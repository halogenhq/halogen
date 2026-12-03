use std::any::TypeId;
use std::fmt::Display;
use std::sync::Arc;
use std::time::Duration;

use laravel::auth::{Ability, Authenticatable, MustVerifyEmail};
use laravel::container::{Container, Registrar};
use laravel::embed::Embedded;
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoMiddleware, MiddlewareGroup, Request};
use laravel::mail::Address;
use laravel::routing::Router;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::branding::{Branding, Colors};
use crate::csp::{ContentSecurityPolicy, SendContentSecurityPolicy};
use crate::custom::{CustomPage, RegisteredPage};
use crate::dashboard::{AnyDashboard, Dashboard, RegisteredDashboard};
use crate::database_notifications::DatabaseNotificationStore;
use crate::database_notifications::store::{self, UserNotifications};
use crate::http::handlers::password_resets;
use crate::http::handlers::verification::Verification;
use crate::i18n::{self, Translator};
use crate::navigation::{MenuItem, NavigationGroup, NavigationItem};
use crate::page::{AnyPage, Page, Registered};
use crate::resource::{BoxAbility, Resource};
use crate::schema::{self, ActionItem, Icon};

const ASSETS: Embedded = laravel::embed!("dist");

/// The panel's own paths, which a resource's or a page's routes would collide with.
const RESERVED_SLUGS: [&str; 8] = [
    "login",
    "logout",
    "uploads",
    "forgot-password",
    "reset-password",
    "verify-email",
    "password",
    "database-notifications",
];

/// How often the bell reloads the unread count, as Filament's `DatabaseNotifications::$pollingInterval`.
const DATABASE_NOTIFICATIONS_POLLING_INTERVAL: Duration = Duration::from_secs(30);

/// An admin panel, mounted at `/admin` by default, for users of the host's session guard.
pub struct Panel<U> {
    pub(crate) path: &'static str,
    pub(crate) brand_name: &'static str,
    pub(crate) branding: Branding,
    pub(crate) login: bool,
    /// The guest routes of the password reset, which [`password_reset`](Self::password_reset) adds.
    pub(crate) password_reset: Option<fn(&mut Router)>,
    pub(crate) verification: Option<Verification<U>>,
    pub(crate) profile: Option<Profile>,
    pub(crate) encrypt_history: bool,
    pub(crate) database_transactions: bool,
    pub(crate) access: BoxAbility<U>,
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
    pub(crate) pages: Vec<Arc<dyn AnyPage<U>>>,
    pub(crate) dashboard: Option<Arc<dyn AnyDashboard<U>>>,
    pub(crate) asset_modules: Vec<&'static str>,
    pub(crate) navigation_groups: Vec<NavigationGroup>,
    pub(crate) navigation_items: Vec<NavigationItem<U>>,
    pub(crate) user_menu_items: Vec<MenuItem<U>>,
    pub(crate) user_name: Option<BoxUserName<U>>,
    pub(crate) user_avatar: Option<BoxUserAvatar<U>>,
    pub(crate) unsaved_changes_alerts: bool,
    /// The store of the users' notifications, which [`database_notifications`](Self::database_notifications) chose.
    pub(crate) database_notifications: Option<Arc<dyn UserNotifications<U>>>,
    pub(crate) database_notifications_polling_interval: Option<Duration>,
    pub(crate) middleware: MiddlewareGroup,
    pub(crate) auth_middleware: MiddlewareGroup,
    pub(crate) content_security_policy: Arc<ContentSecurityPolicy>,
    pub(crate) locale: &'static str,
    pub(crate) locale_resolver: Option<BoxLocaleResolver<U>>,
    pub(crate) translator: Arc<Translator>,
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
/// The name that the panel shows for a user.
pub(crate) type BoxUserName<U> = Arc<dyn Fn(&U) -> String + Send + Sync>;
/// The URL of a user's avatar, if they have one.
pub(crate) type BoxUserAvatar<U> = Arc<dyn Fn(&U) -> Option<String> + Send + Sync>;

impl<U: Authenticatable + Serialize> Panel<U> {
    /// Creates a panel that lets in the users the `access` policy method allows, such as
    /// `AdminPolicy::view_panel`. Pass [`any_user`] to let in every logged-in user.
    pub fn new<F, M>(access: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self {
            path: "/admin",
            brand_name: "Admin",
            branding: Branding::default(),
            login: true,
            password_reset: None,
            verification: None,
            profile: None,
            encrypt_history: true,
            database_transactions: false,
            access: BoxAbility::new(access),
            resources: Vec::new(),
            pages: Vec::new(),
            dashboard: None,
            asset_modules: Vec::new(),
            navigation_groups: Vec::new(),
            navigation_items: Vec::new(),
            user_menu_items: Vec::new(),
            user_name: None,
            user_avatar: None,
            unsaved_changes_alerts: false,
            database_notifications: None,
            database_notifications_polling_interval: Some(DATABASE_NOTIFICATIONS_POLLING_INTERVAL),
            middleware: MiddlewareGroup::new(),
            auth_middleware: MiddlewareGroup::new(),
            content_security_policy: Arc::default(),
            locale: i18n::FALLBACK,
            locale_resolver: None,
            translator: Arc::default(),
        }
    }

