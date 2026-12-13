//! Actions that run on no record: a resource's own, such as pulling a partner's feed into its list,
//! the built-in `export` and `import` of its list, and a schema page's header actions.

use std::any::type_name;
use std::borrow::Cow;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::builtin::assert_not_builtin;
use super::definition::{self, Authorization, Denied, RecordFn, UserBadgeFn};
use super::run::{check_modal, input_json_schema, modal_for, modal_upload_rules, throttle, validate_with_files};
use super::url::{ResourceUrlAction, UserUrlFn};
use super::{ActionDefinition, ActionName, ActionResult, ActionState, Input, RateLimit, Relationships};
use crate::Badge;
use crate::form::{FileRules, Form};
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::resource::{BoxAbility, BoxFuture, ModelResource};
use crate::schema::{self, BuiltinActionName};
use crate::url::is_safe_url;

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
///         definition.icon(Icon::RefreshCw).schema((Select::new(SyncPartnerFeedInput::partner).required(),))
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
/// `actions.add_resource_action::<SyncPartnerFeed>()`. It runs at `{resource}/actions/{name}`, and its
/// modal's relationship selects choose among the records that the resource's form offers, as a
/// record action's do. No record is locked for it, so `handle` opens a transaction of its own when
/// its writes need one.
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
    /// The action's type, a built-in action's name, or the call that built a URL action from its
    /// label, which a duplicate ID's panic names.
    source: Cow<'static, str>,
    /// The trigger's label, which each request words in its locale.
    label: Option<Label>,
    visible: Option<Box<RecordFn<()>>>,
    disabled: Option<Box<RecordFn<()>>>,
    authorization: Authorization,
    rate_limit: Option<RateLimit>,
    /// The badge that each request reads for its user (see [`ActionDefinition::count_badge_with`]).
    count_badge: Option<Box<UserBadgeFn<U>>>,
    /// `None` for `export` and `import`, which run at the list's own endpoints, and for a URL action.
    runner: Option<Box<dyn Runner<U>>>,
    /// The page that a URL action opens for the user.
    url: Option<Box<UserUrlFn<U>>>,
    /// The ability that lets a user see a URL action, which has no `authorize` of its own.
    ability: Option<BoxAbility<U>>,
    /// Whether the action destroys or unlinks what it runs on (see [`ActionDefinition::destructive`]).
    destructive: bool,
}

impl<U> std::fmt::Debug for RecordLessAction<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("RecordLessAction").finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> RecordLessAction<U> {
    /// The resource action `A` of the resource `R`, whose user is `U`.
    pub(super) fn resource<A, R>() -> Self
    where
        A: ResourceAction<R>,
        R: ModelResource<User = U>,
    {
        assert_not_builtin::<A>(A::NAME);
        let (mut action, form) = Self::defined(A::NAME, type_name::<A>(), A::definition(ActionDefinition::new()));
        action.schema.is_resource_action = true;
        action.runner = Some(Box::new(Typed::<A, R> {
            form,
            action: PhantomData,
        }));
        action
    }

    /// The built-in `export` or `import` of a resource's list, which the renderer runs at the list's
    /// export and import endpoints, under their own checks.
    pub(super) fn builtin(name: BuiltinActionName) -> Self {
        let mut action = Self::defined::<()>(name.as_str(), name.as_str(), ActionDefinition::new()).0;
        action.schema.is_resource_action = true;
        action
    }

    /// The schema of the built-in `export` or `import`, as a relation manager's header shows it.
    pub(crate) fn builtin_schema(name: BuiltinActionName) -> schema::Action {
        Self::builtin(name).localized_schema()
    }

