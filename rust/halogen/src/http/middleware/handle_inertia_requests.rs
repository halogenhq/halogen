use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::http::Request;
use laravel::inertia::{self, Config, IntoProps, LiveListener, Props, RootPage, props};
use laravel::view::Html;
use serde_json::Value;

use crate::database_notifications::store::UserNotifications;
use crate::http::PanelUser;
use crate::http::middleware::{appearance, is_dark, is_held, panel_access, request_user};
use crate::panel::AnyPanel;
use crate::panel::attribute;
use crate::plugin::Versioned;
use crate::theme::Preset;
use crate::{Admin, AssetModule, Panel, PanelId, i18n, navigation, render_hook, schema};

pub(crate) struct HandleInertiaRequests<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> inertia::Middleware for HandleInertiaRequests<U, P> {
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        // A panel without a renderer fails its boot and registers no routes.
        let renderer = self
            .0
            .renderer
            .ok_or_else(|| laravel::Error::msg("the panel has no renderer"))?;
        // The theme's class, which `HandleAppearance` picks, so that a dark page paints dark.
        let class = if is_dark() { "h-full dark" } else { "h-full" };
        let url = |file| Html::raw(attribute(&renderer.url(file)));
        page.view("halogen::app")
            .with_html("class", Html::raw(class))
            .with_html("fonts", url("fonts.css"))
            .with_html("stylesheet", self.stylesheets(&renderer))
            .with_html("branding", self.0.branding.head(&self.0.path, is_dark()))
            .with_html("appearance", Html::raw(appearance()))
            .with_html(
                "asset_modules",
                crate::plugin::head(&self.versioned_modules(), &renderer),
            )
            .with_html("shell", Html::raw(shell(&page.page().component)))
            .with_html("preloads", preloads(&renderer, &page.page().component))
            .with_html("script", url("app.js"))
            .render()
    }

    /// The content hashes of the renderer's script and fonts, of the page's stylesheet, the
    /// renderer's or the host's theme that replaces it, of the asset modules, of the theme presets'
    /// stylesheets and of the stylesheets that the host and the plugins add, folded into one: a
    /// deploy that changes any of them reloads the pages that browsers have open. It holds no origin,
    /// so that every host name of the application agrees on it.
    fn version(&self) -> Option<String> {
        let renderer = self.0.renderer?;
        let stylesheet = match &self.0.branding.host_theme {
            Some(theme) => theme.version(),
            None => renderer.hash("app.css"),
        };
        let bundle = [renderer.hash("app.js"), renderer.hash("fonts.css"), stylesheet];
        let modules = self.0.loaded_modules().map(|module| module.versioned().version);
        let presets = self.0.branding.presets.iter().map(Preset::version);
        let stylesheets = self.0.stylesheets().into_iter().map(|stylesheet| stylesheet.version());
        Some(version(
            bundle.into_iter().chain(modules).chain(presets).chain(stylesheets),
        ))
    }

    /// The props of every page. Each prop that reads more than the panel and the user is a closure,
    /// which runs only when the visit asks for its prop: a partial reload, such as the bell's, computes
    /// none of the others.
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        // A request that maintenance holds gets its page without the user, the guests' sidebar or a home
        // that the host works out, none of which a migration may fail.
        let held = is_held(request);
        let user = request_user::<U>(request).await?;
        // The user's data goes only to a user the panel lets in: the verification prompt and a denied
        // user's error page share these props too, and a partial reload of either may ask for any of them.
        let member = match &user {
            Some(user) if self.may_use_panel(user).await? => Some(user.clone()),
            _ => None,
        };
        let attributes = user.as_ref().map(serde_json::to_value).transpose()?;
        let locale = i18n::locale();
        // The browser keeps the catalog until the locale or a message changes.
        let catalog_key = format!(
            "halogen.translations.{locale}.{:016x}",
            self.0.localization.translator.version()
        );
        let (translator, catalog_locale) = (Arc::clone(&self.0.localization.translator), locale.clone());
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
                self.0.path,
                crate::tenancy::tenant_path(self.0.tenancy.route_prefix.as_deref(), segment)
            ),
            _ => self.0.path.to_string(),
        };
        let has_badges = member
            .as_ref()
            .is_some_and(|user| navigation::has_badges(&self.0, user, !outside_tenant));
        let panel = schema::Panel {
            path: self.0.path.to_string(),
            brand_name: self.0.brand().into(),
            brand_logo: self.0.branding.logo.as_deref().map(Into::into),
            dark_mode_brand_logo: self.0.branding.dark_mode_logo.as_deref().map(Into::into),
            brand_logo_height: self.0.branding.logo_height.as_deref().map(Into::into),
            brand_logo_collapsed: self.0.branding.logo_collapsed.as_deref().map(Into::into),
            login_field: U::LOGIN_FIELD.into(),
            locale: locale.clone(),
            locales: self
                .0
                .localization
                .translator
                .offered()
                .into_iter()
                .map(Into::into)
                .collect(),
            timezone: i18n::timezone_name(),
            formatting_locale: i18n::formatting_locale(),
            navigation: Vec::new(),
            creatable_resources: Vec::new(),
            // The browser writes the cookie, `false` once the user collapses the sidebar.
            sidebar: self
                .0
                .navigation
                .shell
                .sidebar
                .to_schema(request.cookie(navigation::SIDEBAR_COOKIE).as_deref() == Some("false")),
            user_menu: None,
            top_navigation: self.0.navigation.shell.top_navigation,
            without_navigation: self.0.navigation.shell.without_navigation,
            without_topbar: self.0.navigation.shell.without_topbar,
            sub_navigation_position: self.0.navigation.shell.sub_navigation_position,
            default_theme_mode: self.0.branding.theme.default_mode,
            density: self.0.applied_density(),
            without_theme_switcher: !self.0.branding.theme.has_switcher,
            unsaved_changes_alerts: self.0.layout.unsaved_changes_alerts,
            has_navigation_badges: has_badges,
            icons: self.0.branding.icons.clone(),
            asset_modules: self.versioned_modules().into_iter().map(|module| module.url).collect(),
            render_hooks: render_hook::visible(&self.0.assets.render_hooks, &self.0.resource_slugs, member.as_ref())
                .await?,
            // The browser connects for a user the panel lets in.
            broadcasting: member
                .as_ref()
                .filter(|_| self.0.http.broadcasting)
                .and_then(|_| crate::broadcast::connection(&laravel::config(), &channels_path)),
            database_notifications: self
                .0
                .notifications
                .database
                .as_ref()
                .map(|_| schema::DatabaseNotifications {
                    polling_interval: self
                        .0
                        .notifications
                        .database_polling_interval
                        .map(|interval| u64::try_from(interval.as_millis()).unwrap_or(u64::MAX)),
                    position: self
                        .0
                        .navigation
                        .shell
                        .bell_position(self.0.notifications.database_position),
                }),
            // The palette searches the records of a user the panel lets in, under a tenant in a panel
            // with tenants.
            global_search: member
                .as_ref()
                .filter(|_| !outside_tenant)
                .and_then(|_| self.0.global_search_schema()),
            login_url: (user.is_none() && !held).then(|| self.0.login_url()),
            home_url: None,
            without_breadcrumbs: self.0.navigation.shell.without_breadcrumbs,
            max_content_width: self.0.layout.max_content_width,
            simple_page_max_content_width: self.0.layout.simple_page_max_content_width,
            error_notifications: self.0.notifications.errors.statuses().clone(),
            without_error_notifications: !self.0.notifications.errors.is_enabled(),
            notifications_position: self.0.notifications.position,
            without_revealable_passwords: !self.0.auth.revealable_passwords,
            tenant: None,
        };
        // The sidebar asks for the badges once the page shows and no save is in flight, which a deferred
        // prop's request would race for the save's flashed toast.
        let badges = match member.clone().filter(|_| has_badges) {
            Some(user) => Some(navigation::badges_prop(self.0.erased(), user, tenant_segment).await?),
            None => None,
        };
        let mut panel = panel.into_props()?;
        if let (Some(user), Some(attributes)) = (&member, &attributes) {
            panel = self.with_navigation(panel, user, attributes, tenant_segment, &locale);
        } else if user.is_none() && self.0.auth.guest_access && !held {
            panel = self.with_guest_navigation(panel, &locale);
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
                        Some(route) => crate::tenancy::switch_path(
                            route.uri(),
                            request.uri().path(),
                            self.0.tenancy.domain.as_ref().map(|_| self.0.path.as_ref()),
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
        // A hook's props for the user on the page, which a page that shows one of those hooks asks for,
        // once the page's handler has named its resource and record.
        let hook_props = member
            .clone()
            .filter(|_| render_hook::has_lazy_props(&self.0.assets.render_hooks))
            .map(|user| {
                let (hooks, slugs) = (self.0.assets.render_hooks.clone(), self.0.resource_slugs.clone());
                inertia::optional(async move || render_hook::props(&hooks, &slugs, &user).await)
            });
        // A notification broadcast to the user reloads their unread count, and shows as a toast.
        let live_count = match (&member, &panel_user) {
            (Some(_), Some(user)) if crate::broadcast::is_connected(&self.0) => {
                Some(crate::broadcast::notifications_listener(&user.id))
            }
            _ => None,
        };
        // The user's queued runs, which each of their jobs reloads in a panel that broadcasts.
        let queued_runs = member.clone().map(|user| {
            let panel = self.0.clone();
            let listener = panel_user
                .as_ref()
                .filter(|_| crate::broadcast::is_connected(&self.0))
                .map(|user| crate::action::queued::runs_listener(&user.id));
            let prop = inertia::lazy(async move || crate::action::queued::runs(&panel, &user).await);
            match listener {
                Some(listener) => crate::broadcast::live(prop, &[listener]),
                None => prop,
            }
        });
        // The banner that stops another user's acting as this one.
        let impersonation = (self.0.auth.impersonation.is_some()
            && member.is_some()
            && crate::auth::impersonation::is_impersonating(request.session()?))
        .then(|| schema::props::Impersonation {
            stop_url: self.0.root_url("/impersonation"),
        });
        let notifications = self.0.notifications.database.clone().zip(member);
        let mut props = props! {
            panel => panel,
            translations => inertia::lazy(async move || translator.catalog(&catalog_locale)).once_as(catalog_key),
            auth => schema::props::Auth { user: panel_user, impersonation },
        };
        if let Some(badges) = badges {
            props = props.with("navigationBadges", badges);
        }
        if let Some(hook_props) = hook_props {
            props = props.with("renderHookProps", hook_props);
        }
        if let Some(queued_runs) = queued_runs {
            props = props.with("queuedRuns", queued_runs);
        }
        if let Some(tenants) = tenants {
            props = props.with("tenants", tenants);
        }
        if let Some((store, user)) = notifications {
            props = database_notifications(props, store, user, live_count);
        }
        Ok(props)
    }

    fn configure(&self, config: Config) -> Config {
        config.encrypt_history(self.0.auth.encrypt_history)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Halogen/Error")
    }
}

