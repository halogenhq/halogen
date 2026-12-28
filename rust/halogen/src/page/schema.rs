use std::any::{Any, TypeId};
use std::future::Future;

use laravel::auth::Access;
use laravel::routing::Router;
use serde_json::{Map, Value};

use super::form::field_problems;
use super::{AnyPage, Navigation, PageOptions, PageTable, PanelPage, navigation, unique_in};
use crate::action::{ActionResult, Input, PageActions, form_action};
use crate::activity_log::timeline::{Narrowing, RunLabel};
use crate::cluster::ClusterInfo;
use crate::form::options::{related_models, related_resources};
use crate::form::save_buttons_problem;
use crate::form::state::{after_validation_problem, live_fields_problem};
use crate::form::{FileRules, Form, FormInput, FormSpec, ItemKeys, Operation, StoredFiles, UploadTarget, store_files};
use crate::http::user_decisions::decided_once;
use crate::i18n::Label;
use crate::macro_support::hooked;
use crate::model_type::ModelType;
use crate::navigation::Badge;
use crate::panel::{AbilityList, AnyPanel, Decider};
use crate::resource::engine::record_files::FileHolders;
use crate::resource::{BoxFuture, Write};
use crate::schema::{self, Version, Width};
use crate::widgets::{WidgetConfiguration, Widgets};
use crate::{Admin, PanelId};

/// A schema page: a page of the panel besides the resources', such as its settings, built from the
/// same fields, entries and layouts as a resource's form, which needs no Node in the host.
///
/// `#[halogen::page]` goes on the page's `impl Page`, declares its struct, implements its
/// [`PanelPage`] from its arguments, the slug, the title and the sidebar item, and adds what it
/// derives, the data and the ability:
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Profile {
///     pub name: String,
///     pub email: String,
/// }
///
/// #[halogen::page(slug = "profile", policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl halogen::Page for ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Option<Profile>> {
///         Ok(Some(Profile { name: user.name.clone(), email: user.email.clone() }))
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).page::<ProfilePage>()
/// ```
///
/// The page lives at `{panel}/{slug}`, renders as `Halogen/Pages/Show` inside the panel's layout and
/// has an item in the sidebar. Its form is typed by its data, a struct that derives
/// [`Input`](crate::Input): `mount` fills it, and `submit` receives it validated by the fields' rules.
/// A page without `mount` starts from its fields' defaults, and one without `submit` shows its form
/// read-only, as does one whose `authorize_submit` denies the user, under the denial's message. A
/// singular resource, such as the user's own profile or an application's settings, is a page whose
/// `mount` reads the record and whose `submit` writes it.
///
/// Its heading may follow the user and the data ([`heading`](Self::heading),
/// [`subheading`](Self::subheading)), widgets show above and below its content, and a table under its
/// form, of a resource's records or a [`TableSource`](crate::table::TableSource)'s rows
/// ([`table`](Self::table)). [`url`](Self::url) is its typed URL.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a panel page",
    label = "no `impl halogen::Page` for this type",
    note = "add `#[halogen::page(policy = ..)]` to an `impl halogen::Page for {Self}` block with `fn components`"
)]
pub trait Page: PanelPage {
    /// What the page's form holds: a struct that derives `halogen::Input`, or `()` for a page without
    /// fields.
    type Data: Input + Sync;

    /// Whether the page submits its form, to [`submit`](Self::submit).
    const HAS_SUBMIT: bool = false;

    /// Whether the page checks each save against the [`version`](Self::version) of what it read, as
    /// `#[halogen::page]` says when the `impl` writes `version` or the page has a `store`.
    const HAS_VERSION: bool = false;

    /// Whether the page has a discussion, as `#[halogen::page(.., discussions)]` gives it, which
    /// everyone who may open the page reads and posts in (see [`crate::discussions`]).
    const HAS_DISCUSSIONS: bool = false;

    /// Whether the panel's activity log records the page's saves, with the fields that each changed,
    /// and the runs of its header actions, unless `#[halogen::page(.., without_activity_log)]` leaves
    /// them out (see [`crate::activity_log`]).
    const HAS_ACTIVITY_LOG: bool = true;

    /// How wide the page's content is at most, as in `max_content_width = Width::Full` on
    /// `#[halogen::page]`, or the panel's [`max_content_width`](crate::Panel::max_content_width).
    const MAX_CONTENT_WIDTH: Option<Width> = None;

