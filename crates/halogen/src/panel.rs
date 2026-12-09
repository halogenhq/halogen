use std::any::{Any, TypeId};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt::Display;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, PoisonError, RwLock, Weak};
use std::time::Duration;

use laravel::auth::{Ability, Authenticatable, MustVerifyEmail};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoMiddleware, MiddlewareGroup, Request};
use laravel::mail::Address;
use laravel::rate_limit::Limit;
use laravel::routing::Router;
use laravel::time::{Span, SpanTotal, Unit};
use serde::Serialize;

use crate::ModelColumn;
use crate::action::PageActions;
use crate::activity_log::{ActivityLog, ActivityLogStore};
use crate::ai::oauth::OAuthStore;
use crate::ai::oauth::enterprise::EnterpriseIdentityStore;
use crate::ai::{AccessTokenStore, AccessTokens, Mcp, OAuth};
use crate::auth::confirmation;
use crate::auth::email_change::EmailChangeRoutes;
use crate::auth::impersonation::ImpersonationRoutes;
use crate::auth::social::{Provider, SocialLogin};
use crate::auth::{
    AuthRoutes, AuthSlugs, HasEmailChangeVerification, HasImpersonation, HasSocialLogin, Login,
    MultiFactorAuthentication, PanelLogin, PanelRequestPasswordReset, PanelResetPassword, Registration,
    RequestPasswordReset, ResetPassword,
};
use crate::boot::{BootChecks, short_name};
use crate::branding::{Branding, Colors, HostTheme};
use crate::cluster::{ClusterInfo, RegisteredCluster};
use crate::collaboration::CollaborationDraftStore;
use crate::collaboration::drafts::Drafts;
use crate::console::doctor::is_any_user;
use crate::console::{PanelDoctor, PanelFiles};
use crate::csp::{ContentSecurityPolicy, Directive, SendContentSecurityPolicy};
#[cfg(feature = "custom-components")]
use crate::custom::{CustomPage, RegisteredPage};
use crate::dashboard::{AnyDashboard, Dashboard, RegisteredDashboard};
use crate::database_notifications::DatabaseNotificationStore;
use crate::database_notifications::store::{self, UserNotifications};
use crate::discussions::notifications::PanelDiscussions;
use crate::errors::ErrorNotifications;
use crate::form::{FormDefaults, item_form_fields};
use crate::http::handlers::passwords::CurrentPasswordCheck;
use crate::http::handlers::verification::Verification;
use crate::http::handlers::{
    auth as login, email_changes, impersonations, password_resets, registrations, social_logins,
};
use crate::i18n::{self, Translator};
use crate::navigation::{BoxNavigationBuilder, MenuItem, NavigationGroup, NavigationItem, Shell};
use crate::page::{AnyPage, Page, PageOptions, PanelPage, Registered};
use crate::panel_id::{Admin, PanelId, PanelKey};
use crate::plugin::{AnyPlugin, AssetModule, Plugin, Source, Stylesheet};
use crate::render_hook::RegisteredHook;
use crate::renderer::{PanelRenderer, Renderer};
use crate::resource::{BoxAbility, BoxFuture, Resource};
use crate::resource_url::RedirectPage;
use crate::saved_views::SavedViewStore;
use crate::saved_views::store::{self as saved_view_store, UserSavedViews};
use crate::schema::{
    self, DatabaseNotificationsPosition, Density, Icon, IconAlias, Key, KeyBinding, NotificationsPosition,
    SubNavigationPosition, Width,
};
use crate::tenancy::{self, HasTenants, SlugAttribute, Tenancy, Tenant, TenantPage};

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
    /// What runs once the application boots, which [`boot_using`](Self::boot_using) adds.
    pub(crate) boot_using: Vec<BoxBoot<U, P>>,
}

/// A panel whatever its ID type: what its handlers, pages, actions and jobs read of it, which
/// [`Panel`] dereferences to, and which [`current`] finds for the code that doesn't know the panel's
/// type.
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
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
    /// The slug of each resource, by the resource's type, which a navigation item names it by.
    pub(crate) resource_slugs: BTreeMap<TypeId, String>,
    pub(crate) pages: Vec<Arc<dyn AnyPage<U>>>,
    /// The home dashboard, at the panel's own path, which [`dashboard`](Panel::dashboard) adds.
    pub(crate) dashboard: Option<Arc<dyn AnyDashboard<U>>>,
    /// Where the panel's own path and its logo lead without a home dashboard, which
    /// [`home_url`](Panel::home_url) and [`home_url_using`](Panel::home_url_using) set.
    pub(crate) home_url: Option<HomeUrl<U>>,
    pub(crate) asset_modules: Vec<AssetModule>,
    pub(crate) render_hooks: Vec<RegisteredHook<U>>,
    /// The stylesheets that the page links after Halogen's own, which [`stylesheet`](Panel::stylesheet)
    /// adds.
    pub(crate) stylesheets: Vec<Stylesheet>,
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
    /// [`navigation_using`](Panel::navigation_using) sets.
    pub(crate) navigation_using: Option<BoxNavigationBuilder<U>>,
    /// The user menu's items, in the groups that `user_menu_items` adds.
    pub(crate) user_menu_groups: Vec<Vec<MenuItem<U>>>,
    pub(crate) user_name: Option<BoxUserName<U>>,
    pub(crate) user_avatar: Option<BoxUserAvatar<U>>,
    pub(crate) unsaved_changes_alerts: bool,
    /// How much room the controls, rows and sections take, which [`density`](Panel::density) sets.
    pub(crate) density: Density,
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
    pub(crate) global_search: Option<GlobalSearchOptions>,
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
    pub(crate) oauth: Option<OAuth<U>>,
    pub(crate) middleware: MiddlewareGroup,
    pub(crate) auth_middleware: MiddlewareGroup,
    pub(crate) content_security_policy: Arc<ContentSecurityPolicy>,
    pub(crate) locale: Cow<'static, str>,
    pub(crate) locale_resolver: Option<BoxLocaleResolver<U>>,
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
    /// The panel's tenants, which [`tenant`](Panel::tenant) names, and their routes and menu.
    pub(crate) tenancy: Tenancy<U>,
}

/// How the command palette searches the panel's records, which the panel's `global_search_*`
/// methods set.
#[derive(Debug, Clone)]
pub(crate) struct GlobalSearchOptions {
    pub(crate) debounce: Duration,
    pub(crate) key_bindings: Vec<KeyBinding>,
}

impl Default for GlobalSearchOptions {
    fn default() -> Self {
        Self {
            debounce: GLOBAL_SEARCH_DEBOUNCE,
            key_bindings: vec![KeyBinding::primary(Key::K)],
        }
    }
}

/// The page that [`Panel::profile`] made the user's profile, with its item in the user menu.
#[derive(Clone, Copy)]
pub(crate) struct Profile {
    pub(crate) page: TypeId,
    pub(crate) label: &'static str,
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
pub(crate) type BoxBoot<U, P> = Arc<dyn for<'a> Fn(&'a Panel<U, P>) -> BoxFuture<'a, ()> + Send + Sync>;

/// Where the panel's own path and its logo lead without a home dashboard.
pub(crate) enum HomeUrl<U> {
    /// A URL that every user shares.
    Url(Cow<'static, str>),
    /// The URL for the user, under the request's tenant.
    Using(crate::navigation::BoxUrl<U>),
}

impl<U> Clone for HomeUrl<U> {
    fn clone(&self) -> Self {
        match self {
            Self::Url(url) => Self::Url(url.clone()),
            Self::Using(url) => Self::Using(Arc::clone(url)),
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
            resources: Vec::new(),
            resource_slugs: BTreeMap::new(),
            pages: Vec::new(),
            dashboard: None,
            home_url: None,
            asset_modules: Vec::new(),
            render_hooks: Vec::new(),
            stylesheets: Vec::new(),
            broadcasting: false,
            routes: Vec::new(),
            authenticated_routes: Vec::new(),
            icons: BTreeMap::new(),
            navigation_groups: Vec::new(),
            navigation_items: Vec::new(),
            navigation_using: None,
            user_menu_groups: Vec::new(),
            user_name: None,
            user_avatar: None,
            unsaved_changes_alerts: false,
            density: Density::Comfortable,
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
            middleware: MiddlewareGroup::new(),
            auth_middleware: MiddlewareGroup::new(),
            content_security_policy: Arc::default(),
            locale: Cow::Borrowed(i18n::FALLBACK),
            locale_resolver: None,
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
            tenancy: Tenancy::default(),
        };
        Self {
            any: Arc::new(any),
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            boot_using: Vec::new(),
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Names the panel by the ID type `W`, as Filament's `id('write')`: the container holds it as
    /// `Panel<U, W>`, which its handlers inject, its routes are its own instantiations, and
    /// `url_in::<W>` links into it. Call it right after [`Panel::new`]: the panel fails to boot when
    /// it already registered pages, login pages, plugins or boot callbacks, which are bound to the
    /// ID they were added under.
    ///
    /// ```ignore
    /// pub struct Write;
    ///
    /// impl halogen::PanelId for Write {
    ///     const ID: &'static str = "write";
    /// }
    ///
    /// Panel::new(PortalPolicy::view_portal).id::<Write>().path("/write")
    /// ```
    pub fn id<W: PanelId>(self) -> Panel<U, W> {
        let Self {
            mut any,
            plugins,
            boot_using,
            ..
        } = self;
        let panel = Arc::make_mut(&mut any);
        let mut bound = std::mem::take(&mut panel.bound);
        if !plugins.is_empty() {
            bound.push("its plugins".to_owned());
        }
        if !boot_using.is_empty() {
            bound.push("its `boot_using` callbacks".to_owned());
        }
        if !bound.is_empty() {
            panel.checks.problem(format!(
                "`.id::<{}>()` comes right after `Panel::new`, but {} came before it, bound to the panel `{}`: \
                 call `.id` first",
                short_name::<W>(),
                bound.join(", "),
                panel.id.id,
            ));
        }
        panel.id = PanelKey::of::<W>();
        panel.root = root::<U, W>;
        if panel.login.is_some() && !bound.iter().any(|what| what == LOGIN_PAGE) {
            panel.login = Some(login::routes::<PanelLogin<U>, W>);
        }
        Panel {
            any,
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            boot_using: Vec::new(),
        }
    }

    /// The panel, its type erased, as the code that outlives the request keeps it.
    pub(crate) fn erased(&self) -> Arc<AnyPanel<U>> {
        Arc::clone(&self.any)
    }

    /// Records that the builder bound `what` to the panel's ID type, which [`id`](Self::id) can't
    /// carry over to another.
    fn bind(&mut self, what: impl Into<String>) {
        self.bound.push(what.into());
    }

    /// The URL path the panel serves under, `/admin` unless set.
    pub fn path(mut self, path: impl Into<Cow<'static, str>>) -> Self {
        self.path = path.into();
        self
    }

    /// Mounts the panel on the host `domain` alone, such as `write.example.com`, at its
    /// [`path`](Self::path), as laravel-rust's domain routing does: its routes answer requests for
    /// that host, and its URLs name it. A domain other than `APP_URL`'s and its subdomains is one of
    /// the application's trusted hosts. The application fails to boot when two panels share a domain
    /// and a path.
    pub fn domain(mut self, domain: impl Into<Cow<'static, str>>) -> Self {
        let domain = domain.into();
        if domain.is_empty() || domain.contains('/') {
            self.checks.problem(format!(
                "its domain `{domain}` isn't a host, such as `write.example.com`"
            ));
        }
        self.domain = Some(domain);
        self
    }

    /// Draws the panel's pages with the renderer `R`, the type that a renderer crate exports (see
    /// [`Renderer`]). The panel serves `R`'s bundle at `/vendor/halogen-{id}/`, links its script and
    /// stylesheets from every page, and resolves the shared imports of its asset modules to the
    /// bundle's entries.
    ///
    /// The panel fails to boot without a renderer, when `R` was built for another
    /// [`schema::VERSION`](crate::schema::VERSION), and when its bundle lacks a file of the contract (`app.js`, `app.css`,
    /// `fonts.css` and Vite's `manifest.json`) or the entry of a shared module.
    pub fn renderer<R: Renderer>(mut self) -> Self {
        self.renderer = Some(PanelRenderer::of::<R>());
        self
    }

    /// Names the panel in the sidebar and the page titles. It defaults to the application's name,
    /// `APP_NAME`, as the panel reads it from the configuration when it registers.
    pub fn brand_name(mut self, brand_name: impl Into<Cow<'static, str>>) -> Self {
        self.brand_name = Some(brand_name.into());
        self
    }

    /// Shows the logo at `url`, such as `/images/logo.svg`, instead of the brand name in the sidebar and
    /// on the login page. The brand name stays its text alternative and the page titles' suffix.
    pub fn brand_logo(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.logo = Some(url.into());
        self
    }

    /// Shows the logo at `url` in dark mode instead of the [`brand_logo`](Self::brand_logo).
    pub fn dark_mode_brand_logo(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.dark_mode_logo = Some(url.into());
        self
    }

    /// The logo's height, a CSS length such as `2rem`. It defaults to `1.5rem`.
    pub fn brand_logo_height(mut self, height: impl Into<Cow<'static, str>>) -> Self {
        self.branding.logo_height = Some(height.into());
        self
    }

    /// The icon that browsers show in the panel's tabs, at `url`, such as `/favicon.svg`.
    pub fn favicon(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.branding.favicon = Some(url.into());
        self
    }

    /// Replaces some of the theme's colors, such as the primary color, each derived from one brand
    /// color into its light and dark shades.
    pub fn colors(mut self, colors: Colors) -> Self {
        self.branding.colors = colors;
        self
    }

    /// Replaces the renderer's stylesheet with the host's theme, the stylesheet at `url` that
    /// `make:halogen-theme`'s entry compiles into the public directory, such as
    /// `/build/halogen/theme.css`, as Filament's `viteTheme`. The entry imports the renderer's
    /// stylesheet ([`Renderer::STYLESHEET`]), with its tokens and the sources of its components, and
    /// adds the host's components as sources, so that Tailwind compiles the panel's utilities and the
    /// host's in one pass and in its own order, against the same tokens. It may override any of the
    /// tokens under `:root` and `.dark`, such as `--radius`. The renderer's fonts load from a
    /// stylesheet of their own beside it, and the [`colors`](Self::colors) and the [`font`](Self::font)s
    /// apply after it.
    ///
    /// The page loads the file at its content hash, which joins the panel's Inertia version, as an
    /// [`asset_module`](Self::asset_module)'s does. The panel fails to boot when `url` isn't a path of
    /// the public directory, or its file isn't there. Rebuild the theme whenever Halogen is updated, so
    /// that it holds the classes of Halogen's components.
    pub fn theme(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        let theme = HostTheme::new(url.into());
        if let Some(problem) = theme.problem() {
            self.checks.problem(problem);
        }
        self.branding.host_theme = Some(theme);
        self
    }

    /// Replaces the icons that the panel shows of its own, by the place they show in, with lucide's
    /// or with icons that an [`asset_module`](Self::asset_module) registers, as Filament's
    /// `FilamentIcon::register`:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).icons([
    ///     (IconAlias::DashboardNavigationItem, Icon::custom("forge-anvil")),
    ///     (IconAlias::TablesSearchField, Icon::TextSearch),
    /// ])
    /// ```
    pub fn icons(mut self, icons: impl IntoIterator<Item = (IconAlias, Icon)>) -> Self {
        self.icons.extend(icons);
        self
    }

    /// Sends guests to the application's own login page, marked `#[laravel::auth::page(login)]`,
    /// instead of the panel's.
    pub fn without_login(mut self) -> Self {
        self.login = None;
        self
    }

    /// Makes `P` the panel's login page, whose form and checks the host sets (see [`Login`]), such as
    /// a notice above the fields or a captcha.
    pub fn login<P: Login<User = U>>(mut self) -> Self {
        self.login = Some(login::routes::<P, I>);
        self.bind(LOGIN_PAGE);
        self
    }

    /// The login page's path segment, `login` unless set, as in `login_route_slug("sign-in")` for
    /// `{panel}/sign-in`.
    pub fn login_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.auth_slugs.login = self.auth_slug(slug.into());
        self
    }

    /// Lets users who forgot their password reset it, from a "Forgot password?" link on the login
    /// page: `{panel}/forgot-password` emails a link to `{panel}/reset-password/{token}` to the user
    /// who logs in as the address given, when the panel's access rule lets them in. Every request
    /// gets the same answer, so the page doesn't tell who has an account, and a failure to queue the
    /// email is reported rather than answered.
    ///
    /// The email is laravel-rust's `ResetPasswordEmail`, which the queue sends, so a worker must run,
    /// and the user type must convert into a mail [`Address`]. A link works once, for 60 minutes, and
    /// a reset logs the user out of their other sessions.
    pub fn password_reset(self) -> Self
    where
        for<'a> &'a U: Into<Address>,
    {
        self.password_reset_pages::<PanelRequestPasswordReset<U>, PanelResetPassword<U>>()
    }

    /// The [`password_reset`](Self::password_reset) with the host's own pages: `Q` asks for the link
    /// and `R` sets the new password (see [`RequestPasswordReset`] and [`ResetPassword`]).
    pub fn password_reset_pages<Q, R>(mut self) -> Self
    where
        Q: RequestPasswordReset<User = U>,
        R: ResetPassword<User = U>,
        for<'a> &'a U: Into<Address>,
    {
        self.password_reset = Some(password_resets::routes::<Q, R, I>);
        self.bind("its password reset");
        self
    }

    /// The path segment of the page that asks for a reset link, `forgot-password` unless set.
    pub fn request_password_reset_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.auth_slugs.request_password_reset = self.auth_slug(slug.into());
        self
    }