impl<U: PanelUser, P: PanelId> HandleInertiaRequests<U, P> {
    /// The page's stylesheets: the renderer's or the host's theme, and then those that the host and
    /// the plugins add, whose rules then win at equal specificity.
    fn stylesheets(&self, renderer: &crate::renderer::PanelRenderer) -> Html {
        let mut links = self.0.branding.stylesheet(renderer).as_str().to_owned();
        links.push_str(&crate::plugin::stylesheet_links(&self.0.stylesheets()));
        Html::raw(links)
    }

    /// The asset modules that the page loads, as it loads them.
    fn versioned_modules(&self) -> Vec<Versioned> {
        self.0.loaded_modules().map(AssetModule::versioned).collect()
    }

    /// Whether the panel's access rule lets `user` in and, with
    /// [`email_verification`](Panel::email_verification), they have verified their address, as
    /// [`Authenticate`](super::Authenticate), which reuses the rule's answer, and
    /// [`RequireVerifiedEmail`](super::RequireVerifiedEmail) ask.
    async fn may_use_panel(&self, user: &U) -> laravel::Result<bool> {
        if self
            .0
            .auth
            .verification
            .is_some_and(|verification| !(verification.is_verified)(user))
        {
            return Ok(false);
        }
        Ok(panel_access(&self.0, user).await?.allowed())
    }

