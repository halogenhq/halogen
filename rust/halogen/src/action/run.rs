//! The typed half of a record action: its own `authorize` and `handle`, and the validation of its
//! modal's input and uploads.

use std::any::TypeId;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::rate_limit;
use schemars::Schema;
use serde_json::{Map, Value};

use super::definition::{Fill, RateLimit};
use super::input::Input;
use super::record::{FillFn, RecordAction};
use super::relationships::Relationships;
use super::result::ActionResult;
use super::{Action, Footer};
use crate::form::input::stop_precognition_after_step;
use crate::form::state::live_fields_problem;
use crate::form::{FileRules, Form, ItemKeys, Operation, StoredFiles, has_uploads, store_files, upload_rules};
use crate::http::PanelUser;
use crate::http::precognition::Precognition;
use crate::resource::{BoxFuture, ModelResource};
use crate::schema;

/// The typed half of a [`RecordAction`]: the action's own `authorize` and `handle`.
pub(super) trait Runner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    /// `fill` as the modal's fields show it to `user`: each value after its field's `format_state`,
    /// without the fields that the user may not see.
    fn shown_fill<'a>(&'a self, user: &'a R::User, fill: Value) -> BoxFuture<'a, Value>;

    /// The actions that the modal's footer offers.
    fn footers(&self) -> Vec<&RecordAction<R>>;

    fn footer_fill<'a>(
        &'a self,
        name: &'a str,
        user: &'a R::User,
        record: &'a R::Model,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Value>;

    /// Validates `input`, as a run does, without running the action.
    fn check<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ()>;

    /// Runs the action with `input`, and with `selected`, the field of the input that receives the
    /// selected records' keys and those keys, for an action that reads them, with the uploads that
    /// the run stored, which the caller commits.
    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
        selected: Option<(&'static str, Value)>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)>;

    /// The rules of the modal's file field at `path`, for which `user` uploads a file.
    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules>;

    /// The JSON Schema of the input that a run by `user` takes.
    fn input_json_schema<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Schema>;
}

pub(super) struct Typed<A: Action<R>, R: ModelResource> {
    pub(super) form: Option<Form<A::Input>>,
    pub(super) footers: Vec<Footer<R, A::Input>>,
    pub(super) action: PhantomData<fn() -> (A, R)>,
}

impl<A: Action<R>, R: ModelResource> Runner<R> for Typed<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user, record))
    }

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn input_json_schema<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Schema> {
        Box::pin(input_json_schema(self.form.as_ref(), user))
    }

    fn shown_fill<'a>(&'a self, user: &'a R::User, fill: Value) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let Some(form) = &self.form else {
                return Ok(Value::Object(Map::new()));
            };
            let mut fill = form.format_states(fill)?;
            if let Value::Object(values) = &mut fill {
                form.access(user).await?.hide_in(values);
            }
            Ok(fill)
        })
    }

    fn footers(&self) -> Vec<&RecordAction<R>> {
        self.footers.iter().map(|footer| &footer.action).collect()
    }

    fn footer_fill<'a>(
        &'a self,
        name: &'a str,
        user: &'a R::User,
        record: &'a R::Model,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let footer = self
                .footers
                .iter()
                .find(|footer| footer.action.name() == name)
                .ok_or_else(|| laravel::abort(404))?;
            let input = validate::<A::Input, _>(self.form.as_ref(), user, input, relationships).await?;
            (footer.fill)(record, user, input)
        })
    }

    fn check<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            validate::<A::Input, _>(self.form.as_ref(), user, input, relationships).await?;
            Ok(())
        })
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
        selected: Option<(&'static str, Value)>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)> {
        Box::pin(async move {
            let mut values = validated(self.form.as_ref(), user, input, relationships).await?;
            let files = store_modal_files(self.form.as_ref(), &mut values, relationships).await?;
            if let Some((field, keys)) = selected {
                values.insert(field.to_owned(), keys);
            }
            let ran = match A::Input::decode(values) {
                Ok(input) => A::handle(record, user, input).await,
                Err(error) => Err(error),
            };
            match ran {
                Ok(result) => Ok((result, files)),
                Err(error) => {
                    files.discard().await;
                    Err(error)
                }
            }
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(modal_upload_rules(self.form.as_ref(), user, path))
    }
}

/// Checks that the modal `form` of the action `name` can be submitted.
///
/// # Panics
///
/// When its fields' conditions read one another in a cycle, or a field is `unique` without the
/// table that `unique_in` names, since an action's input has no table of its own to check against.
pub(super) fn check_modal<I: 'static>(name: &str, form: Option<&Form<I>>) {
    let Some(form) = form else {
        return;
    };
    if let Err(error) = form.check(&[]) {
        panic!("the action `{name}`'s modal: {error}");
    }
    let owner = format!("the action `{name}`'s modal");
    if let Some(problem) =
        live_fields_problem(form, &owner).or_else(|| super::form_action::form_actions_problem(form, &owner))
    {
        panic!("{problem}");
    }
    if let Some(field) = form.fields().find(|field| field.is_unique() && !field.has_unique_in()) {
        panic!(
            "the action `{name}` can't check that `{}` is unique: an action's input has no table, so name the column \
             to check with `unique_in`",
            field.name(),
        );
    }
}

