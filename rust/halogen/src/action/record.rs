use std::any::{TypeId, type_name};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::builtin::{ReplacedWrite, Replica, ReplicateAction, ViewAction, assert_not_builtin, assert_own_transaction};
use super::definition::{ActionDefinition, ActionSpec, Authorization, Denied, FillFn, PerRecord, RateLimit, Words};
use super::files::makes_file;
use super::impersonate::ImpersonateAction;
use super::modal::RecordModal;
use super::queued::assert_queueable;
use super::result::{ActionResult, Answers, PendingQueue};
#[cfg(feature = "dev-mcp")]
use super::run::declared_input;
use super::run::{
    ModalAccess, RunInput, Runner, Typed, blank_passwords, check_modal, input_json_schema, modal_access, modal_with,
    option_labels, requires_file, throttle, validated, validated_with_files, without_password,
};
use super::uploads::Taking;
use super::url::{UrlAbility, UrlActionSpec, safe_url};
use super::{ActionOf, Footer};
use crate::accounts::confirmation;
use crate::form::{FormSpec, StoredFiles, UploadTarget};
use crate::http::precognition::Precognition;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::panel::{AbilityList, Decider};
use crate::records::StaleRecord;
use crate::resource::engine::managers::needs_update;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn, ReplacedDelete, ReplacedSave};
use crate::version::{ExpectedVersion, VersionMissing};
use crate::{NotificationAction, PanelUser, schema};

/// An action that [`Actions::add`] or [`Actions::add_url`] registered, with its type erased.
///
/// [`Actions::add`]: super::Actions::add
/// [`Actions::add_url`]: super::Actions::add_url
pub struct RecordAction<U> {
    pub(super) schema: schema::Action,
    source: Cow<'static, str>,
    words: Words,
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    authorization: Authorization,
    per_record: PerRecord,
    rate_limit: Option<RateLimit>,
    fill: Option<Box<FillFn<U>>>,
    record_modal: RecordModal,
    selected_records: Option<&'static str>,
    pub(super) kind: Kind<U>,
    answers: Answers,
    replica: Option<Replica>,
    pub(super) requires_version: bool,
    undoable: bool,
    queued: bool,
    run: super::queued::RunOptions,
    without_database_transactions: bool,
    destructive: bool,
    write: Option<ReplacedWrite<U>>,
    impersonates: bool,
}

impl<U> std::fmt::Debug for RecordAction<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RecordAction")
            .field("selected_records", &self.selected_records)
            .field("answers", &self.answers)
            .field("requires_version", &self.requires_version)
            .field("undoable", &self.undoable)
            .field("queued", &self.queued)
            .field("without_database_transactions", &self.without_database_transactions)
            .field("destructive", &self.destructive)
            .finish_non_exhaustive()
    }
}

pub(super) enum Kind<U> {
    Run(Box<Run<U>>),
    Url(RecordFn<Option<String>>, Option<UrlAbility>),
}

pub(super) struct Run<U> {
    runner: Box<dyn Runner<U>>,
    form: Option<FormSpec>,
    footers: Vec<Footer<U>>,
    // The page that a built-in action opens in place of a run.
    page: Option<RecordFn<Option<String>>>,
}

struct Declared<U> {
    name: &'static str,
    source: &'static str,
    action: TypeId,
    runner: Box<dyn Runner<U>>,
}

/// Whether a record offers an action to a user.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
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