    /// `panel` with the sidebar that a guest may see in a panel with
    /// [`guest_access`](Panel::guest_access), as a `once` prop that every guest shares, and no user
    /// menu.
    fn with_guest_navigation(&self, panel: Props, locale: &str) -> Props {
        let key = navigation::key(&self.0, &Value::Null, None, locale);
        let shell = self.0.clone();
        panel.with(
            "navigation",
            inertia::lazy(async move || navigation::navigation::<U>(&shell, None).await)
                .once_as(format!("halogen.navigation.{key}")),
        )
    }

    /// `panel` with the path that the page's routes answer under, the tenant's once `IdentifyTenant`
    /// found it, and the tenant that heads the tenant menu, as `member`, a user the panel lets in,
    /// sees it, or none.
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

    /// `panel` with the sidebar, the resources that the command palette offers Create for and the user
    /// menu that `user`, a user the panel lets in, may see under the tenant whose segment the URL
    /// names, as `once` props under [`navigation::key`]: the browser keeps them from page to page, and
    /// a visit from a page that has them computes none of them.
    fn with_navigation(&self, panel: Props, user: &U, attributes: &Value, tenant: Option<&str>, locale: &str) -> Props {
        let key = navigation::key(&self.0, attributes, tenant, locale);
        let (shell, member) = (self.0.clone(), user.clone());
        let panel = panel.with(
            "navigation",
            inertia::lazy(async move || navigation::navigation(&shell, Some(&member)).await)
                .once_as(format!("halogen.navigation.{key}")),
        );
        let (shell, member) = (self.0.clone(), user.clone());
        let panel = panel.with(
            "creatableResources",
            inertia::lazy(async move || navigation::creatable_resources(&shell, &member).await)
                .once_as(format!("halogen.creatableResources.{key}")),
        );
        if self.0.navigation.shell.without_user_menu {
            return panel;
        }
        let (shell, member) = (self.0.clone(), user.clone());
        panel.with(
            "userMenu",
            inertia::lazy(async move || navigation::user_menu(&shell, &member).await)
                .once_as(format!("halogen.userMenu.{key}")),
        )
    }
}