    /// Whether the page needs the tenant's subscription, as `requires_tenant_subscription = true` on
    /// `#[halogen::page]` says, or `= false` as an exception under the panel's
    /// [`requires_tenant_subscription`](crate::Panel::requires_tenant_subscription). None follows the
    /// panel.
    const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = None;

    /// The policy method that [`authorize`](Self::authorize) checks, as `#[halogen::page(policy = SettingsPolicy::view)]`
    /// names it, which [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists and
    /// [`Panel::authorize_with`](crate::Panel::authorize_with) answers for. None for a page that
    /// authorizes otherwise, and for a closure, which has no name.
    fn ability() -> Option<crate::PolicyAbility> {
        None
    }

    /// Whether `user` may open the page, usually through a policy method. A user it denies neither
    /// sees the page's item nor may open or submit the page, which is a `403` with the denial's message.
    fn authorize(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// The page's form, built on `form`, as a resource's `form` builds on the form it is given.
    fn components(form: Form<Self::Data>) -> Form<Self::Data>;

    /// The data that the form starts from for `user`. `None`, by default, starts it from its fields'
    /// defaults.
    fn mount(user: &Self::User) -> impl Future<Output = laravel::Result<Option<Self::Data>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The version of what [`mount`](Self::mount) gives, such as its row's `updated_at`, which the form
    /// sends back with its save. When another save changed it since the page opened, the save writes
    /// nothing, and the form merges the other save's values with the user's, asking where both changed
    /// a field, as an edit page's does. `None`, by default, takes every save.
    ///
    /// ```ignore
    /// async fn version(_user: &User) -> laravel::Result<Option<String>> {
    ///     let settings = Setting::query().lock_for_update().first_or_fail().await?;
    ///     Ok(Some(settings.updated_at.to_string()))
    /// }
    /// ```
    ///
    /// The page reads it before `mount`, so a save between the two is a conflict rather than lost. A
    /// save that carries a version reads it again in a database transaction, whatever the panel's
    /// [`database_transactions`](crate::Panel::database_transactions), so that `lock_for_update` keeps
    /// another save waiting until this one ends. The form sends the version under the name
    /// `version`, so the panel fails to boot when it has a field of that name.
    fn version(user: &Self::User) -> impl Future<Output = laravel::Result<Option<String>>> + Send {
        let _ = user;
        async { Ok(None) }
    }

    /// The badge of its item for `user`, such as a count, which loads after the page: `None`, by
    /// default, for no badge, or a future of the badge, which may still find none:
    ///
    /// ```ignore
    /// fn navigation_badge(user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
    ///     Some(async move { Ok(Some(Badge::new(count(user).await?))) })
    /// }
    /// ```
    fn navigation_badge(user: &Self::User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        let _ = user;
        None::<std::future::Ready<laravel::Result<Option<Badge>>>>
    }

    /// The actions in the page's header, built on `actions`: `actions.add::<RegenerateApiToken>()`,
    /// where `RegenerateApiToken` implements [`PageAction<Self>`](crate::action::PageAction). None by default.
    fn header_actions(actions: PageActions<Self>) -> PageActions<Self>
    where
        Self: Sized,
    {
        actions
    }

    /// Handles the form's validated `data`: the toast that the result names, or else "Saved", and the
    /// page it leads to, or else the page itself. A client error such as `laravel::abort_with(409, "..")`
    /// shows its message as a danger toast, and the form keeps what the user typed. It runs in a
    /// database transaction when the panel's [`database_transactions`](crate::Panel::database_transactions)
    /// is on, so that an error rolls back every query that it ran.
    fn submit(user: &Self::User, data: Self::Data) -> impl Future<Output = laravel::Result<ActionResult>> + Send {
        let _ = (user, data);
        async { Err(laravel::abort(405)) }
    }

    /// Whether `user`, who may open the page, may also submit its form. A user it denies sees the
    /// form read-only, without its submit button, under the denial's message, and a submit of theirs
    /// is a `403` with that message. Every user who may open the page may submit it by default.
    fn authorize_submit(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::allow()) }
    }

    /// The page's own [`authorize_submit`](Self::authorize_submit), as `#[halogen::page]` names it
    /// when the page declares one, `SettingsPage::authorize_submit`, which
    /// [`AnyPanel::abilities`](crate::AnyPanel::abilities) lists and
    /// [`Panel::authorize_with`](crate::Panel::authorize_with) answers for. None for the default,
    /// which lets in every user who may open the page.
    fn submit_ability() -> Option<crate::PolicyAbility> {
        None
    }

    /// Whether `user` may edit and delete the others' messages in the page's discussion. Nobody may
    /// by default, and each author keeps their own.
    fn moderate_discussion(user: &Self::User) -> impl Future<Output = laravel::Result<bool>> + Send {
        let _ = user;
        async { Ok(false) }
    }

    /// The page's heading and the title of its browser tab for `user`, with the data that `mount`
    /// gave, when it gave some: its [`title`](PanelPage::title) by default.
    fn heading(user: &Self::User, data: Option<&Self::Data>) -> String {
        let _ = (user, data);
        Self::title().text()
    }

    /// The line under the page's heading for `user`, with the data that `mount` gave: none by default.
    fn subheading(user: &Self::User, data: Option<&Self::Data>) -> Option<String> {
        let _ = (user, data);
        None
    }

    /// The label of the form's submit button for `user`, with the data that `mount` gave, which says
    /// what submitting does, such as "Register publication": "Save changes" by default.
    fn submit_label(user: &Self::User, data: Option<&Self::Data>) -> Option<String> {
        let _ = (user, data);
        None
    }

    /// The widgets above the page's content, built on `widgets` as a dashboard's are:
    /// `widgets.add::<NextMeetup>()`. Each shows to the users whom its `can_view` lets see it. None by
    /// default.
    fn header_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The widgets below the page's content, built on `widgets`. None by default.
    fn footer_widgets(widgets: Widgets<Self::User>) -> Widgets<Self::User> {
        widgets
    }

    /// The table under the page's form, if any: a resource's records through its own table, or the
    /// rows of a [`TableSource`](crate::table::TableSource), such as a search engine's report. It is
    /// built for each request.
    fn table() -> Option<PageTable<Self::User>> {
        None
    }

    /// The page's absolute URL, which follows the panel's path, for a link such as a sidebar item's
    /// [`url_with`](crate::NavigationItem::url_with) or a notification's.
    ///
    /// # Errors
    ///
    /// Fails when no panel registers the page.
    fn url() -> laravel::Result<String>
    where
        Self: Sized,
    {
        Self::url_in::<Admin>()
    }

    /// The page's absolute URL in the panel `W`, which registers it at a slug of its own with
    /// [`Panel::page_with`](crate::Panel::page_with), as `CalendarPage::url_in::<Write>()`.
    ///
    /// # Errors
    ///
    /// Fails when the panel `W` doesn't register the page.
    fn url_in<W: PanelId>() -> laravel::Result<String>
    where
        Self: Sized,
    {
        crate::http::page_url::<Self, W>()
    }
}

