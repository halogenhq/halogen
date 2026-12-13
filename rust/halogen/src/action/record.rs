//! [`RecordAction`]: an action that a resource registered, with its type erased, and its state,
//! schema and run on a record.

use std::any::{TypeId, type_name};
use std::borrow::Cow;
use std::marker::PhantomData;

use schemars::Schema;
use serde_json::{Map, Value};

use super::builtin::{Replica, ReplicateAction, ViewAction, assert_not_builtin};
use super::definition::{ActionDefinition, Authorization, Denied, PerRecord, RateLimit, RecordFn};
use super::impersonate::ImpersonateAction;
use super::modal::RecordModal;
use super::queued::assert_queueable;
use super::relationships::Relationships;
use super::result::{ActionResult, is_downloading};
use super::run::{Runner, Typed, check_modal, erase_fill, throttle};
use super::url::{UrlAbility, UrlAction, UrlFn, safe_url};
use super::{Action, Definition, Footer, Model, User};
use crate::auth::confirmation;
use crate::form::StoredFiles;
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::resource::{BoxFuture, ModelResource, ReplacedDelete, ReplacedSave};
use crate::{NotificationAction, schema};

/// An action that [`Actions::add`] or [`Actions::add_url`] registered, with its type erased.
///
/// [`Actions::add`]: super::Actions::add
/// [`Actions::add_url`]: super::Actions::add_url
pub struct RecordAction<R: ModelResource> {
    pub(super) schema: schema::Action,
    /// The action's type, or the call that built a URL action from its label, which a duplicate
    /// ID's panic names.
    source: Cow<'static, str>,
    /// The trigger's label, which each request words in its locale.
    label: Option<Label>,
    visible: Option<Box<RecordFn<R::Model>>>,
    disabled: Option<Box<RecordFn<R::Model>>>,
    authorization: Authorization,
    per_record: PerRecord<R::Model>,
    rate_limit: Option<RateLimit>,
    fill: Option<Box<FillFn<R>>>,
    record_modal: RecordModal<R::Model>,
    /// The field of the action's input that receives the selected records' route keys.
    selected_records: Option<&'static str>,
    pub(super) kind: Kind<R>,
    /// Whether the action answers with a file (see [`ActionDefinition::downloads`]).
    downloads: bool,
    /// What the built-in [`ReplicateAction`]'s copy leaves out and changes, which only it has.
    replica: Option<Replica<R::Model>>,
    /// Whether a run carries the record's version (see [`ActionDefinition::requires_version`]).
    pub(super) requires_version: bool,
    /// Whether the run's toast offers to undo it (see [`ActionDefinition::undoable`]).
    undoable: bool,
    /// Whether the action runs on the queue (see [`ActionDefinition::queued`]).
    queued: bool,
    /// Whether the action destroys or unlinks its record (see [`ActionDefinition::destructive`]).
    destructive: bool,
    /// The write that [`EditAction::save_with`] or [`DeleteAction::delete_with`] puts in place of the model's.
    write: Option<super::builtin::ReplacedWrite<R>>,
    /// Whether the action is [`ImpersonateAction`], which the panel's boot checks against its
    /// impersonation.
    impersonates: bool,
}

impl<R: ModelResource> std::fmt::Debug for RecordAction<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RecordAction")
            .field("selected_records", &self.selected_records)
            .field("downloads", &self.downloads)
            .field("requires_version", &self.requires_version)
            .field("undoable", &self.undoable)
            .field("queued", &self.queued)
            .field("destructive", &self.destructive)
            .finish_non_exhaustive()
    }
}

/// The input, as JSON, that a record action's modal opens with on a record, for a user.
pub(super) type FillFn<R> = dyn Fn(&Model<R>, &User<R>) -> laravel::Result<Value> + Send + Sync;

/// What an action does: run on the server, or open a URL, for the users whom its ability allows. A
/// built-in action that runs, such as `EditAction`, may open its page for a record instead.
pub(super) enum Kind<R: ModelResource> {
    Run(Box<dyn Runner<R>>, Option<Box<UrlFn<R::Model>>>),
    Url(Box<UrlFn<R::Model>>, Option<UrlAbility>),
}

