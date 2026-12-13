//! The panel: [`Panel`], whose builder this module's files configure by concern, its state, and the
//! defaults that a new panel starts from.

mod abilities;
mod any_panel;
mod assets;
mod auth;
mod branding;
mod features;
mod http;
mod identity;
mod layout;
mod locale;
mod mounted;
mod pages;
mod provider;
mod tenants;

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use laravel::auth::{Ability, Authenticatable};
use laravel::http::{MiddlewareGroup, Request};
use laravel::rate_limit::Limit;
use laravel::routing::Router;
use serde::Serialize;

pub use self::abilities::{AbilitySubject, AuthorizeWith, PanelAbility, PolicyAbility};
pub(crate) use self::abilities::{BoxAuthorizeWith, before};
pub(crate) use self::mounted::{CURRENT, CURRENT_URL, Panels, current, current_id, current_name};
pub(crate) use self::pages::PageActionRunner;
pub use self::provider::HalogenServiceProvider;
use crate::activity_log::ActivityLog;
use crate::ai::{AccessTokens, Mcp, Oauth};
use crate::api::Api;
use crate::auth::email_change::EmailChangeRoutes;
use crate::auth::impersonation::ImpersonationRoutes;
use crate::auth::social::SocialLogin;
use crate::auth::{AuthRoutes, AuthSlugs, MultiFactorAuthentication, PanelLogin, confirmation, timebox};
use crate::boot::BootChecks;
use crate::branding::Branding;
use crate::collaboration::drafts::Drafts;
use crate::console::doctor::is_any_user;
use crate::csp::ContentSecurityPolicy;
use crate::dashboard::AnyDashboard;
use crate::database_notifications::store::UserNotifications;
use crate::errors::ErrorNotifications;
use crate::form::FormDefaults;
use crate::global_search::GlobalSearchProvider;
use crate::http::handlers::auth as login;
use crate::http::handlers::verification::Verification;
use crate::http::middleware::BlockSession;
use crate::i18n::{self, Translator};
use crate::navigation::{BoxNavigationBuilder, MenuItem, NavigationGroup, NavigationItem, Shell};
use crate::page::AnyPage;
use crate::panel_id::{Admin, PanelId, PanelKey};
use crate::plugin::{AnyPlugin, AssetModule, InstalledPlugin, Stylesheet};
use crate::render_hook::RegisteredHook;
use crate::renderer::PanelRenderer;
use crate::resource::{BoxAbility, BoxFuture, Resource};
use crate::resource_url::RedirectPage;
use crate::saved_views::store::UserSavedViews;
use crate::schema::{
    DatabaseNotificationsPosition, Density, Icon, IconAlias, Key, KeyBinding, NotificationsPosition, Width,
};
use crate::tenancy::Tenancy;
use crate::widgets::WidgetConfiguration;

/// Failed logins from one IP address, whatever the login. Filament throttles every attempt from an
/// address to five a minute (`Login::authenticate`); a success doesn't count here.
const LOGIN_RATE_LIMIT: Limit = Limit::per_minute(5);

/// How often the bell reloads the unread count, as Filament's `DatabaseNotifications::$pollingInterval`.
const DATABASE_NOTIFICATIONS_POLLING_INTERVAL: Duration = Duration::from_secs(30);

/// How long the palette waits for the user to stop typing before it searches the records, as
/// Filament's `globalSearchDebounce` default.
const GLOBAL_SEARCH_DEBOUNCE: Duration = Duration::from_millis(500);

/// How long the files of queued exports and imports stay unless the panel sets it: a week.
const EXPORTS_RETENTION_SECONDS: i64 = 7 * 86_400;

/// An admin panel, mounted at `/admin` by default, for users of the host's session guard, named by
/// its ID type `P`: [`Admin`] unless [`id`](Self::id) names another, so that the container, the
/// handlers and the URLs of two panels of one user type are each panel's own.
pub struct Panel<U, P: PanelId = Admin> {
    any: Arc<AnyPanel<U>>,
    /// The plugins that the panel registers as it registers itself.
    pub(crate) plugins: Vec<Arc<dyn AnyPlugin<U, P>>>,
    /// The plugins that the panel registered, which boot with it.
    pub(crate) registered_plugins: Vec<Arc<dyn AnyPlugin<U, P>>>,
    /// What runs once the application boots, which [`on_boot`](Self::on_boot) adds.
    pub(crate) on_boot: Vec<BoxBoot<U>>,
}