// What a form's record carries its version under, as a resource's does.
pub(crate) const VERSION: &str = "version";

pub(crate) struct Registered<P: Page> {
    path: String,
    options: PageOptions<P::User>,
    routes: fn(&Self, &mut Router),
    form: FormSpec,
    actions: PageActions<P>,
    header_widgets: Vec<WidgetConfiguration<P::User>>,
    footer_widgets: Vec<WidgetConfiguration<P::User>>,
}

impl<P: Page> Registered<P> {
    pub(crate) fn heading(&self, user: &P::User, data: Option<&P::Data>) -> String {
        self.options
            .title
            .as_ref()
            .map_or_else(|| P::heading(user, data), Label::text)
    }

    pub(crate) fn new<I: PanelId>(options: PageOptions<P::User>) -> Self {
        Self {
            path: options.path(P::SLUG, P::CLUSTER),
            options,
            routes: Self::add_routes::<I>,
            form: P::components(Form::new()).into(),
            actions: P::header_actions(PageActions::new()),
            header_widgets: P::header_widgets(Widgets::new()).into_vec(),
            footer_widgets: P::footer_widgets(Widgets::new()).into_vec(),
        }
    }

    fn add_routes<I: PanelId>(&self, route: &mut Router) {
        crate::http::routes::schema_page_routes::<P, I>(route, &format!("/{}", self.path));
    }