    /// The path segment of the page that sets a new password, `reset-password` unless set: the link
    /// opens `{panel}/{slug}/{token}`.
    pub fn reset_password_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.auth_slugs.reset_password = self.auth_slug(slug.into());
        self
    }

    /// Lets guests sign up at `{panel}/register` through the page `P` (see [`Registration`]), whose
    /// `register` creates the user, as Filament's `registration()`, with a "Sign up" link on the
    /// login page. The sign-up logs the new user in; with
    /// [`email_verification`](Self::email_verification), it sends them a link and keeps them on the
    /// prompt, so they open the panel only once their address is verified. Two sign-ups a minute from
    /// one address, and two for one login, are allowed, and each dispatches
    /// [`Registered`](crate::events::Registered).
    pub fn registration<P: Registration<User = U>>(mut self) -> Self {
        self.registration = Some(registrations::routes::<P, I>);
        self.bind("its registration");
        self
    }

    /// The path segment of the sign-up page, `register` unless set.
    pub fn registration_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.auth_slugs.registration = self.auth_slug(slug.into());
        self
    }

    /// Changes a user's email address only once the new one is verified, as Filament's
    /// `emailChangeVerification()`: the profile's `submit` calls
    /// [`request_email_change`](crate::auth::request_email_change) instead of writing the address,
    /// which mails the new address a link that works for an hour, and the old one a notice with a link
    /// that reverts the change for a day, even without a login. The user type implements
    /// [`HasEmailChangeVerification`] and converts into a mail [`Address`]. Each link dispatches its
    /// security event, [`EmailChanged`](crate::events::EmailChanged) or
    /// [`EmailChangeReverted`](crate::events::EmailChangeReverted).
    pub fn email_change_verification(mut self) -> Self
    where
        U: HasEmailChangeVerification,
        for<'a> &'a U: Into<Address>,
    {
        self.email_change = Some(EmailChangeRoutes {
            verify: email_changes::verify_routes::<U, I>,
            revert: email_changes::revert_routes::<U, I>,
            links: crate::auth::email_change::links::<U, I>,
        });
        self.bind("its email change verification");
        self
    }

    /// Offers the login page's guests to log in through `providers` (see [`Provider`]), on
    /// `laravel::auth::social`, as Filament's social login plugin:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).social_login([Provider::github()])
    /// ```
    ///
    /// Each provider's button shows once its client ID and secret are configured, and leads to
    /// `{panel}/auth/{provider}/redirect`; the provider sends the user back to
    /// `{panel}/auth/{provider}/callback`, which its `*_REDIRECT_URI` names. The user type's
    /// [`HasSocialLogin`] links the provider's profile to a user, then the panel's access rule and the
    /// user's second factor follow, as after a password, throttled as the login is.
    ///
    /// The panel fails to boot without providers, with two of one name, and without its login page.
    pub fn social_login(mut self, providers: impl IntoIterator<Item = Provider>) -> Self
    where
        U: HasSocialLogin,
    {
        let providers: Arc<[Provider]> = providers.into_iter().collect();
        if providers.is_empty() {
            self.checks.problem(
                "its social login has no providers: pass at least one, such as `Provider::github()`".to_owned(),
            );
        }
        for (index, provider) in providers.iter().enumerate() {
            if providers[..index].iter().any(|other| other.name() == provider.name()) {
                self.checks.problem(format!(
                    "its social login offers the provider `{}` twice: list each provider once",
                    provider.name()
                ));
            }
        }
        self.social_login = Some(SocialLogin {
            providers,
            routes: social_logins::routes::<U, I>,
        });
        self.bind("its social login");
        self
    }

    /// Lets the users whom [`HasImpersonation::can_impersonate`] allows act as others through
    /// [`ImpersonateAction`](crate::action::ImpersonateAction), on a resource of the panel's users:
    /// the session keeps the impersonator's key, every page shows a banner with "Stop impersonating",
    /// and starting and stopping dispatch [`ImpersonationStarted`](crate::events::ImpersonationStarted)
    /// and [`ImpersonationStopped`](crate::events::ImpersonationStopped).
    pub fn impersonation(mut self) -> Self
    where
        U: HasImpersonation,
    {
        self.impersonation = Some(ImpersonationRoutes {
            start: impersonations::start_routes::<U, I>,
            stop: impersonations::stop_routes::<U, I>,
            link: crate::action::impersonate::link::<U, I>,
        });
        self.bind("its impersonation");
        self
    }

    /// Lets guests, visitors who haven't logged in, open the lists and the View pages of the
    /// resources whose policy lets a guest in: a `view_any` that takes `Option<&User>` for the list,
    /// and with `view = true`, a `view` that takes `Option<&User>` for the View page, as Laravel's
    /// policies let guests in with `?User`. A policy method that takes `&User` denies a guest without
    /// running, so the panel's other resources and pages stay for its users.
    ///
    /// A guest sees what a policy method or a `visible_to` that takes `Option<&User>` allows them,
    /// the records of a resource's `query` or `#[filter]`, `#[search]`, `#[tab]` or `#[ternary]`
    /// method that takes `Option<&User>` too, and none through one that takes `&User`. A guest's
    /// sidebar lists the resources they may list and the links whose `visible` allows them. Their
    /// list offers no action, selection, saved view, widget or relationship filter's records, and
    /// their View page shows the resource's infolist, which a resource needs for guests to view a
    /// record. A store-backed resource reads its store for a user, so it shows a guest nothing.
    /// Every other page, the dashboard included, sends a guest to the login page.
    pub fn guest_access(mut self) -> Self {
        self.guest_access = true;
        self
    }

    /// How long a user's confirmation that it's them lasts, which the actions that
    /// [require it](crate::ActionDefinition::requires_password_confirmation) ask for: three hours unless
    /// set, as Laravel's `auth.password_timeout`, as in `.password_confirmation(15.minutes())`.
    ///
    /// The confirm page, `{panel}/confirm-password`, asks for the user's password, or for a code or a
    /// passkey of their second factor when they turned one on, and keeps when they answered in the
    /// session, for that user alone. It allows 5 wrong answers a minute for a user from an address and
    /// the [`login_rate_limit`](Self::login_rate_limit) for the address, and dispatches
    /// [`PasswordConfirmed`](crate::events::PasswordConfirmed) or
    /// [`PasswordConfirmationFailed`](crate::events::PasswordConfirmationFailed).
    ///
    /// # Panics
    ///
    /// When `timeout` isn't positive, or counts months or years, whose length varies, so that the
    /// panel fails to build.
    #[track_caller]
    pub fn password_confirmation(mut self, timeout: Span) -> Self {
        let seconds = timeout
            .total(SpanTotal::from(Unit::Second).days_are_24_hours())
            .unwrap_or_else(|error| {
                panic!("the password confirmation's timeout `{timeout}` has no fixed length: {error}")
            });
        assert!(
            seconds >= 1.0,
            "the password confirmation's timeout `{timeout}` isn't positive"
        );
        self.password_confirmation_timeout = seconds as i64;
        self
    }

    /// Leaves out the button that shows a typed password, which the password inputs of the panel's
    /// own forms have: the login, the new password of a reset and the profile's password update.
    pub fn without_revealable_passwords(mut self) -> Self {
        self.revealable_passwords = false;
        self
    }

    /// `slug` as a login page's path segment, which the panel fails to boot without: one segment of
    /// letters, digits, `-` and `_`.
    fn auth_slug(&mut self, slug: Cow<'static, str>) -> Cow<'static, str> {
        let is_segment = !slug.is_empty() && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !is_segment {
            self.checks.problem(format!(
                "the login page's slug `{slug}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        slug
    }

    /// Keeps users who haven't verified their email address on `{panel}/verify-email`, which offers
    /// to send them a new link, until they have. A request that expects JSON gets a `403` instead.
    ///
    /// The link is laravel-rust's `VerificationEmail`, which opens the application's page marked
    /// `#[laravel::auth::page(verify_email)]`. That page's `Redirect::intended` brings the user back
    /// to the panel page they asked for. The user type derives `MustVerifyEmail` and converts into a
    /// mail [`Address`].
    pub fn email_verification(mut self) -> Self
    where
        U: MustVerifyEmail,
        for<'a> &'a U: Into<Address>,
    {
        self.verification = Some(Verification::new::<I>());
        self.bind("its email verification");
        self
    }

    /// Asks for a second factor after the password, from the providers that the user turned on, such as
    /// codes from an authenticator app, codes by email or a passkey:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .profile::<EditProfile>()
    ///     .multi_factor_authentication(
    ///         MultiFactorAuthentication::new()
    ///             .app(AppAuthentication::new().recoverable())
    ///             .email(EmailAuthentication::new())
    ///             .required_for(AdminPolicy::requires_multi_factor_authentication),
    ///     )
    /// ```
    ///
    /// The password step then logs nobody in who has a provider on: it leads to
    /// `{panel}/multi-factor-authentication/challenge`, which logs the user in once a provider accepts
    /// its answer, at most 5 attempts a minute per user. Every logged-in route asks for the challenge
    /// too, of a session that logged in anywhere else in the application, and a user whom
    /// [`required_for`](MultiFactorAuthentication::required_for) covers and who has no provider on
    /// sees `{panel}/multi-factor-authentication/set-up` until they turn one on. Users turn providers
    /// on and off on their [`profile`](Self::profile), which the panel fails to boot without.
    pub fn multi_factor_authentication(mut self, multi_factor_authentication: MultiFactorAuthentication<U>) -> Self {
        for id in multi_factor_authentication.duplicate_ids() {
            self.checks.problem(format!(
                "its multi-factor authentication has two providers with the ID `{id}`, which the challenge can't \
                 tell apart: give each its own"
            ));
        }
        self.multi_factor_authentication = Some(Arc::new(multi_factor_authentication));
        self
    }

    /// Keeps the panel's pages unencrypted in the browser's history. By default they are encrypted,
    /// so that the records a page showed can't be restored from the history after logging out. The
    /// browser encrypts only in a secure context, over HTTPS or on `localhost`, so turn encryption
    /// off for a panel served over plain HTTP.
    pub fn without_history_encryption(mut self) -> Self {
        self.encrypt_history = false;
        self
    }

    /// Wraps each write in a database transaction on the model's connection: the policy check,
    /// the validation, the resource's `before_*` and `after_*` hooks, and the write with the
    /// model's hooks, so that an error in any of them, such as a failing `after_save`, rolls the
    /// write back. A resource overrides it with `#[halogen::resource(.., database_transactions = false)]`.
    ///
    /// A model event's listeners still run after the commit, unless marked `#[listener(at_dispatch)]`.
    ///
    /// An update that carries the edit page's version runs in a transaction either way, since the
    /// version check locks the row until the write ends.
    pub fn database_transactions(mut self) -> Self {
        self.database_transactions = true;
        self
    }

    /// Where every resource's create page goes once it creates a record: its edit page unless set,
    /// as in `resource_create_page_redirect(RedirectPage::Index)`. A page that the user may not open
    /// falls back to the edit page, then the View page, then the list. A resource's own
    /// `create_page_redirect` hook overrides it, and "Create & create another" returns to the create
    /// page.
    pub fn resource_create_page_redirect(mut self, page: RedirectPage) -> Self {
        self.create_page_redirect = page;
        self
    }

    /// Where every resource's edit page goes once it saves, as
    /// [`resource_create_page_redirect`](Self::resource_create_page_redirect) sets the create page's.
    /// A resource's own `edit_page_redirect` hook overrides it.
    pub fn resource_edit_page_redirect(mut self, page: RedirectPage) -> Self {
        self.edit_page_redirect = page;
        self
    }

    /// Shows the panel in `locale`, a BCP 47 tag such as `vi` or `pt-BR`. It defaults to `en`, the
    /// locale of the messages that Halogen ships; another needs its messages from
    /// [`translations`](Self::translations), or the panel fails to boot. `<html lang dir>` follows the
    /// locale, and the catalog's `layout.direction` message sets the direction, `ltr` or `rtl`.
    pub fn locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Picks each request's locale, such as from the user's settings or the `Accept-Language`
    /// header. A request whose locale is `None`, or has no messages, gets the panel's
    /// [`locale`](Self::locale). A tag without messages of its own takes its language's, as `vi-VN`
    /// takes `vi`'s.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .translations("vi", include_str!("../../resources/lang/halogen/vi.json"))
    ///     .locale_using(|_request, user: Option<&User>| user.map(|user| user.locale.clone()))
    /// ```
    pub fn locale_using<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&Request, Option<&U>) -> Option<String> + Send + Sync + 'static,
    {
        self.locale_resolver = Some(Arc::new(resolve));
        self
    }

    /// Adds `locale`'s messages, or rewords some of Halogen's: a JSON object from the keys of
    /// Halogen's `en` catalog to messages, such as `{ "resources.created": "Đã tạo." }`. A key
    /// that the object leaves out keeps its `en` message. Pass `en` to reword the English messages.
    ///
    /// The panel fails to boot when `locale` isn't a language tag, or `json` isn't an object of
    /// strings, or names a key that Halogen has no message for, as a misspelt key does.
    pub fn translations(mut self, locale: &str, json: &str) -> Self {
        if let Err(problem) = Arc::make_mut(&mut self.translator).add(locale, json) {
            self.checks.problem(problem);
        }
        self
    }

    /// Registers the application's catalog `C`, whose keys the builders take as labels, as
    /// `.label(Forge::StartsAt)`, and which `#[derive(halogen::i18n::Catalog)]` implements.
    ///
    /// The panel fails to boot when a locale of the panel, `en` or one that
    /// [`translations`](Self::translations) adds, has no messages in the catalog or lacks the message
    /// of one of its keys, and when the catalog's messages name a key that it doesn't declare.
    pub fn catalog<C: i18n::Catalog>(mut self) -> Self {
        if !self.catalogs.iter().any(|(catalog, _)| *catalog == TypeId::of::<C>()) {
            self.catalogs.push((TypeId::of::<C>(), i18n::catalog_problems::<C>));
        }
        self
    }

    /// Shows and reads dates in the IANA time zone `zone`, such as `Asia/Ho_Chi_Minh`, whatever the
    /// browser's: the date and time columns and entries, the date and time pickers that set no zone
    /// of their own, the days of the date filters and the timestamps of the exports. It defaults to
    /// UTC, the zone of laravel-rust's clock. A host's code reads the request's zone with
    /// [`halogen::i18n::timezone()`](crate::i18n::timezone).
    ///
    /// The panel fails to boot when `zone` isn't a zone of the IANA database.
    pub fn timezone(mut self, zone: impl Into<Cow<'static, str>>) -> Self {
        let zone = zone.into();
        if let Some(problem) = i18n::zone_problem(&zone) {
            self.checks.problem(format!("the panel's time zone: {problem}"));
        }
        self.timezone = zone;
        self
    }

    /// Picks the time zone of each logged-in user, such as from their settings. A user whose zone is
    /// `None`, or isn't a zone of the IANA database, and a guest get the panel's
    /// [`timezone`](Self::timezone).
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .timezone("Asia/Ho_Chi_Minh")
    ///     .timezone_using(|user: &User| user.timezone.clone())
    /// ```
    pub fn timezone_using<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.timezone_resolver = Some(Arc::new(resolve));
        self
    }

    /// Writes numbers, amounts of money and dates in the BCP 47 locale `locale`, such as `vi-VN`,
    /// apart from the locale of the panel's messages, as for a panel in English whose staff read
    /// Vietnamese numbers. Without it, a request writes them in its own locale, so that a `vi`
    /// request shows a fee as "2.500.000 ₫" and an `en` one as "₫2,500,000". The renderer passes it
    /// to every `Intl.NumberFormat` and `Intl.DateTimeFormat`, the number inputs read typed numbers
    /// in it, and a column, an entry, a stat or a chart may pin its own with `locale(..)`. Dates keep
    /// the panel's [`timezone`](Self::timezone). A host's code reads the request's with
    /// [`halogen::i18n::formatting_locale()`](crate::i18n::formatting_locale).
    ///
    /// The panel fails to boot when `locale` isn't a BCP 47 language tag, such as `vi_VN`.
    pub fn formatting_locale(mut self, locale: impl Into<Cow<'static, str>>) -> Self {
        let locale = locale.into();
        if let Some(problem) = i18n::tag_problem(&locale) {
            self.checks.problem(format!("the panel's formatting locale: {problem}"));
        }
        self.formatting_locale = Some(locale);
        self
    }

    /// Picks each request's formatting locale, such as from the user's settings. A request whose
    /// locale is `None`, or isn't a BCP 47 language tag, gets the panel's
    /// [`formatting_locale`](Self::formatting_locale), or else the request's locale.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .formatting_locale_using(|_request, user: Option<&User>| user.and_then(|user| user.number_locale.clone()))
    /// ```
    pub fn formatting_locale_using<F>(mut self, resolve: F) -> Self
    where
        F: Fn(&Request, Option<&U>) -> Option<String> + Send + Sync + 'static,
    {
        self.formatting_locale_resolver = Some(Arc::new(resolve));
        self
    }

    /// Adds the resource `R`, which `#[halogen::resource]` declares, as the panel adds its pages,
    /// dashboard and plugins: `.resource::<PostResource>()`.
    ///
    /// The panel fails to boot, with a report of every problem, when one of the resource's labels is
    /// empty: its navigation label, or the label of a form field or entry, a column, a filter or an
    /// action. Assistive technology names a control by its label, so a control without one can't be
    /// told apart. And when a relationship select of an action's modal has none of the same column
    /// and title in the form, whose records it chooses among; when its slug is another resource's or
    /// a page's, or one of the panel's own paths, such as `login` or `verify-email`, whose routes
    /// would shadow it; and when building it found a problem, such as a form field it can't save.
    ///
    /// A resource that joins a [`Cluster`](crate::Cluster) brings the cluster along: its item in the
    /// navigation, its page at its path, which leads to its first member that the user may open, and
    /// its sub-navigation on its members' pages. The panel fails to boot when two clusters share a
    /// slug, and when a nested resource joins one.
    pub fn resource<R: Resource<U> + Default + 'static>(self) -> Self {
        self.configured_resource(R::default())
    }

    /// Adds `resource`, a resource built with a configuration value, as
    /// `.configured_resource(PostResource::with(Shelf::Archived))` adds the posts again, under the slug,
    /// labels and query scope that the configuration gives them, beside those that
    /// [`resource`](Self::resource) adds. Each registration has its own pages, navigation item and
    /// URLs, which the resource's `url_for(config, page)` links to.
    ///
    /// The panel fails to boot as with [`resource`](Self::resource), and when the configuration's
    /// slug is another registration's.
    pub fn configured_resource<R: Resource<U> + 'static>(mut self, resource: R) -> Self {
        self.checks.resource(short_name::<R>(), &resource);
        // The first registration of a type stands for it, as `NavigationItem::resource::<R>()` names it.
        self.resource_slugs
            .entry(TypeId::of::<R>())
            .or_insert_with(|| resource.slug().to_owned());
        if let Some(cluster) = resource.cluster() {
            self.join_cluster(cluster);
        }
        self.resources.push(Arc::new(resource));
        self
    }

    /// Adds the page of `cluster`, which a resource or a page joins, unless the panel has it.
    fn join_cluster(&mut self, cluster: ClusterInfo) {
        let known = self
            .pages
            .iter()
            .any(|page| page.as_cluster().is_some_and(|known| known.slug == cluster.slug));
        if !known {
            self.checks.cluster(&cluster);
            self.bind(format!("the cluster `{}`", cluster.slug));
            self.pages.push(Arc::new(RegisteredCluster::<U>::new::<I>(cluster)));
        }
    }

    /// Adds the schema page `P`, which `#[halogen::page]` declares, at its slug under the panel, with
    /// an item in the sidebar unless it opts out.
    ///
    /// The panel fails to boot when its title or the label of a field or entry of its form, or of a
    /// header action or its modal's fields, is empty, when its form can't be submitted (see
    /// [`Page`]), and when its slug is a resource's or another page's, or one of the panel's own
    /// paths, such as `login` or `verify-email`.
    pub fn page<P: Page<User = U>>(self) -> Self {
        self.page_with::<P>(|page| page)
    }

    /// Adds the schema page `P` as [`page`](Self::page) does, shown as `configure` sets for this
    /// panel: its slug, and its sidebar item's label, group, sort and badge (see [`PageOptions`]).
    /// One page type registers in several panels this way, each with its own slug and item, and its
    /// form, actions and access check the same in each; [`Page::url_in`] links to it in each panel.
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .page_with::<SettingsPage>(|page| page.slug("preferences").navigation_label("Preferences"))
    /// ```
    pub fn page_with<P: Page<User = U>>(mut self, configure: impl FnOnce(PageOptions<U>) -> PageOptions<U>) -> Self {
        let page = Registered::<P>::new::<I>(configure(PageOptions::new()));
        self.checks.page(&page);
        if let Some(cluster) = P::CLUSTER {
            self.join_cluster(cluster);
        }
        self.bind(format!("the page `{}`", short_name::<P>()));
        self.pages.push(Arc::new(page));
        self
    }

    /// Adds the schema page `P` as the user's profile, such as the one that
    /// `make:halogen-page EditProfile --profile` writes: at its slug under the panel, as
    /// [`page`](Self::page) adds it, but first in the user menu instead of in the sidebar, with its
    /// navigation label and icon, or [`Icon::CircleUser`]. Below its form, the page offers to change
    /// the user's password, which asks for the current one and logs the user out of their other
    /// sessions.
    ///
    /// With [`email_verification`](Self::email_verification), a save that leaves the user's email
    /// unverified, such as a new address, sends the address a link at once and leads to the prompt.
    ///
    /// The panel fails to boot as with [`page`](Self::page).
    pub fn profile<P: Page<User = U>>(mut self) -> Self {
        self = self.page::<P>();
        self.profile = Some(Profile {
            page: TypeId::of::<P>(),
            label: P::NAVIGATION_LABEL,
            icon: P::NAVIGATION_ICON.unwrap_or(Icon::CircleUser),
        });
        self
    }

    /// Adds the custom page `P`, which a page component of an [`asset_module`](Self::asset_module)
    /// renders, at its slug under the panel, with an item in the sidebar unless it opts out.
    ///
    /// The panel fails to boot when its title or component is empty, when its component is in
    /// Halogen's own `Halogen/` namespace, when the label of a header action or its modal's fields is
    /// empty, and when its slug is a resource's or another page's, or one of the panel's own paths,
    /// such as `login` or `verify-email`.
    #[cfg(feature = "custom-components")]
    pub fn custom_page<P: CustomPage<User = U>>(self) -> Self {
        self.custom_page_with::<P>(|page| page)
    }

    /// Adds the custom page `P` as [`custom_page`](Self::custom_page) does, shown as `configure`
    /// sets for this panel: its slug, and its sidebar item's label, group, sort and badge (see
    /// [`PageOptions`]). One page type registers in several panels this way, each with its own slug
    /// and item, its props, actions and access check the same in each;
    /// [`CustomPage::url_in`](crate::custom::CustomPage::url_in) links to it in each panel.
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .custom_page_with::<CalendarPage>(|page| page.navigation_label("Meetups").navigation_sort(1))
    /// ```
    #[cfg(feature = "custom-components")]
    pub fn custom_page_with<P: CustomPage<User = U>>(
        mut self,
        configure: impl FnOnce(PageOptions<U>) -> PageOptions<U>,
    ) -> Self {
        let page = RegisteredPage::<P>::new::<I>(configure(PageOptions::new()));
        self.checks.custom_page(&page);
        self.bind(format!("the page `{}`", short_name::<P>()));
        self.pages.push(Arc::new(page));
        self
    }

    /// Adds the dashboard `D`, its widgets, filters and header actions: at the panel's own path, its
    /// home page, when its slug is empty, or else at its slug under the panel, with an item in the
    /// sidebar unless it opts out. A panel has as many dashboards as it needs.
    ///
    /// The panel fails to boot when two dashboards are its home page, when a dashboard's slug is a
    /// resource's or a page's, or one of the panel's own paths, when a dashboard at a slug of its own
    /// has no title, when a widget of its is placed with `on`, which only a resource's widget is, when
    /// the label of a field of its filters or of a header action is empty, when its filters' form
    /// can't be validated, and when a relationship select among its filters relates to a model that
    /// the panel has no resource for (see [`Dashboard`]).
    ///
    /// # Panics
    ///
    /// When it lists a widget twice.
    pub fn dashboard<D: Dashboard<User = U>>(mut self) -> Self {
        let dashboard = Arc::new(RegisteredDashboard::<D>::new::<I>());
        self.checks.dashboard(&*dashboard);
        self.bind(format!("the dashboard `{}`", short_name::<D>()));
        if RegisteredDashboard::<D>::is_home() && self.dashboard.is_none() {
            self.dashboard = Some(Arc::clone(&dashboard) as Arc<dyn AnyDashboard<U>>);
        }
        self.pages.push(dashboard);
        self
    }

    /// Sends the user who opens the panel's own path to `url`, such as another site's address, and
    /// makes the panel's logo lead there, as Filament's `homeUrl`, for a panel without a home
    /// dashboard: the sidebar has no Dashboard item then. A page of the panel's own is a typed URL,
    /// which [`home_url_using`](Self::home_url_using) takes. The panel fails to boot when a dashboard
    /// is its home page.
    pub fn home_url(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.home_url = Some(HomeUrl::Url(url.into()));
        self
    }

    /// Sends the user who opens the panel's own path, or its tenant's home in a panel with
    /// [`tenant`](Self::tenant)s, to the URL that `url` gives for them, and makes the panel's logo lead
    /// there, as [`home_url`](Self::home_url) does. The URL is typed, such as a resource's list, and
    /// follows the request's tenant:
    ///
    /// ```ignore
    /// Panel::new(PortalPolicy::view_portal)
    ///     .id::<Write>()
    ///     .tenant::<Publication>()
    ///     .home_url_using(|_user: &User| DraftResource::url_in::<Write>(ResourcePage::Index))
    /// ```
    pub fn home_url_using<F>(mut self, url: F) -> Self
    where
        F: Fn(&U) -> laravel::Result<String> + Send + Sync + 'static,
    {
        self.home_url = Some(HomeUrl::Using(Arc::new(url)));
        self
    }

    /// Loads the host's ES module, such as `AssetModule::new::<R>("/build/halogen-extensions.js")` for the renderer `R`,
    /// before the first page of the panel's layout. The module registers the components of the host's
    /// [`custom`](crate::custom) fields, columns, entries and pages:
    ///
    /// ```js
    /// import { registerHalogenPage } from '@halogenhq/core/registry';
    ///
    /// registerHalogenPage('Reports', () => import('./reports'));
    /// ```
    ///
    /// The page's import map resolves Halogen's specifiers, `@halogenhq/core`,
    /// `@halogenhq/core/registry` and `@inertiajs/core`, and those of the panel's
    /// [`renderer`](Self::renderer) to the entries of its bundle, so the host builds the module with
    /// those left external, and its components share the panel's framework, Inertia router and
    /// registry.
    ///
    /// The module's file is in the application's `public` directory, whose content hash the page
    /// loads it with, as `?id=`, and which a deploy that changes it reloads the open pages for. A
    /// [`Plugin`] embeds its bundle with [`AssetModule::embedded`] instead, and lists what its module
    /// registers, which its boot checks:
    /// `AssetModule::embedded::<CustomElements>("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"])`.
    ///
    /// The panel fails to boot when the module's file isn't in the public directory or the bundle,
    /// and when the host's module is written for another renderer than the panel's. A plugin's module
    /// for another renderer is left out.
    pub fn asset_module(mut self, mut module: AssetModule) -> Self {
        self.checks.asset_module(&mut module);
        for problem in module.problems() {
            self.checks.problem(problem);
        }
        self.asset_modules.push(module);
        self
    }

    /// Links the stylesheet at `url` from every page, after Halogen's own stylesheet, so that its
    /// rules win over the panel's at equal specificity, as Filament's `Panel::assets` does with a
    /// `Css` asset: a path of the public directory, such as `/build/print.css`, which the page loads
    /// at its content hash, or a URL on another origin, such as a web font's, which the panel's
    /// [`content_security_policy`](Self::content_security_policy) must allow in `style-src`. A
    /// plugin's stylesheets come with its asset module ([`AssetModule::stylesheets`]).
    ///
    /// The panel fails to boot when the URL is neither, when the policy doesn't allow its origin,
    /// and when the public directory doesn't have the file.
    pub fn stylesheet(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.stylesheets.push(Stylesheet::new(url.into()));
        self
    }

    /// Mounts the routes that `register` adds under the panel's path and its middleware, the
    /// session, the locale, Inertia, the CSRF check and the Content Security Policy, for guests and
    /// users alike, as Filament's `Panel::routes`:
    ///
    /// ```ignore
    /// panel.routes(|route| {
    ///     route.get("/status", status);
    /// })
    /// ```
    ///
    /// A route answers ahead of the resources' `/{resource}`, so its fixed path wins over a slug.
    pub fn routes(mut self, register: impl Fn(&mut Router) + Send + Sync + 'static) -> Self {
        self.routes.push(Arc::new(register));
        self
    }

    /// Mounts the routes that `register` adds under the panel's path for its logged-in users alone:
    /// behind its middleware and its access rule, as its own pages are, with the host's
    /// [`auth_middleware`](Self::auth_middleware), as Filament's `Panel::authenticatedRoutes`. A
    /// guest is sent to the login page, and a user whom the panel denies gets a `403`.
    pub fn authenticated_routes(mut self, register: impl Fn(&mut Router) + Send + Sync + 'static) -> Self {
        self.authenticated_routes.push(Arc::new(register));
        self
    }

    /// Runs `boot` once the application boots, after the panel's boot check passed and its plugins
    /// booted, with the panel as its plugins made it, as Filament's `Panel::bootUsing`. An error stops
    /// the application's startup:
    ///
    /// ```ignore
    /// panel.boot_using(|panel| Box::pin(async move {
    ///     tracing::info!(path = %panel.path(), "The panel is up");
    ///     Ok(())
    /// }))
    /// ```
    pub fn boot_using<F>(mut self, boot: F) -> Self
    where
        F: for<'a> Fn(&'a Panel<U, I>) -> BoxFuture<'a, ()> + Send + Sync + 'static,
    {
        self.boot_using.push(Arc::new(boot));
        self
    }

    /// Broadcasts the panel's writes to the other browsers that show what they changed (D28): each
    /// of a resource's lists refreshes as its records change, behind a "N updated · Refresh" pill
    /// unless its table refreshes at once ([`Table::auto_refresh`](crate::table::Table::auto_refresh)),
    /// and the user's notifications sent with
    /// [`Notification::broadcast`](crate::Notification::broadcast) reach each panel they have open.
    ///
    /// The panel's listeners broadcast a [`RecordsChanged`](crate::broadcast::RecordsChanged) after
    /// each write commits, to everyone but the tab that wrote it, through the application's default
    /// broadcast connection, which is Reverb's in production. Each list reloads its records under
    /// its user's own query scope and policy, so the broadcast carries IDs alone. The panel authorizes
    /// its private channels at `POST {path}/broadcasting/auth`, behind its own middleware, and adds the
    /// Reverb server's origin to its Content Security Policy's `connect-src`. Without a Reverb
    /// connection, as with `BROADCAST_CONNECTION=log`, a list polls its records instead.
    pub fn broadcasting(mut self) -> Self {
        self.broadcasting = true;
        self
    }

    /// Adds the plugin `P`, as in `.plugin::<Redirects>()`, which registers its resources, pages,
    /// navigation items, render hooks and asset modules as the panel registers itself, with its
    /// section of the application's configuration.
    ///
    /// The panel fails to boot, naming the plugin, when another plugin has its ID, when it was built
    /// for another [`schema::VERSION`](crate::schema::VERSION), when its section isn't set, when a slug of its resources or
    /// pages is another's, when one of its asset modules doesn't list a component that it renders,
    /// and with any problem of what it adds.
    pub fn plugin<P: Plugin<U, I> + Default>(mut self) -> Self {
        self.plugins.push(Arc::new(crate::plugin::Registered(P::default())));
        self
    }

    /// Orders the sidebar's groups, and gives them their icons and whether they collapse. A group that
    /// a resource or item names but this leaves out follows these, with neither.
    pub fn navigation_groups(mut self, groups: impl IntoIterator<Item = NavigationGroup>) -> Self {
        self.navigation_groups = groups.into_iter().collect();
        self
    }

    /// Adds a link to the sidebar besides the resources', such as to a page of the application, or the
    /// item of a resource or a page, [`NavigationItem::resource`] or [`NavigationItem::page`], in place
    /// of the one that it adds itself, as to nest it under another with
    /// [`parent_item`](NavigationItem::parent_item). The panel fails to boot when the item has no
    /// [`url`](NavigationItem::url), when it names a resource or a page that the panel doesn't
    /// register, or one that another item names, and when its parent isn't an item of the panel in
    /// the same group, or is itself under another.
    pub fn navigation_item(mut self, item: NavigationItem<U>) -> Self {
        if !item.has_url() {
            self.checks.problem(
                "a navigation item has no URL: give it one, as in `NavigationItem::new(\"Reports\").url(\"/reports\")`"
                    .to_owned(),
            );
        }
        self.navigation_items.push(item);
        self
    }

    /// Where a record's sub-navigation shows beside its pages, its View and Edit pages and those of
    /// its relations, as Filament's `subNavigationPosition`: [`SubNavigationPosition::Start`] unless
    /// set, [`SubNavigationPosition::End`], or [`SubNavigationPosition::Top`], as tabs above the
    /// page's content.
    pub fn sub_navigation_position(mut self, position: SubNavigationPosition) -> Self {
        self.shell.sub_navigation_position = position;
        self
    }

    /// The name that the user menu shows for a user. It defaults to their `name` attribute, or else
    /// their login.
    pub fn user_name<F>(mut self, name: F) -> Self
    where
        F: Fn(&U) -> String + Send + Sync + 'static,
    {
        self.user_name = Some(Arc::new(name));
        self
    }

    /// The URL of a user's avatar in the user menu, such as `|user: &User| user.avatar_url()`. It
    /// defaults to their `avatar_url` attribute; a user without one shows their initials.
    pub fn user_avatar<F>(mut self, avatar: F) -> Self
    where
        F: Fn(&U) -> Option<String> + Send + Sync + 'static,
    {
        self.user_avatar = Some(Arc::new(avatar));
        self
    }

    /// Asks before leaving a form with unsaved changes, for a visit to another page as for closing
    /// or reloading the tab.
    pub fn unsaved_changes_alerts(mut self) -> Self {
        self.unsaved_changes_alerts = true;
        self
    }

    /// Sets how much room the panel's controls, rows and sections take: [`Density::Comfortable`]
    /// unless set, or [`Density::Compact`] for a team that works through long lists and forms, which
    /// then show more at once. On a touch screen every control keeps a hit area of at least 44px
    /// whatever the density.
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Sets the defaults of the fields of the panel's forms, which a field's own modifiers override,
    /// as in `form_defaults(FormDefaults::new().without_seconds())` for pickers without seconds.
    pub fn form_defaults(mut self, defaults: FormDefaults) -> Self {
        self.form_defaults = defaults;
        self
    }

    /// How wide the pages' content is at most, as in `max_content_width(Width::Full)` for no bound.
    /// It defaults to 80rem, 1280 px ([`Width::SevenExtraLarge`]): on a wider screen the content keeps
    /// to the middle, while the top bar spans the window. A resource sets its own with
    /// `#[halogen::resource(max_content_width = Width::Full)]`, a schema page with the same argument
    /// of `#[halogen::page]`, and a custom page with
    /// [`CustomPage::MAX_CONTENT_WIDTH`](crate::custom::CustomPage::MAX_CONTENT_WIDTH).
    pub fn max_content_width(mut self, width: Width) -> Self {
        self.max_content_width = Some(width);
        self
    }

    /// How wide the login pages' content is at most: the login, the password reset and the email
    /// verification prompt. It defaults to 24rem ([`Width::Small`]).
    pub fn simple_page_max_content_width(mut self, width: Width) -> Self {
        self.simple_page_max_content_width = Some(width);
        self
    }

    /// Keeps each user's notifications in the table of the model `S`, which
    /// `#[halogen::database_notification]` declares and `halogen:install --notifications` writes,
    /// and shows them in a drawer that a bell in the header opens, with the unread count:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
    /// ```
    ///
    /// `Notification::new("Export ready").send_to_database(&user)` then stores a notification, and
    /// the user marks it as read or unread, removes it, or marks all as read and clears them from the
    /// drawer. The bell reloads the count every 30 seconds unless
    /// [`database_notifications_polling_interval`](Self::database_notifications_polling_interval)
    /// sets another interval.
    pub fn database_notifications<S: DatabaseNotificationStore<U>>(mut self) -> Self {
        self.database_notifications = Some(store::of::<S, U>());
        self
    }

    /// How often the bell reloads the unread count of the users'
    /// [`database_notifications`](Self::database_notifications). It defaults to 30 seconds. The panel
    /// fails to boot when `interval` is shorter than a millisecond.
    pub fn database_notifications_polling_interval(mut self, interval: Duration) -> Self {
        if interval.as_millis() == 0 {
            self.checks
                .problem("the database notifications can't poll more often than every millisecond".to_owned());
        }
        self.database_notifications_polling_interval = Some(interval);
        self
    }

    /// Reloads the unread count of the users' [`database_notifications`](Self::database_notifications)
    /// only with each page, never on a timer.
    pub fn without_database_notifications_polling(mut self) -> Self {
        self.database_notifications_polling_interval = None;
        self
    }

    /// Where the bell of the users' [`database_notifications`](Self::database_notifications) sits:
    /// in the header above the page, its place unless set, or in the sidebar, above the user menu.
    pub fn database_notifications_position(mut self, position: DatabaseNotificationsPosition) -> Self {
        self.database_notifications_position = position;
        self
    }

    /// Keeps the panel's activity log in the table of the model `S`, which
    /// `#[halogen::activity_log]` declares and `halogen:install --activity-log` writes: who created,
    /// updated or deleted which record, or ran which action on it, with the fields that changed, and
    /// who logged in or out, reset their password, was denied a page, or exported or imported records.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .activity_log::<ActivityEntry>()
    ///     .activity_log_page(AdminPolicy::view_activity)
    /// ```
    ///
    /// Each entry of a write is written in the write's transaction, and commits or rolls back with
    /// it. A record's View page shows its timeline to the users whom its policy's `view_activity`, or
    /// else its `view`, allows. A resource that `without_activity_log` leaves out records nothing.
    pub fn activity_log<S: ActivityLogStore<U>>(mut self) -> Self {
        let (page, retention) = self
            .activity_log
            .take()
            .map_or((None, None), |log| (log.page, log.retention));
        self.activity_log = Some(ActivityLog {
            store: crate::activity_log::store::of::<S, U>(),
            page,
            retention,
        });
        self
    }

    /// Lists the [`activity_log`](Self::activity_log)'s entries on the panel's Activity page, at
    /// `{panel}/activity`, with an item in the navigation, for the users whom `ability`, a policy
    /// method without a record such as `AdminPolicy::view_activity`, allows. The page leaves out the
    /// entries of the records that the user may not `view`. The panel fails to boot when it keeps no
    /// activity log.
    pub fn activity_log_page<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        match &mut self.activity_log {
            Some(log) => log.page = Some(BoxAbility::new(ability)),
            None => self.checks.problem(
                "the Activity page lists the panel's activity log: call `activity_log::<S>()` first".to_owned(),
            ),
        }
        self
    }

    /// Keeps the [`activity_log`](Self::activity_log)'s entries for `retention`, as in
    /// `.activity_log_retention(1.year())`, rather than forever: `halogen:prune`, which the
    /// application schedules, deletes the panel's older entries. A span of months or years counts
    /// back from the moment of the prune on the calendar.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, so that the panel fails to build.
    #[track_caller]
    pub fn activity_log_retention(mut self, retention: Span) -> Self {
        assert!(
            retention.is_positive(),
            "the activity log's retention `{retention}` isn't positive"
        );
        match &mut self.activity_log {
            Some(log) => log.retention = Some(retention),
            None => self
                .checks
                .problem("the retention prunes the panel's activity log: call `activity_log::<S>()` first".to_owned()),
        }
        self
    }

    /// Leaves the records out of the command palette, which keeps its pages and actions: the panel
    /// has no global search, whichever resources list `globally_searchable_attributes`, as Filament's
    /// `globalSearch(false)`.
    pub fn without_global_search(mut self) -> Self {
        self.global_search = None;
        self
    }

    /// How long the palette waits for the user to stop typing before it searches the records: 500 ms
    /// unless set, as Filament's. The panel fails to boot when `debounce` is over 5 seconds, which
    /// no typing waits for.
    pub fn global_search_debounce(mut self, debounce: Duration) -> Self {
        if debounce > Duration::from_secs(5) {
            self.checks
                .problem("the global search can't wait more than 5 seconds for the typing to stop".to_owned());
        }
        if let Some(search) = &mut self.global_search {
            search.debounce = debounce;
        }
        self
    }

    /// The keyboard shortcuts that open the command palette and its search, which the top bar's
    /// search field shows the first of: `[KeyBinding::primary(Key::K)]`, ⌘K or Ctrl+K, unless set.
    /// The panel fails to boot without one, since the palette is how the keyboard reaches the panel's
    /// pages.
    pub fn global_search_key_bindings(mut self, bindings: impl IntoIterator<Item = KeyBinding>) -> Self {
        let bindings: Vec<KeyBinding> = bindings.into_iter().collect();
        if bindings.is_empty() {
            self.checks
                .problem("the global search needs a key binding that opens the palette".to_owned());
        }
        if let Some(search) = &mut self.global_search {
            search.key_bindings = bindings;
        }
        self
    }

    /// Keeps each user's views of the resources' lists in the table of the model `S`, which
    /// `#[halogen::saved_view]` declares and `halogen:install --saved-views` writes, and gives every
    /// list a Views menu in its toolbar, unless its table is
    /// [`without_saved_views`](crate::table::Table::without_saved_views):
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
    /// ```
    ///
    /// A user saves the list's query and the layout of its columns under a name, then renames the
    /// view, saves the list's state into it again, deletes it, or marks it as their default, which a
    /// visit to the list without a query applies. A view is the user's own unless they share it with
    /// the team, which the resource's policy allows with a `share_views` method, and denies without
    /// one:
    ///
    /// ```ignore
    /// pub fn share_views(user: &User) -> bool {
    ///     user.role.can_edit()
    /// }
    /// ```
    ///
    /// Others apply a shared view or save a copy of their own, and only its owner changes it.
    pub fn saved_views<S: SavedViewStore<U>>(mut self) -> Self {
        self.saved_views = Some(saved_view_store::of::<S, U>());
        self
    }

    /// Keeps the drafts of the [`collaborative`](crate::form::RichEditor::collaborative) fields in the
    /// table of the model `S`, which `#[halogen::collaboration_draft]` declares and
    /// `halogen:install --collaboration` writes. The panel fails to boot with a collaborative field
    /// and no drafts.
    pub fn collaboration_drafts<S: CollaborationDraftStore>(mut self) -> Self {
        let retention = self.collaboration_drafts.take().map(|drafts| drafts.retention);
        let mut drafts = Drafts::of::<S>();
        drafts.retention = retention.unwrap_or(drafts.retention);
        self.collaboration_drafts = Some(drafts);
        self
    }

    /// Keeps a [`collaboration_drafts`](Self::collaboration_drafts) draft that no edit changed for
    /// `retention`, as in `.collaboration_draft_retention(7.days())`, rather than 30 days:
    /// `halogen:prune`, which the application schedules, deletes the drafts left idle longer, and the
    /// next user to open the record's form starts from the field's saved value.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, so that the panel fails to build.
    #[track_caller]
    pub fn collaboration_draft_retention(mut self, retention: Span) -> Self {
        assert!(
            retention.is_positive(),
            "the collaborative drafts' retention `{retention}` isn't positive"
        );
        match &mut self.collaboration_drafts {
            Some(drafts) => drafts.retention = retention,
            None => self.checks.problem(
                "the retention prunes the collaborative fields' drafts: call `collaboration_drafts::<S>()` first"
                    .to_owned(),
            ),
        }
        self
    }

    /// Keeps the users' personal access tokens, with which AI clients act as them, in the table of the
    /// model `S`, which `#[halogen::access_token]` declares and `halogen:install --ai` writes.
    /// `halogen:prune` deletes the tokens that expired or were revoked more than a day ago.
    pub fn access_tokens<S: AccessTokenStore<U>>(mut self) -> Self {
        self.access_tokens = Some(AccessTokens::of::<S>());
        self
    }

    /// Serves the panel's MCP server at `{panel}/mcp`, with `mcp`'s settings, such as
    /// `Mcp::new().token_prefix("forge_").max_token_lifetime(30.days())`, through which AI clients
    /// act as the panel's users with a [personal access token](Panel::access_tokens) or, with
    /// [`Mcp::oauth`], an OAuth access token, each within its grant. The route has no session and no
    /// CSRF token: the resource server authenticates each request, and answers a client without a
    /// credential with MCP's `401` challenge rather than the login page. The protected resource's
    /// metadata answers at `/.well-known/oauth-protected-resource{panel}/mcp`.
    pub fn mcp(mut self, mcp: Mcp) -> Self {
        self.mcp = Some(mcp);
        self
    }

    /// Keeps the tables of the panel's OAuth 2.1 authorization server, which [`Mcp::oauth`] turns
    /// on, in the host type `S`, which `#[halogen::oauth_store]` declares over the models that
    /// `halogen:install --ai` writes: the clients, the users' consents, the authorization codes,
    /// the tokens, and the links between an organization's identity provider's users and the panel's,
    /// which its grant finds a user through. `halogen:prune` deletes the codes and tokens that expired
    /// or were revoked more than a day ago.
    pub fn oauth_store<S: OAuthStore<U> + EnterpriseIdentityStore<U>>(mut self) -> Self {
        self.oauth = Some(OAuth::of::<S>());
        self
    }

    /// Where the toasts show: the top or bottom edge of the page, at its start, center or end, which
    /// follow the writing direction. They show at the bottom end unless set.
    pub fn notifications_position(mut self, position: NotificationsPosition) -> Self {
        self.notifications_position = position;
        self
    }

    /// Adds middleware to every route of the panel, its login page included. It runs after
    /// Halogen's own, inside the session, the locale, Inertia, the CSRF check and the Content Security
    /// Policy, so it can read the request's nonce with `laravel::view::csp_nonce()`.
    pub fn middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.middleware.append(middleware);
        self
    }

    /// Adds sources to the panel's strict [`ContentSecurityPolicy`], which every response of the
    /// panel carries, such as the CDN that serves the users' avatars:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))
    /// ```
    pub fn content_security_policy(
        mut self,
        configure: impl FnOnce(ContentSecurityPolicy) -> ContentSecurityPolicy,
    ) -> Self {
        self.content_security_policy = Arc::new(configure(ContentSecurityPolicy::default()));
        self
    }

    /// Adds middleware to the routes of logged-in users, which runs after the panel lets the user
    /// in.
    pub fn auth_middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.auth_middleware.append(middleware);
        self
    }

    /// Throttles the failed logins from one IP address, whatever login they try, to `limit`, rather
    /// than five a minute, as in `login_rate_limit(Limit::per_minute(10))`. Above it, every attempt
    /// from the address, a right password's too, is a `429` until the limit lets one through. A
    /// success doesn't count, so staff who share an office's address don't lock each other out.
    /// The address is `request.ip()`: behind a load balancer, trust it with
    /// `middleware.trust_proxies([..])`, or every user shares its address.
    pub fn login_rate_limit(mut self, limit: Limit) -> Self {
        self.login_rate_limit = limit;
        self
    }

    /// Refuses an upload, with a `422` on the file, once the uploads that one user's saves haven't
    /// taken yet would hold more than `bytes`. Without it, the per-user throttle of 60 uploads a
    /// minute and each field's `max_size_kb` bound them.
    pub fn max_pending_upload_bytes(mut self, bytes: u64) -> Self {
        self.max_pending_upload_bytes = Some(bytes);
        self
    }

    /// Keeps the panel's own files on the disk named `disk`, as `config/filesystems` configures it,
    /// rather than on the default disk: the uploads that wait for a save, and the files of the exports
    /// and imports whose `file_disk` names no other. The panel serves them only through its own
    /// authorized downloads, so the disk must be private: the panel fails to boot when it isn't
    /// configured, or when anyone may download its files, as from the `public` disk, a local disk
    /// marked `public()` or a public Laravel Cloud bucket, unless
    /// [`allow_public_files_disk`](Self::allow_public_files_disk). An S3 bucket's policy, which the
    /// panel can't read, decides whether its files are public.
    ///
    /// `halogen:prune`, which the application schedules, deletes the stale files.
    pub fn files_disk(mut self, disk: impl Into<String>) -> Self {
        self.files_disk = Some(disk.into());
        self
    }

    /// Keeps the files of queued exports and imports, the downloads that their notifications link to
    /// and the rows that an import failed on, for `retention`, in days of 24 hours or shorter units,
    /// as in `.exports_retention(30.days())`, rather than for a week. A download of an older file
    /// answers that it expired, even before `halogen:prune` deletes it.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, or counts months or years, whose length varies, so that the
    /// panel fails to build.
    #[track_caller]
    pub fn exports_retention(mut self, retention: Span) -> Self {
        let seconds = retention
            .total(SpanTotal::from(Unit::Second).days_are_24_hours())
            .unwrap_or_else(|error| panic!("the exports' retention `{retention}` has no fixed length: {error}"));
        assert!(seconds >= 1.0, "the exports' retention `{retention}` isn't positive");
        self.exports_retention = seconds as i64;
        self
    }

    /// Lets the panel's [`files_disk`](Self::files_disk), and an export's or import's `file_disk`,
    /// be a public disk, whose files anyone with their URL downloads: the users' uploads, exports of
    /// the records they may list and the rows their imports failed on. Only for a disk whose public
    /// URLs nobody can guess or list.
    pub fn allow_public_files_disk(mut self) -> Self {
        self.allows_public_files_disk = true;
        self
    }

    /// Answers `GET {path}/ready` with the checks of `halogen:doctor`: `204 No Content` when they
    /// find no problem, and `503 Service Unavailable` when they find one, which only the command
    /// tells. A deploy's readiness probe reads it. Each request inspects every resource's table and
    /// counts its rows, so a probe asks seldom, and the route allows 6 requests a minute.
    pub fn readiness_route(mut self) -> Self {
        self.has_readiness_route = true;
        self
    }

    /// Gives the panel tenants of the type `T`, such as the publications that a magazine's staff write
    /// for, as Filament's `tenant(Team::class)`: each user belongs to several, through
    /// [`HasTenants<T>`], and switches between them in the tenant menu at the top of the sidebar.
    ///
    /// The panel's pages, resources and dashboards answer under `{panel}/{tenant}`, where the
    /// tenant's segment is its route key, or the [`tenant_slug_attribute`](Self::tenant_slug_attribute),
    /// after the [`tenant_route_prefix`](Self::tenant_route_prefix) when it has one. A tenant that
    /// doesn't exist, or that [`HasTenants::can_access_tenant`] denies the user, is a `404`, as if it
    /// didn't exist. The request's code reads the tenant with [`tenancy::key`], and its handlers with
    /// `request.extension::<T>()`. The panel's own path and the login go to the user's
    /// [`default_tenant`](HasTenants::default_tenant); a user without one goes to the
    /// [`tenant_registration`](Self::tenant_registration) page, or gets a `403` when the panel has none.
    /// The login pages, the user's account and the host's routes stay under the panel's own path.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .tenant::<Publication>()
    ///     .tenant_slug_attribute(Publication::slug)
    ///     .tenant_registration::<RegisterPublication>()
    ///     .tenant_profile::<EditPublicationProfile>()
    /// ```
    ///
    /// The panel fails to boot with [`guest_access`](Self::guest_access), since a guest belongs to no
    /// tenant.
    pub fn tenant<T: Tenant>(mut self) -> Self
    where
        U: HasTenants<T>,
    {
        self.tenancy.set::<T>();
        self
    }

    /// Finds the panel's tenants by `column`, such as `Publication::slug`, in their URLs, rather than
    /// by their route key, as Filament's `slugAttribute`: `{panel}/{tenant:slug}`. The panel fails to
    /// boot when `column` isn't a column of its tenants' model.
    pub fn tenant_slug_attribute<T: Tenant, C: ModelColumn<T>>(mut self, column: C) -> Self {
        self.tenancy.slug_attribute = Some(SlugAttribute {
            model: TypeId::of::<T>(),
            model_name: short_name::<T>(),
            column: column.name(),
        });
        self
    }

    /// Puts the tenants' URLs under `prefix`, as `tenant_route_prefix("publication")` does for
    /// `{panel}/publication/{tenant}`, so that a tenant's slug never meets a path of the panel's own.
    /// The panel fails to boot when `prefix` isn't one path segment of letters, digits, `-` and `_`.
    pub fn tenant_route_prefix(mut self, prefix: impl Into<Cow<'static, str>>) -> Self {
        let prefix = prefix.into();
        if !is_segment(&prefix) {
            self.checks.problem(format!(
                "the tenants' route prefix `{prefix}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        self.tenancy.route_prefix = Some(prefix);
        self
    }

    /// Adds middleware to the routes under a tenant, which runs once the panel found the tenant and
    /// checked that the user belongs to it, as Filament's `tenantMiddleware`: it may read the tenant
    /// with [`tenancy::key`].
    pub fn tenant_middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.tenancy.middleware.append(middleware);
        self
    }

    /// Adds items to the tenant menu, below the user's other tenants: links, and typed
    /// [`UserMenuAction`](crate::action::UserMenuAction)s, which run for the user at
    /// `{panel}/{tenant}/tenant-menu/actions/{name}`, under the tenant:
    ///
    /// ```ignore
    /// panel.tenant_menu_items([MenuItem::new("Style guide").url("/style-guide").icon(Icon::BookOpen)])
    /// ```
    ///
    /// The panel fails to boot when a link has no [`url`](MenuItem::url), or two actions share a name.
    pub fn tenant_menu_items(mut self, items: impl IntoIterator<Item = MenuItem<U>>) -> Self {
        for item in items {
            if !item.has_target() {
                self.checks.problem(
                    "a tenant menu item has no URL: give it one, as in `MenuItem::new(\"Style guide\").url(\"/style-guide\")`"
                        .to_owned(),
                );
            }
            if let Some(action) = item.menu_action()
                && self.tenant_menu_action(action.name()).is_some()
            {
                self.checks
                    .problem(format!("the tenant menu has the action `{}` twice", action.name()));
            }
            self.tenancy.menu_items.push(item);
        }
        self
    }

    /// Leaves the user's other tenants out of the tenant menu, which keeps its items, as Filament's
    /// `tenantSwitcher(false)`.
    pub fn without_tenant_switcher(mut self) -> Self {
        self.tenancy.has_switcher = false;
        self
    }

    /// Leaves out the tenant menu, its switcher and its items with it, as Filament's
    /// `tenantMenu(false)`.
    pub fn without_tenant_menu(mut self) -> Self {
        self.tenancy.has_menu = false;
        self
    }

    /// Adds the schema page `P` that registers a new tenant, at its slug under the panel's own path,
    /// such as `{panel}/new`, outside any tenant, as Filament's `tenantRegistration`: the one that
    /// `make:halogen-page RegisterPublication --tenant-registration` writes, whose `submit` creates the
    /// tenant with the user as its first member and leads to [`tenancy::url`]. The tenant menu links
    /// to it for the users whom its policy allows, and a user who belongs to no tenant lands there.
    /// The page has no item in the sidebar, which belongs to a tenant.
    ///
    /// The panel fails to boot as with [`page`](Self::page), and without [`tenant`](Self::tenant).
    pub fn tenant_registration<P: Page<User = U>>(mut self) -> Self {
        self = self.page::<P>();
        self.tenancy.registration = Some(TenantPage::of::<P>());
        self
    }

    /// Adds the schema page `P` that edits the current tenant, at its slug under the tenant, such as
    /// `{panel}/{tenant}/profile`, as Filament's `tenantProfile`: the one that
    /// `make:halogen-page EditPublicationProfile --tenant-profile` writes, whose `mount` reads the
    /// tenant with [`tenancy::key`] and whose `submit` updates it. The tenant menu links to it for the
    /// users whom its policy allows, in place of an item in the sidebar.
    ///
    /// The panel fails to boot as with [`page`](Self::page), and without [`tenant`](Self::tenant).
    pub fn tenant_profile<P: Page<User = U>>(mut self) -> Self {
        self = self.page::<P>();
        self.tenancy.profile = Some(TenantPage::of::<P>());
        self
    }

    /// Answers each tenant on a host of its own, as Filament's `tenantDomain`: with
    /// `tenant_domain("{tenant}.example.com")`, The Forge's posts are at
    /// `forge.example.com{panel}/posts` rather than `{panel}/forge/posts`, through laravel-rust's
    /// domain routing. The host's `{tenant}` label is the tenant's route key, which
    /// `#[model(route_key = "slug")]` sets, since a domain parameter names no binding field.
    ///
    /// The tenant's pages answer on its host alone, and a host whose tenant doesn't exist or that the
    /// user doesn't belong to is a `404`, as under `{panel}/{tenant}`. The panel's own pages, the
    /// login, the registration of a tenant and the user's account, answer on the panel's
    /// [`domain`](Self::domain), or on `APP_URL`'s host, where the panel's own links lead. The session
    /// reaches every tenant's host when `SESSION_DOMAIN` is the parent domain, such as `.example.com`,
    /// and every host is one of the application's trusted hosts.
    ///
    /// The panel fails to boot when `domain` isn't a host with one `{tenant}` label, and with
    /// [`tenant_slug_attribute`](Self::tenant_slug_attribute) or
    /// [`tenant_route_prefix`](Self::tenant_route_prefix), which shape the tenant's path.
    pub fn tenant_domain(mut self, domain: impl Into<Cow<'static, str>>) -> Self {
        let domain = domain.into();
        if let Some(problem) = tenancy::domain::problem(&domain) {
            self.checks.problem(problem);
        }
        self.tenancy.domain = Some(domain);
        self
    }

    /// Gives the tenants billing through the host's `provider`, as Filament's
    /// `tenantBillingProvider`: the billing page at `{panel}/{tenant}/billing`, which the provider
    /// answers, as with a redirect to its portal, and a Billing item in the tenant menu. With
    /// [`requires_tenant_subscription`](Self::requires_tenant_subscription), the provider also says
    /// whether a tenant is subscribed. Halogen bundles no payment client (see [`BillingProvider`]).
    ///
    /// ```ignore
    /// panel.tenant_billing_provider(Subscriptions).requires_tenant_subscription()
    /// ```
    ///
    /// The panel fails to boot without [`tenant`](Self::tenant), and when the provider bills
    /// another model than the panel's tenants.
    ///
    /// [`BillingProvider`]: crate::tenancy::BillingProvider
    pub fn tenant_billing_provider<T: Tenant, B: tenancy::BillingProvider<T>>(mut self, provider: B) -> Self {
        self.tenancy.billing = Some(tenancy::TenantBilling::new::<T, B>(provider));
        self
    }

    /// Puts the billing page at `slug` under the tenant, `billing` unless set, as Filament's
    /// `tenantBillingRouteSlug`. The panel fails to boot when `slug` isn't one path segment of
    /// letters, digits, `-` and `_`, or is a resource's or a page's.
    pub fn tenant_billing_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        let slug = slug.into();
        if !is_segment(&slug) {
            self.checks.problem(format!(
                "the tenants' billing route slug `{slug}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        self.tenancy.billing_route_slug = slug;
        self
    }

    /// Requires a subscription of the tenant, as the billing provider tells it, before its pages
    /// and writes, as Filament's `requiresTenantSubscription`. An Inertia visit or a form's write
    /// under a tenant that isn't subscribed gets a `303` to the billing page with a toast, and a
    /// request that expects JSON a `402`, and nothing runs. The billing page, the logout, the
    /// user's and the tenant's profiles and the tenant menu's actions stay open.
    ///
    /// A resource with `#[halogen::resource(.., requires_tenant_subscription = false)]`, a schema
    /// page with `#[halogen::page(.., requires_tenant_subscription = false)]` and a custom page with
    /// `const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = Some(false)` stay open; with `true`, they
    /// require a subscription in a panel that doesn't. The panel fails to boot without a
    /// [`tenant_billing_provider`](Self::tenant_billing_provider).
    pub fn requires_tenant_subscription(mut self) -> Self {
        self.tenancy.requires_subscription = true;
        self
    }
}

/// Whether `segment` is one path segment of letters, digits, `-` and `_`.
fn is_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl<U> AnyPanel<U> {
    /// The panel's name in the context: its ID type's and its user type's paths, as
    /// `halogen::Admin@app::models::User`, since panels of two user types may share an ID, and two
    /// panels on two hosts a path.
    pub(crate) fn name(&self) -> String {
        format!("{}@{}", self.id.name, std::any::type_name::<U>())
    }

    /// The panel's path after its domain when it has one, as `write.example.com/admin`, which its
    /// channels' names hold, so that two panels on two hosts that share a path broadcast apart.
    pub(crate) fn channel_path(&self) -> String {
        match &self.domain {
            Some(domain) => format!("{}{}", domain.to_ascii_lowercase(), self.path),
            None => self.path.to_string(),
        }
    }

    /// The settings of the panel's AI access: those that [`mcp`](Panel::mcp) set, or the defaults.
    pub(crate) fn mcp_settings(&self) -> Cow<'_, Mcp> {
        self.mcp
            .as_ref()
            .map_or_else(|| Cow::Owned(Mcp::default()), Cow::Borrowed)
    }
}

impl<U: Authenticatable + Serialize> AnyPanel<U> {
    /// The message of `key` in the request's locale, with its `:name` placeholders replaced.
    pub(crate) fn trans(&self, key: &str, replacements: &[(&str, &dyn Display)]) -> String {
        i18n::replace(self.translator.message(&i18n::locale(), key), replacements)
    }

    /// The form of the plural message `key` for `count` in the request's locale, with `count` for its
    /// `:count`.
    pub(crate) fn trans_choice(&self, key: &str, count: usize) -> String {
        let message = self.translator.plural_message(&i18n::locale(), key, count);
        i18n::replace(message, &[("count", &count)])
    }

    /// The locale of `request`: the one that [`locale_using`](Self::locale_using) picks, when it has
    /// messages, or else the panel's.
    pub(crate) async fn resolve_locale(&self, request: &Request) -> laravel::Result<&str> {
        if let Some(resolve) = &self.locale_resolver {
            let user = request.user::<U>().await?;
            if let Some(locale) = resolve(request, user.as_ref()).and_then(|locale| self.translator.negotiate(&locale))
            {
                return Ok(locale);
            }
        }
        Ok(self.translator.negotiate(&self.locale).unwrap_or(i18n::FALLBACK))
    }

    /// The time zone of `request`: the one that [`timezone_using`](Self::timezone_using) picks for
    /// its user, when it is a zone, or else the panel's.
    pub(crate) async fn resolve_timezone(&self, request: &Request) -> laravel::Result<String> {
        if let Some(resolve) = &self.timezone_resolver
            && let Some(user) = request.user::<U>().await?
            && let Some(zone) = resolve(&user).filter(|zone| i18n::zone_problem(zone).is_none())
        {
            return Ok(zone);
        }
        Ok(self.timezone.to_string())
    }

    /// The formatting locale of `request`, whose catalog's locale is `locale`: the one that
    /// [`formatting_locale_using`](Self::formatting_locale_using) picks, when it is a language tag,
    /// or else the panel's, or else `locale`.
    pub(crate) async fn resolve_formatting_locale(&self, request: &Request, locale: &str) -> laravel::Result<String> {
        if let Some(resolve) = &self.formatting_locale_resolver {
            let user = request.user::<U>().await?;
            if let Some(tag) = resolve(request, user.as_ref()).filter(|tag| i18n::tag_problem(tag).is_none()) {
                return Ok(tag);
            }
        }
        Ok(self.formatting_locale.as_deref().unwrap_or(locale).to_owned())
    }

    /// The panel's name, which its registration gives it.
    /// The asset modules that the page loads: those of the panel's renderer, and the custom-element
    /// modules. A plugin's module for another renderer is left out, and so is a host's, which fails
    /// the boot.
    pub(crate) fn loaded_modules(&self) -> impl Iterator<Item = &AssetModule> {
        self.asset_modules.iter().filter(|module| {
            self.renderer
                .is_some_and(|renderer| module.target.is_loaded_by(renderer.id()))
        })
    }

    /// The stylesheets that the page links after Halogen's own: the loaded asset modules', and then
    /// the panel's, so that the host's rules win over its plugins'.
    pub(crate) fn stylesheets(&self) -> Vec<Stylesheet> {
        self.loaded_modules()
            .flat_map(AssetModule::stylesheet_files)
            .chain(self.stylesheets.iter().cloned())
            .collect()
    }

    /// The palette's search as the pages share it: none when the panel turned it off or none of its
    /// resources is searchable, so that the endpoint has no route and the palette searches no records.
    pub(crate) fn global_search_schema(&self) -> Option<schema::GlobalSearch> {
        let search = self.global_search.as_ref()?;
        self.resources
            .iter()
            .any(|resource| resource.is_globally_searchable())
            .then(|| schema::GlobalSearch {
                debounce: u64::try_from(search.debounce.as_millis()).unwrap_or(u64::MAX),
                key_bindings: search.key_bindings.clone(),
            })
    }

    pub(crate) fn brand(&self) -> &str {
        self.brand_name.as_deref().unwrap_or_default()
    }

    /// The absolute URL of `path` under the request's tenant in a panel with
    /// [`tenant`](Panel::tenant)s, `{panel}/{tenant}{path}` or on the tenant's host, or else under
    /// the panel's own path, on its [`domain`](Panel::domain) when it has one: the URL of a page, a
    /// resource or a write.
    pub(crate) fn url(&self, path: &str) -> String {
        let tenant = self
            .tenant_path()
            .and_then(|_| tenancy::current())
            .and_then(|current| self.tenant_url(&current.segment, path));
        tenant.unwrap_or_else(|| self.root_url(path))
    }

    /// The absolute URL of `path` under the tenant whose segment is `segment`, or none for a segment
    /// that can't be a label of the panel's tenant domain.
    pub(crate) fn tenant_url(&self, segment: &str, path: &str) -> Option<String> {
        tenancy::tenant_url(
            &self.root_url(""),
            &self.path,
            self.tenancy.route_prefix.as_deref(),
            self.tenancy.domain.as_deref(),
            segment,
            path,
        )
    }

    /// The absolute URL of `path` under the panel's own path, whatever the request's tenant: the URL
    /// of a login page, or of the user's account. It is on the panel's [`domain`](Panel::domain) when
    /// it has one, and with a [tenant domain](Panel::tenant_domain) on `APP_URL`'s host, since a
    /// tenant's host answers the tenant's pages alone.
    pub(crate) fn root_url(&self, path: &str) -> String {
        match (&self.domain, &self.tenancy.domain) {
            (Some(_), _) => match (self.root)() {
                Ok(root) => format!("{}{path}", root.trim_end_matches('/')),
                Err(_) => laravel::url::to(&format!("{}{path}", self.path)),
            },
            (None, Some(_)) => format!("{}{}{path}", laravel::config().app.url.trim_end_matches('/'), self.path),
            (None, None) => laravel::url::to(&format!("{}{path}", self.path)),
        }
    }

    /// The path that the request's pages and resources answer under: `{panel}/{tenant}` under a
    /// tenant, or else the panel's own path.
    pub(crate) fn base_path(&self) -> String {
        format!("{}{}", self.path, self.tenant_path().unwrap_or_default())
    }

    /// The request's tenant's path under the panel's, `/{tenant}` or `/{prefix}/{tenant}`, or none
    /// past the panel's with a [tenant domain](Panel::tenant_domain), when the request is this
    /// panel's and [`IdentifyTenant`](crate::http::middleware::IdentifyTenant) found its tenant.
    fn tenant_path(&self) -> Option<String> {
        if !self.tenancy.is_enabled() || !self.is_current() {
            return None;
        }
        let current = tenancy::current()?;
        Some(match self.tenancy.domain {
            Some(_) => String::new(),
            None => tenancy::tenant_path(self.tenancy.route_prefix.as_deref(), &current.segment),
        })
    }

    /// Whether the panel serves the current request, or served the request that dispatched the job.
    pub(crate) fn is_current(&self) -> bool {
        current_name().is_some_and(|current| current == self.name())
    }

    /// Whether the panel has tenants and the request identified none, as on the page that registers a
    /// tenant: its navigation, which leads into a tenant, is then empty.
    pub(crate) fn is_outside_tenant(&self) -> bool {
        self.tenancy.is_enabled() && self.tenant_path().is_none()
    }

    /// Where the panel's own path and its logo lead `user` in place of a home dashboard: none without a
    /// [`home_url`](Panel::home_url), for a guest when the URL is the user's, and outside a tenant in a
    /// panel with tenants, whose home is a tenant's.
    pub(crate) fn home_url_for(&self, user: Option<&U>) -> laravel::Result<Option<String>> {
        match (&self.home_url, user) {
            (None, _) | (Some(HomeUrl::Using(_)), None) => Ok(None),
            (Some(_), _) if self.is_outside_tenant() => Ok(None),
            (Some(HomeUrl::Url(url)), _) => Ok(Some(url.to_string())),
            (Some(HomeUrl::Using(url)), Some(user)) => url(user).map(Some),
        }
    }

    /// The page where users log in: the panel's, or else the panel's own path, where the application's
    /// login page, marked `#[laravel::auth::page(login)]`, takes a guest and returns them once they log
    /// in.
    pub(crate) fn login_url(&self) -> String {
        match self.login {
            Some(_) => self.root_url(&format!("/{}", self.auth_slugs.login)),
            None => self.root_url(""),
        }
    }

    /// A redirect with `status` to `url`, one of the panel's own pages, which stay on the panel's host.
    /// With a [tenant domain](Self::tenant_domain), the request may come from a tenant's host, from
    /// which an Inertia visit can't follow a redirect to another origin, so the panel sends any
    /// request there through a full page load (`inertia::location`).
    ///
    /// # Errors
    ///
    /// Fails on a route without Inertia's middleware.
    pub(crate) fn redirect_to_own_page(
        &self,
        url: String,
        status: laravel::http::StatusCode,
    ) -> laravel::Result<laravel::http::Response> {
        use laravel::http::IntoResponse;
        match self.tenancy.domain {
            Some(_) => Ok(laravel::inertia::location(url)?.into_response()),
            None => Ok(laravel::http::Redirect::to(url).status(status).into_response()),
        }
    }

    /// What keeps the panel's multi-factor authentication from working: a panel without a
    /// [`profile`](Self::profile) has nowhere to turn a provider on.
    pub(crate) fn multi_factor_authentication_problem(&self) -> Option<String> {
        (self.multi_factor_authentication.is_some() && self.profile.is_none()).then(|| {
            "it has multi-factor authentication but no profile, where users turn it on and off: add one with \
             `.profile::<EditProfile>()`"
                .to_owned()
        })
    }

    /// Whether `page` is the user's [`profile`](Self::profile).
    pub(crate) fn is_profile(&self, page: TypeId) -> bool {
        self.profile.is_some_and(|profile| profile.page == page)
    }

    /// The registered page `P`, which only its own routes reach.
    pub(crate) fn find_page<P: Page<User = U>>(&self) -> laravel::Result<&Registered<P>> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| page.as_any().downcast_ref())
            .ok_or_else(|| laravel::abort(404))
    }

    /// The registered page `P`, schema or custom, with the actions in its header.
    pub(crate) fn find_page_actions<P: PanelPage<User = U>>(
        &self,
    ) -> laravel::Result<(&dyn AnyPage<U>, &PageActions<P>)> {
        self.pages
            .iter()
            .find(|page| page.page_type() == TypeId::of::<P>())
            .and_then(|page| Some((&**page, page.header_actions().downcast_ref()?)))
            .ok_or_else(|| laravel::abort(404))
    }

    /// The resource at `slug`, other than a nested resource, whose pages live under a parent record
    /// alone. Under a cluster's prefix, `slug` is the resource's own under the cluster's: a resource of
    /// a cluster is found under the cluster's prefix alone, and any other outside every prefix.
    pub(crate) fn find(&self, slug: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        let path = match crate::cluster::current() {
            Some(cluster) => format!("{cluster}/{slug}"),
            None => slug.to_owned(),
        };
        self.resources
            .iter()
            .find(|r| r.slug() == path && r.parent_model().is_none())
            .ok_or_else(|| laravel::abort(404))
    }

    /// The resource at `slug` nested under `parent`'s records.
    pub(crate) fn find_nested(&self, parent: &dyn Resource<U>, slug: &str) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.slug() == slug && r.parent_model() == Some(parent.model()))
    }

    /// The resource of the model whose `TypeId` is `model` nested under `parent`'s records.
    pub(crate) fn nested_resource_of(&self, parent: &dyn Resource<U>, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.model() == model && r.parent_model() == Some(parent.model()))
    }

    /// The panel's resource of the model whose `TypeId` is `model`.
    pub(crate) fn resource_of(&self, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources.iter().find(|resource| resource.model() == model)
    }

    /// The resources of the related models of `resource`'s relationships that the panel has, by
    /// foreign key column, whatever the user may see of them: their query scopes bound the records
    /// a write may choose. Those of the relationship selects in its lists' items follow, by the
    /// select's name in its item.
    pub(crate) fn related_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        let items: Vec<(&'static str, TypeId)> = item_form_fields(resource.form_fields())
            .into_iter()
            .filter_map(|(_, field)| Some((field.name(), field.relationship()?.model()?)))
            .collect();
        resource
            .relationships()
            .into_iter()
            .chain(items)
            .filter_map(|(field, model)| {
                let related = self.resources.iter().find(|r| r.model() == model)?;
                Some((field, &**related))
            })
            .collect()
    }

    /// The resources of the related models of `resource`'s entry relations that the panel has, by
    /// relation, whose query scopes and policies bound the related records that the View page shows.
    pub(crate) fn entry_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        resource
            .entry_relations()
            .into_iter()
            .filter_map(|(relation, model)| {
                let related = self.resources.iter().find(|r| r.model() == model)?;
                Some((relation, &**related))
            })
            .collect()
    }

    /// The resource of the related model of `resource`'s relationship on `field`, when the panel
    /// has one whose policy allows `user` to `view_any`. None otherwise, and when `field` isn't a
    /// relationship of `resource`.
    pub(crate) async fn related(
        &self,
        user: &U,
        resource: &dyn Resource<U>,
        field: &str,
    ) -> laravel::Result<Option<&dyn Resource<U>>> {
        let related = self
            .related_resources(resource)
            .into_iter()
            .find(|(name, _)| *name == field);
        match related {
            Some((_, related)) if related.can_view_any(Some(user)).await? => Ok(Some(related)),
            _ => Ok(None),
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> ServiceProvider for Panel<U, I> {
    /// Loads Halogen's config sections, such as enterprise-managed authorization's, from the
    /// environment.
    fn config(&self, config: &mut laravel::config::Config, env: &laravel::config::Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    /// Registers the panel with its plugins, which the final configuration configures.
    fn register(&self, app: &mut Registrar) {
        let mut panel = self.with_plugins(Some(app.config()));
        panel
            .brand_name
            .get_or_insert_with(|| app.config().app.name.clone().into());
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        if let Some(renderer) = panel.renderer {
            app.instance(renderer);
        }
        app.instance(panel.clone());
        app.instance(Panels::default());

        app.instance(CurrentPasswordCheck::<U>::new());
        if let Some(store) = &panel.database_notifications {
            store.register(app);
        }
        if panel.broadcasting {
            crate::broadcast::listen(app, &panel);
        }
        if let Some(log) = &panel.activity_log {
            let without = panel
                .resources
                .iter()
                .filter(|resource| !resource.has_activity_log())
                .map(|resource| resource.slug().to_owned())
                .collect();
            crate::activity_log::listeners::listen(app, &panel, Arc::clone(&log.store), without);
        }

        // A panel that can't boot registers no routes, which could collide, so that its boot reports
        // every problem at once.
        if panel.check().is_err() {
            return;
        }
        if let Some(renderer) = panel.renderer {
            // The namespace that `vendor_asset` hashes the bundle's files under, which the renderer's
            // route serves before the framework's asset route.
            app.routing().assets(&renderer.namespace(), renderer.assets());
            if routes_bundle(app, renderer.id()) {
                app.routing().routes(renderer.routes);
            }
        }
        for module in panel.loaded_modules() {
            if let Source::Embedded { namespace, files, .. } = module.source {
                app.routing().assets(namespace, files);
            }
        }
        // The policy's nonce comes first in the host's middleware, which may read it.
        let mut routed = panel.clone();
        if let Some(connection) = panel
            .broadcasting
            .then(|| crate::broadcast::connection(app.config(), &panel.path))
            .flatten()
        {
            let origin = crate::broadcast::websocket_origin(&connection);
            routed.content_security_policy = Arc::new(
                ContentSecurityPolicy::clone(&panel.content_security_policy).add(Directive::ConnectSrc, [origin]),
            );
        }
        routed.middleware = MiddlewareGroup::new()
            .with(SendContentSecurityPolicy(
                Arc::clone(&routed.content_security_policy),
                panel.path.clone(),
            ))
            .with(panel.middleware.clone());
        app.routing()
            .routes(move |route| crate::routes::routes::<U, I>(route, &routed));
    }

    /// Fails with a report of every problem that keeps the panel, with its plugins, from booting
    /// (see [`assert_panel_boots`](crate::testing::assert_panel_boots)), and of its files disks, which
    /// the final configuration names.
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let panel = app.resolve::<Self>().await?;
        let mounted = app.resolve::<Panels>().await?.mount::<U>(Arc::clone(&panel.any));
        panel
            .check_with(Some(app.config()))
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        mounted.map_err(laravel::Error::msg)?;
        for plugin in &panel.registered_plugins {
            plugin.boot(&panel, Some(app.config())).await?;
        }
        for boot in &panel.boot_using {
            boot(&panel).await?;
        }
        Ok(())
    }
}

/// Registers Halogen's commands, `halogen:install` and the `make:halogen-*` generators, with the
/// renderer `R`, without a panel. Add it to a new application's providers to run `halogen:install`,
/// which scaffolds the panel with `R`, as in `HalogenServiceProvider::<R>::new()`. The panel
/// registers the same commands with its own renderer, so this provider is optional once the panel
/// is registered.
pub struct HalogenServiceProvider<R>(PhantomData<fn() -> R>);

impl<R: Renderer> HalogenServiceProvider<R> {
    /// The provider of the commands with the renderer `R`.
    pub fn new() -> Self {
        Self(PhantomData)
    }
}

impl<R: Renderer> Default for HalogenServiceProvider<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Renderer> ServiceProvider for HalogenServiceProvider<R> {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.instance(PanelRenderer::of::<R>());
    }
}

impl<U> Clone for AnyPanel<U> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            root: self.root,
            bound: self.bound.clone(),
            domain: self.domain.clone(),
            path: self.path.clone(),
            brand_name: self.brand_name.clone(),
            branding: self.branding.clone(),
            renderer: self.renderer,
            login: self.login,
            password_reset: self.password_reset,
            registration: self.registration,
            guest_access: self.guest_access,
            email_change: self.email_change,
            social_login: self.social_login.clone(),
            impersonation: self.impersonation,
            password_confirmation_timeout: self.password_confirmation_timeout,
            auth_slugs: self.auth_slugs.clone(),
            revealable_passwords: self.revealable_passwords,
            verification: self.verification,
            profile: self.profile,
            multi_factor_authentication: self.multi_factor_authentication.clone(),
            encrypt_history: self.encrypt_history,
            database_transactions: self.database_transactions,
            create_page_redirect: self.create_page_redirect,
            edit_page_redirect: self.edit_page_redirect,
            access: self.access.clone(),
            admits_any_user: self.admits_any_user,
            resources: self.resources.clone(),
            resource_slugs: self.resource_slugs.clone(),
            pages: self.pages.clone(),
            dashboard: self.dashboard.clone(),
            home_url: self.home_url.clone(),
            asset_modules: self.asset_modules.clone(),
            render_hooks: self.render_hooks.clone(),
            stylesheets: self.stylesheets.clone(),
            broadcasting: self.broadcasting,
            routes: self.routes.clone(),
            authenticated_routes: self.authenticated_routes.clone(),
            icons: self.icons.clone(),
            navigation_groups: self.navigation_groups.clone(),
            navigation_items: self.navigation_items.clone(),
            navigation_using: self.navigation_using.clone(),
            user_menu_groups: self.user_menu_groups.clone(),
            user_name: self.user_name.clone(),
            user_avatar: self.user_avatar.clone(),
            unsaved_changes_alerts: self.unsaved_changes_alerts,
            density: self.density,
            form_defaults: self.form_defaults,
            shell: self.shell.clone(),
            max_content_width: self.max_content_width,
            simple_page_max_content_width: self.simple_page_max_content_width,
            error_notifications: self.error_notifications.clone(),
            database_notifications: self.database_notifications.clone(),
            database_notifications_polling_interval: self.database_notifications_polling_interval,
            database_notifications_position: self.database_notifications_position,
            activity_log: self.activity_log.clone(),
            discussions: self.discussions.clone(),
            global_search: self.global_search.clone(),
            notifications_position: self.notifications_position,
            saved_views: self.saved_views.clone(),
            collaboration_drafts: self.collaboration_drafts.clone(),
            access_tokens: self.access_tokens.clone(),
            mcp: self.mcp.clone(),
            oauth: self.oauth.clone(),
            middleware: self.middleware.clone(),
            auth_middleware: self.auth_middleware.clone(),
            content_security_policy: Arc::clone(&self.content_security_policy),
            locale: self.locale.clone(),
            locale_resolver: self.locale_resolver.clone(),
            translator: Arc::clone(&self.translator),
            catalogs: self.catalogs.clone(),
            timezone: self.timezone.clone(),
            timezone_resolver: self.timezone_resolver.clone(),
            formatting_locale: self.formatting_locale.clone(),
            formatting_locale_resolver: self.formatting_locale_resolver.clone(),
            checks: self.checks.clone(),
            login_rate_limit: self.login_rate_limit,
            max_pending_upload_bytes: self.max_pending_upload_bytes,
            files_disk: self.files_disk.clone(),
            exports_retention: self.exports_retention,
            allows_public_files_disk: self.allows_public_files_disk,
            has_readiness_route: self.has_readiness_route,
            tenancy: self.tenancy.clone(),
        }
    }
}