impl<U, P: PanelId> std::fmt::Debug for Panel<U, P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Panel").finish_non_exhaustive()
    }
}

/// A panel whatever its ID type: what its handlers, pages, actions and jobs read of it, which
/// [`Panel`] dereferences to, and which the request's context finds for the code that doesn't
/// know the panel's type.
pub struct AnyPanel<U> {
    /// The panel's ID type, which [`Panel::id`] sets.
    pub(crate) id: PanelKey,
    /// The URL of the panel's own path, by its home route, which names its domain.
    pub(crate) root: fn() -> laravel::Result<String>,
    /// What the builder bound to the panel's ID type before [`Panel::id`] changed it, if anything.
    pub(crate) bound: Vec<String>,
    /// The host that the panel answers on alone, which [`Panel::domain`] sets.
    pub(crate) domain: Option<Cow<'static, str>>,
    pub(crate) path: Cow<'static, str>,
    /// The panel's name, or until it registers without one, none: it then takes the application's.
    pub(crate) brand_name: Option<Cow<'static, str>>,
    pub(crate) branding: Branding,
    /// The renderer that draws the panel's pages, which [`renderer`](Panel::renderer) chooses.
    pub(crate) renderer: Option<PanelRenderer>,
    /// The guest routes of the login page, the panel's own unless [`login`](Panel::login) sets another, or
    /// none with [`without_login`](Panel::without_login).
    pub(crate) login: Option<AuthRoutes>,
    /// The guest routes of the password reset, which [`password_reset`](Panel::password_reset) adds.
    pub(crate) password_reset: Option<AuthRoutes>,
    /// The guest routes of the sign-up page, which [`registration`](Panel::registration) adds.
    pub(crate) registration: Option<AuthRoutes>,
    /// The links of the email change verification, which
    /// [`email_change_verification`](Panel::email_change_verification) adds.
    pub(crate) email_change: Option<EmailChangeRoutes>,
    /// The providers of the social login, which [`social_login`](Panel::social_login) adds.
    pub(crate) social_login: Option<SocialLogin>,
    /// The routes of the impersonation, which [`impersonation`](Panel::impersonation) adds.
    pub(crate) impersonation: Option<ImpersonationRoutes>,
    /// Whether guests open the resources' lists and View pages, which
    /// [`guest_access`](Panel::guest_access) sets.
    pub(crate) guest_access: bool,
    /// How many seconds a user's confirmation that it's them lasts, which
    /// [`password_confirmation`](Panel::password_confirmation) sets.
    pub(crate) password_confirmation_timeout: i64,
    /// How long a guest's login or reset request takes at least, which [`timebox`](Panel::timebox) sets.
    pub(crate) timebox: Duration,
    /// The path segments of the login pages.
    pub(crate) auth_slugs: AuthSlugs,
    /// Whether the password inputs of the panel's own forms show what was typed on demand.
    pub(crate) revealable_passwords: bool,
    pub(crate) verification: Option<Verification<U>>,
    pub(crate) profile: Option<Profile>,
    /// The second factors that the login asks for, which
    /// [`multi_factor_authentication`](Panel::multi_factor_authentication) adds.
    pub(crate) multi_factor_authentication: Option<Arc<MultiFactorAuthentication<U>>>,
    pub(crate) encrypt_history: bool,
    pub(crate) database_transactions: bool,
    /// Where the create and edit pages go once they save, which
    /// [`resource_create_page_redirect`](Panel::resource_create_page_redirect) and
    /// [`resource_edit_page_redirect`](Panel::resource_edit_page_redirect) set.
    pub(crate) create_page_redirect: RedirectPage,
    pub(crate) edit_page_redirect: RedirectPage,
    pub(crate) access: BoxAbility<U>,
    /// Whether `access` is [`any_user`], which `halogen:doctor` flags outside local development.
    pub(crate) admits_any_user: bool,
    /// The hooks that run before the panel's policy checks, which [`authorize_with`](Panel::authorize_with) adds.
    pub(crate) authorize_with: Vec<BoxAuthorizeWith<U>>,
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
    /// What [`resources_with`](Panel::resources_with) adds to each resource, once the plugins registered.
    pub(crate) resources_with: Vec<crate::resource::BoxResourcesWith<U>>,
    /// The slug of each resource, by the resource's type, which a navigation item names it by.
    pub(crate) resource_slugs: BTreeMap<TypeId, String>,
    pub(crate) pages: Vec<Arc<dyn AnyPage<U>>>,
    /// The home dashboard, at the panel's own path, which [`dashboard`](Panel::dashboard) adds.
    pub(crate) dashboard: Option<Arc<dyn AnyDashboard<U>>>,
    /// The widgets that the home dashboard shows after its own, which [`widget`](Panel::widget) adds.
    pub(crate) widgets: Vec<WidgetConfiguration<U>>,
    /// Where the panel's own path and its logo lead without a home dashboard, which
    /// [`home_url`](Panel::home_url) and [`home_url_with`](Panel::home_url_with) set.
    pub(crate) home_url: Option<HomeUrl<U>>,
    pub(crate) asset_modules: Vec<AssetModule>,
    pub(crate) render_hooks: Vec<RegisteredHook<U>>,
    /// The stylesheets that the page links after Halogen's own, which [`stylesheet`](Panel::stylesheet)
    /// adds.
    pub(crate) stylesheets: Vec<Stylesheet>,
    /// The plugins that registered with the panel, in the order they did, which
    /// [`plugin`](crate::plugin()) and [`has_plugin`](Self::has_plugin) find by type.
    pub(crate) installed_plugins: Vec<InstalledPlugin>,
    /// Whether the panel broadcasts its writes, which [`broadcasting`](Panel::broadcasting) turns on.
    pub(crate) broadcasting: bool,
    /// The host's routes under the panel's middleware, which [`routes`](Panel::routes) adds, and those
    /// of its logged-in users, which [`authenticated_routes`](Panel::authenticated_routes) adds.
    pub(crate) routes: Vec<BoxRoutes>,
    pub(crate) authenticated_routes: Vec<BoxRoutes>,
    /// The icons that replace the panel's own, which [`icons`](Panel::icons) sets.
    pub(crate) icons: BTreeMap<IconAlias, Icon>,
    pub(crate) navigation_groups: Vec<NavigationGroup>,
    pub(crate) navigation_items: Vec<NavigationItem<U>>,
    /// The navigation that the host builds for each user in place of the panel's, which
    /// [`navigation_with`](Panel::navigation_with) sets.
    pub(crate) navigation_with: Option<BoxNavigationBuilder<U>>,
    /// The user menu's items, in the groups that `user_menu_items` adds.
    pub(crate) user_menu_groups: Vec<Vec<MenuItem<U>>>,
    pub(crate) user_name: Option<BoxUserName<U>>,
    pub(crate) user_avatar: Option<BoxUserAvatar<U>>,
    pub(crate) unsaved_changes_alerts: bool,
    /// How much room the controls, rows and sections take, which [`density`](Panel::density) sets, or
    /// else a theme preset ([`AnyPanel::applied_density`]).
    pub(crate) density: Option<Density>,
    /// The defaults of the fields of the panel's forms, which [`form_defaults`](Panel::form_defaults) sets.
    pub(crate) form_defaults: FormDefaults,
    pub(crate) shell: Shell,
    /// How wide the pages' content is at most, which [`max_content_width`](Panel::max_content_width) sets.
    pub(crate) max_content_width: Option<Width>,
    /// How wide the login pages' content is at most, which
    /// [`simple_page_max_content_width`](Panel::simple_page_max_content_width) sets.
    pub(crate) simple_page_max_content_width: Option<Width>,
    pub(crate) error_notifications: ErrorNotifications,
    /// The store of the users' notifications, which [`database_notifications`](Panel::database_notifications) chose.
    pub(crate) database_notifications: Option<Arc<dyn UserNotifications<U>>>,
    pub(crate) database_notifications_polling_interval: Option<Duration>,
    /// Where the bell sits, which [`database_notifications_position`](Panel::database_notifications_position) sets.
    pub(crate) database_notifications_position: DatabaseNotificationsPosition,
    /// The panel's activity log, which [`activity_log`](Panel::activity_log) turns on.
    pub(crate) activity_log: Option<ActivityLog<U>>,
    /// The discussions of the resources and pages that have one, which [`discussions`](Panel::discussions) turns on.
    pub(crate) discussions: Option<crate::discussions::Discussions<U>>,
    /// The palette's search of the resources' records, unless
    /// [`without_global_search`](Panel::without_global_search) turned it off.
    pub(crate) global_search: Option<GlobalSearchOptions<U>>,
    /// Where the toasts show, which [`notifications_position`](Panel::notifications_position) sets.
    pub(crate) notifications_position: NotificationsPosition,
    /// The store of the users' saved views of the lists, which [`saved_views`](Panel::saved_views) chose.
    pub(crate) saved_views: Option<Arc<dyn UserSavedViews<U>>>,
    /// The collaborative fields' drafts, which [`collaboration_drafts`](Panel::collaboration_drafts) keeps.
    pub(crate) collaboration_drafts: Option<Drafts>,
    /// The users' personal access tokens, which [`access_tokens`](Panel::access_tokens) keeps.
    pub(crate) access_tokens: Option<AccessTokens<U>>,
    /// The panel's MCP server's settings, which [`mcp`](Panel::mcp) turns it on with.
    pub(crate) mcp: Option<Mcp>,
    /// The tables of the panel's authorization server, which [`oauth_store`](Panel::oauth_store) names.
    pub(crate) oauth: Option<Oauth<U>>,
    /// The panel's HTTP API's settings, which [`api`](Panel::api) turns it on with.
    pub(crate) api: Option<Api>,
    /// The API's OpenAPI document, built once the panel serves it.
    pub(crate) openapi: Arc<OnceLock<String>>,
    /// Whether the panel has pages, a login and a renderer, unless [`without_ui`](Panel::without_ui).
    pub(crate) has_ui: bool,
    /// The header actions of the panel's pages, by page, which the API runs by name.
    pub(crate) page_actions: Vec<PageActionRunner<U>>,
    pub(crate) middleware: MiddlewareGroup,
    pub(crate) auth_middleware: MiddlewareGroup,
    pub(crate) content_security_policy: Arc<ContentSecurityPolicy>,
    pub(crate) locale: Cow<'static, str>,
    pub(crate) locale_resolver: Option<BoxLocaleResolver<U>>,
    pub(crate) locale_changed: Option<locale::BoxLocaleChanged<U>>,
    pub(crate) translator: Arc<Translator>,
    /// The checks of the application's catalogs that [`catalog`](Panel::catalog) registers, each given
    /// the panel's locales.
    pub(crate) catalogs: Vec<(TypeId, i18n::CatalogCheck)>,
    /// The IANA name of the zone that the panel shows and reads dates in, which
    /// [`timezone`](Panel::timezone) sets.
    pub(crate) timezone: Cow<'static, str>,
    pub(crate) timezone_resolver: Option<BoxTimezoneResolver<U>>,
    /// The BCP 47 locale that numbers and dates are written in, apart from the catalog's, which
    /// [`formatting_locale`](Panel::formatting_locale) sets.
    pub(crate) formatting_locale: Option<Cow<'static, str>>,
    pub(crate) formatting_locale_resolver: Option<BoxLocaleResolver<U>>,
    /// What the builder found wrong with what it added, which the panel's boot reports.
    pub(crate) checks: BootChecks,
    /// Failed logins from one IP address, whatever the login, which [`login_rate_limit`](Panel::login_rate_limit) sets.
    pub(crate) login_rate_limit: Limit,
    /// The bytes of the uploads that one user's saves haven't taken yet, at most.
    pub(crate) max_pending_upload_bytes: Option<u64>,
    /// The disk of the panel's own files, which [`files_disk`](Panel::files_disk) names, or else the
    /// default disk.
    pub(crate) files_disk: Option<String>,
    /// How many seconds the files of queued exports and imports stay, which
    /// [`exports_retention`](Panel::exports_retention) sets.
    pub(crate) exports_retention: i64,
    /// Whether the disks of the panel's files may be public, as
    /// [`allow_public_files_disk`](Panel::allow_public_files_disk) lets them.
    pub(crate) allows_public_files_disk: bool,
    /// Whether the panel answers `GET {path}/ready` with the outcome of `halogen:doctor`.
    pub(crate) has_readiness_route: bool,
    /// The lock that runs one request of a session at a time, which
    /// [`session_lock`](Panel::session_lock) and [`session_lock_wait`](Panel::session_lock_wait) set
    /// and [`without_session_lock`](Panel::without_session_lock) turns off.
    pub(crate) session_lock: Option<BlockSession>,
    /// The panel's tenants, which [`tenant`](Panel::tenant) names, and their routes and menu.
    pub(crate) tenancy: Tenancy<U>,
}

