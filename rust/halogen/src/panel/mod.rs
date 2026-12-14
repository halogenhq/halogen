//! The panel: [`Panel`], whose builder this module's files configure by concern, its state, and the
//! defaults that a new panel starts from.

mod abilities;
pub(crate) mod ai;
mod any_panel;
pub(crate) mod assets;
pub(crate) mod auth;
pub(crate) mod branding;
pub(crate) mod features;
pub(crate) mod files;
pub(crate) mod http;
pub(crate) mod identity;
mod layout;
pub(crate) mod locale;
mod mounted;
mod navigation;
pub(crate) mod notifications;
pub(crate) mod pages;
mod provider;
mod tenants;

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use laravel::auth::{Ability, Authenticatable};
use serde::Serialize;

pub(crate) use self::abilities::before;
pub use self::abilities::{AbilitySubject, AuthorizeWith, PanelAbility, PolicyAbility};
pub use self::branding::{Colors, Font, ThemeColor};
pub(crate) use self::branding::{Theme, attribute, css_length};
pub(crate) use self::mounted::{CURRENT, CURRENT_URL, Panels, current, current_id, current_name};
pub(crate) use self::pages::PageActionRunner;
pub use self::provider::HalogenServiceProvider;
use crate::boot::BootChecks;
use crate::dashboard::AnyDashboard;
use crate::page::AnyPage;
use crate::panel_id::{Admin, PanelId, PanelKey};
use crate::plugin::{AnyPlugin, InstalledPlugin};
use crate::renderer::PanelRenderer;
use crate::resource::{BoxFuture, Resource};
use crate::tenancy::Tenancy;
use crate::widgets::WidgetConfiguration;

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
    /// The renderer that draws the panel's pages, which [`renderer`](Panel::renderer) chooses.
    pub(crate) renderer: Option<PanelRenderer>,
    /// Whether the panel has pages, a login and a renderer, unless [`without_ui`](Panel::without_ui).
    pub(crate) has_ui: bool,
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
    /// What [`resources_with`](Panel::resources_with) adds to each resource, once the plugins registered.
    pub(crate) resources_with: Vec<crate::resource::BoxResourcesWith<U>>,
    /// The slug of each resource, by the resource's type, which a navigation item names it by.
    pub(crate) resource_slugs: BTreeMap<TypeId, String>,
    pub(crate) pages: Vec<Arc<dyn AnyPage<U>>>,
    /// The header actions of the panel's pages, by page, which the API runs by name.
    pub(crate) page_actions: Vec<PageActionRunner<U>>,
    /// The home dashboard, at the panel's own path, which [`dashboard`](Panel::dashboard) adds.
    pub(crate) dashboard: Option<Arc<dyn AnyDashboard<U>>>,
    /// The widgets that the home dashboard shows after its own, which [`widget`](Panel::widget) adds.
    pub(crate) widgets: Vec<WidgetConfiguration<U>>,
    /// Where the panel's own path and its logo lead without a home dashboard, which
    /// [`home_url`](Panel::home_url) and [`home_url_with`](Panel::home_url_with) set.
    pub(crate) home_url: Option<HomeUrl<U>>,
    /// The plugins that registered with the panel, in the order they did, which
    /// [`plugin`](crate::plugin()) and [`has_plugin`](Self::has_plugin) find by type.
    pub(crate) installed_plugins: Vec<InstalledPlugin>,
    /// What the builder found wrong with what it added, which the panel's boot reports.
    pub(crate) checks: BootChecks,
    pub(crate) access: abilities::Access<U>,
    pub(crate) auth: auth::Auth<U>,
    pub(crate) branding: branding::Branding,
    pub(crate) layout: layout::Layout,
    pub(crate) navigation: navigation::Navigation<U>,
    pub(crate) localization: locale::Localization<U>,
    pub(crate) notifications: notifications::Notifications<U>,
    pub(crate) features: features::Features<U>,
    pub(crate) ai: ai::Ai<U>,
    pub(crate) assets: assets::Assets<U>,
    pub(crate) http: http::Http,
    pub(crate) files: files::Files,
    pub(crate) writes: pages::Writes,
    /// The panel's tenants, which [`tenant`](Panel::tenant) names, and their routes and menu.
    pub(crate) tenancy: Tenancy<U>,
}

impl<U> std::fmt::Debug for AnyPanel<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("AnyPanel").finish_non_exhaustive()
    }
}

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
            renderer: None,
            has_ui: true,
            resources: Vec::new(),
            resources_with: Vec::new(),
            resource_slugs: BTreeMap::new(),
            pages: Vec::new(),
            page_actions: Vec::new(),
            dashboard: None,
            widgets: Vec::new(),
            home_url: None,
            installed_plugins: Vec::new(),
            checks: BootChecks::default(),
            access: abilities::Access::new(access),
            auth: auth::Auth::default(),
            branding: branding::Branding::default(),
            layout: layout::Layout::default(),
            navigation: navigation::Navigation::default(),
            localization: locale::Localization::default(),
            notifications: notifications::Notifications::default(),
            features: features::Features::default(),
            ai: ai::Ai::default(),
            assets: assets::Assets::default(),
            http: http::Http::default(),
            files: files::Files::default(),
            writes: pages::Writes::default(),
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
    use crate::NavigationItem;

    #[derive(Clone, Serialize)]
    pub(super) struct User;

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
        assert!(panel.auth.login.is_some());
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
