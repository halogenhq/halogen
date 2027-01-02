use std::sync::Arc;

use ::inertia::ssr::HttpGateway;
use laravel::http::Request;
use laravel::inertia::{self, Config, IntoProp, LiveListener, Props, RootPage, props};
use laravel::view::Html;
use serde_json::{Map, Value};

use crate::accounts::impersonation::{self, Impersonation};
use crate::accounts::{confirmation, idle};
use crate::database_notifications::store::UserNotifications;
use crate::http::middleware::share_navigation::Viewer;
use crate::http::middleware::{appearance, is_dark, is_held, request_user};
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::panel::attribute;
use crate::plugin::{Shown, Stylesheet, Versioned};
use crate::{Admin, AssetModule, Panel, PanelId, PanelUser, i18n, icon_nodes, navigation, render_hook, schema};

// What the root view writes before the app runs: the document's direction, and the words of its shell.
const SHELL_MESSAGES: [(&str, &str); 7] = [
    ("direction", "layout.direction"),
    ("dashboard_title", "pages.dashboard.title"),
    ("login_title", "auth.login.title"),
    ("login_email", "auth.login.fields.email"),
    ("login_password", "auth.login.fields.password"),
    ("login_remember", "auth.login.fields.remember"),
    ("login_submit", "auth.login.actions.login"),
];

// The panel, with the members of its shared `panel` prop that no request changes, as JSON.
pub(crate) struct HandleInertiaRequests<U, P: PanelId = Admin>(Panel<U, P>, Vec<(String, Arc<Value>)>);

// What `share` gives every page.
pub(crate) const SHARED_PROPS: [&str; 9] = [
    "auth",
    "databaseNotifications",
    "navigationBadges",
    "pageHookProps",
    "panel",
    "queuedRuns",
    "renderHookProps",
    "tenants",
    "unreadDatabaseNotificationsCount",
];