impl<U> std::fmt::Debug for AnyPanel<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("AnyPanel").finish_non_exhaustive()
    }
}

/// How the command palette searches the panel's records, which the panel's `global_search_*`
/// methods set.
pub(crate) struct GlobalSearchOptions<U> {
    pub(crate) debounce: Duration,
    pub(crate) key_bindings: Vec<KeyBinding>,
    /// The searches of the host and the plugins that run beside the resources'.
    pub(crate) providers: Vec<Arc<dyn GlobalSearchProvider<U>>>,
}

impl<U> Clone for GlobalSearchOptions<U> {
    fn clone(&self) -> Self {
        Self {
            debounce: self.debounce,
            key_bindings: self.key_bindings.clone(),
            providers: self.providers.clone(),
        }
    }
}

impl<U> Default for GlobalSearchOptions<U> {
    fn default() -> Self {
        Self {
            debounce: GLOBAL_SEARCH_DEBOUNCE,
            key_bindings: vec![KeyBinding::primary(Key::K)],
            providers: Vec::new(),
        }
    }
}

/// The page that [`Panel::profile`] made the user's profile, with its item in the user menu.
#[derive(Clone, Copy)]
pub(crate) struct Profile {
    pub(crate) page: TypeId,
    pub(crate) label: fn() -> crate::i18n::Label,
    pub(crate) icon: Icon,
}