    /// The URL action `action` of the resource `R`, which opens a page rather than running.
    ///
    /// # Panics
    ///
    /// When `action` takes the name of a built-in action, or has no URL.
    pub(super) fn url<R: ModelResource<User = U>>(action: ResourceUrlAction<R>) -> Self {
        assert_not_builtin::<ResourceUrlAction<R>>(&action.name);
        let source = Cow::Owned(action.source());
        let parts = action.into_parts();
        let url = parts.url.unwrap_or_else(|| {
            panic!(
                "the URL action `{}` has no URL: give it one with `.url_with(|user| ..)`",
                parts.schema.name
            )
        });
        Self {
            schema: parts.schema,
            source,
            label: parts.label,
            visible: None,
            disabled: None,
            authorization: Authorization::default(),
            rate_limit: None,
            count_badge: parts.count_badge,
            runner: None,
            url: Some(url),
            ability: parts.ability,
            destructive: false,
        }
    }

    /// The action named `name` as `definition` shows it, without a runner yet, and the fields of its
    /// modal. `source` is its type, or a built-in action's name.
    ///
    /// # Panics
    ///
    /// When the modal can't be submitted (see [`check_modal`]), or the definition requires a record's
    /// version, shows its outcome at once, is undoable or queued, which an action on no record has no
    /// record for.
    pub(super) fn defined<I: Input>(
        name: &str,
        source: &'static str,
        mut definition: ActionDefinition<(), I>,
    ) -> (Self, Option<Form<I>>) {
        let count_badge = definition.count_badge.take().map(|badge| badge.erase::<U>(name));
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
        assert!(
            !definition.queued,
            "the action `{name}` runs on no record: only a record or bulk action runs on the queue",
        );
        let action = Self {
            schema: definition.to_schema(name),
            source: Cow::Borrowed(source),
            label: definition.trigger_label(),
            visible: definition.visible.take(),
            disabled: definition.disabled.take(),
            authorization: definition.authorization,
            rate_limit: definition.rate_limit,
            count_badge,
            runner: None,
            url: None,
            ability: None,
            destructive: definition.destructive,
        };
        (action, definition.form)
    }

    /// The action of a schema page, which `runner` runs.
    pub(super) fn with_runner(mut self, runner: Box<dyn Runner<U>>) -> Self {
        self.runner = Some(runner);
        self
    }

    /// The action's wire name, such as `sync-partner-feed`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    /// Whether the action destroys or unlinks what it runs on (see [`ActionDefinition::destructive`]).
    pub fn is_destructive(&self) -> bool {
        self.destructive
    }

    /// The JSON Schema 2020-12 of the input that a run by `user` takes: the modal's fields that
    /// `user` may change (see [`Form::json_schema`]), or the action's input's own without a modal
    /// (see [`Input::json_schema`]). `None` for an action that doesn't run at its resource's or its
    /// page's endpoint: the list's `export` and `import`, and a URL action.
    ///
    /// # Errors
    ///
    /// When a field's policy method fails.
    pub async fn input_json_schema(&self, user: &U) -> laravel::Result<Option<Schema>> {
        match &self.runner {
            Some(runner) => Ok(Some(runner.input_json_schema(user).await?)),
            None => Ok(None),
        }
    }

    /// The action's type, a built-in action's name, or the call that built a URL action.
    pub(super) fn source(&self) -> &str {
        &self.source
    }

    /// Whether the action runs at its resource's or its page's endpoint: not the list's `export` and
    /// `import`, which the renderer runs at endpoints of their own, nor a URL action, which opens a
    /// page.
    pub(super) fn runs_here(&self) -> bool {
        self.runner.is_some()
    }

    /// The action's schema with its label in the request's locale.
    pub(crate) fn localized_schema(&self) -> schema::Action {
        definition::localized(self.schema.clone(), self.label.as_ref())
    }