impl<U, P: PanelId> Clone for Panel<U, P> {
    fn clone(&self) -> Self {
        Self {
            any: Arc::clone(&self.any),
            plugins: self.plugins.clone(),
            registered_plugins: self.registered_plugins.clone(),
            boot_using: self.boot_using.clone(),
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

/// The renderers whose bundle's route each application has, by the address of its configuration,
/// with a token that its container keeps, so that the entry lives as long as the application: a
/// configuration's address is the application's own only while its token lives.
static BUNDLE_ROUTES: Mutex<Vec<Routed>> = Mutex::new(Vec::new());

/// An application's entry in [`BUNDLE_ROUTES`]: its configuration's address, its token and the IDs
/// of the renderers whose bundle it routes.
type Routed = (usize, Weak<BundleRoutes>, Vec<&'static str>);

/// The token of an application's entry in [`BUNDLE_ROUTES`], which its container keeps.
struct BundleRoutes;

/// Whether the panel that `app` registers adds the route of the bundle of the renderer `id`: the
/// application's first panel with that renderer does, and the others share its route, since the
/// application refuses a route registered twice.
fn routes_bundle(app: &mut Registrar, id: &'static str) -> bool {
    let address = std::ptr::from_ref(app.config()) as usize;
    let mut applications = BUNDLE_ROUTES.lock().unwrap_or_else(PoisonError::into_inner);
    applications.retain(|(_, token, _)| token.strong_count() > 0);
    if let Some((_, _, renderers)) = applications.iter_mut().find(|(other, ..)| *other == address) {
        if renderers.contains(&id) {
            return false;
        }
        renderers.push(id);
        return true;
    }
    let token = Arc::new(BundleRoutes);
    applications.push((address, Arc::downgrade(&token), vec![id]));
    app.instance_as(token);
    true
}

/// The URL of the panel `P`'s own path, from its home route, which names its domain.
fn root<U: Authenticatable + Serialize, P: PanelId>() -> laravel::Result<String> {
    laravel::url::route(crate::http::handlers::dashboard::show::<U, P>, ())
}

/// The key of the request's or the job's panel in the context, its [name](AnyPanel::name), which
/// [`SetLocale`](crate::http::middleware::SetLocale) adds.
pub(crate) const CURRENT: &str = "halogen.panel_type";

/// The [name](AnyPanel::name) of the request's or the job's panel, which the context holds.
pub(crate) fn current_name() -> Option<String> {
    laravel::context::Context::current().and_then(|_| laravel::context::get_hidden::<String>(CURRENT))
}

/// The path of the ID type of the request's or the job's panel, as `halogen::Admin`.
pub(crate) fn current_id() -> Option<String> {
    current_name().map(|name| name.split('@').next().unwrap_or_default().to_owned())
}

/// The key of the own URL of the request's or the job's panel in the context, which
/// [`SetLocale`](crate::http::middleware::SetLocale) adds, and which the URLs of the resources' pages
/// that a run leads to start with.
pub(crate) const CURRENT_URL: &str = "halogen.panel_url";

/// The application's panels, which each adds itself to as it boots: the registry that [`current`]
/// reads, and that keeps two panels from sharing a domain and a path.
#[derive(Default)]
pub(crate) struct Panels(RwLock<Vec<Mounted>>);

/// A panel of the application, its type erased.
struct Mounted {
    user: TypeId,
    key: PanelKey,
    domain: Option<String>,
    path: String,
    panel: Arc<dyn Any + Send + Sync>,
    files: PanelFiles,
    doctor: PanelDoctor,
    discussions: Option<PanelDiscussions>,
}

impl Panels {
    /// Adds `panel`, or says why it can't share the application with the panels before it: one of
    /// its user type with its ID, or one on its domain at its path.
    pub(crate) fn mount<U: Authenticatable + Serialize>(&self, panel: Arc<AnyPanel<U>>) -> Result<(), String> {
        let mut panels = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let path = panel.path.trim_end_matches('/').to_owned();
        let domain = panel.domain.as_deref().map(str::to_ascii_lowercase);
        let key = panel.id;
        let id = key.id;
        for other in panels.iter() {
            if other.user == TypeId::of::<U>() && other.key.id == id {
                return Err(format!(
                    "two panels of the users `{}` have the ID `{id}`: give each its own with `.id::<W>()`",
                    short_name::<U>()
                ));
            }
            if other.domain == domain && other.path == path {
                let host = domain
                    .as_deref()
                    .map_or_else(String::new, |domain| format!(" on `{domain}`"));
                let at = if path.is_empty() { "/" } else { &path };
                return Err(format!(
                    "the panels `{}` and `{id}` are both at `{at}`{host}: give each its own path or domain",
                    other.key.id,
                ));
            }
        }
        panels.push(Mounted {
            user: TypeId::of::<U>(),
            key,
            domain,
            path,
            files: PanelFiles::of(&panel),
            doctor: PanelDoctor::of(&panel),
            discussions: PanelDiscussions::of(&panel),
            panel,
        });
        Ok(())
    }

    /// What `halogen:prune` cleans of each panel, in the order they booted.
    pub(crate) fn files(&self) -> Vec<PanelFiles> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels.iter().map(|panel| panel.files.clone()).collect()
    }

    /// The checkup of each panel, with its ID, in the order they booted.
    pub(crate) fn doctors(&self) -> Vec<(&'static str, PanelDoctor)> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .map(|panel| (panel.key.id, panel.doctor.clone()))
            .collect()
    }

    /// What delivers the discussions' notifications of the panel that a delivery names `name`.
    pub(crate) fn discussions(&self, name: &str) -> Option<PanelDiscussions> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter_map(|panel| panel.discussions.as_ref())
            .find(|discussions| discussions.is(name))
            .cloned()
    }

    /// The panels of the users `U`, in the order they booted.
    pub(crate) fn all<U: Send + Sync + 'static>(&self) -> Vec<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .filter_map(|panel| Arc::clone(&panel.panel).downcast().ok())
            .collect()
    }

    /// The panel of the users `U` whose ID type's path is `name`, or without one, the first that
    /// booted.
    pub(crate) fn find<U: Send + Sync + 'static>(&self, name: Option<&str>) -> Option<Arc<AnyPanel<U>>> {
        let panels = self.0.read().unwrap_or_else(PoisonError::into_inner);
        panels
            .iter()
            .filter(|panel| panel.user == TypeId::of::<U>())
            .find(|panel| name.is_none_or(|name| panel.key.name == name))
            .and_then(|panel| Arc::clone(&panel.panel).downcast().ok())
    }
}

/// The panel of the users `U` that serves the current request, or whose request dispatched the
/// current job, for the code that doesn't know its type: an action's handler, a page's hook or a
/// queued run. Outside a panel's request, the panel of `U` that booted first.
///
/// # Errors
///
/// Fails when the application has no panel of the users `U`.
pub(crate) async fn current<U: Send + Sync + 'static>() -> laravel::Result<Arc<AnyPanel<U>>> {
    let name = current_id();
    let panels = laravel::resolve::<Panels>().await?;
    panels
        .find::<U>(name.as_deref())
        .ok_or_else(|| laravel::Error::msg(format!("no panel of the users `{}` is registered", short_name::<U>())))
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
}
