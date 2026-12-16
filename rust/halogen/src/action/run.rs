use std::any::TypeId;
use std::marker::PhantomData;

use laravel::auth::Access;
use laravel::rate_limit;
use schemars::Schema;
use serde::Serialize;
use serde_json::{Map, Value};

use super::definition::{Fill, RateLimit};
use super::input::Input;
use super::record::{FillFn, RecordAction};
use super::relationships::Relationships;
use super::result::ActionResult;
use super::{Action, Footer};
use crate::PanelUser;
use crate::entries::InfolistAccess;
use crate::form::input::stop_precognition_after_step;
use crate::form::state::live_fields_problem;
use crate::form::{
    FieldAccess, FileRules, Form, ItemKeys, Operation, StoredFiles, has_uploads, store_files, upload_rules,
};
use crate::http::precognition::Precognition;
use crate::resource::{BoxFuture, ModelResource};
use crate::schema;

pub(super) trait Runner<R: ModelResource>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a R::User, record: &'a R::Model) -> BoxFuture<'a, Access>;

    fn modal_access<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, FieldAccess>;

    fn modal_with(&self, access: &FieldAccess) -> Option<Vec<schema::Component>>;

    fn shown_fill<'a>(&'a self, user: &'a R::User, fill: Value) -> BoxFuture<'a, Value>;

    fn footers(&self) -> Vec<&RecordAction<R>>;

    fn footer_fill<'a>(
        &'a self,
        name: &'a str,
        user: &'a R::User,
        record: &'a R::Model,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, Value>;

    fn check<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ()>;

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        record: &'a mut R::Model,
        input: Map<String, Value>,
        selected: Option<(&'static str, Value)>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, (ActionResult, StoredFiles)>;

    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules>;

    fn input_json_schema<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Schema>;

    #[cfg(feature = "dev-mcp")]
    fn declared_input(&self) -> Schema;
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

    fn modal_access<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, FieldAccess> {
        Box::pin(modal_access(self.form.as_ref(), user))
    }

    fn modal_with(&self, access: &FieldAccess) -> Option<Vec<schema::Component>> {
        modal_with(self.form.as_ref(), access)
    }

    fn input_json_schema<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Schema> {
        Box::pin(input_json_schema(self.form.as_ref(), user))
    }

    #[cfg(feature = "dev-mcp")]
    fn declared_input(&self) -> Schema {
        declared_input(self.form.as_ref())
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
            let input = match A::Input::decode(values) {
                Ok(input) => input,
                Err(error) => {
                    files.discard().await;
                    return Err(error);
                }
            };
            match A::handle(record, user, input).await {
                Ok(result) => Ok((result, files)),
                failed => {
                    files.settle(&failed).await;
                    failed.map(|result| (result, StoredFiles::default()))
                }
            }
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(modal_upload_rules(self.form.as_ref(), user, path))
    }
}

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

/// What one user may see and do in the modal of an action: its fields, the entries of a record action's
/// content, and the modals of its footer actions, in their order.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub(super) struct ModalAccess {
    pub(super) form: FieldAccess,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) content: Option<InfolistAccess>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) footers: Vec<Self>,
}

/// What one user may do in the modals of the actions that a place shows, in their order, as
/// [`Actions::access`](super::Actions::access) and [`BulkActions::access`](super::BulkActions::access)
/// find it: everything that the actions' schema depends on beside what they declare.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ActionsAccess(pub(super) Vec<ModalAccess>);

impl ActionsAccess {
    // An action without its access would show the fields that a policy hides.
    pub(super) fn modals<'a>(&'a self) -> impl FnMut() -> &'a ModalAccess {
        let mut modals = self.0.iter();
        move || modals.next().expect("an access of the same actions, in the same panel")
    }
}

pub(super) async fn modal_access<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<FieldAccess> {
    match form {
        Some(form) => form.access(user).await,
        None => Ok(FieldAccess::default()),
    }
}

pub(super) fn modal_with<I: 'static>(form: Option<&Form<I>>, access: &FieldAccess) -> Option<Vec<schema::Component>> {
    form.map(|form| form.to_schema_for(access).components)
}

pub(super) async fn modal_for<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<Option<Vec<schema::Component>>> {
    Ok(modal_with(form, &modal_access(form, user).await?))
}

pub(super) async fn input_json_schema<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
) -> laravel::Result<Schema> {
    match form {
        Some(form) => Ok(form.json_schema(Operation::Create, &form.access(user).await?)),
        None => Ok(I::json_schema()),
    }
}

#[cfg(feature = "dev-mcp")]
pub(super) fn declared_input<I: Input>(form: Option<&Form<I>>) -> Schema {
    form.map_or_else(I::json_schema, |form| {
        form.json_schema(Operation::Create, &FieldAccess::default())
    })
}

// A Precognition request (D29) stops here with a `204` once the input is valid, so the action never runs.
pub(super) async fn validate<I: Input, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    input: Map<String, Value>,
    relationships: &Relationships<'_, U>,
) -> laravel::Result<I> {
    I::decode(validated(form, user, input, relationships).await?)
}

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
    let access = form.access(user).await?;
    let (states, mut values) = form.resolve(Operation::Create, input, None, &access, &[])?;
    let rules = laravel::validation::Rules::new();
    // The input is no record, so a `unique_in` check ignores none.
    let unique = crate::page::unique_in(form, None);
    Precognition::asked(
        form.validate_resolved(Operation::Create, &states, &mut values, &access, rules, unique)
            .await,
    )?;
    Precognition::asked(relationships.check(user, &form.to_schema().components, &values).await)?;
    stop_precognition_after_step(form, Operation::Create, user, &values).await?;
    Ok(values)
}

// A run that takes no uploads fails here: its files can't be ones that the user uploaded.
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

pub(super) async fn modal_upload_rules<I: 'static, U: Send + Sync + 'static>(
    form: Option<&Form<I>>,
    user: &U,
    path: &str,
) -> laravel::Result<FileRules> {
    let form = form.ok_or_else(|| laravel::abort(404))?;
    let fields: Vec<_> = form.fields().collect();
    upload_rules(&fields, &form.access(user).await?, path, Operation::Create)
}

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

#[track_caller]
pub(super) fn assert_no_uploads<I: 'static>(name: &str, form: Option<&Form<I>>, place: &str) {
    if form.is_some_and(|form| has_uploads(form)) {
        panic!("the action `{name}` can't upload files: {place} take no uploads, only a resource's and a page's do");
    }
}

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

// A Precognition request runs nothing, so its middleware's own throttle bounds it.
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