/// Whether a record offers an action to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionState {
    /// The row offers the action.
    Enabled,
    /// The row shows the action, disabled, with the tooltip that tells why.
    Disabled {
        /// Why the action is disabled, if the row says.
        tooltip: Option<String>,
    },
    /// The row shows the action, whose trigger shows the policy's denial as a toast rather than
    /// running it (see [`ActionDefinition::authorization_notification`]).
    Denied {
        /// Why the user may not run the action.
        message: String,
    },
    /// The row doesn't show the action.
    Hidden,
}

impl<R: ModelResource> RecordAction<R> {
    pub(super) fn new<A: Action<R>>(configure: impl FnOnce(Definition<A, R>) -> Definition<A, R>) -> Self {
        assert_not_builtin::<A>(A::NAME);
        let mut definition = configure(A::definition(ActionDefinition::new()));
        check_modal(A::NAME, definition.form.as_ref());
        assert!(
            !definition.in_modal || TypeId::of::<A>() == TypeId::of::<ViewAction>(),
            "the action `{}` can't open in a modal: only `ViewAction` has a page to show in one",
            A::NAME,
        );
        let fill = definition
            .fill
            .take()
            .map(|fill| erase_fill::<R, A::Input>(A::NAME, fill));
        assert_queueable(A::NAME, &definition);
        let record_modal = std::mem::take(&mut definition.record_modal);
        let per_record = std::mem::take(&mut definition.per_record);
        assert!(
            !definition.atomic && definition.titles.is_empty(),
            "the action `{}` runs on one record: only a bulk action is atomic or has its toast's titles",
            A::NAME,
        );
        let replica = std::mem::take(&mut definition.replica);
        let replica = match TypeId::of::<A>() == TypeId::of::<ReplicateAction>() {
            true => Some(replica),
            false => {
                assert!(
                    !replica.is_set(),
                    "the action `{}` makes no copy: only `ReplicateAction` has excluded attributes or mutates its data",
                    A::NAME,
                );
                None
            }
        };
        let selected_records = definition.selected_records.take();
        let write = definition.write.take().map(super::builtin::ReplacedWrite::new::<A>);
        let footers: Vec<Footer<R, A::Input>> = std::mem::take(&mut definition.footers)
            .into_iter()
            .map(|entry| {
                *entry.footer.downcast().unwrap_or_else(|_| {
                    panic!(
                        "the footer action `{}` of `{}` is an action of another resource",
                        entry.name,
                        A::NAME
                    )
                })
            })
            .collect();
        let width = definition.modal.width();
        let label = definition.trigger_label();
        let mut schema = definition.to_schema(A::NAME);
        schema.modal_content = record_modal.content_schema();
        // The modal loads its footer actions' states on its record, which hide or disable them.
        schema.has_record_modal = fill.is_some() || record_modal.is_set() || !footers.is_empty();
        schema.extra_footer_actions = footers.iter().map(|footer| footer.action.schema.clone()).collect();
        schema.modal_width = width.or_else(|| schema.default_modal_width());
        schema.selected_records_field = selected_records.map(str::to_owned);
        let runner = Box::new(Typed::<A, R> {
            form: definition.form,
            footers,
            action: PhantomData,
        });
        Self {
            schema,
            source: Cow::Borrowed(type_name::<A>()),
            label,
            visible: definition.visible,
            disabled: definition.disabled,
            authorization: definition.authorization,
            per_record,
            rate_limit: definition.rate_limit,
            fill,
            record_modal,
            selected_records,
            kind: Kind::Run(runner, definition.url),
            downloads: definition.downloads,
            replica,
            requires_version: definition.requires_version,
            undoable: definition.undoable,
            queued: definition.queued,
            destructive: definition.destructive,
            write,
            impersonates: TypeId::of::<A>() == TypeId::of::<ImpersonateAction>(),
        }
    }