/// The fields of the modal `form` as `user` may see them (see [`Form::schema_for`]).
pub(super) async fn modal_for<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<Option<Vec<schema::Component>>> {
    match form {
        Some(form) => Ok(Some(form.schema_for(user).await?.0.components)),
        None => Ok(None),
    }
}

/// The JSON Schema of the input that the modal `form` takes from `user`, which validates it as a
/// create form does, or without a modal, the input's own.
pub(super) async fn input_json_schema<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<Schema> {
    match form {
        Some(form) => Ok(form.json_schema(Operation::Create, &form.access(user).await?)),
        None => Ok(I::json_schema()),
    }
}

/// Validates `input` against the modal's `form`, as a create form validates `user`'s input, with
/// each repeater and builder item's own rules, checks that its relationship selects choose records
/// that `relationships` offer, and decodes what the form writes into the action's input. Without a
/// modal, the input is empty.
///
/// A Precognition request (D29), which a wizard's "Next" and a footer action send, stops here once
/// the input is valid, with the `204` that the endpoint answers, so that the action never runs. It
/// validates only the fields that it names, when it names some, and a wizard's step that they fill
/// runs its `after_validation`, whose changes the answer carries.
pub(super) async fn validate<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<I> {
    I::decode(validated(form, user, input, relationships).await?)
}

/// The values that [`validate`] decodes into the action's input, once they are valid.
async fn validated<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<Map<String, Value>> {
    let Some(form) = form else {
        Precognition::stop()?;
        return Ok(Map::new());
    };
    let precognition = Precognition::current();
    let only = |result| match &precognition {
        Some(precognition) => precognition.only_errors(result),
        None => result,
    };
    let access = form.access(user).await?;
    let (states, mut values) = form.resolve(Operation::Create, input, None, &access, &[])?;
    let rules = laravel::validation::Rules::new();
    // The input is no record, so a `unique_in` check ignores none.
    let unique = crate::page::unique_in(form, None);
    only(
        form.validate_resolved(Operation::Create, &states, &mut values, &access, rules, unique)
            .await,
    )?;
    only(relationships.check(user, &form.to_schema().components, &values).await)?;
    stop_precognition_after_step(form, Operation::Create, user, &values).await?;
    Ok(values)
}