/// The user's name and avatar as the panel's `user_name` and `user_avatar` give them, or else
/// their `name` attribute, or else their login, and their `avatar_url` attribute; and their
/// `email` attribute when the model has one. `attributes` is the user as JSON.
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

/// The shell that the first page paints before the bundle runs, by the layout that its component
/// renders in: the login pages' own, or the panel's. An error page has none, since its layout
/// depends on whether the panel admits the user.
fn shell(component: &str) -> &'static str {
    match component {
        "Halogen/Error" => "",
        auth if auth.starts_with("Halogen/Auth/") || auth.starts_with("Halogen/OAuth/") => "auth",
        _ => "app",
    }
}

/// A `modulepreload` of each chunk that the first page of `component` loads before it paints, which
/// the browser fetches beside the bundle's entry rather than after it, as each import comes to light.
fn preloads(renderer: &crate::renderer::PanelRenderer, component: &str) -> Html {
    let nonce = laravel::view::csp_nonce()
        .map(|nonce| format!(r#" nonce="{}""#, attribute(&nonce)))
        .unwrap_or_default();
    Html::raw(
        renderer
            .preloads(component)
            .iter()
            .map(|url| format!(r#"<link rel="modulepreload" href="{}"{nonce}>"#, attribute(url)))
            .collect::<String>(),
    )
}

/// The Inertia version of the content `hashes`, in order: a hash of them all, in hex. An asset whose
/// hash is unknown counts as such.
fn version(hashes: impl IntoIterator<Item = Option<String>>) -> String {
    let mut hasher = DefaultHasher::new();
    for hash in hashes {
        hash.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

/// The notifications that the drawer pages through, as Filament's `DatabaseNotifications` does.
const NOTIFICATIONS_PER_PAGE: u64 = 20;
/// The query parameter of the drawer's cursor, apart from the page's own.
const NOTIFICATIONS_CURSOR: &str = "notifications";

/// Adds the user's unread count, which every full visit carries and a partial reload only when it
/// asks, or a notification broadcast to the user on `live`, and their notifications, which only the
/// drawer asks for, a page at a time.
///
/// A store that fails to count, as when its table is gone, is reported, and its count is `null`,
/// which hides the bell: every page carries the count, so its failure would otherwise fail them all.
fn database_notifications<U: PanelUser>(
    props: Props,
    store: Arc<dyn UserNotifications<U>>,
    user: U,
    live: Option<LiveListener>,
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
            match live {
                Some(listener) => count.live([listener]),
                None => count,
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

    #[test]
    fn a_changed_module_hash_changes_the_version() {
        let hashes = |module: &str| [Some("app".into()), Some("css".into()), Some(module.into())];
        let current = version(hashes("3f9a"));
        assert_eq!(current, version(hashes("3f9a")));
        assert_ne!(current, version(hashes("b71c")));
        assert_ne!(
            current,
            version([Some("app".into()), Some("css".into())]),
            "a new module changes it"
        );
        assert!(
            current.len() == 16 && current.bytes().all(|byte| byte.is_ascii_hexdigit()),
            "{current}"
        );
    }
}