    /// The URL action `action`, whose [`visible_for`](UrlAction::visible_for) ability, if any, checks
    /// the resource's user.
    ///
    /// # Panics
    ///
    /// When `action` takes the name of a built-in action, has no URL, or its ability checks another
    /// user than the resource's.
    pub(super) fn from_url(action: UrlAction<R::Model>) -> Self {
        assert_not_builtin::<UrlAction<R::Model>>(&action.name);
        let schema = action.to_schema();
        let source = Cow::Owned(action.source());
        let label = action.trigger_label();
        let url = action.url.unwrap_or_else(|| {
            panic!(
                "the URL action `{}` has no URL: give it one with `.url_with(|record| ..)`",
                action.name
            )
        });
        if let Some(ability) = &action.ability {
            ability.assert_user::<R::User>(&action.name);
        }
        let ability = action.ability;
        Self {
            schema,
            source,
            label,
            visible: action.visible,
            disabled: None,
            authorization: Authorization::default(),
            per_record: PerRecord::default(),
            rate_limit: None,
            fill: None,
            record_modal: RecordModal::default(),
            selected_records: None,
            kind: Kind::Url(url, ability),
            downloads: false,
            replica: None,
            requires_version: false,
            undoable: false,
            queued: false,
            destructive: false,
            write: None,
            impersonates: false,
        }
    }

    /// The action's wire name, such as `publish`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    /// The action's wire name and its source: its type, or the call that built a URL action from its
    /// label.
    pub(super) fn id(&self) -> (&str, &str) {
        (&self.schema.name, &self.source)
    }