/// Picks a request's locale from the request and its logged-in user.
pub(crate) type BoxLocaleResolver<U> = Arc<dyn Fn(&Request, Option<&U>) -> Option<String> + Send + Sync>;
/// Picks the time zone of a logged-in user's requests.
pub(crate) type BoxTimezoneResolver<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
/// The name that the panel shows for a user.
pub(crate) type BoxUserName<U> = Arc<dyn Fn(&U) -> String + Send + Sync>;
/// The URL of a user's avatar, if they have one.
pub(crate) type BoxUserAvatar<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;
/// Registers the host's routes inside the panel's route group.
pub(crate) type BoxRoutes = Arc<dyn Fn(&mut Router) + Send + Sync>;
/// Runs once the application boots, with the panel.
pub(crate) type BoxBoot<U> = Arc<dyn for<'a> Fn(&'a AnyPanel<U>) -> BoxFuture<'a, ()> + Send + Sync>;

/// Where the panel's own path and its logo lead without a home dashboard.
pub(crate) enum HomeUrl<U> {
    /// A URL that every user shares.
    Url(Cow<'static, str>),
    /// The URL for the user, under the request's tenant.
    Callback(crate::navigation::BoxUrl<U>),
}

impl<U> Clone for HomeUrl<U> {
    fn clone(&self) -> Self {
        match self {
            Self::Url(url) => Self::Url(url.clone()),
            Self::Callback(url) => Self::Callback(Arc::clone(url)),
        }
    }
}

impl<U: Authenticatable + Serialize> Panel<U> {
    /// Creates the panel [`Admin`] that lets in the users the `access` policy method allows, such as
    /// `AdminPolicy::view_panel`. Pass [`any_user`] to let in every logged-in user. Name another
    /// panel with [`id`](Self::id).
    pub fn new<F, M>(access: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        let any = AnyPanel {
            id: PanelKey::of::<Admin>(),
            root: root::<U, Admin>,
            bound: Vec::new(),
            domain: None,
            path: Cow::Borrowed("/admin"),
            brand_name: None,
            branding: Branding::default(),
            renderer: None,
            login: Some(login::routes::<PanelLogin<U>, Admin>),
            password_reset: None,
            registration: None,
            guest_access: false,
            email_change: None,
            social_login: None,
            impersonation: None,
            password_confirmation_timeout: confirmation::DEFAULT_TIMEOUT_SECONDS,
            timebox: timebox::DEFAULT_BUDGET,
            auth_slugs: AuthSlugs::default(),
            revealable_passwords: true,
            verification: None,
            profile: None,
            multi_factor_authentication: None,
            encrypt_history: true,
            database_transactions: false,
            create_page_redirect: RedirectPage::Edit,
            edit_page_redirect: RedirectPage::Edit,
            access: BoxAbility::new(access),
            admits_any_user: is_any_user::<U, F>(),
            authorize_with: Vec::new(),
            resources: Vec::new(),
            resources_with: Vec::new(),
            resource_slugs: BTreeMap::new(),
            pages: Vec::new(),
            dashboard: None,
            widgets: Vec::new(),
            home_url: None,
            asset_modules: Vec::new(),
            render_hooks: Vec::new(),
            stylesheets: Vec::new(),
            installed_plugins: Vec::new(),
            broadcasting: false,
            routes: Vec::new(),
            authenticated_routes: Vec::new(),
            icons: BTreeMap::new(),
            navigation_groups: Vec::new(),
            navigation_items: Vec::new(),
            navigation_with: None,
            user_menu_groups: Vec::new(),
            user_name: None,
            user_avatar: None,
            unsaved_changes_alerts: false,
            density: None,
            form_defaults: FormDefaults::new(),
            shell: Shell::default(),
            max_content_width: None,
            simple_page_max_content_width: None,
            error_notifications: ErrorNotifications::default(),
            database_notifications: None,
            database_notifications_polling_interval: Some(DATABASE_NOTIFICATIONS_POLLING_INTERVAL),
            database_notifications_position: DatabaseNotificationsPosition::Topbar,
            activity_log: None,
            discussions: None,
            global_search: Some(GlobalSearchOptions::default()),
            notifications_position: NotificationsPosition::BottomEnd,
            saved_views: None,
            collaboration_drafts: None,
            access_tokens: None,
            mcp: None,
            oauth: None,
            api: None,
            openapi: Arc::default(),
            has_ui: true,
            page_actions: Vec::new(),
            middleware: MiddlewareGroup::new(),
            auth_middleware: MiddlewareGroup::new(),
            content_security_policy: Arc::default(),
            locale: Cow::Borrowed(i18n::FALLBACK),
            locale_resolver: None,
            locale_changed: None,
            translator: Arc::default(),
            catalogs: Vec::new(),
            timezone: Cow::Borrowed(i18n::UTC),
            timezone_resolver: None,
            formatting_locale: None,
            formatting_locale_resolver: None,
            checks: BootChecks::default(),
            login_rate_limit: LOGIN_RATE_LIMIT,
            max_pending_upload_bytes: None,
            files_disk: None,
            exports_retention: EXPORTS_RETENTION_SECONDS,
            allows_public_files_disk: false,
            has_readiness_route: false,
            session_lock: Some(BlockSession::default()),
            tenancy: Tenancy::default(),
        };
        Self {
            any: Arc::new(any),
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            on_boot: Vec::new(),
        }
    }
}

impl<U, P: PanelId> Clone for Panel<U, P> {
    fn clone(&self) -> Self {
        Self {
            any: Arc::clone(&self.any),
            plugins: self.plugins.clone(),
            registered_plugins: self.registered_plugins.clone(),
            on_boot: self.on_boot.clone(),
        }
    }
}

impl<U, P: PanelId> Deref for Panel<U, P> {
    type Target = AnyPanel<U>;