impl<U: PanelUser, P: PanelId> inertia::Middleware for HandleInertiaRequests<U, P> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        // A panel without a renderer fails its boot and registers no routes.
        let renderer = self
            .0
            .renderer
            .ok_or_else(|| laravel::Error::msg("the panel has no renderer"))?;
        // The theme's class, which `RequestContext` picks, so that a dark page paints dark.
        let class = if is_dark() { "h-full dark" } else { "h-full" };
        let url = |file| Html::raw(attribute(&renderer.url(file)));
        let chunks = renderer.chunks(&page.page().component);
        let shown = Shown::of(&page.page().component, &page.page().props);
        let painted = Painted::of(&page.page().component, &page.page().props);
        // Beside the bundle, since the app renders no page before it has the messages.
        let preloads: Vec<String> = std::iter::once(self.0.catalog_url()).chain(chunks.preloads).collect();
        SHELL_MESSAGES
            .into_iter()
            .fold(page.view("halogen::app"), |view, (name, key)| {
                view.with_html(name, Html::raw(attribute(&self.0.trans(key, &[]))))
            })
            .with_html("login_idle", Html::raw(attribute(&self.idle_reason(page))))
            .with_html("page_title", Html::raw(attribute(&painted.title)))
            .with_html("page_width", Html::raw(attribute(painted.width)))
            .with_html("form_width", Html::raw(attribute(painted.form_width)))
            .with_html(
                "hangs_on_form",
                Html::raw(if painted.hangs_on_form { "true" } else { "" }),
            )
            .with_html("class", Html::raw(class))
            .with_html("fonts", url("fonts.css"))
            .with_html("stylesheet", self.stylesheets(&renderer, &shown))
            .with_html("branding", self.0.branding.head(self.0.url_prefix(), is_dark()))
            .with_html("appearance", Html::raw(appearance()))
            .with_html(
                "asset_modules",
                crate::plugin::head(&self.versioned_modules(&shown), &renderer),
            )
            // The markup that the server rendered stands where the shell would.
            .with_html(
                "shell",
                Html::raw(if page.ssr() { "" } else { shell(&page.page().component) }),
            )
            .with_html("preloads", links(r#"rel="modulepreload""#, &preloads))
            // A module's import is a CORS request, which reuses a prefetch only of the same mode.
            .with_html(
                "prefetches",
                links(r#"rel="prefetch" as="script" crossorigin"#, &chunks.prefetches),
            )
            .with_html("script", url("app.js"))
            // Laravel's script that reloads the page once the application restarts.
            .with_html(
                "reload",
                match crate::csp::dev_server() {
                    Some(_) => laravel::view::vite(std::iter::empty::<&str>()),
                    None => Html::raw(""),
                },
            )
            .render()
    }

    /// The panel's asset version (see [`AnyPanel::asset_version`]).
    fn version(&self) -> Option<String> {
        self.0.asset_version()
    }

    /// The props of every page, [`SHARED_PROPS`]. Each prop that reads more than the panel and the user is a closure,
    /// which runs only when the visit asks for its prop: a partial reload, such as the bell's, computes
    /// none of the others.
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        boxed(|| self.shared_props(request)).await
    }

    fn configure(&self, config: Config) -> Config {
        let config = config.encrypt_history(self.0.auth.encrypt_history);
        // `INERTIA_SSR` is the application's, whose server may render its own pages alone.
        if self.0.http.ssr || !laravel::config().inertia.ssr {
            return config;
        }
        config.ssr(HttpGateway::new().enabled(false))
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}

impl<U: PanelUser, P: PanelId> HandleInertiaRequests<U, P> {
    // Why the login page shows, where a limit of the panel ended the login.
    fn idle_reason(&self, page: &RootPage<'_>) -> String {
        if page.page().props.get("hasExpired").is_some() {
            return self.0.trans("auth.login.expired", &[]);
        }
        let limit = page.page().props.get("idleTimeout").and_then(Value::as_u64);
        limit.map_or_else(String::new, |seconds| {
            let minutes = usize::try_from(seconds / 60).unwrap_or(usize::MAX);
            self.0.trans_choice("auth.login.idle", minutes)
        })
    }

    async fn shared_props(&self, request: &Request) -> laravel::Result<Props> {
        // A request that maintenance holds gets its page without the user, the guests' sidebar or a home
        // that the host works out, none of which a migration may fail.
        let held = is_held(request);
        let user = request_user::<U>(request).await?;
        let viewer = Viewer::of(&self.0, request).await?;
        let member = viewer.as_ref().and_then(Viewer::member).cloned();
        let attributes = user.as_ref().map(serde_json::to_value).transpose()?;
        // The tenant that the route names, which `IdentifyTenant` identifies after this runs: the lazy
        // props below read the identified one.
        let route = request.current_route();
        let tenant_segment = route
            .and_then(|route| route.param("tenant"))
            .filter(|_| self.0.tenancy.is_enabled());
        let outside_tenant = self.0.tenancy.is_enabled() && tenant_segment.is_none();
        // A tenant's channels are authorized under the tenant's path, or on its host past the panel's.
        let channels_path = match (tenant_segment, &self.0.tenancy.domain) {
            (Some(segment), None) => format!(
                "{}{}",
                self.0.url_prefix(),
                crate::tenancy::tenant_path(self.0.tenancy.route_prefix.as_deref(), segment)
            ),
            _ => self.0.path.to_string(),
        };
        let has_badges = member
            .as_ref()
            .is_some_and(|user| navigation::has_badges(&self.0, user, !outside_tenant));
        let error_notifications = self.0.notifications.errors.statuses();
        let render_hooks =
            render_hook::visible(&self.0.assets.render_hooks, &self.0.resource_slugs, member.as_ref()).await?;
        // The browser connects for a user the panel lets in.
        let broadcasting = member
            .as_ref()
            .filter(|_| self.0.http.broadcasting)
            .and_then(|_| crate::broadcast::connection(&laravel::config(), &channels_path));
        // The palette searches the records of a user the panel lets in, under a tenant in a panel
        // with tenants.
        let global_search = member
            .as_ref()
            .filter(|_| !outside_tenant)
            .and_then(|_| self.0.global_search_schema());
        // A user the panel lets in opens the assistant, under a tenant in a panel with tenants, and never while an
        // admin acts as them, so that nobody reads a colleague's conversations.
        let is_impersonating = request
            .session()
            .is_ok_and(|session| impersonation::is_impersonating(&self.0, session));
        let assistant = match (member.as_ref(), &self.0.ai.assistant) {
            (Some(user), Some(assistant)) if !outside_tenant && !is_impersonating => {
                assistant
                    .prop(user, &channels_path, self.0.ai.screens.is_some())
                    .await?
            }
            _ => None,
        };
        // The browser writes the cookie once the user opens or collapses the sidebar.
        let is_collapsed = match request.cookie(navigation::SIDEBAR_COOKIE).as_deref() {
            Some("false") => Some(true),
            Some("true") => Some(false),
            _ => None,
        };
        let mut panel = self
            .fixed_props()
            .with("locale", i18n::locale())
            .with("catalogUrl", self.0.catalog_url())
            .with("timezone", i18n::timezone_name())
            .with("formattingLocale", i18n::formatting_locale())
            .with("sidebar", self.0.navigation.shell.sidebar.to_schema(is_collapsed));
        let environment_indicator = self.0.layout.environment_indicator.as_ref();
        if let Some(indicator) = environment_indicator.and_then(|of| of(&laravel::config().app.env)) {
            panel = panel.with("environment", indicator.to_schema());
        }
        if has_badges {
            panel = panel.with("hasNavigationBadges", true);
        }
        if self.0.loaded_modules().next().is_some() {
            let shell = self.0.clone();
            let modules = async move || shell.loaded_modules().map(AssetModule::to_schema).collect::<Vec<_>>();
            panel = panel.with("assetModules", inertia::lazy(modules));
        }
        if !render_hooks.is_empty() {
            panel = panel.with(
                "renderHooks",
                inertia::lazy(async move || render_hook::on_page(render_hooks)),
            );
        }
        if let Some(broadcasting) = broadcasting {
            panel = panel.with("broadcasting", broadcasting);
        }
        // A session on a tenant's domain doesn't reach the confirm page's, so a run there leads to it.
        if member.is_some() && self.0.tenancy.domain.is_none() {
            panel = panel.with("passwordConfirmationUrl", self.0.root_url(confirmation::PATH));
        }
        if let Some(user) = &member {
            if let Some(limit) = self.0.auth.idle_timeout {
                panel = panel.with("idleTimeout", limit);
            }
            if self.0.auth.login_lifetime.is_some() {
                let status = idle::status(&self.0, request.session()?, user)?;
                panel = panel.with("loginSecondsLeft", status.login_seconds_left);
            }
            if idle::is_counted(&self.0).await? {
                panel = panel.with("reportsActivity", true);
            }
        }
        if member.is_some() && !outside_tenant && self.0.features.saved_views.is_some() {
            panel = panel.with("hasSavedViews", true);
        }
        if let Some(global_search) = global_search {
            panel = panel.with("globalSearch", global_search);
        }
        let home_label = member.as_ref().and(self.0.dashboard.as_ref());
        if let Some(label) = home_label.and_then(|dashboard| dashboard.home_label()) {
            panel = panel.with("homeLabel", label);
        }
        if let Some(assistant) = assistant {
            panel = panel.with("assistant", assistant);
        }
        if user.is_none() && !held {
            panel = panel.with("loginUrl", self.0.login_url());
        }
        if !error_notifications.is_empty() {
            panel = panel.with("errorNotifications", error_notifications);
        }
        // The sidebar asks for the badges once it shows. A deferred prop would load them for a page without a sidebar
        // too, and run a failed page's handler again to load them for its error page.
        let badges = match member.clone().filter(|_| has_badges) {
            Some(user) => Some(navigation::badges_prop(self.0.erased(), user, tenant_segment).await?),
            None => None,
        };
        // A full visit gets these from `PageResponse`, once the request's tenant is known.
        if let Some(viewer) = &viewer {
            panel.extend(navigation::props(&self.0.erased(), viewer.member(), is_impersonating));
        }
        if self.0.home_url.is_some() && !held {
            // The home follows the tenant, which `IdentifyTenant` identifies after this runs.
            let (shell, member) = (self.0.clone(), member.clone());
            panel = panel.with(
                "homeUrl",
                inertia::lazy(async move || shell.home_url_for(member.as_ref())),
            );
        }
        if self.0.tenancy.is_enabled() {
            panel = self.with_tenant(panel, member.clone());
        }
        // The user's other tenants, which the tenant menu asks for as it opens.
        let tenants = member
            .clone()
            .filter(|_| tenant_segment.is_some() && self.0.tenancy.has_menu && self.0.tenancy.has_switcher)
            .map(|user| {
                let (shell, switch_path) = (
                    self.0.clone(),
                    match route {
                        Some(route) => crate::custom::switch_path(
                            &self.0,
                            crate::tenancy::switch_path(
                                route.uri(),
                                request.uri().path(),
                                self.0.tenancy.domain.as_ref().map(|_| self.0.path.as_ref()),
                            ),
                        ),
                        None => String::new(),
                    },
                );
                inertia::optional(async move || navigation::tenants(&shell, &user, &switch_path).await)
            });
        let panel_user = user
            .as_ref()
            .zip(attributes.as_ref())
            .map(|(user, attributes)| panel_user(&self.0, user, attributes))
            .transpose()?;
        // The hooks' props for the user on the page, computed once its handler has named its component, resource and
        // record.
        let hook_props = |above_content: bool| {
            let user = member
                .clone()
                .filter(|_| render_hook::computes_props(&self.0.assets.render_hooks, above_content))?;
            let (hooks, slugs) = (self.0.assets.render_hooks.clone(), self.0.resource_slugs.clone());
            Some(async move || render_hook::props(&hooks, &slugs, &user, above_content).await)
        };
        let page_hook_props = hook_props(true).map(inertia::lazy);
        let render_hook_props = hook_props(false).map(inertia::optional);
        // A notification broadcast to the user reloads their unread count, and shows as a toast.
        let notifications_listener = match (&member, &panel_user) {
            (Some(_), Some(user)) if crate::broadcast::is_connected(&self.0) => {
                Some(crate::broadcast::notifications_listener::<U>(&user.id).await)
            }
            _ => None,
        };
        // The user's queued runs, which each of their jobs reloads in a panel that broadcasts.
        let runs_listener = match (&member, &panel_user) {
            (Some(_), Some(user)) if crate::broadcast::is_connected(&self.0) => {
                Some(crate::action::followed::runs_listener::<U>(&user.id).await)
            }
            _ => None,
        };
        let queued_runs = member.clone().map(|user| {
            let panel = self.0.clone();
            let prop = inertia::lazy(async move || crate::action::followed::runs(&panel, &user).await);
            match runs_listener.clone() {
                Some(listener) => crate::broadcast::live(prop, &[listener]),
                None => prop,
            }
        });
        // The banner that stops another user's acting as this one.
        let stop_url = match (member.as_ref(), Impersonation::of(&self.0, request.session()?)) {
            (Some(user), Some(impersonation)) if self.0.auth.impersonation.is_some() => {
                impersonation.stop_url(&self.0, user).await?
            }
            _ => None,
        };
        let impersonation = stop_url.map(|stop_url| schema::props::Impersonation { stop_url });
        let notifications = self.0.notifications.database.clone().zip(member);
        let mut props = props! {
            panel => panel,
            auth => schema::props::Auth { user: panel_user, impersonation },
        };
        if let Some(badges) = badges {
            props = props.with("navigationBadges", badges);
        }
        if let Some(page_hook_props) = page_hook_props {
            props = props.with("pageHookProps", page_hook_props);
        }
        if let Some(render_hook_props) = render_hook_props {
            props = props.with("renderHookProps", render_hook_props);
        }
        if let Some(queued_runs) = queued_runs {
            props = props.with("queuedRuns", queued_runs);
        }
        if let Some(tenants) = tenants {
            props = props.with("tenants", tenants);
        }
        if let Some((store, user)) = notifications {
            // The end of a queued run stores a notification.
            let listeners = notifications_listener.into_iter().chain(runs_listener).collect();
            props = database_notifications(props, store, user, listeners);
        }
        Ok(props)
    }

    pub(crate) fn new(panel: Panel<U, P>) -> Self {
        let fixed = fixed_members(&panel);
        Self(panel, fixed)
    }

    // The drawings and the other maps are copied only for a response that carries them.
    fn fixed_props(&self) -> Props {
        let prop = |value: &Arc<Value>| match value.as_ref() {
            Value::Object(_) => {
                let value = Arc::clone(value);
                inertia::lazy(async move || Value::clone(&value))
            }
            value => value.into_prop(),
        };
        self.1
            .iter()
            .map(|(name, value)| (name.as_str(), prop(value)))
            .collect()
    }

    // The renderer links the stylesheets of a module that a later page loads before the meta, so that the panel's own
    // still win.
    fn stylesheets(&self, renderer: &crate::renderer::PanelRenderer, shown: &Shown) -> Html {
        let mut links = self.0.branding.stylesheet(renderer).as_str().to_owned();
        let modules: Vec<_> = self
            .0
            .loaded_modules()
            .filter(|module| module.loads_on(shown))
            .flat_map(|module| module.stylesheets.iter().cloned())
            .collect();
        links.push_str(&crate::plugin::stylesheet_links(&modules));
        if self.0.loaded_modules().any(AssetModule::is_on_demand) {
            links.push_str(r#"<meta name="halogen-module-stylesheets" content="">"#);
        }
        let linked: Vec<String> = modules.iter().map(Stylesheet::href).collect();
        let own: Vec<_> = self
            .0
            .assets
            .stylesheets
            .iter()
            .filter(|stylesheet| !linked.contains(&stylesheet.href()))
            .cloned()
            .collect();
        links.push_str(&crate::plugin::stylesheet_links(&own));
        Html::raw(links)
    }

    fn versioned_modules(&self, shown: &Shown) -> Vec<(Versioned, bool)> {
        self.0
            .loaded_modules()
            .map(|module| (module.versioned(), module.loads_on(shown)))
            .collect()
    }

    fn with_tenant(&self, panel: Props, member: Option<U>) -> Props {
        let (shell, tenant_shell) = (self.0.clone(), self.0.clone());
        panel.with("path", inertia::lazy(async move || shell.base_path())).with(
            "tenant",
            inertia::lazy(async move || match &member {
                Some(user) => navigation::tenant(&tenant_shell, user).await,
                None => Ok(None),
            }),
        )
    }
}

// A request replaces the empty members that the contract requires, such as `locale`, and adds the optional ones that
// depend on it.
fn fixed_members<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<(String, Arc<Value>)> {
    let (branding, shell, notifications) = (&panel.branding, &panel.navigation.shell, &panel.notifications);
    let icons = branding.icons();
    let locales = panel.localization.translator.offered();
    let fixed = schema::Panel {
        path: panel.url_prefix().to_owned(),
        brand_name: panel.brand().into(),
        brand_logo: branding.logo.as_deref().map(Into::into),
        dark_mode_brand_logo: branding.dark_mode_logo.as_deref().map(Into::into),
        brand_logo_height: branding.logo_height.as_deref().map(Into::into),
        brand_logo_collapsed: branding.logo_collapsed.as_deref().map(Into::into),
        login_field: U::LOGIN_FIELD.into(),
        locales: locales.into_iter().map(Into::into).collect(),
        top_navigation: shell.top_navigation,
        without_navigation: shell.without_navigation,
        without_topbar: shell.without_topbar,
        sub_navigation_position: shell.sub_navigation_position,
        density: panel.applied_density(),
        without_theme_switcher: !branding.theme.has_switcher,
        without_unsaved_changes_alerts: panel.layout.without_unsaved_changes_alerts,
        icon_nodes: icon_nodes::of_icons(icons.values().copied()),
        icons,
        database_notifications: notifications.database.as_ref().map(|_| schema::DatabaseNotifications {
            polling_interval: notifications
                .database_polling_interval
                .map(|interval| u64::try_from(interval.as_millis()).unwrap_or(u64::MAX)),
            position: shell.bell_position(notifications.database_position),
        }),
        without_breadcrumbs: shell.without_breadcrumbs,
        max_content_width: panel.layout.max_content_width,
        simple_page_max_content_width: panel.layout.simple_page_max_content_width,
        without_error_notifications: !notifications.errors.is_enabled(),
        notifications_position: notifications.position,
        without_revealable_passwords: !panel.auth.revealable_passwords,
        ..schema::Panel::default()
    };
    match serde_json::to_value(fixed) {
        Ok(Value::Object(members)) => members
            .into_iter()
            .map(|(name, value)| (name, Arc::new(value)))
            .collect(),
        _ => unreachable!("the panel's props are a JSON object"),
    }
}

pub(crate) fn panel_user<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    attributes: &Value,
) -> laravel::Result<schema::PanelUser> {
    let text = |key: &str| attributes.get(key).and_then(Value::as_str).map(str::to_owned);
    let id = serde_json::to_value(user.auth_id())?;
    let name = match &panel.navigation.user_name {
        Some(name) => name(user),
        None => text("name")
            .or_else(|| text(U::LOGIN_FIELD))
            .unwrap_or_else(|| id.to_string()),
    };
    let avatar_url = match &panel.navigation.user_avatar {
        Some(avatar) => avatar(user),
        None => text("avatar_url"),
    };
    Ok(schema::PanelUser {
        id,
        name,
        email: text("email"),
        avatar_url,
    })
}

// An error page has none, since its layout depends on whether the panel admits the user.
fn shell(component: &str) -> &'static str {
    match component {
        "Halogen/Error" => "",
        auth if auth.starts_with("Halogen/Auth/") || auth.starts_with("Halogen/OAuth/") => "auth",
        _ => "app",
    }
}

