use std::any::{TypeId, type_name};
use std::borrow::Cow;
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::badges::ReadBadge;
use super::builtin::assert_not_builtin;
use super::definition::{self, ActionSpec, Authorization, Denied, UserBadgeFn, Words};
use super::files::makes_file;
use super::result::Answers;
use super::run::{
    ModalAccess, RunInput, blank_passwords, check_modal, input_json_schema, requires_file, throttle, validated,
    validated_with_files,
};
use super::uploads::Taking;
use super::url::{PageUrlAction, ResourceUrlAction, UserUrlFn, UserUrlSpec};
use super::{ActionDefinition, ActionName, ActionResult, ActionState, Input, PendingQueue, RateLimit};
use crate::form::{FormSpec, UploadTarget};
use crate::http::precognition::Precognition;
use crate::macro_support::hooked;
use crate::page::PanelPage;
use crate::panel::{AbilityList, Decider};
use crate::resource::{BoxAbility, BoxFuture, ErasedRecord, ModelResource, RecordFn};
use crate::schema::{self, BuiltinActionName};
use crate::url::is_safe_url;
use crate::{PanelUser, PolicyAbility};

/// An action of the resource `R` that runs on no record, such as pulling a partner's feed into the
/// posts. `authorize` decides whether the user may run it, and `handle` runs it with the input its
/// modal collects, writing through the models so that their hooks and events run.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct SyncPartnerFeed;
///
/// impl ResourceAction<PostResource> for SyncPartnerFeed {
///     type Input = SyncPartnerFeedInput;
///
///     fn definition(
///         definition: ActionDefinition<(), SyncPartnerFeedInput>,
///     ) -> ActionDefinition<(), SyncPartnerFeedInput> {
///         definition.icon(Icon::RefreshCw).schema([Select::new(SyncPartnerFeedInput::partner).enum_options().required()])
///     }
///
///     async fn authorize(user: &User) -> laravel::Result<Access> {
///         Ok(PostPolicy::sync_partner_feed(user))
///     }
///
///     async fn handle(user: &User, input: SyncPartnerFeedInput) -> laravel::Result<ActionResult> {
///         // ..
///     }
/// }
/// ```
///
/// The resource places it in any of its pages' headers or in its table's toolbar, as
/// `actions.add_resource_action::<SyncPartnerFeed>()`. It runs at `{resource}/actions/{name}`. No
/// record is locked for it, so `handle` opens a transaction of its own when its writes need one.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a resource action of `{R}`",
    label = "no `impl halogen::action::ResourceAction<{R}>` for this type",
    note = "implement `halogen::action::ResourceAction<{R}>` for `{Self}`, and add it to one of the resource's \
            header or toolbar actions with `add_resource_action`"
)]
pub trait ResourceAction<R: ModelResource>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user` may run the action. A user it denies doesn't see the action, unless it shows the
    /// denial as a tooltip or a notification, and a request that runs it anyway gets a `403` with the denial's message.
    fn authorize(user: &R::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action, with the modal's validated `input`.
    fn handle(user: &R::User, input: Self::Input) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// An action that runs on no record, with its type erased, for the users `U`: a resource's or a
/// schema page's own, a built-in that the renderer runs at an endpoint of its own, or a URL action
/// that opens a page.
pub struct RecordLessAction<U> {
    pub(super) schema: schema::Action,
    source: Cow<'static, str>,
    words: Words,
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    authorization: Authorization,
    rate_limit: Option<RateLimit>,
    count_badge: Option<Arc<UserBadgeFn<U>>>,
    form: Option<FormSpec>,
    runner: Option<Box<dyn Runner<U>>>,
    url: Option<Box<UserUrlFn<U>>>,
    ability: Option<BoxAbility<U>>,
    destructive: bool,
    without_database_transactions: bool,
    answers: Answers,
    run: super::queued::RunOptions,
}

impl<U> std::fmt::Debug for RecordLessAction<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RecordLessAction").finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> RecordLessAction<U> {
    // Its own `authorize`, or the ability of a URL action's `visible_for`.
    pub(super) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        match &self.runner {
            Some(runner) => list.user(
                runner.ability(),
                Some(Decider::Type(runner.action_type())),
                move |user| Box::pin(async move { Ok(runner.authorize(user).await?.allowed()) }),
            ),
            None => list.ability(self.ability.as_ref()),
        }
    }

    #[track_caller]
    pub(super) fn resource<A, R>() -> Self
    where
        A: ResourceAction<R>,
        R: ModelResource<User = U>,
    {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new());
        definition.spec.assert_no_transaction_to_leave(A::NAME);
        let mut action =
            Self::defined(A::NAME, type_name::<A>(), definition.spec).with_runner(Box::new(Typed::<A, R>(PhantomData)));
        action.schema.resource_action = true;
        action
    }

    pub(super) fn builtin(name: BuiltinActionName) -> Self {
        Self::builtin_with(name, |definition| definition)
    }

    #[track_caller]
    pub(super) fn builtin_with(
        name: BuiltinActionName,
        configure: impl FnOnce(ActionDefinition<()>) -> ActionDefinition<()>,
    ) -> Self {
        let definition = configure(ActionDefinition::new());
        definition.spec.assert_words_alone(name.as_str());
        let mut action = Self::defined(name.as_str(), name.as_str(), definition.spec);
        action.schema.resource_action = true;
        action
    }

    pub(crate) fn builtin_schema(name: BuiltinActionName) -> schema::Action {
        Self::builtin(name).localized_schema()
    }

    #[track_caller]
    pub(super) fn resource_url<R: ModelResource<User = U>>(action: ResourceUrlAction<R>) -> Self {
        let mut action = Self::url::<ResourceUrlAction<R>>(action.into_spec(), "ResourceUrlAction");
        action.schema.resource_action = true;
        action
    }

    #[track_caller]
    pub(super) fn page_url<P: PanelPage<User = U>>(action: PageUrlAction<P>) -> Self {
        Self::url::<PageUrlAction<P>>(action.into_spec(), "PageUrlAction")
    }

    #[track_caller]
    fn url<A: 'static>(spec: UserUrlSpec<U>, kind: &str) -> Self {
        assert_not_builtin(TypeId::of::<A>(), &spec.name);
        let (schema, words, source) = (spec.to_schema(), spec.words(), spec.source(kind));
        let Some(url) = spec.url else {
            panic!(
                "the URL action `{}` has no URL: give it one with `.url_with(|user| ..)`",
                schema.name
            );
        };
        Self {
            schema,
            source: Cow::Owned(source),
            words,
            visible: None,
            disabled: None,
            authorization: Authorization::default(),
            rate_limit: None,
            count_badge: spec.count_badge,
            form: None,
            runner: None,
            url: Some(url),
            ability: spec.ability,
            destructive: false,
            without_database_transactions: false,
            answers: Answers::default(),
            run: super::queued::RunOptions::default(),
        }
    }

    #[track_caller]
    pub(super) fn defined(name: &str, source: &'static str, mut definition: ActionSpec) -> Self {
        let count_badge = definition.count_badge.take().map(|badge| {
            badge.take::<U, _>(|user, page_user| {
                format!("the action `{name}`'s `count_badge_with` takes a `{user}`, but its user is a `{page_user}`")
            })
        });
        check_modal(name, definition.form.as_ref());
        assert!(
            !definition.requires_version,
            "the action `{name}` runs on no record, so it has no record's version to require",
        );
        assert!(
            !definition.undoable,
            "the action `{name}` runs on no record, so it changes no record's values to undo",
        );
        assert!(
            definition.optimistic.is_none(),
            "the action `{name}` runs on no record, so it has no row to show its outcome in at once",
        );
        super::queued::assert_queueable(name, &definition);
        let mut schema = definition.to_schema(name);
        schema.count_badge = count_badge.is_some();
        Self {
            schema,
            source: Cow::Borrowed(source),
            words: definition.words(),
            answers: definition.answers(),
            visible: definition.visible,
            disabled: definition.disabled,
            authorization: definition.authorization,
            rate_limit: definition.rate_limit,
            count_badge,
            form: definition.form,
            runner: None,
            url: None,
            ability: None,
            destructive: definition.destructive,
            without_database_transactions: definition.without_database_transactions,
            run: definition.run,
        }
    }

    pub(crate) fn leaves_transactions(&self) -> bool {
        self.without_database_transactions
    }

    pub(crate) fn is_download(&self) -> bool {
        self.answers.downloads
    }

    pub(crate) fn reveals(&self) -> bool {
        self.answers.reveals
    }

    pub(crate) fn is_queued(&self) -> bool {
        self.schema.queued
    }

    fn waits_for_link(&self) -> bool {
        self.answers.downloads && !self.schema.queued && !makes_file(self.answers.openable)
    }

    pub(super) fn with_runner(mut self, runner: Box<dyn Runner<U>>) -> Self {
        self.runner = Some(runner);
        self
    }

    /// The action's wire name, such as `sync-partner-feed`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    fn label_text(&self) -> String {
        self.words
            .label
            .as_ref()
            .map_or_else(|| self.schema.label.clone(), crate::i18n::Label::text)
    }

    /// Whether the action destroys or unlinks what it runs on (see [`ActionDefinition::destructive`]).
    pub(crate) fn is_destructive(&self) -> bool {
        self.destructive
    }

    /// The JSON Schema 2020-12 of the input that a run by `user` takes: the modal's fields that
    /// `user` may change (see [`Form::json_schema`](crate::form::Form::json_schema)), or the
    /// action's input's own without a modal (see [`Input::json_schema`]). `None` for an action that doesn't run at its resource's or its
    /// page's endpoint: the list's `export` and `import`, and a URL action.
    ///
    /// # Errors
    ///
    /// When a field's policy method fails.
    pub async fn input_json_schema(&self, user: &U) -> laravel::Result<Option<Schema>> {
        match &self.runner {
            Some(runner) => Ok(Some(
                input_json_schema(self.form.as_ref(), user, || runner.json_schema()).await?,
            )),
            None => Ok(None),
        }
    }

    /// Whether its modal requires a file, which only the panel's pages upload.
    pub(crate) async fn requires_file(&self, user: &U) -> laravel::Result<bool> {
        requires_file(self.form.as_ref(), user).await
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared_input(&self) -> Option<Schema> {
        let runner = self.runner.as_ref()?;
        Some(super::run::declared_input(self.form.as_ref(), || runner.json_schema()))
    }

    pub(super) fn form(&self) -> Option<&FormSpec> {
        self.form.as_ref()
    }

    pub(super) fn source(&self) -> &str {
        &self.source
    }

    // The renderer runs `export` and `import` at endpoints of their own, and a URL action opens a page.
    pub(super) fn runs_here(&self) -> bool {
        self.runner.is_some()
    }

    pub(crate) fn localized_schema(&self) -> schema::Action {
        definition::localized(self.schema.clone(), &self.words)
    }

    pub(super) async fn access(&self, user: &U) -> laravel::Result<ModalAccess> {
        ModalAccess::of(self.form.as_ref(), user).await
    }

    /// Its schema as `user` sees it, with the modal's fields that they may change.
    pub(crate) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        Ok(self.schema_with(&self.access(user).await?))
    }

    pub(super) fn schema_with(&self, access: &ModalAccess) -> schema::Action {
        let mut schema = self.localized_schema();
        access.apply(&mut schema, self.form.as_ref());
        schema
    }

    pub(super) async fn state(&self, user: &U) -> laravel::Result<ActionState> {
        if !self.is_visible() {
            return Ok(ActionState::Hidden);
        }
        let access = match (&self.runner, &self.ability) {
            (Some(runner), _) => runner.authorize(user).await?,
            (None, Some(ability)) => ability.check(user).await?,
            (None, None) => Access::allow(),
        };
        Ok(self.state_with(access))
    }

    pub(super) fn state_with(&self, access: Access) -> ActionState {
        if !self.is_visible() {
            return ActionState::Hidden;
        }
        if !access.allowed() {
            return match (self.authorization.denied, self.authorization.message(access)) {
                (Denied::Tooltip, Some(message)) => ActionState::Disabled { tooltip: Some(message) },
                (Denied::Notification, Some(message)) => ActionState::Denied { message },
                _ => ActionState::Hidden,
            };
        }
        if self.is_disabled() {
            ActionState::Disabled { tooltip: None }
        } else {
            ActionState::Enabled
        }
    }

    pub(super) async fn page_state(&self, user: &U) -> laravel::Result<Option<schema::RecordActionState>> {
        let Some(mut state) = page_state_of(self.state(user).await?) else {
            return Ok(None);
        };
        if let Some(url) = &self.url {
            match Some(url(user)?).filter(|url| is_safe_url(url)) {
                Some(url) => state.url = Some(url),
                None => return Ok(None),
            }
        }
        Ok(Some(state))
    }

    pub(super) fn has_count_badge(&self) -> bool {
        self.count_badge.is_some()
    }

    pub(super) fn badge_of(&self, user: &U) -> Option<Arc<ReadBadge>>
    where
        U: Clone,
    {
        let (badge, user) = (Arc::clone(self.count_badge.as_ref()?), user.clone());
        Some(Arc::new(move || badge(&user)))
    }

    pub(super) fn authorize_with(&self, access: Access) -> laravel::Result<()> {
        if !self.is_visible() || self.is_disabled() {
            return Err(laravel::abort(403));
        }
        access.authorize()
    }

    /// Checks that the page offers the action to `user`. A request for an action that the page hides
    /// or disables is a `403`, with the message of `authorize`'s denial, and one for a built-in that
    /// runs at its own endpoint a `404`.
    pub async fn authorize(&self, user: &U) -> laravel::Result<()> {
        let runner = self.runner.as_ref().ok_or_else(|| laravel::abort(404))?;
        if !self.is_visible() || self.is_disabled() {
            return Err(laravel::abort(403));
        }
        runner.authorize(user).await?.authorize()
    }

    // What `authorize` answers alone, whether or not the page shows the action.
    pub(crate) async fn is_authorized(&self, user: &U) -> laravel::Result<bool> {
        match &self.runner {
            Some(runner) => Ok(runner.authorize(user).await?.allowed()),
            None => Ok(false),
        }
    }

    /// The form of the action's modal, once it checks that the action is offered to `user`, as
    /// [`authorize`](Self::authorize) does. An action without one is a `404`.
    pub(crate) async fn form_for(&self, user: &U) -> laravel::Result<&FormSpec> {
        self.authorize(user).await?;
        self.form().ok_or_else(|| laravel::abort(404))
    }

    /// Validates `input` against the action's modal, whose files were uploaded for `uploads`, decodes
    /// it into the action's input and runs the action. Call [`authorize`](Self::authorize) first. A
    /// queued action's run outside its job stops once the input is valid, with the
    /// [pending run](ActionResult::is_pending_queue) that the job runs with, and a download's outside
    /// its link with the [pending download](ActionResult::is_pending_download) unless the panel keeps its file.
    pub(crate) async fn run(
        &self,
        user: &U,
        input: RunInput,
        uploads: Option<&UploadTarget>,
    ) -> laravel::Result<ActionResult> {
        let runner = self.runner.as_ref().ok_or_else(|| laravel::abort(404))?;
        if self.schema.queued && !super::queued::is_running() {
            validated(self.form.as_ref(), user, input.clone()).await?;
            return Ok(ActionResult::pending_queue(PendingQueue {
                input: blank_passwords(self.form.as_ref(), input.values),
                label: self.label_text(),
                options: self.run.clone(),
            }));
        }
        if self.waits_for_link() {
            validated(self.form.as_ref(), user, input.clone()).await?;
            return Ok(ActionResult::pending_download(blank_passwords(
                self.form.as_ref(),
                input.values,
            )));
        }
        let (values, mut files) = validated_with_files(self.form.as_ref(), user, input, uploads).await?;
        let taking = Taking::of(self.form.as_ref(), uploads, &values);
        let run = match runner.run(user, values) {
            Ok(run) => run,
            Err(error) => {
                files.discard().await;
                return Err(error);
            }
        };
        let ran = taking.during(&mut files, run).await;
        let ran = ran.and_then(|result| result.declared(self.answers));
        files.settle(&ran).await;
        ran
    }

    fn is_visible(&self) -> bool {
        self.visible
            .as_ref()
            .is_none_or(|visible| visible.call(&ErasedRecord::none()))
    }

    fn is_disabled(&self) -> bool {
        self.disabled
            .as_ref()
            .is_some_and(|disabled| disabled.call(&ErasedRecord::none()))
    }
}

pub(super) fn page_state_of(state: ActionState) -> Option<schema::RecordActionState> {
    match state {
        ActionState::Hidden => None,
        ActionState::Disabled { tooltip } => Some(schema::RecordActionState {
            disabled: true,
            tooltip,
            ..schema::RecordActionState::default()
        }),
        ActionState::Denied { message } => Some(schema::RecordActionState {
            authorization_notification: Some(message),
            ..schema::RecordActionState::default()
        }),
        ActionState::Enabled => Some(schema::RecordActionState::default()),
    }
}

impl<U: PanelUser> RecordLessAction<U> {
    /// Counts a run by `user` against the action's [`rate_limit`](ActionDefinition::rate_limit),
    /// under `owner`, the resource's slug or the page's. A run over it is a `429`, and one that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) the user
    /// hasn't given recently a `423`.
    pub(crate) async fn throttle(&self, user: &U, owner: &str, check: Option<&Precognition>) -> laravel::Result<()> {
        // The request that queued the run counted it and asked for the password.
        if self.schema.queued && super::queued::is_running() {
            return Ok(());
        }
        crate::accounts::confirmation::require::<U>(&self.schema, None, check).await?;
        // The run of a download's link counts, which makes the file.
        if self.waits_for_link() {
            return Ok(());
        }
        throttle(
            self.rate_limit.as_ref(),
            user,
            &format!("{owner}|{}", self.name()),
            check,
        )
        .await
    }
}

// What an action's type does on no record, once the engine authorized the run and found its input valid.
pub(super) trait Runner<U>: Send + Sync {
    // The action's own `authorize`, which `authorize` asks the panel's hooks about first.
    fn ability(&self) -> Option<PolicyAbility>;

    fn action_type(&self) -> TypeId;

    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    fn run<'a>(&'a self, user: &'a U, values: Map<String, Value>) -> laravel::Result<BoxFuture<'a, ActionResult>>;

    fn json_schema(&self) -> Schema;
}

struct Typed<A, R>(PhantomData<fn() -> (A, R)>);

impl<A: ResourceAction<R>, R: ModelResource> Runner<R::User> for Typed<A, R> {
    fn ability(&self) -> Option<PolicyAbility> {
        PolicyAbility::authorize(A::OWNER, false)
    }

    fn action_type(&self) -> TypeId {
        TypeId::of::<A>()
    }

    fn authorize<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Access> {
        hooked(self.ability(), Some(user), Box::pin(A::authorize(user)))
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        values: Map<String, Value>,
    ) -> laravel::Result<BoxFuture<'a, ActionResult>> {
        Ok(Box::pin(A::handle(user, A::Input::decode(values)?)))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}