    /// The action's schema, with its modal's fields as `user` may see them.
    pub(super) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        let mut schema = self.localized_schema();
        if let Some(runner) = &self.runner {
            schema.schema = runner.modal_for(user).await?;
        }
        Ok(schema)
    }

    /// Whether the page offers the action to `user`: hidden when its `visible` closure says so, or
    /// when `authorize` denies, or a URL action's `visible_for`, unless the action shows the denial as
    /// a tooltip or a notification and the denial has a message; disabled when its `disabled` closure
    /// says so.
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

    /// Whether the page offers the action once `access` says whether the user may run it, as
    /// [`state`](Self::state) tells it, for an action whose authorization runs beside it, as one that
    /// [`Panel::resources_with`](crate::Panel::resources_with) adds to every resource does.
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
        match self.is_disabled() {
            true => ActionState::Disabled { tooltip: None },
            false => ActionState::Enabled,
        }
    }

    /// What the action is for `user`, as the page receives it, with the badge that it reads for them
    /// and the page that a URL action opens: `None` when the page hides it, as a URL action whose URL
    /// has a scheme that the panel doesn't link to.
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
        if let Some(badge) = &self.count_badge {
            state.badge = badge(user).await?.map(Badge::into_schema);
        }
        Ok(Some(state))
    }

    /// Checks that the page offers the action once `access` says whether the user may run it, as
    /// [`authorize`](Self::authorize) does: a `403` for an action that the page hides or disables, with
    /// the message of `access`'s denial.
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

    /// The rules of the file field at `path` of the action's modal, for which `user` uploads a file,
    /// once it checks that the action is offered to them, as [`authorize`](Self::authorize) does.
    pub async fn upload_rules(&self, user: &U, path: &str) -> laravel::Result<FileRules> {
        self.authorize(user).await?;
        let runner = self.runner.as_ref().ok_or_else(|| laravel::abort(404))?;
        runner.upload_rules(user, path).await
    }

    /// Validates `input` against the action's modal, checks its relationship selects against
    /// `relationships`, decodes it into the action's input and runs the action. Call
    /// [`authorize`](Self::authorize) first.
    pub async fn run(
        &self,
        user: &U,
        input: Map<String, Value>,
        relationships: &Relationships<'_, U>,
    ) -> laravel::Result<ActionResult> {
        let runner = self.runner.as_ref().ok_or_else(|| laravel::abort(404))?;
        runner.run(user, input, relationships).await
    }

    fn is_visible(&self) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible(&()))
    }

    fn is_disabled(&self) -> bool {
        self.disabled.as_ref().is_some_and(|disabled| disabled(&()))
    }
}

/// What an action is for a user as the page receives it: `None` when the page hides it.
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
    pub async fn throttle(&self, user: &U, owner: &str) -> laravel::Result<()> {
        crate::auth::confirmation::require::<U>(&self.schema, None).await?;
        throttle(self.rate_limit.as_ref(), user, &format!("{owner}|{}", self.name())).await
    }
}

/// The typed half of a [`RecordLessAction`]: the action's own `authorize` and `handle`.
pub(super) trait Runner<U>: Send + Sync {
    fn authorize<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access>;

    fn modal_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Option<Vec<schema::Component>>>;

    /// The JSON Schema of the input that a run by `user` takes.
    fn input_json_schema<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Schema>;

    fn run<'a>(
        &'a self,
        user: &'a U,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, U>,
    ) -> BoxFuture<'a, ActionResult>;

    /// The rules of the modal's file field at `path`, for which `user` uploads a file.
    fn upload_rules<'a>(&'a self, user: &'a U, path: &'a str) -> BoxFuture<'a, FileRules>;
}

struct Typed<A: ResourceAction<R>, R: ModelResource> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, R)>,
}

impl<A: ResourceAction<R>, R: ModelResource> Runner<R::User> for Typed<A, R> {
    fn authorize<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn modal_for<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(modal_for(self.form.as_ref(), user))
    }

    fn input_json_schema<'a>(&'a self, user: &'a R::User) -> BoxFuture<'a, Schema> {
        Box::pin(input_json_schema(self.form.as_ref(), user))
    }

    fn run<'a>(
        &'a self,
        user: &'a R::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, R::User>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let (input, files) = validate_with_files(self.form.as_ref(), user, input, relationships).await?;
            files.settle(A::handle(user, input).await).await
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a R::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(modal_upload_rules(self.form.as_ref(), user, path))
    }
}