// What the shell paints of a page: its title, empty where the renderer words it, and how wide the page is.
#[derive(Debug, Default, PartialEq)]
struct Painted<'a> {
    title: String,
    // The page's own width, or the panel's, by its name.
    width: &'a str,
    // The width of the form that narrows the page.
    form_width: &'a str,
    // The renderer alone knows whether the form narrows the page, which then moves its title on a wide screen.
    hangs_on_form: bool,
}

// From the narrowest.
const WIDTHS: [&str; 11] = ["sm", "md", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl", "full"];

impl<'a> Painted<'a> {
    fn of(component: &str, props: &'a Map<String, Value>) -> Self {
        let places: &[(&str, &str)] = match component {
            "Halogen/Dashboard" => &[("dashboard", "/title")],
            "Halogen/Screens/Show" => &[("view", "/title")],
            "Halogen/Activity/Index" => &[("resource", "/navigationLabel")],
            "Halogen/Resources/Related" => &[("title", "")],
            "Halogen/Resources/Index" => &[
                ("heading", "/heading"),
                ("heading", "/title"),
                ("resource", "/navigationLabel"),
            ],
            "Halogen/Resources/Edit" | "Halogen/Resources/View" => &[("heading", "/heading"), ("heading", "/title")],
            "Halogen/Pages/Show" => &[("page", "/title")],
            _ => &[],
        };
        let shown = props.get(if component == "Halogen/Pages/Show" {
            "page"
        } else {
            "resource"
        });
        let width_of = |value: Option<&'a Value>| value.and_then(|value| value.get("maxContentWidth")?.as_str());
        let painted = Self {
            title: places
                .iter()
                .filter_map(|(prop, path)| props.get(*prop)?.pointer(path)?.as_str())
                .find(|title| !title.is_empty())
                .unwrap_or_default()
                .to_owned(),
            width: width_of(shown)
                .or_else(|| width_of(props.get("panel")))
                .unwrap_or_default(),
            ..Self::default()
        };
        match (beside_form(component), shown) {
            (Some(beside), Some(shown)) => painted.narrowed(shown, props, beside),
            _ => painted,
        }
    }

    fn narrowed(mut self, shown: &'a Value, props: &Map<String, Value>, beside: &[&str]) -> Self {
        if self.title.is_empty()
            && let Some(record) = props.get("record")
        {
            self.title = record_title(shown, record);
        }
        let form = shown.get("form");
        let lists_sections = form.and_then(|form| form.get("tableOfContents")?.as_bool()) == Some(true);
        if lists_sections || beside.iter().any(|prop| props.get(*prop).is_some_and(holds)) {
            return self;
        }
        let place = |width: &str| WIDTHS.iter().position(|name| *name == width);
        match form.and_then(|form| form.get("maxWidth")?.as_str()) {
            None => self.hangs_on_form = true,
            // The renderer leaves the width of an infolist that holds a list or an editor to the page.
            Some(_) if shown.get("infolist").is_some_and(Value::is_object) => self.title.clear(),
            Some(width) if place(width) < place(if self.width.is_empty() { "7xl" } else { self.width }) => {
                self.form_width = width;
            }
            Some(_) => {}
        }
        self
    }
}

// The pages that the renderer narrows to their form, unless one of these props holds something beside it.
fn beside_form(component: &str) -> Option<&'static [&'static str]> {
    match component {
        "Halogen/Resources/Edit" | "Halogen/Resources/View" => {
            Some(&["relationManagers", "headerWidgets", "footerWidgets", "subNavigation"])
        }
        "Halogen/Pages/Show" => Some(&[
            "isProfile",
            "aiAccess",
            "table",
            "headerWidgets",
            "footerWidgets",
            "subNavigation",
        ]),
        _ => None,
    }
}