    /// The URL path the panel serves under, `/admin` unless set.
    pub fn path(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    /// Names the panel in the sidebar and the page titles. It defaults to "Admin".
    pub fn brand_name(mut self, brand_name: &'static str) -> Self {
        self.brand_name = brand_name;
        self
    }

    /// Shows the logo at `url`, such as `/images/logo.svg`, instead of the brand name in the sidebar and
    /// on the login page. The brand name stays its text alternative and the page titles' suffix.
    pub fn brand_logo(mut self, url: &'static str) -> Self {
        self.branding.logo = Some(url);
        self
    }

    /// Shows the logo at `url` in dark mode instead of the [`brand_logo`](Self::brand_logo).
    pub fn dark_mode_brand_logo(mut self, url: &'static str) -> Self {
        self.branding.dark_mode_logo = Some(url);
        self
    }

    /// The logo's height, a CSS length such as `2rem`. It defaults to `1.5rem`.
    pub fn brand_logo_height(mut self, height: &'static str) -> Self {
        self.branding.logo_height = Some(height);
        self
    }

    /// The icon that browsers show in the panel's tabs, at `url`, such as `/favicon.svg`.
    pub fn favicon(mut self, url: &'static str) -> Self {
        self.branding.favicon = Some(url);
        self
    }

    /// Replaces some of the theme's colors, such as the primary color, in light and dark mode.
    pub fn colors(mut self, colors: Colors) -> Self {
        self.branding.colors = colors;
        self
    }

    /// Adds the stylesheet at `url`, such as `/css/admin.css`, after Halogen's own, so that it can
    /// override any of the theme's CSS variables under `:root` and `.dark`, such as `--radius` or
    /// `--sidebar`. The [`colors`](Self::colors) apply after it.
    pub fn theme_stylesheet(mut self, url: &'static str) -> Self {
        self.branding.theme_stylesheet = Some(url);
        self
    }

    /// Sends guests to the application's own login page, marked `#[laravel::auth::page(login)]`,
    /// instead of the panel's.
    pub fn without_login(mut self) -> Self {
        self.login = false;
        self
    }

    /// Lets users who forgot their password reset it, from a "Forgot password?" link on the login
    /// page: `{panel}/forgot-password` emails a link to `{panel}/reset-password/{token}` to the user
    /// who logs in as the address given, when the panel's access rule lets them in. Every request
    /// gets the same answer, so the page doesn't tell who has an account.
    ///
    /// The email is laravel-rust's `ResetPasswordEmail`, which the queue sends, so a worker must run,
    /// and the user type must convert into a mail [`Address`]. A link works once, for 60 minutes, and
    /// a reset logs the user out of their other sessions.
    pub fn password_reset(mut self) -> Self
    where
        for<'a> &'a U: Into<Address>,
    {
        self.password_reset = Some(password_resets::routes::<U>);
        self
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
        self.verification = Some(Verification::new());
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

    /// Shows the panel in `locale`, a BCP 47 tag such as `vi` or `pt-BR`. It defaults to `en`, the
    /// locale of the messages that Halogen ships; another needs its messages from
    /// [`translations`](Self::translations), or the panel fails to boot. `<html lang dir>` follows the
    /// locale, and the catalog's `layout.direction` message sets the direction, `ltr` or `rtl`.
    pub fn locale(mut self, locale: &'static str) -> Self {
        self.locale = locale;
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
    /// # Panics
    ///
    /// When `locale` isn't a language tag, or `json` isn't an object of strings, or names a key that
    /// Halogen has no message for, so that a misspelt key fails at boot.
    pub fn translations(mut self, locale: &str, json: &str) -> Self {
        Arc::make_mut(&mut self.translator).add(locale, json);
        self
    }

    /// Adds a resource.
    ///
    /// # Panics
    ///
    /// When one of the resource's labels is empty, so that the panel fails to boot: its navigation
    /// label, or the label of a form field or entry, a column, a filter or an action. Assistive
    /// technology names a control by its label, so a control without one can't be told apart. And
    /// when a relationship select of an action's modal has none of the same column and title in the
    /// form, whose records it chooses among. And when its slug is another resource's or a page's, or
    /// one of the panel's own paths, such as `login` or `verify-email`, whose routes would shadow it.
    pub fn resource<R: Resource<U> + 'static>(mut self, resource: R) -> Self {
        let schema = resource.schema();
        let name = std::any::type_name::<R>().rsplit("::").next().unwrap_or_default();
        let slug = resource.slug();
        assert!(
            self.is_free(slug),
            "{name}'s slug `{slug}` is taken: give it another with `#[halogen::resource(slug = \"..\")]`"
        );
        let unlabeled = unlabeled(&schema);
        if !unlabeled.is_empty() {
            panic!(
                "{name} has an empty label on {}: give each a label, as in `.label(\"Title\")`",
                unlabeled.join(", "),
            );
        }
        let unrelated = crate::action::unrelated_selects(&schema);
        if !unrelated.is_empty() {
            panic!(
                "{name}'s form has no relationship select of the same column and title as {}: an action's \
                 relationship select chooses among the records that the form's does",
                unrelated.join(", "),
            );
        }
        self.resources.push(Arc::new(resource));
        self
    }

    /// Adds the schema page `P`, which `#[halogen::page]` declares, at its slug under the panel, with
    /// an item in the sidebar unless it opts out.
    ///
    /// # Panics
    ///
    /// When its title or the label of a field or entry of its form, or of a header action or its
    /// modal's fields, is empty, when its form can't be submitted (see [`Page`]), and when its slug is a resource's or another page's, or one of the
    /// panel's own paths, such as `login` or `verify-email`.
    pub fn page<P: Page<User = U>>(mut self) -> Self {
        let page = Registered::<P>::new();
        let name = std::any::type_name::<P>().rsplit("::").next().unwrap_or_default();
        assert!(
            self.is_free(P::SLUG),
            "{name}'s slug `{}` is taken: give it another with `#[halogen::page(slug = \"..\")]`",
            P::SLUG,
        );
        let schema = page.schema();
        let mut unlabeled = Vec::new();
        if is_blank(&schema.title) {
            unlabeled.push("its title".to_owned());
        }
        for component in &schema.form.components {
            unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
        }
        unlabeled_actions(&schema.header_actions, &mut unlabeled);
        if !unlabeled.is_empty() {
            panic!(
                "{name} has an empty label on {}: give each a label, as in `.label(\"Title\")`",
                unlabeled.join(", "),
            );
        }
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
    /// # Panics
    ///
    /// As [`page`](Self::page) does.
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
    /// # Panics
    ///
    /// When its title or component is empty, when its component is in Halogen's own `Halogen/`
    /// namespace, and when its slug is a resource's or another page's, or one of the panel's own
    /// paths, such as `login` or `verify-email`.
    pub fn custom_page<P: CustomPage<User = U>>(mut self) -> Self {
        let page = RegisteredPage::<P>::new();
        let name = std::any::type_name::<P>().rsplit("::").next().unwrap_or_default();
        assert!(
            self.is_free(P::SLUG),
            "{name}'s slug `{}` is taken: give it another `SLUG`",
            P::SLUG,
        );
        assert!(!is_blank(P::TITLE), "{name} has an empty title: give it a `TITLE`");
        self.pages.push(Arc::new(page));
        self
    }

    /// Shows the dashboard `D`, its widgets and their filters, on the panel's home page, rather than
    /// links to its pages.
    ///
    /// # Panics
    ///
    /// When the label of a field of its filters is empty, or its filters' form can't be validated
    /// (see [`Dashboard`]), or it lists a widget twice.
    pub fn dashboard<D: Dashboard<User = U>>(mut self) -> Self {
        let dashboard = RegisteredDashboard::<D>::new();
        let name = std::any::type_name::<D>().rsplit("::").next().unwrap_or_default();
        let mut unlabeled = Vec::new();
        for component in dashboard.schema().filters.iter().flat_map(|form| &form.components) {
            unlabeled_fields(&component.component, &component.props, "the filters", &mut unlabeled);
        }
        if !unlabeled.is_empty() {
            panic!(
                "{name} has an empty label on {}: give each a label, as in `.label(\"From\")`",
                unlabeled.join(", "),
            );
        }
        self.dashboard = Some(Arc::new(dashboard));
        self
    }

    /// Loads the host's ES module at `url`, such as `/build/halogen-extensions.js`, before the first
    /// page of the panel's layout. The module registers the components of the host's
    /// [`custom`](crate::custom) fields, columns, entries and pages:
    ///
    /// ```js
    /// import { lazy } from 'react';
    /// import { registerHalogenComponent, registerHalogenPage } from '@halogenhq/react/registry';
    ///
    /// registerHalogenComponent('MapPicker', lazy(() => import('./map-picker')));
    /// registerHalogenPage('Reports', () => import('./reports'));
    /// ```
    ///
    /// The page maps `react`, `react/jsx-runtime`, `react-dom`, `@inertiajs/react`,
    /// `@halogenhq/react` and `@halogenhq/react/registry` to the panel's own copies with an import
    /// map, so the host builds the module with those left external, and its components share the
    /// panel's React, Inertia and form state.
    pub fn asset_module(mut self, url: &'static str) -> Self {
        self.asset_modules.push(url);
        self
    }

    /// Whether no resource, page or route of the panel's own takes `slug`.
    fn is_free(&self, slug: &str) -> bool {
        !RESERVED_SLUGS.contains(&slug)
            && self.resources.iter().all(|other| other.slug() != slug)
            && self.pages.iter().all(|other| other.slug() != slug)
    }

    /// Orders the sidebar's groups, and gives them their icons and whether they collapse. A group that
    /// a resource or item names but this leaves out follows these, with neither.
    pub fn navigation_groups(mut self, groups: impl IntoIterator<Item = NavigationGroup>) -> Self {
        self.navigation_groups = groups.into_iter().collect();
        self
    }

    /// Adds a link to the sidebar besides the resources', such as to a page of the application.
    ///
    /// # Panics
    ///
    /// When the item has no [`url`](NavigationItem::url), so that the panel fails to boot.
    pub fn navigation_item(mut self, item: NavigationItem<U>) -> Self {
        assert!(
            item.has_url(),
            "a navigation item has no URL: give it one, as in `NavigationItem::new(\"Reports\").url(\"/reports\")`"
        );
        self.navigation_items.push(item);
        self
    }

    /// Adds links to the user menu, such as to the user's profile, above its appearance choice.
    ///
    /// # Panics
    ///
    /// When an item has no [`url`](MenuItem::url), so that the panel fails to boot.
    pub fn user_menu_items(mut self, items: impl IntoIterator<Item = MenuItem<U>>) -> Self {
        for item in items {
            assert!(
                item.has_url(),
                "a user menu item has no URL: give it one, as in `MenuItem::new(\"Profile\").url(\"/profile\")`"
            );
            self.user_menu_items.push(item);
        }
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
    /// [`database_notifications`](Self::database_notifications). It defaults to 30 seconds.
    ///
    /// # Panics
    ///
    /// When `interval` is shorter than a millisecond.
    #[track_caller]
    pub fn database_notifications_polling_interval(mut self, interval: Duration) -> Self {
        assert!(
            interval.as_millis() > 0,
            "the database notifications can't poll more often than every millisecond"
        );
        self.database_notifications_polling_interval = Some(interval);
        self
    }

    /// Reloads the unread count of the users' [`database_notifications`](Self::database_notifications)
    /// only with each page, never on a timer.
    pub fn without_database_notifications_polling(mut self) -> Self {
        self.database_notifications_polling_interval = None;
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

    /// The message of `key` in the request's locale, with its `:name` placeholders replaced.
    pub(crate) fn trans(&self, key: &str, replacements: &[(&str, &dyn Display)]) -> String {
        i18n::replace(self.translator.message(&i18n::locale(), key), replacements)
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
        Ok(self.translator.negotiate(self.locale).unwrap_or(i18n::FALLBACK))
    }

    pub(crate) fn url(&self, path: &str) -> String {
        laravel::url::to(&format!("{}{path}", self.path))
    }

    /// The page where users log in: the panel's, or else the application's.
    pub(crate) fn login_url(&self) -> String {
        if self.login {
            self.url("/login")
        } else {
            laravel::url::to("/")
        }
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

    pub(crate) fn find(&self, slug: &str) -> laravel::Result<&Arc<dyn Resource<U>>> {
        self.resources
            .iter()
            .find(|r| r.slug() == slug)
            .ok_or_else(|| laravel::abort(404))
    }

    /// The panel's resource of the model whose `TypeId` is `model`.
    pub(crate) fn resource_of(&self, model: TypeId) -> Option<&Arc<dyn Resource<U>>> {
        self.resources.iter().find(|resource| resource.model() == model)
    }

    /// The resources of the related models of `resource`'s relationships that the panel has, by
    /// foreign key column, whatever the user may see of them: their query scopes bound the records
    /// a write may choose.
    pub(crate) fn related_resources(&self, resource: &dyn Resource<U>) -> Vec<(&'static str, &dyn Resource<U>)> {
        resource
            .relationships()
            .into_iter()
            .filter_map(|(field, model)| {
                let related = self.resources.iter().find(|r| r.model() == model)?;
                Some((field, &**related))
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
            Some((_, related)) if related.can_view_any(user).await? => Ok(Some(related)),
            _ => Ok(None),
        }
    }
}

impl<U: Authenticatable + Serialize> ServiceProvider for Panel<U> {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        app.views().namespace("halogen", laravel::embed!("resources/views"));
        app.routing().assets("halogen", ASSETS);
        app.instance(self.clone());
        if let Some(store) = &self.database_notifications {
            store.register(app);
        }

        // The policy's nonce comes first in the host's middleware, which may read it.
        let mut panel = self.clone();
        panel.middleware = MiddlewareGroup::new()
            .with(SendContentSecurityPolicy(Arc::clone(&self.content_security_policy)))
            .with(self.middleware.clone());
        app.routing().routes(move |route| crate::routes::routes(route, &panel));
    }

    /// Fails, naming the resource and the relation, when a relation manager manages a model that the
    /// panel has no resource for, since that resource scopes and authorizes the manager's records, and
    /// likewise when a has-many repeater writes such a model's records, which it authorizes.
    async fn boot(&self, _app: &Container) -> laravel::Result<()> {
        for resource in &self.resources {
            for field in resource.form_fields() {
                let has_many = field.items().and_then(|items| items.has_many());
                if has_many.is_some_and(|has_many| self.resource_of(has_many.related_model()).is_none()) {
                    return Err(laravel::Error::msg(format!(
                        "the `{}` resource's `{}` repeater writes records of a model that the panel has no resource \
                         for: add that model's resource, whose policy authorizes each of the repeater's writes",
                        resource.slug(),
                        field.name(),
                    )));
                }
            }
            for manager in resource.relation_managers() {
                let manager = manager.manager();
                if self.resource_of(manager.related_model()).is_none() {
                    return Err(laravel::Error::msg(format!(
                        "the `{}` resource's relation manager of `{}` manages records of a model that the panel has \
                         no resource for: add that model's resource, whose query scope and policy the manager's \
                         records keep to",
                        resource.slug(),
                        manager.relationship(),
                    )));
                }
            }
        }
        self.translator.panel_locale(self.locale).map(drop)
    }
}

/// Registers Halogen's commands, `halogen:install`, `make:halogen-resource`,
/// `make:halogen-relation-manager`, `make:halogen-page` and `make:halogen-component`, without a panel. Add it to a new application's providers to
/// run `halogen:install`, which scaffolds the panel. The panel registers the same commands, so this
/// provider is optional once the panel is registered.
pub struct HalogenServiceProvider;

impl ServiceProvider for HalogenServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

impl<U> Clone for Panel<U> {
    fn clone(&self) -> Self {
        Self {
            path: self.path,
            brand_name: self.brand_name,
            branding: self.branding.clone(),
            login: self.login,
            password_reset: self.password_reset,
            verification: self.verification,
            profile: self.profile,
            encrypt_history: self.encrypt_history,
            database_transactions: self.database_transactions,
            access: self.access.clone(),
            resources: self.resources.clone(),
            pages: self.pages.clone(),
            dashboard: self.dashboard.clone(),
            asset_modules: self.asset_modules.clone(),
            navigation_groups: self.navigation_groups.clone(),
            navigation_items: self.navigation_items.clone(),
            user_menu_items: self.user_menu_items.clone(),
            user_name: self.user_name.clone(),
            user_avatar: self.user_avatar.clone(),
            unsaved_changes_alerts: self.unsaved_changes_alerts,
            database_notifications: self.database_notifications.clone(),
            database_notifications_polling_interval: self.database_notifications_polling_interval,
            middleware: self.middleware.clone(),
            auth_middleware: self.auth_middleware.clone(),
            content_security_policy: Arc::clone(&self.content_security_policy),
            locale: self.locale,
            locale_resolver: self.locale_resolver.clone(),
            translator: Arc::clone(&self.translator),
        }
    }
}

/// What has an empty label in a resource's schema, such as "the form field `title` (TextInput)".
fn unlabeled(schema: &schema::Resource) -> Vec<String> {
    let mut unlabeled = Vec::new();
    if is_blank(&schema.navigation_label) {
        unlabeled.push("its navigation label".to_owned());
    }
    for component in &schema.form.components {
        unlabeled_fields(&component.component, &component.props, "the form", &mut unlabeled);
    }
    let table = &schema.table;
    for column in table.columns.iter().filter(|column| is_blank(&column.label)) {
        unlabeled.push(format!("the column `{}`", column.name));
    }
    for filter in table.filters.iter().filter(|filter| is_blank(&filter.label)) {
        unlabeled.push(format!("the filter `{}`", filter.name));
    }
    for items in [&table.record_actions, &table.toolbar_actions, &table.header_actions] {
        unlabeled_actions(items, &mut unlabeled);
    }
    unlabeled
}

/// Adds the actions of `items` with an empty label to `unlabeled`, and the fields of their modals.
fn unlabeled_actions(items: &[ActionItem], unlabeled: &mut Vec<String>) {
    let actions = items.iter().flat_map(|item| match item {
        ActionItem::Action(action) => std::slice::from_ref(&**action),
        ActionItem::Group(group) => &group.group[..],
    });
    for action in actions {
        let owner = format!("the action `{}`", action.name);
        for component in action.schema.iter().flatten() {
            unlabeled_fields(
                &component.component,
                &component.props,
                &format!("{owner}'s modal"),
                unlabeled,
            );
        }
        if is_blank(&action.label) {
            unlabeled.push(owner);
        }
    }
}

/// Adds a form component to `unlabeled` when it is a field or entry with an empty label, and its
/// children when it is a layout. A `Hidden` field shows nothing, so it needs no label.
fn unlabeled_fields(component: &str, props: &Map<String, Value>, owner: &str, unlabeled: &mut Vec<String>) {
    if let (Some(Value::String(name)), Some(Value::String(label))) = (props.get("name"), props.get("label"))
        && component != "Hidden"
        && is_blank(label)
    {
        unlabeled.push(format!("{owner}'s `{name}` ({component})"));
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            unlabeled_fields(component, props, owner, unlabeled);
        }
    }
}

fn is_blank(label: &str) -> bool {
    label.trim().is_empty()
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
    use crate::entries::TextEntry;
    use crate::form::{Form, Hidden, Section, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::schema::{Action, ActionGroup, Component};
    use crate::table::{Table, TernaryFilter, TextColumn};

    fn resource(form: Form<Post>, table: Table<Post>) -> schema::Resource {
        schema::Resource {
            navigation_label: "Posts".into(),
            form: form.to_schema(),
            table: table.to_schema(),
            ..schema::Resource::default()
        }
    }

    fn action(name: &str, label: &str) -> Action {
        Action {
            name: name.into(),
            label: label.into(),
            ..Action::default()
        }
    }

    #[test]
    fn labels_default_to_the_column_names() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Section::new("Details").schema((TextEntry::new(Post::CREATED_AT),)),
        ));
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE),))
            .filters((TernaryFilter::new(Post::PUBLISHED),));
        assert!(unlabeled(&resource(form, table)).is_empty());
    }

    #[test]
    fn empty_labels_are_named_wherever_they_are() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).label(""),
            Hidden::new(Post::VIEWS).label(""),
            Section::new("Details").schema((TextEntry::new(Post::CREATED_AT).label("  "),)),
        ));
        let table = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).label(""),))
            .filters((TernaryFilter::new(Post::PUBLISHED).label(""),));
        let mut schema = resource(form, table);
        schema.navigation_label = String::new();
        let input = Component {
            component: "TextInput".into(),
            props: [("name".into(), "reason".into()), ("label".into(), "".into())]
                .into_iter()
                .collect(),
        };
        schema.table.record_actions = vec![
            Action {
                schema: Some(vec![input]),
                ..action("publish", "Publish")
            }
            .into(),
            ActionItem::Group(ActionGroup {
                group: vec![action("archive", "")],
                ..ActionGroup::default()
            }),
        ];

        assert_eq!(
            unlabeled(&schema),
            [
                "its navigation label",
                "the form's `title` (TextInput)",
                "the form's `created_at` (TextEntry)",
                "the column `title`",
                "the filter `published`",
                "the action `publish`'s modal's `reason` (TextInput)",
                "the action `archive`",
            ]
        );
    }
}