/// Stores the uploads that the modal `form`'s file fields submit in `values`, its validated input, for
/// the action that `relationships` names, as a save stores its form's (see
/// [`FileUpload`](crate::form::FileUpload)). The run commits them once the action succeeds.
///
/// A modal with file fields whose run takes no uploads, such as a relation manager's, fails: its
/// fields upload nothing, so the files that it submits can't be ones that the user uploaded.
async fn store_modal_files<I: 'static, U: 'static>(
    form: Option<&Form<I>>,
    values: &mut Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<StoredFiles> {
    let Some(form) = form.filter(|form| has_uploads(form)) else {
        return Ok(StoredFiles::default());
    };
    let target = relationships.upload_target().ok_or_else(|| {
        laravel::Error::msg("this action's modal uploads files, which only a resource's or a page's actions take")
    })?;
    store_files(form, target, values, None, None, &ItemKeys::default()).await
}

/// The rules of the file field at `path` of the modal `form`, for which `user` uploads a file: a
/// `404` without such a field, and a `403` when `visible_for` or `editable_for` keeps it from the user.
pub(super) async fn modal_upload_rules<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    path: &str,
) -> laravel::Result<FileRules> {
    let form = form.ok_or_else(|| laravel::abort(404))?;
    let fields: Vec<_> = form.fields().collect();
    upload_rules(&fields, &form.access(user).await?, path, Operation::Create)
}

/// Validates `input` against the modal `form`, as [`validate`] does, and stores the uploads that its
/// file fields submit, for an action that runs on no record: its run commits the files once it
/// succeeds, and discards them when it fails.
pub(super) async fn validate_with_files<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<(I, StoredFiles)> {
    let mut values = validated(form, user, input, relationships).await?;
    let files = store_modal_files(form, &mut values, relationships).await?;
    match I::decode(values) {
        Ok(input) => Ok((input, files)),
        Err(error) => {
            files.discard().await;
            Err(error)
        }
    }
}

/// Panics when the modal `form` of the action `name`, which runs where nothing takes uploads, such as
/// a bulk action or the user menu's, has a file field.
#[track_caller]
pub(super) fn assert_no_uploads<I: 'static>(name: &str, form: Option<&Form<I>>, place: &str) {
    if form.is_some_and(|form| has_uploads(form)) {
        panic!("the action `{name}` can't upload files: {place} take no uploads, only a resource's and a page's do");
    }
}

/// `fill`, which only a record action whose resource's user is `U` takes, with its user's type
/// checked once, at boot.
///
/// # Panics
///
/// When `fill` takes another user than the resource's.
pub(super) fn erase_fill<R: ModelResource, I: Input>(name: &str, fill: Fill<R::Model, I>) -> Box<FillFn<R>> {
    assert!(
        fill.user == TypeId::of::<R::User>(),
        "the action `{name}`'s `fill` takes a `{}`, but its resource's user is a `{}`",
        fill.user_type,
        std::any::type_name::<R::User>(),
    );
    let (user_type, fill) = (fill.user_type, fill.fill);
    let name = name.to_owned();
    Box::new(move |record, user| {
        let input = fill(record, user).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the action `{name}`'s `fill` takes a `{user_type}`, not the panel's user"
            ))
        })?;
        Ok(serde_json::to_value(input)?)
    })
}

/// Counts a run of an action by `user` against its `rate_limit`, under the panel, the user and
/// `scope`, which names the resource, the action and its records. A run over the limit is a `429`
/// with the action's [`rate_limited_notification_with`](super::ActionDefinition::rate_limited_notification_with), or
/// else the toast that [`throttle`](crate::http::throttle) answers it with. A Precognition request
/// runs nothing, so it isn't counted: the Precognition middleware's own throttle bounds it.
pub(super) async fn throttle<U: PanelUser>(
    rate_limit: Option<&RateLimit>,
    user: &U,
    scope: &str,
) -> laravel::Result<()> {
    let (Some(rate_limit), None) = (rate_limit, Precognition::current()) else {
        return Ok(());
    };
    let (path, actor, _) = crate::macro_support::written_by(user)?;
    let key = format!("halogen.action:{path}|{scope}|{actor}");
    let Some(notification) = &rate_limit.notification else {
        let panel = crate::panel::current::<U>().await?;
        return crate::http::throttle(&panel, &key, rate_limit.limit).await;
    };
    let Err(too_many) = rate_limit::attempt(&key, rate_limit.limit).await? else {
        return Ok(());
    };
    notification(too_many.retry_after()).send()?;
    Err(too_many.into())
}