fn holds(prop: &Value) -> bool {
    match prop {
        Value::Null => false,
        Value::Bool(holds) => *holds,
        Value::Array(items) => !items.is_empty(),
        Value::String(text) => !text.is_empty(),
        Value::Number(_) | Value::Object(_) => true,
    }
}

fn record_title(resource: &Value, record: &Value) -> String {
    let named = |name: &str| record.get(resource.get(name)?.as_str()?);
    let title = record
        .get("$title")
        .filter(|title| !title.is_null())
        .or_else(|| named("recordTitleAttribute"))
        .or_else(|| named("recordRouteKeyName"));
    match title {
        Some(Value::String(title)) => title.clone(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

fn links(kind: &str, urls: &[String]) -> Html {
    let nonce = laravel::view::csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
        .unwrap_or_default();
    Html::raw(
        urls.iter()
            .map(|url| format!(r#"<link {kind} href="{}"{nonce}>"#, attribute(url)))
            .collect::<String>(),
    )
}

const NOTIFICATIONS_PER_PAGE: u64 = 20;
// Apart from the page's own cursor.
const NOTIFICATIONS_CURSOR: &str = "notifications";

// Every page carries the count, so a store that fails to count hides the bell rather than failing them all.
fn database_notifications<U: PanelUser>(
    props: Props,
    store: Arc<dyn UserNotifications<U>>,
    user: U,
    listeners: Vec<LiveListener>,
) -> Props {
    let (count_store, count_user) = (Arc::clone(&store), user.clone());
    let count = inertia::lazy(async move || {
        count_store
            .unread_count(&count_user)
            .await
            .map_err(laravel::report)
            .ok()
    });
    props
        .with(
            "unreadDatabaseNotificationsCount",
            if listeners.is_empty() {
                count
            } else {
                crate::broadcast::live(count, &listeners)
            },
        )
        .with(
            "databaseNotifications",
            inertia::scroll_with(async move || store.page(&user, NOTIFICATIONS_PER_PAGE, NOTIFICATIONS_CURSOR).await)
                .optional(),
        )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn each_layout_has_its_shell() {
        assert_eq!(shell("Halogen/Resources/Index"), "app");
        assert_eq!(
            shell("Reports/Show"),
            "app",
            "a host's page renders in the panel's layout"
        );
        assert_eq!(shell("Halogen/Auth/Login"), "auth");
        assert_eq!(shell("Halogen/OAuth/Authorize"), "auth");
        assert_eq!(shell("Halogen/Error"), "");
    }

    fn painted(component: &str, props: &Value) -> (String, String, String, bool) {
        let painted = Painted::of(component, props.as_object().unwrap());
        (
            painted.title,
            painted.width.to_owned(),
            painted.form_width.to_owned(),
            painted.hangs_on_form,
        )
    }

    #[test]
    fn a_page_is_titled_by_the_prop_that_holds_its_title() {
        let titled = |component: &str, props: Value| painted(component, &props).0;
        let resource = json!({ "navigationLabel": "Posts", "modelLabel": "post" });

        assert_eq!(
            titled("Halogen/Dashboard", json!({ "dashboard": { "title": "Newsroom" } })),
            "Newsroom"
        );
        assert_eq!(
            titled("Halogen/Resources/Index", json!({ "resource": resource })),
            "Posts"
        );
        let heading = json!({ "title": "Posts of the week", "heading": "This week" });
        assert_eq!(
            titled(
                "Halogen/Resources/Index",
                json!({ "resource": resource, "heading": heading })
            ),
            "This week"
        );
        assert_eq!(titled("Halogen/Resources/Create", json!({ "resource": resource })), "");
        assert_eq!(titled("Reports/Show", json!({ "title": "Reports" })), "");
    }

    #[test]
    fn a_record_page_is_titled_by_its_record() {
        let titled = |record: Value, heading: Value| {
            let resource = json!({ "recordTitleAttribute": "title", "recordRouteKeyName": "id" });
            painted(
                "Halogen/Resources/Edit",
                &json!({ "resource": resource, "record": record, "heading": heading }),
            )
            .0
        };
        assert_eq!(titled(json!({ "id": 7, "title": "Phở" }), Value::Null), "Phở");
        assert_eq!(
            titled(
                json!({ "id": 7, "title": "Phở", "$title": "Phở, the post" }),
                Value::Null
            ),
            "Phở, the post"
        );
        assert_eq!(titled(json!({ "id": 7 }), Value::Null), "7");
        assert_eq!(titled(json!({ "id": 7, "title": null }), Value::Null), "");
        assert_eq!(titled(json!({ "id": 7 }), json!({ "title": "The cover" })), "The cover");
    }

    #[test]
    fn a_page_takes_the_width_of_a_form_that_stands_alone() {
        let page = |resource: Value, beside: Value| {
            let mut props = json!({
                "panel": { "maxContentWidth": "6xl" },
                "resource": resource,
                "record": { "$title": "Phở" },
            });
            props
                .as_object_mut()
                .unwrap()
                .extend(beside.as_object().unwrap().clone());
            painted("Halogen/Resources/View", &props)
        };
        let as_painted =
            |title: &str, form: &str, hangs: bool| (title.to_owned(), "6xl".to_owned(), form.to_owned(), hangs);

        // Its cards, which the renderer reads, say whether it fills the page.
        assert_eq!(page(json!({ "form": {} }), json!({})), as_painted("Phở", "", true));
        assert_eq!(
            page(json!({ "form": { "maxWidth": "xl" } }), json!({})),
            as_painted("Phở", "xl", false)
        );
        assert_eq!(
            page(json!({ "form": { "maxWidth": "7xl" } }), json!({})),
            as_painted("Phở", "", false),
            "a form wider than the page"
        );
        assert_eq!(
            page(
                json!({ "form": { "maxWidth": "xl" } }),
                json!({ "relationManagers": [{}] })
            ),
            as_painted("Phở", "", false),
            "a table beside the form"
        );
        assert_eq!(
            page(
                json!({ "form": { "maxWidth": "xl" }, "infolist": { "components": [] } }),
                json!({})
            ),
            as_painted("", "", false)
        );
        let custom = json!({ "page": { "title": "Reports", "maxContentWidth": "full", "form": {} }, "table": {} });
        assert_eq!(
            painted("Halogen/Pages/Show", &custom),
            ("Reports".to_owned(), "full".to_owned(), String::new(), false)
        );
    }
}