    /// The field of the action's input that receives the route keys of the table's selected
    /// records, when its definition [`access_selected_records`](ActionDefinition::access_selected_records).
    /// The resource's `run_action` narrows the keys that a run sends in it to the records of its
    /// query scope before it runs the action.
    pub fn selected_records_field(&self) -> Option<&'static str> {
        self.selected_records
    }

    /// The action's schema as every record shows it, with its label in the request's locale.
    pub(crate) fn localized_schema(&self) -> schema::Action {
        super::definition::localized(self.schema.clone(), self.label.as_ref())
    }

    /// The action's label in the request's locale.
    fn label_text(&self) -> String {
        self.label
            .as_ref()
            .map_or_else(|| self.schema.label.clone(), Label::text)
    }

    /// The action's schema, with its modal and its footer actions' as `user` may see them.
    pub(super) fn schema_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, schema::Action> {
        Box::pin(async move {
            let mut schema = self.localized_schema();
            if let Kind::Run(runner, _) = &self.kind {
                schema.schema = runner.modal_for(user).await?;
                for (footer, action) in schema.extra_footer_actions.iter_mut().zip(runner.footers()) {
                    *footer = action.schema_for(user).await?;
                }
            }
            Ok(schema)
        })
    }

    /// The footer action named `name` that the action's modal offers. Any other name is a `404`.
    pub(super) fn footer(&self, name: &str) -> laravel::Result<&Self> {
        match &self.kind {
            Kind::Run(runner, _) => runner.footers().into_iter().find(|footer| footer.name() == name),
            Kind::Url(..) => None,
        }
        .ok_or_else(|| laravel::abort(404))
    }

    /// The input, as JSON, that the footer action named `name` opens with on `record`, from `input`,
    /// this action's input, once it is valid.
    pub(super) async fn footer_fill(
        &self,
        name: &str,
        user: &R::User,
        record: &R::Model,
        input: Map<String, Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<Value> {
        match &self.kind {
            Kind::Run(runner, _) => runner.footer_fill(name, user, record, input, relationships).await,
            Kind::Url(..) => Err(laravel::abort(404)),
        }
    }

    /// What the action's modal shows of `record` to `user`, starting from `fill` when it is given, or
    /// else from the action's own [`fill`](ActionDefinition::fill_with) (see [`Actions::modal`]). The
    /// fill's values are those its fields show, without the fields that `user` may not see, and its
    /// footer actions' states are those that `record` offers `user`: a footer action without one is
    /// hidden.
    pub(super) async fn modal(
        &self,
        user: &R::User,
        record: &R::Model,
        attributes: &Map<String, Value>,
        fill: Option<Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<schema::ActionModal> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        let mut modal = schema::ActionModal::default();
        let fill = match fill {
            Some(fill) => Some(fill),
            None => self.fill.as_ref().map(|fill| fill(record, user)).transpose()?,
        };
        if let Some(fill) = fill {
            let values = match runner.shown_fill(user, fill).await? {
                Value::Object(values) => values,
                _ => Map::new(),
            };
            let components = self.schema.schema.as_deref().unwrap_or_default();
            modal.option_labels = relationships.labels(user, components, &values).await?;
            modal.fill = Some(values);
        }
        self.record_modal.apply(&mut modal, user, record, attributes).await?;
        let footers = runner.footers();
        if !footers.is_empty() {
            let mut states = std::collections::BTreeMap::new();
            for footer in footers {
                if let Some(state) = footer.record_state(user, record).await? {
                    states.insert(footer.name().to_owned(), state);
                }
            }
            modal.footer_actions = Some(states);
        }
        Ok(modal)
    }

    /// Whether `record` offers the action to `user`: hidden when its `visible` closure says so, or
    /// when `authorize` denies, unless the action shows the denial as a tooltip or a notification
    /// and the denial has a message; disabled when its `disabled` closure says so. A URL action is
    /// hidden on the records that it gives no URL that it may open, and from the users whom its
    /// `visible_for` ability denies.
    pub async fn state(&self, user: &R::User, record: &R::Model) -> laravel::Result<ActionState> {
        if !self.is_visible(record) {
            return Ok(ActionState::Hidden);
        }
        let runner = match &self.kind {
            Kind::Run(runner, _) => runner,
            Kind::Url(url, ability) => {
                let allowed = match ability {
                    Some(ability) => ability.allows(self.name(), user).await?,
                    None => true,
                };
                return Ok(match (allowed, safe_url(url, record)) {
                    (true, Some(_)) => ActionState::Enabled,
                    _ => ActionState::Hidden,
                });
            }
        };
        let access = runner.authorize(user, record).await?;
        if !access.allowed() {
            return Ok(match (self.authorization.denied, self.authorization.message(access)) {
                (Denied::Tooltip, Some(message)) => ActionState::Disabled { tooltip: Some(message) },
                (Denied::Notification, Some(message)) => ActionState::Denied { message },
                _ => ActionState::Hidden,
            });
        }
        Ok(match self.is_disabled(record) {
            true => ActionState::Disabled { tooltip: None },
            false => ActionState::Enabled,
        })
    }

    /// The action under the toast of a run that it undoes (see [`ActionResult::undo`]), which runs it
    /// on `record` as the record's own trigger does, under its label: none unless `record` offers it
    /// to `user`.
    ///
    /// # Errors
    ///
    /// Fails for an action that collects input or opens a URL, which a toast can't run, and when the
    /// resource's URLs do.
    pub async fn undo_offer(&self, user: &R::User, record: &R::Model) -> laravel::Result<Option<NotificationAction>> {
        if self.schema.schema.is_some() || !matches!(self.kind, Kind::Run(_, None)) {
            return Err(laravel::Error::msg(format!(
                "the action `{}` undoes a run from its toast, which can't open a modal or a page",
                self.name()
            )));
        }
        if self.state(user, record).await? != ActionState::Enabled {
            return Ok(None);
        }
        let url = format!(
            "{}/actions/{}",
            R::record_url(record, crate::resource::RecordPage::View)?,
            self.name()
        );
        Ok(Some(NotificationAction::undo_run(self.label_text(), self.name(), url)))
    }

    /// What the action is on `record` for `user`, as the page receives it: `None` when the record
    /// hides it, and the URL of a URL action or of a built-in action that opens a page. A disabled
    /// action has no URL, so that its trigger can't open the page.
    pub async fn record_state(
        &self,
        user: &R::User,
        record: &R::Model,
    ) -> laravel::Result<Option<schema::RecordActionState>> {
        let mut state = match self.state(user, record).await? {
            ActionState::Hidden => return Ok(None),
            ActionState::Disabled { tooltip } => schema::RecordActionState {
                disabled: true,
                tooltip,
                ..schema::RecordActionState::default()
            },
            ActionState::Denied { message } => schema::RecordActionState {
                authorization_notification: Some(message),
                ..schema::RecordActionState::default()
            },
            ActionState::Enabled => schema::RecordActionState {
                url: match &self.kind {
                    Kind::Url(url, _) | Kind::Run(_, Some(url)) => safe_url(url, record),
                    Kind::Run(_, None) => None,
                },
                ..schema::RecordActionState::default()
            },
        };
        self.per_record.apply(record, &mut state);
        Ok(Some(state))
    }

    /// Checks that `record` offers the action to `user`. A request for an action that the record
    /// hides or disables is a `403`, with the message of `authorize`'s denial. A URL action has no
    /// endpoint: a request for one is a `404`.
    pub async fn authorize(&self, user: &R::User, record: &R::Model) -> laravel::Result<()> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        if !self.is_visible(record) || self.is_disabled(record) {
            return Err(laravel::abort(403));
        }
        runner.authorize(user, record).await?.authorize()
    }

    /// Validates `input` against the action's modal, checks its relationship selects against
    /// `relationships`, decodes it into the action's input and runs the action on `record`. The
    /// selected records' keys in `input`, for an action that reads them, pass as they are, so the
    /// caller narrows them to its scope first. Call [`authorize`](Self::authorize) first.
    ///
    /// A download action's run, outside its download's link, stops once the input is valid, with
    /// the [pending download](ActionResult::is_pending_download) that the link runs with. So does a
    /// queued action's outside its job, with the [pending run](ActionResult::is_pending_queue) that
    /// the job runs with.
    ///
    /// The run stores the uploads that the modal's file fields submit, and returns them with the
    /// result: the caller commits them once its write transaction commits, as a save does, or
    /// discards them when the write fails. A run that fails discards them itself.
    pub async fn run(
        &self,
        user: &R::User,
        record: &mut R::Model,
        mut input: Map<String, Value>,
        relationships: &Relationships<'_, R::User>,
    ) -> laravel::Result<(ActionResult, StoredFiles)> {
        let Kind::Run(runner, _) = &self.kind else {
            return Err(laravel::abort(404));
        };
        if self.replica.is_some() {
            return Err(laravel::Error::msg(
                "a `ReplicateAction` runs through its resource, which creates the copy",
            ));
        }
        let selected = self.selected_records.map(|field| {
            let keys = input.remove(field).unwrap_or_else(|| Value::Array(Vec::new()));
            (field, keys)
        });
        if self.downloads && !is_downloading() {
            runner.check(user, input.clone(), relationships).await?;
            if let Some((field, keys)) = selected {
                input.insert(field.to_owned(), keys);
            }
            return Ok((ActionResult::pending_download(input), StoredFiles::default()));
        }
        if self.queued && !super::queued::is_running() {
            runner.check(user, input.clone(), relationships).await?;
            if let Some((field, keys)) = selected {
                input.insert(field.to_owned(), keys);
            }
            let label = self.label_text();
            return Ok((ActionResult::pending_queue(input, label), StoredFiles::default()));
        }
        if self.undoable {
            super::undo::collect();
        }
        runner.run(user, record, input, selected, relationships).await
    }

    /// Whether a run carries the record's version as the page or the row showed it (see
    /// [`ActionDefinition::requires_version`]).
    pub fn requires_version(&self) -> bool {
        self.requires_version
    }

    /// Whether the action destroys or unlinks its record (see [`ActionDefinition::destructive`]).
    pub fn is_destructive(&self) -> bool {
        self.destructive
    }

    /// The JSON Schema 2020-12 of the input that a run by `user` takes: the modal's fields that
    /// `user` may change (see [`Form::json_schema`](crate::form::Form::json_schema)), or the action's
    /// input's own without a modal (see [`Input::json_schema`](super::Input::json_schema)). `None`
    /// for a URL action, which opens a page rather than running.
    ///
    /// # Errors
    ///
    /// When a field's policy method fails.
    pub async fn input_json_schema(&self, user: &R::User) -> laravel::Result<Option<Schema>> {
        match &self.kind {
            Kind::Run(runner, _) => Ok(Some(runner.input_json_schema(user).await?)),
            Kind::Url(..) => Ok(None),
        }
    }

    /// What the copy of the built-in [`ReplicateAction`] leaves out and changes, which its
    /// resource creates through the create form, rather than [`run`](Self::run).
    pub fn replica(&self) -> Option<&Replica<R::Model>> {
        self.replica.as_ref()
    }

    /// The update that [`EditAction::save_with`] puts in place of the model's, which the resource's
    /// write path calls when the action edits in a modal.
    ///
    /// [`EditAction::save_with`]: super::EditAction::save_with
    pub fn replaced_save(&self) -> Option<&ReplacedSave<R::Model, R::User>> {
        match &self.write {
            Some(super::builtin::ReplacedWrite::Save(using)) => Some(using),
            _ => None,
        }
    }

    /// The delete that [`DeleteAction::delete_with`] puts in place of the model's, which the resource's
    /// write path calls rather than [`run`](Self::run).
    ///
    /// [`DeleteAction::delete_with`]: super::DeleteAction::delete_with
    pub fn replaced_delete(&self) -> Option<&ReplacedDelete<R::Model, R::User>> {
        match &self.write {
            Some(super::builtin::ReplacedWrite::Delete(using)) => Some(using),
            _ => None,
        }
    }

    /// Whether the action is [`ImpersonateAction`], whose run needs the panel's impersonation.
    pub(super) fn impersonates(&self) -> bool {
        self.impersonates
    }

    fn is_visible(&self, record: &R::Model) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(record))
    }

    fn is_disabled(&self, record: &R::Model) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled(record))
    }
}