impl<U: Send + Sync + 'static> RecordAction<U> {
    // Its own `authorize` and its footer actions', or a URL action's `visible_for`.
    pub(super) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        match &self.kind {
            Kind::Run(run) => {
                list.record(run.runner.ability(), Some(Decider::Type(run.runner.action_type())));
                for footer in &run.footers {
                    footer.action.list_abilities(list);
                }
            }
            Kind::Url(_, ability) => {
                if let Some(ability) = ability {
                    ability.list_abilities(&self.schema.name, list);
                }
            }
        }
    }

    // `R` is the resource that a built-in checks and writes through. An `Action` runs the same with any, so a footer's is
    // `()`.
    pub(super) fn new<A, R>(
        configure: impl FnOnce(ActionDefinition<A::Model, A::Input>) -> ActionDefinition<A::Model, A::Input>,
    ) -> Self
    where
        A: ActionOf<R, User = U>,
        R: 'static,
    {
        let declared = Declared {
            name: A::NAME,
            source: type_name::<A>(),
            action: TypeId::of::<A>(),
            runner: Box::new(Typed::<A, R>(PhantomData)),
        };
        Self::defined(declared, configure(A::definition(ActionDefinition::new())).spec)
    }

    fn defined(declared: Declared<U>, mut definition: ActionSpec) -> Self {
        let Declared { name, action, .. } = declared;
        assert_not_builtin(action, name);
        check_modal(name, definition.form.as_ref());
        assert!(
            !definition.in_modal || action == TypeId::of::<ViewAction>(),
            "the action `{name}` can't open in a modal: only `ViewAction` has a page to show in one",
        );
        let fill = definition.fill.take().map(|fill| {
            fill.take::<U, _>(|user, panel_user| {
                format!("the action `{name}`'s `fill` takes a `{user}`, but its resource's user is a `{panel_user}`")
            })
        });
        assert_queueable(name, &definition);
        assert_own_transaction(name, &definition, action == TypeId::of::<ReplicateAction>());
        assert!(
            !definition.atomic && definition.titles.is_empty(),
            "the action `{name}` runs on one record: only a bulk action is atomic or has its toast's titles",
        );
        let replica = if action == TypeId::of::<ReplicateAction>() {
            Some(std::mem::take(&mut definition.replica))
        } else {
            assert!(
                !definition.replica.is_set(),
                "the action `{name}` makes no copy: only `ReplicateAction` has excluded attributes or mutates its data",
            );
            None
        };
        let write = definition
            .write
            .take()
            .map(|write| ReplacedWrite::of(action, declared.source, write));
        let footers: Vec<Footer<U>> = std::mem::take(&mut definition.footers)
            .into_iter()
            .map(|entry| {
                entry.footer.take::<U, _>(|user, panel_user| {
                    format!(
                        "the footer action `{}` of `{name}` runs for a `{user}`, but its resource's user is a \
                         `{panel_user}`",
                        entry.name
                    )
                })
            })
            .collect();
        // `to_schema` refuses what reads a record, which these do.
        let per_record = std::mem::take(&mut definition.per_record);
        let record_modal = std::mem::take(&mut definition.record_modal);
        let selected_records = definition.selected_records.take();
        let words = definition.words();
        let mut schema = definition.to_schema(name);
        schema.modal_content = record_modal.content_schema();
        // The modal loads its footer actions' states on its record, which hide or disable them.
        schema.record_modal = fill.is_some() || record_modal.is_set() || !footers.is_empty();
        schema.extra_footer_actions = footers.iter().map(|footer| footer.action.schema.clone()).collect();
        schema.modal_width = definition.modal.width().or_else(|| schema.default_modal_width());
        schema.selected_records_field = selected_records.map(str::to_owned);
        Self {
            schema,
            source: Cow::Borrowed(declared.source),
            words,
            answers: definition.answers(),
            visible: definition.visible,
            disabled: definition.disabled,
            authorization: definition.authorization,
            per_record,
            rate_limit: definition.rate_limit,
            fill,
            record_modal,
            selected_records,
            kind: Kind::Run(Box::new(Run {
                runner: declared.runner,
                form: definition.form,
                footers,
                page: definition.url,
            })),
            replica,
            requires_version: definition.requires_version,
            undoable: definition.undoable,
            queued: definition.queued,
            run: definition.run.clone(),
            without_database_transactions: definition.without_database_transactions,
            destructive: definition.destructive,
            write,
            impersonates: action == TypeId::of::<ImpersonateAction>(),
        }
    }

    pub(super) fn from_url(action: UrlActionSpec) -> Self {
        assert_not_builtin(TypeId::of::<UrlActionSpec>(), &action.name);
        let schema = action.to_schema();
        let source = Cow::Owned(action.source());
        let words = action.words();
        let url = action.url.unwrap_or_else(|| {
            panic!(
                "the URL action `{}` has no URL: give it one with `.url_with(|record| ..)`",
                action.name
            )
        });
        if let Some(ability) = &action.ability {
            ability.assert_user::<U>(&action.name);
        }
        Self {
            schema,
            source,
            words,
            visible: action.visible,
            disabled: None,
            authorization: Authorization::default(),
            per_record: PerRecord::default(),
            rate_limit: None,
            fill: None,
            record_modal: RecordModal::default(),
            selected_records: None,
            kind: Kind::Url(url, action.ability),
            answers: Answers::default(),
            replica: None,
            requires_version: false,
            undoable: false,
            queued: false,
            run: super::queued::RunOptions::default(),
            without_database_transactions: false,
            destructive: false,
            write: None,
            impersonates: false,
        }
    }

    /// The action's wire name, such as `publish`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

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

    pub(crate) fn localized_schema(&self) -> schema::Action {
        super::definition::localized(self.schema.clone(), &self.words)
    }

    fn label_text(&self) -> String {
        self.words
            .label
            .as_ref()
            .map_or_else(|| self.schema.label.clone(), Label::text)
    }

    pub(super) fn access<'a>(&'a self, user: &'a U) -> BoxFuture<'a, ModalAccess> {
        Box::pin(async move {
            let Kind::Run(run) = &self.kind else {
                return Ok(ModalAccess::default());
            };
            let mut access = ModalAccess {
                form: modal_access(run.form.as_ref(), user).await?,
                content: self.record_modal.content_access(user).await?,
                footers: Vec::new(),
            };
            for footer in &run.footers {
                access.footers.push(footer.action.access(user).await?);
            }
            Ok(access)
        })
    }

    /// Its schema as `user` sees it, with the modal's fields that they may change.
    pub(crate) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        Ok(self.schema_with(&self.access(user).await?))
    }

    pub(super) fn schema_with(&self, access: &ModalAccess) -> schema::Action {
        let mut schema = self.localized_schema();
        if let Kind::Run(run) = &self.kind {
            schema.schema = modal_with(run.form.as_ref(), &access.form);
            if let Some(content) = &access.content {
                schema.modal_content = self.record_modal.content_schema_for(content);
            }
            let footers = run.footers.iter().zip(&access.footers);
            for (shown, (footer, access)) in schema.extra_footer_actions.iter_mut().zip(footers) {
                *shown = footer.action.schema_with(access);
            }
        }
        schema
    }

    fn running(&self) -> laravel::Result<&Run<U>> {
        match &self.kind {
            Kind::Run(run) => Ok(run),
            Kind::Url(..) => Err(laravel::abort(404)),
        }
    }

    pub(super) fn form(&self) -> laravel::Result<&FormSpec> {
        self.running()?.form.as_ref().ok_or_else(|| laravel::abort(404))
    }

    pub(super) fn modal_forms<'a>(&'a self, forms: &mut Vec<(&'a str, &'a FormSpec)>) {
        let Kind::Run(run) = &self.kind else {
            return;
        };
        forms.extend(run.form.iter().map(|form| (self.name(), form)));
        for footer in &run.footers {
            footer.action.modal_forms(forms);
        }
    }

    pub(super) fn footer(&self, name: &str) -> laravel::Result<&Self> {
        Ok(&self.running()?.footer(name)?.action)
    }

    pub(super) async fn footer_fill(
        &self,
        name: &str,
        user: &U,
        record: &ErasedRecord<'_>,
        input: Map<String, Value>,
    ) -> laravel::Result<Value> {
        let run = self.running()?;
        let footer = run.footer(name)?;
        let values = without_password(run.form.as_ref(), user, RunInput::new(input)).await?;
        (footer.fill)(record, user, values)
    }

    /// Whether the modal's content shows files by signed URLs.
    pub(crate) fn shows_private_files(&self) -> bool {
        self.record_modal.has_private_files()
    }

    pub(super) async fn modal(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        fill: Option<Value>,
    ) -> laravel::Result<schema::ActionModal> {
        let run = self.running()?;
        let mut modal = schema::ActionModal::default();
        let fill = match fill {
            Some(fill) => Some(fill),
            None => self.fill.as_ref().map(|fill| fill(record, user)).transpose()?,
        };
        if let Some(fill) = fill {
            let values = run.shown_fill(user, fill).await?;
            modal.option_labels = option_labels(run.form.as_ref(), user, &values).await?;
            modal.fill = Some(values);
        }
        self.record_modal.apply(&mut modal, user, record, attributes).await?;
        if !run.footers.is_empty() {
            let mut states = BTreeMap::new();
            for Footer { action, .. } in &run.footers {
                if let Some(state) = action.record_state(user, record, None).await? {
                    states.insert(action.name().to_owned(), state);
                }
            }
            modal.icon_nodes = icon_nodes::of(&states);
            modal.footer_actions = Some(states);
        }
        Ok(modal)
    }

    /// Whether `record` offers the action to `user`: hidden when its `visible` closure says so, or
    /// when `authorize` denies, unless the action shows the denial as a tooltip or a notification
    /// and the denial has a message; disabled when its `disabled` closure says so. A URL action is
    /// hidden on the records that it gives no URL that it may open, and from the users whom its
    /// `visible_for` ability denies. `update` is what a relation manager's related policy answers of an
    /// update of the record, which decides once the action's own `authorize` allows it.
    pub async fn state(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        update: Option<&Access>,
    ) -> laravel::Result<ActionState> {
        if !self.is_visible(record) {
            return Ok(ActionState::Hidden);
        }
        let run = match &self.kind {
            Kind::Run(run) => run,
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
        let own = run.runner.authorize(user, record).await?;
        let access = match update {
            Some(update) if own.allowed() && needs_update(self.name()) => update.clone(),
            _ => own,
        };
        if !access.allowed() {
            return Ok(match (self.authorization.denied, self.authorization.message(access)) {
                (Denied::Tooltip, Some(message)) => ActionState::Disabled { tooltip: Some(message) },
                (Denied::Notification, Some(message)) => ActionState::Denied { message },
                _ => ActionState::Hidden,
            });
        }
        Ok(if self.is_disabled(record) {
            ActionState::Disabled { tooltip: None }
        } else {
            ActionState::Enabled
        })
    }

    /// The action under the toast of a run that it undoes (see [`ActionResult::undo`]), which runs it
    /// on `record`, whose page is at `url`, as the record's own trigger does, under its label: none
    /// unless `record` offers it to `user`.
    ///
    /// # Errors
    ///
    /// Fails for an action that collects input, opens a URL or requires a version, which a toast can't run.
    pub(crate) async fn undo_offer(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        url: &str,
    ) -> laravel::Result<Option<NotificationAction>> {
        match &self.kind {
            Kind::Run(run) if self.schema.schema.is_none() && run.page.is_none() && !self.requires_version => {}
            _ => {
                return Err(laravel::Error::msg(format!(
                    "the action `{}` undoes a run from its toast, which can't open a modal or a page, nor name a version",
                    self.name()
                )));
            }
        }
        if self.state(user, record, None).await? != ActionState::Enabled {
            return Ok(None);
        }
        let url = format!("{url}/actions/{}", self.name());
        Ok(Some(NotificationAction::undo_run(self.label_text(), self.name(), url)))
    }

    /// What the action is on `record` for `user`, as the page receives it: `None` when the record
    /// hides it, and the URL of a URL action or of a built-in action that opens a page. A disabled
    /// action has no URL, so that its trigger can't open the page.
    pub(crate) async fn record_state(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        update: Option<&Access>,
    ) -> laravel::Result<Option<schema::RecordActionState>> {
        let mut state = match self.state(user, record, update).await? {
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
                    Kind::Url(url, _) => safe_url(url, record),
                    Kind::Run(run) => run.page.as_ref().and_then(|url| safe_url(url, record)),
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
    pub async fn authorize(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<()> {
        let run = self.running()?;
        laravel::abort_unless(self.is_open_on(record), 403)?;
        run.runner.authorize(user, record).await?.authorize()
    }

    // What `authorize` answers alone, whether or not the record shows the action.
    pub(crate) async fn is_authorized(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        Ok(self.running()?.runner.authorize(user, record).await?.allowed())
    }

    /// Validates `input` against the action's modal, decodes it into the action's input and runs the
    /// action on `record`. The selected records' keys in `input`, for an action that reads them, pass
    /// as they are, so the caller narrows them to its scope first. Call
    /// [`authorize`](Self::authorize) first.
    ///
    /// The run of a download that the panel doesn't keep, outside its link, stops once the input is valid,
    /// with the [pending download](ActionResult::is_pending_download) that the link runs with. So does
    /// a queued action's outside its job, with the [pending run](ActionResult::is_pending_queue) that the
    /// job runs with.
    ///
    /// The run stores the files that the modal's file fields uploaded for `uploads`, and returns them
    /// with the result, for the caller to [`settle`](StoredFiles::settle) as a save does. A run that fails
    /// settles them itself.
    pub(crate) async fn run(
        &self,
        user: &U,
        record: &mut ErasedRecord<'static>,
        input: RunInput,
        uploads: Option<&UploadTarget>,
    ) -> laravel::Result<(ActionResult, StoredFiles)> {
        let RunInput {
            values: mut input,
            check,
            ..
        } = input;
        let Run { runner, form, .. } = self.running()?;
        let form = form.as_ref();
        if self.replica.is_some() {
            return Err(laravel::Error::msg(
                "a `ReplicateAction` runs through its resource, which creates the copy",
            ));
        }
        let selected = self.selected_records.map(|field| {
            let keys = input.remove(field).unwrap_or_else(|| Value::Array(Vec::new()));
            (field, keys)
        });
        let is_queueing = self.queued && !super::queued::is_running();
        if is_queueing || self.waits_for_link() {
            runner.check(validated(form, user, RunInput::sent(input.clone(), check)).await?)?;
            if let Some((field, keys)) = selected {
                input.insert(field.to_owned(), keys);
            }
            let input = blank_passwords(form, input);
            let pending = if is_queueing {
                ActionResult::pending_queue(PendingQueue {
                    input,
                    label: self.label_text(),
                    options: self.run.clone(),
                })
            } else {
                ActionResult::pending_download(input)
            };
            return Ok((pending, StoredFiles::default()));
        }
        if self.undoable {
            super::undo::collect();
        }
        let (mut values, mut files) = validated_with_files(form, user, RunInput::sent(input, check), uploads).await?;
        let taking = Taking::of(form, uploads, &values);
        if let Some((field, keys)) = selected {
            values.insert(field.to_owned(), keys);
        }
        let run = match runner.run(user, record, values) {
            Ok(run) => run,
            Err(error) => {
                files.discard().await;
                return Err(error);
            }
        };
        let ran = taking.during(&mut files, run).await;
        match ran.and_then(|result| result.declared(self.answers)) {
            Ok(result) => Ok((result, files)),
            failed => {
                files.settle(&failed).await;
                failed.map(|result| (result, StoredFiles::default()))
            }
        }
    }

    /// Whether a run carries the record's version as the page or the row showed it (see
    /// [`ActionDefinition::requires_version`]).
    pub fn requires_version(&self) -> bool {
        self.requires_version
    }

    pub(crate) fn leaves_transactions(&self) -> bool {
        self.without_database_transactions
    }

    /// Whether the action destroys or unlinks its record (see [`ActionDefinition::destructive`]).
    pub(crate) fn is_destructive(&self) -> bool {
        self.destructive
    }

    /// Whether a run offers to put back the fields that it changed (see [`ActionDefinition::undoable`]).
    pub(crate) fn is_undoable(&self) -> bool {
        self.undoable
    }

    /// Whether the action answers with a file (see [`ActionDefinition::downloads`]).
    pub fn is_download(&self) -> bool {
        self.answers.downloads
    }

    /// Whether the action answers with values that the page shows once (see
    /// [`ActionDefinition::reveals`]).
    pub(crate) fn reveals(&self) -> bool {
        self.answers.reveals
    }

    /// Whether the action runs on the queue (see [`ActionDefinition::queued`]).
    pub(crate) fn is_queued(&self) -> bool {
        self.queued
    }

    fn waits_for_link(&self) -> bool {
        self.answers.downloads && !self.queued && !makes_file(self.answers.openable)
    }

    /// The JSON Schema 2020-12 of the input that a run by `user` takes: the modal's fields that
    /// `user` may change (see [`Form::json_schema`](crate::form::Form::json_schema)), or the action's
    /// input's own without a modal (see [`Input::json_schema`](super::Input::json_schema)). `None`
    /// for a URL action, which opens a page rather than running.
    ///
    /// # Errors
    ///
    /// When a field's policy method fails.
    pub async fn input_json_schema(&self, user: &U) -> laravel::Result<Option<Schema>> {
        match &self.kind {
            Kind::Run(run) => {
                let input = input_json_schema(run.form.as_ref(), user, || run.runner.json_schema());
                Ok(Some(input.await?))
            }
            Kind::Url(..) => Ok(None),
        }
    }

    /// Whether its modal requires a file, which only the panel's pages upload.
    pub(crate) async fn requires_file(&self, user: &U) -> laravel::Result<bool> {
        match &self.kind {
            Kind::Run(run) => requires_file(run.form.as_ref(), user).await,
            Kind::Url(..) => Ok(false),
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared_input(&self) -> Option<Schema> {
        match &self.kind {
            Kind::Run(run) => Some(declared_input(run.form.as_ref(), || run.runner.json_schema())),
            Kind::Url(..) => None,
        }
    }

    /// What the copy of the built-in [`ReplicateAction`] leaves out and changes, which its
    /// resource creates through the create form, rather than `run`.
    pub(crate) fn replica(&self) -> Option<&Replica> {
        self.replica.as_ref()
    }

    /// The update that [`EditAction::save_with`] puts in place of the model's, which the resource's
    /// write path calls when the action edits in a modal.
    ///
    /// [`EditAction::save_with`]: super::EditAction::save_with
    pub fn replaced_save(&self) -> Option<&ReplacedSave<U>> {
        match &self.write {
            Some(ReplacedWrite::Save(using)) => Some(using),
            _ => None,
        }
    }

    /// The delete that [`DeleteAction::delete_with`] puts in place of the model's, which the resource's
    /// write path calls rather than `run`.
    ///
    /// [`DeleteAction::delete_with`]: super::DeleteAction::delete_with
    pub fn replaced_delete(&self) -> Option<&ReplacedDelete<U>> {
        match &self.write {
            Some(ReplacedWrite::Delete(using)) => Some(using),
            _ => None,
        }
    }

    pub(super) fn impersonates(&self) -> bool {
        self.impersonates
    }

    /// Whether the record decides if the action shows, through `visible_with` or `disabled_with`.
    pub(crate) fn varies_by_record(&self) -> bool {
        self.visible.is_some() || self.disabled.is_some()
    }

    /// Whether `record` shows the action enabled, whatever the policy says.
    pub(crate) fn is_open_on(&self, record: &ErasedRecord<'_>) -> bool {
        self.is_visible(record) && !self.is_disabled(record)
    }

    fn is_visible(&self, record: &ErasedRecord<'_>) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible.call(record))
    }

    fn is_disabled(&self, record: &ErasedRecord<'_>) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled.call(record))
    }
}

impl<U> Run<U> {
    fn footer(&self, name: &str) -> laravel::Result<&Footer<U>> {
        self.footers
            .iter()
            .find(|footer| footer.action.schema.name == name)
            .ok_or_else(|| laravel::abort(404))
    }
}

impl<U: Send + Sync + 'static> Run<U> {
    async fn shown_fill(&self, user: &U, fill: Value) -> laravel::Result<Map<String, Value>> {
        let Some(form) = &self.form else {
            return Ok(Map::new());
        };
        let Value::Object(mut values) = form.format_states(fill)? else {
            return Ok(Map::new());
        };
        form.field_access(user).await?.unseen().leave_out_of(&mut values);
        values.retain(|name, _| !form.fields().any(|field| field.name() == name && field.is_password()));
        Ok(values)
    }
}

impl<U: PanelUser> RecordAction<U> {
    /// Refuses a run when `expected`, the version that the page or a client read, isn't `current`, the
    /// locked record's: a `409` whose message, "The post has changed. Reload and try again.", names the
    /// record by `model_label`, and which the page shows as a danger toast. An action that requires a
    /// version refuses a run that names none, and any other runs, as a delete does. A resource that checks
    /// no versions has no `current`.
    pub(crate) async fn check_version(
        &self,
        expected: &ExpectedVersion,
        current: Option<&Value>,
        model_label: &str,
    ) -> laravel::Result<()> {
        let Some(current) = current else {
            return Ok(());
        };
        if *expected == ExpectedVersion::Missing {
            return if self.requires_version {
                Err(VersionMissing::error())
            } else {
                Ok(())
            };
        }
        if expected.allows(current) {
            return Ok(());
        }
        let panel = crate::panel::current::<U>().await?;
        let message = panel.trans("actions.changed_since_opened", &[("label", &model_label)]);
        Err(StaleRecord::new(message, Some(current.clone())).into_error())
    }

    /// Counts a run by `user` on the record whose route key is `key`, of the resource `slug`, against
    /// the action's [`rate_limit`](ActionDefinition::rate_limit). A run over it is a `429`.
    /// An action that waits for its download's link counts the link's run rather than the request that
    /// checks it, and a queued action the request that queues it, rather than its job. A run that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) the user
    /// hasn't given recently is a `423`.
    pub(crate) async fn throttle(
        &self,
        user: &U,
        slug: &str,
        key: &str,
        check: Option<&Precognition>,
    ) -> laravel::Result<()> {
        confirmation::require::<U>(&self.schema, Some((slug, key)), check).await?;
        if self.waits_for_link() || (self.queued && super::queued::is_running()) {
            return Ok(());
        }
        throttle(
            self.rate_limit.as_ref(),
            user,
            &format!("{slug}|{}|{key}", self.name()),
            check,
        )
        .await
    }
}