    pub(crate) fn problems(&self, name: &str) -> Vec<String> {
        let mut problems = Vec::new();
        for widget in &self.header_widgets {
            if self.footer_widgets.iter().any(|below| below.name() == widget.name()) {
                problems.push(format!(
                    "{name} shows the widget `{}` in both its header and its footer, whose data would share one prop",
                    widget.name(),
                ));
            }
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            if !widget.pages().is_empty() {
                problems.push(format!(
                    "{name}'s widget `{}` is placed on a resource's page with `on`, but a page shows each of its \
                     widgets: leave `on` to a resource's header and footer widgets",
                    widget.name(),
                ));
            }
        }
        problems.extend(crate::widgets::hidden_by_default_problems(
            name,
            self.header_widgets.iter().chain(&self.footer_widgets),
            "a dashboard",
        ));
        if let Some(table) = P::table() {
            problems.extend(table.problems(&format!("{name}'s table")));
        }
        if let Err(error) = self.form.check(&[]) {
            problems.push(format!("{name}'s form: {error}"));
        }
        if P::HAS_VERSION && self.form.fields().any(|field| field.name() == VERSION) {
            problems.push(format!(
                "{name} has a `version`, which its form sends under the name of its field `version`: rename the field"
            ));
        }
        if !P::HAS_SUBMIT && !P::HAS_ACTIVITY_LOG && self.actions.is_empty() {
            problems.push(format!(
                "{name} has no `submit` and no header actions, so the activity log records nothing of it: remove its \
                 `without_activity_log`"
            ));
        }
        if !P::HAS_SUBMIT {
            problems.extend(live_fields_problem(&self.form, &format!("{name}'s read-only form")));
            problems.extend(after_validation_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        problems.extend(form_action::problems::<P::User>(
            &format!("{name}'s form"),
            &self.form.actions().collect::<Vec<_>>(),
        ));
        if !P::HAS_SUBMIT {
            problems.extend(form_action::form_actions_problem(
                &self.form,
                &format!("{name}'s read-only form"),
            ));
        }
        problems.extend(save_buttons_problem(&self.form, &format!("{name}'s form")));
        problems.extend(field_problems(name, &self.form));
        problems
    }

    pub(crate) fn form(&self) -> &FormSpec {
        &self.form
    }

    pub(crate) fn actions(&self) -> &PageActions<P> {
        &self.actions
    }

    pub(crate) fn schema(&self) -> schema::Page {
        schema::Page {
            v: Version,
            slug: self.path.clone(),
            title: self.options.title_or(P::title).text(),
            subheading: None,
            form: self.form.to_schema(),
            submit: P::HAS_SUBMIT,
            submit_label: None,
            submit_denial: None,
            header_actions: self.actions.to_schema(),
            max_content_width: P::MAX_CONTENT_WIDTH,
        }
    }

    pub(crate) fn header_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.header_widgets
    }

    pub(crate) fn footer_widgets(&self) -> &[WidgetConfiguration<P::User>] {
        &self.footer_widgets
    }

    pub(crate) fn operation(mounted: bool, submits: bool) -> Operation {
        match (P::HAS_SUBMIT && submits, mounted) {
            (false, _) => Operation::View,
            (true, true) => Operation::Edit,
            (true, false) => Operation::Create,
        }
    }

    pub(crate) async fn validate(
        &self,
        panel: &AnyPanel<P::User>,
        user: &P::User,
        write: Write,
        mounted: Option<Map<String, Value>>,
    ) -> laravel::Result<(P::Data, StoredFiles)> {
        let operation = Self::operation(mounted.is_some(), true);
        let rules = laravel::validation::Rules::new();
        let validated = FormInput::validate(
            &self.form,
            operation,
            user,
            write,
            mounted.as_ref(),
            rules,
            &[],
            unique_in(&self.form, None),
        )
        .await?;
        let related = related_resources(panel, &self.form);
        validated
            .check_relationships(&self.form, user, &related, mounted.as_ref(), None, operation)
            .await?;
        validated
            .stop_precognition_after_step(&self.form, operation, user)
            .await?;
        let mut values = validated.into_values();
        let stored = mounted.clone().map(Value::Object);
        let mut files = store_files(
            &self.form,
            &UploadTarget::Page(self.path.clone()),
            &mut values,
            stored.as_ref(),
            None,
            &ItemKeys::default(),
        )
        .await?;
        files.keep_held(FileHolders::of(panel.edit_forms()));
        for (name, value) in mounted.into_iter().flatten() {
            values.entry(name).or_insert(value);
        }
        match P::Data::decode(values) {
            Ok(data) => Ok((data, files)),
            Err(error) => {
                files.discard().await;
                Err(error)
            }
        }
    }
}

/// What the page's `authorize_submit` says of `user`, after the panel's hooks when the page declares one.
pub(crate) fn authorize_submit<P: Page>(user: &P::User) -> BoxFuture<'_, Access> {
    hooked(P::submit_ability(), Some(user), Box::pin(P::authorize_submit(user)))
}