    fn deref(&self) -> &AnyPanel<U> {
        &self.any
    }
}

impl<U, P: PanelId> DerefMut for Panel<U, P> {
    fn deref_mut(&mut self) -> &mut AnyPanel<U> {
        Arc::make_mut(&mut self.any)
    }
}

/// What [`Panel::login`] binds to the panel's ID type, which [`Panel::id`] otherwise carries over.
const LOGIN_PAGE: &str = "its login page";
/// The URL of the panel `P`'s own path, from its home route, which names its domain.
fn root<U: Authenticatable + Serialize, P: PanelId>() -> laravel::Result<String> {
    laravel::url::route(crate::http::handlers::dashboard::show::<U, P>, ())
}
/// A panel access rule that lets in every logged-in user, for development only.
///
/// Every account that can log in reaches the panel, including one that anybody can register.
/// Before you deploy, pass a policy method that decides who may use the panel instead, such as
/// `AdminPolicy::view_panel` checking an `is_admin` column.
pub fn any_user<U>(_user: &U) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Serialize)]
    struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[derive(Clone, Serialize)]
    struct Reader;

    impl Authenticatable for Reader {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    struct Write;

    impl PanelId for Write {
        const ID: &'static str = "write";
    }

    fn admin() -> Panel<User> {
        Panel::new(any_user::<User>)
    }

    fn write() -> Panel<User, Write> {
        Panel::new(any_user::<User>).id::<Write>().path("/write")
    }

    #[test]
    fn two_panels_of_one_user_type_mount_at_their_own_paths() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        panels.mount(write().erased()).unwrap();
        assert!(panels.find::<User>(Some(std::any::type_name::<Write>())).is_some());
        assert_eq!(panels.find::<User>(None).unwrap().id.id, "admin");
    }

    #[test]
    fn two_panels_on_two_hosts_at_one_path_have_names_and_channels_of_their_own() {
        let staff = admin().domain("Admin.Example.com").path("/").erased();
        let readers = Panel::new(any_user::<Reader>)
            .domain("app.example.com")
            .path("/")
            .erased();
        let panels = Panels::default();
        panels.mount(Arc::clone(&staff)).unwrap();
        panels.mount(Arc::clone(&readers)).unwrap();
        assert_eq!(
            staff.name(),
            format!("{}@{}", std::any::type_name::<Admin>(), std::any::type_name::<User>())
        );
        assert_ne!(staff.name(), readers.name(), "two user types share the ID `admin`");
        assert_eq!(staff.channel_path(), "admin.example.com/");
        assert_ne!(staff.channel_path(), readers.channel_path());
    }

    #[test]
    fn a_second_panel_at_the_first_ones_path_fails_the_boot() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        let error = panels.mount(write().path("/admin/").erased()).unwrap_err();
        assert_eq!(
            error,
            "the panels `admin` and `write` are both at `/admin`: give each its own path or domain"
        );
    }

    #[test]
    fn panels_on_their_own_domains_share_a_path_but_not_a_domain() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        panels
            .mount(write().path("/admin").domain("write.example.com").erased())
            .unwrap();
        let readers = Panel::new(any_user::<Reader>).domain("Write.example.com");
        let error = panels.mount(readers.erased()).unwrap_err();
        assert_eq!(
            error,
            "the panels `write` and `admin` are both at `/admin` on `write.example.com`: give each its own path or \
             domain"
        );
    }

    #[test]
    fn two_panels_of_one_user_type_need_their_own_ids() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        let error = panels.mount(admin().path("/staff").erased()).unwrap_err();
        assert!(
            error.starts_with("two panels of the users `User` have the ID `admin`"),
            "{error}"
        );
    }

    #[test]
    fn a_domain_is_a_host() {
        let error = admin().domain("https://write.example.com").check().unwrap_err();
        assert!(
            error
                .to_string()
                .contains("its domain `https://write.example.com` isn't a host"),
            "{error}"
        );
    }

    #[test]
    fn the_id_carries_the_default_login_over() {
        let panel = write();
        assert!(panel.bound.is_empty());
        assert!(panel.login.is_some());
        assert!(panel.id.is::<Write>());
    }

    /// The sidebar groups of the panels' items.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Desk {
        Staff,
        Writers,
    }

    impl crate::HasLabel for Desk {
        fn label(&self) -> String {
            format!("{self:?}")
        }
    }

    /// The groups of the plugins whose `config` ran, in the order it did.
    #[derive(Clone, Default)]
    struct Configured(Vec<Desk>);

    /// A plugin of every panel, configured in code with the group that each panel files its items
    /// under.
    struct Grouped(Desk);

    impl<P: PanelId> crate::Plugin<User, P> for Grouped {
        const ID: &'static str = "grouped";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn config(&self, config: &mut laravel::config::Config, _env: &laravel::config::Env) {
            if config.get::<Configured>().is_none() {
                config.set(Configured::default());
            }
            config.section_mut::<Configured>().0.push(self.0);
        }

        fn register(&self, panel: Panel<User, P>, _config: &()) -> Panel<User, P> {
            panel.navigation_item(NavigationItem::new("Reports").url("/reports").group(self.0))
        }
    }

    /// A plugin that no panel adds.
    #[derive(Default)]
    struct Unused;

    impl crate::Plugin<User> for Unused {
        const ID: &'static str = "unused";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
        }
    }

    #[test]
    fn each_panel_reads_the_plugin_value_that_it_added() {
        let staff = admin().plugin_with(Grouped(Desk::Staff)).with_plugins(None);
        let writers = write().plugin_with(Grouped(Desk::Writers)).with_plugins(None);
        let panels = Panels::default();
        panels.mount(staff.erased()).unwrap();
        panels.mount(writers.erased()).unwrap();
        let group = |name: Option<&str>| panels.plugin::<Grouped>(name).map(|plugin| plugin.0);
        assert_eq!(group(Some(&writers.name())), Some(Desk::Writers));
        assert_eq!(group(Some(&staff.name())), Some(Desk::Staff));
        assert_eq!(
            group(None),
            Some(Desk::Staff),
            "outside a panel's request, the first panel's"
        );
        assert!(panels.plugin::<Unused>(None).is_none());
    }

    #[test]
    fn a_plugins_boot_reads_the_panel_as_its_plugins_made_it() {
        let panel = admin()
            .path("/staff")
            .domain("staff.example.com")
            .plugin_with(Grouped(Desk::Staff))
            .with_plugins(None);
        let any: &AnyPanel<User> = &panel;
        assert_eq!(any.id(), "admin");
        assert_eq!(any.path(), "/staff");
        assert_eq!(any.domain(), Some("staff.example.com"));
        assert_eq!(any.renderer(), None);
        assert_eq!(any.locale(), "en");
        assert!(any.locales().contains(&"en"));
        assert!(!any.has_tenancy());
        assert_eq!(any.tenant_model(), None);
        assert_eq!(any.resources().count(), 0);
        assert_eq!(any.plugin_ids().collect::<Vec<_>>(), ["grouped"]);
        assert!(any.has_plugin::<Grouped>());
        assert!(!any.has_plugin::<Unused>());
    }

    #[test]
    fn a_plugin_that_two_panels_add_installs_once_with_the_first_panels_value() {
        let staff = admin().plugin_with(Grouped(Desk::Staff));
        let writers = write().plugin_with(Grouped(Desk::Writers));
        let mut config = laravel::config::Config::default();
        let env = laravel::config::Env::from_process();
        crate::plugin::PluginInstalls::config(&staff, &mut config, &env);
        crate::plugin::PluginInstalls::config(&writers, &mut config, &env);
        assert_eq!(config.section::<Configured>().0, [Desk::Staff]);
    }
}