impl<R: ModelResource<User: PanelUser>> RecordAction<R> {
    /// Refuses a run when `sent`, the version that the page or a client read, isn't `current`, the
    /// locked record's: a `409` whose message, "The post changed since you opened it.", names the
    /// record by `model_label`, and which the page shows as a danger toast. The page sends a version
    /// for an action that requires it, and an API client for any delete that its `If-Match` names. A
    /// run that sends no version passes.
    pub async fn check_version(
        &self,
        sent: Option<&str>,
        current: Option<&Value>,
        model_label: &str,
    ) -> laravel::Result<()> {
        let Some(sent) = sent else {
            return Ok(());
        };
        if current.is_some_and(|current| version_text(current) == sent) {
            return Ok(());
        }
        let panel = crate::panel::current::<R::User>().await?;
        Err(laravel::abort_with(
            409,
            panel.trans("actions.changed_since_opened", &[("label", &model_label)]),
        ))
    }

    /// Counts a run by `user` on the record whose route key is `key`, of the resource `slug`, against
    /// the action's [`rate_limit`](ActionDefinition::rate_limit). A run over it is a `429`.
    /// A download action counts the run of its download's link, which runs it, rather than the request
    /// that checks it, and a queued action the request that queues it, rather than its job. A run that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) the user
    /// hasn't given recently is a `423`.
    pub async fn throttle(&self, user: &R::User, slug: &str, key: &str) -> laravel::Result<()> {
        confirmation::require::<R::User>(&self.schema, Some((slug, key))).await?;
        if (self.downloads && !is_downloading()) || (self.queued && super::queued::is_running()) {
            return Ok(());
        }
        throttle(self.rate_limit.as_ref(), user, &format!("{slug}|{}|{key}", self.name())).await
    }
}

/// A record's version token (D24) as a run sends it back: an integer as its digits, and a time as
/// its text.
pub(crate) fn version_text(version: &Value) -> String {
    match version {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}