pub(crate) fn authorize<P: Page>(user: &P::User) -> BoxFuture<'_, Access> {
    Box::pin(decided_once(
        TypeId::of::<P>(),
        "authorize",
        Some(user),
        P::authorize(user),
    ))
}

impl<P: Page> AnyPage<P::User> for Registered<P> {
    fn page_type(&self) -> TypeId {
        TypeId::of::<P>()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn slug(&self) -> &str {
        &self.path
    }

    fn read_labels(&self) {
        drop(self.schema());
    }

    fn navigation(&self) -> Option<Navigation> {
        navigation::<P>().map(|navigation| self.options.navigation(navigation))
    }

    fn navigation_badge<'a>(&'a self, user: &'a P::User) -> Option<BoxFuture<'a, Option<Badge>>> {
        self.options
            .badge(user)
            .or_else(|| P::navigation_badge(user).map(|badge| Box::pin(badge) as BoxFuture<'a, Option<Badge>>))
    }

    fn can_access<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(authorize::<P>(user).await?.allowed()) })
    }

    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        authorize::<P>(user)
    }

    fn ability(&self) -> Option<crate::PolicyAbility> {
        P::ability()
    }

    fn abilities<'p>(&'p self, list: &mut AbilityList<'p, P::User>) {
        list.user(P::ability(), None, move |user| self.can_access(user));
        let page = Some(Decider::Type(TypeId::of::<P>()));
        list.user(P::submit_ability().filter(|_| P::HAS_SUBMIT), page, move |user| {
            Box::pin(async move { Ok(authorize_submit::<P>(user).await?.allowed()) })
        });
        self.form.list_abilities(list);
        self.actions.list_abilities(list);
        for (_, form) in self.actions.modal_forms() {
            form.list_abilities(list);
        }
        for widget in self.header_widgets.iter().chain(&self.footer_widgets) {
            widget.list_abilities(list);
        }
    }

    fn has_discussions(&self) -> bool {
        P::HAS_DISCUSSIONS
    }

    fn has_activity_log(&self) -> bool {
        P::HAS_ACTIVITY_LOG
    }

    fn has_submit(&self) -> bool {
        P::HAS_SUBMIT
    }

    fn title(&self) -> String {
        self.options.title_or(P::title).text()
    }

    fn narrowing<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Narrowing<'a>> {
        Box::pin(Narrowing::of_page(self.title(), &self.form, self.action_labels(), user))
    }

    fn action_labels(&self) -> Vec<(String, RunLabel)> {
        let mut labels = self.actions.labels();
        labels.extend(crate::activity_log::timeline::form_action_labels(self.form.actions()));
        labels
    }

    fn requires_tenant_subscription(&self) -> Option<bool> {
        P::REQUIRES_TENANT_SUBSCRIPTION
    }

    fn can_moderate_discussion<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, bool> {
        Box::pin(P::moderate_discussion(user))
    }

    fn header_actions(&self) -> &dyn Any {
        &self.actions
    }

    fn queued_actions(&self) -> Vec<String> {
        crate::action::queued::queued_actions(&[self.actions.to_schema()])
    }

    fn run_header_action<'a>(
        &'a self,
        user: &'a P::User,
        action: &'a str,
        input: Map<String, Value>,
        transactions: bool,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(self.actions.run(
            user,
            self.slug(),
            action,
            crate::action::run::RunInput::new(input),
            transactions,
        ))
    }

    fn upload_rules<'a>(
        &'a self,
        user: &'a P::User,
        action: Option<&'a str>,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        Box::pin(async move {
            P::authorize(user).await?.authorize()?;
            if let Some(action) = action {
                let form = self.actions.form(user, action).await?;
                return form.upload_rules(user, path, Operation::Create).await;
            }
            if !P::HAS_SUBMIT {
                return Err(laravel::abort(404));
            }
            authorize_submit::<P>(user).await?.authorize()?;
            let operation = Self::operation(P::mount(user).await?.is_some(), true);
            self.form.upload_rules(user, path, operation).await
        })
    }

    fn related_models(&self) -> Vec<(&'static str, ModelType)> {
        related_models(&self.form)
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        self.actions.modal_forms()
    }

    fn table_model(&self) -> Option<TypeId> {
        P::table().and_then(|table| table.model())
    }

    fn cluster(&self) -> Option<ClusterInfo> {
        self.options.cluster_or(P::CLUSTER)
    }

    fn routes(&self, route: &mut Router) {
        (self.routes)(self, route);
    }
}
