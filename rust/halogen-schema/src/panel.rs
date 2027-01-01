use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    AssistantPanel, Color, CreatableResource, DatabaseNotificationsPosition, Density, Icon, IconAlias, IconNodes,
    KeyBinding, MenuItem, NavigationGroup, NotificationsPosition, RenderHookComponent, Sidebar, SubNavigationPosition,
    UserMenu, Width, components, props,
};

/// The panel shared with every page.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    /// The URL path that the page's panel routes answer under, which the renderer builds the URLs of
    /// the resources, the uploads and the user's menu on: the panel's, such as `/admin`, or in a panel
    /// with tenants, the current tenant's, such as `/admin/forge`.
    pub path: String,
    /// The panel's name, which the sidebar and the page titles show.
    pub brand_name: String,
    /// The logo shown instead of the brand name, whose text alternative is the brand name.
    pub brand_logo: Option<String>,
    /// The logo shown in dark mode instead of `brandLogo`.
    pub dark_mode_brand_logo: Option<String>,
    /// The logo's height, a CSS length such as `2rem`.
    pub brand_logo_height: Option<String>,
    /// The logo that the sidebar shows collapsed to its icons, such as a square mark.
    pub brand_logo_collapsed: Option<String>,
    /// The user attribute that the login form asks for, such as `email`.
    pub login_field: String,
    /// The BCP 47 tag of the locale whose messages the page shows, such as `en` or `pt-BR`.
    pub locale: String,
    /// The URL of the ES module whose default export is the `Catalog` of the page's `locale`, such as
    /// `/admin/lang/vi.js?id=3f2a9c41d07be586`: Halogen's `en` messages under the host's translations.
    /// The renderer loads it before it renders the page. The URL changes with the messages, and the
    /// module never does.
    pub catalog_url: String,
    /// The BCP 47 tags of the locales that the user menu's language switcher offers, in the panel's
    /// order, each named in its own language. A panel with one locale offers none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locales: Vec<String>,
    /// The IANA name of the time zone that the page shows dates in and its pickers read them in,
    /// such as `Asia/Ho_Chi_Minh`, whatever the browser's.
    pub timezone: String,
    /// The BCP 47 tag of the locale that the page writes its numbers, amounts of money and dates in,
    /// and its number inputs read typed numbers in, such as `vi` or `en-GB`: the page's `locale`
    /// unless the panel sets another, whatever the browser's.
    pub formatting_locale: String,
    /// The sidebar: the links to the resources the current user can view, in groups. The browser
    /// keeps it from page to page, so a visit from a page that has it leaves it out.
    #[serde(default)]
    pub navigation: Vec<NavigationGroup>,
    /// The resources whose records the user may create, in the panel's order, which the command
    /// palette offers Create for. The browser keeps them from page to page as it keeps the sidebar.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creatable_resources: Vec<CreatableResource>,
    /// How the sidebar collapses, and whether it is collapsed.
    #[serde(default)]
    pub sidebar: Sidebar,
    /// Whether the navigation shows in the topbar, each group as a menu of its items, rather than in
    /// the sidebar, which then opens over the page only below its breakpoint.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub top_navigation: bool,
    /// Whether the panel shows no navigation, in neither the sidebar nor the topbar, so that its pages
    /// take the whole width under the topbar.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_navigation: bool,
    /// Whether the pages leave out the topbar, whose breadcrumbs then head the page's content.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_topbar: bool,
    /// Where a record's or a cluster's sub-navigation shows, at the start of the page's content unless
    /// set.
    #[serde(default, skip_serializing_if = "SubNavigationPosition::is_start")]
    pub sub_navigation_position: SubNavigationPosition,
    /// The user menu of a logged-in member, or none when the panel has none.
    pub user_menu: Option<UserMenu>,
    /// How much room the controls, rows and sections take: `comfortable` unless the panel sets
    /// `compact`.
    #[serde(default)]
    pub density: Density,
    /// The environment that the application runs in, when the panel marks it: the renderer draws its label
    /// as a badge and its color along the top of the window, on every page.
    pub environment: Option<EnvironmentIndicator>,
    /// Whether the user menu leaves out the theme choice, so that every page has the default theme.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_theme_switcher: bool,
    /// Whether leaving a form with unsaved changes asks nothing first.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_unsaved_changes_alerts: bool,
    /// Whether an item has a badge, which the page then asks for as the optional prop
    /// `navigationBadges`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub has_navigation_badges: bool,
    /// Whether the panel keeps views of its lists, which the command palette then asks
    /// `GET {panel}/saved-views` for as it opens. Absent for a guest.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub has_saved_views: bool,
    /// The host's and the plugins' ES modules, which the renderer loads with the pages that need them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_modules: Vec<AssetModule>,
    /// The icons that replace the panel's own, by the place they show in.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<IconAlias, Icon>,
    /// The drawings of the icons in `icons`.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The components of the asset modules that render in the layout's [`crate::RenderHook`]s, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub render_hooks: Vec<RenderHookComponent>,
    /// How the browser connects to the panel's broadcasts, when the panel broadcasts its writes over
    /// Reverb: the lists then refresh as their records change, and the user's notifications reach
    /// each panel they have open.
    pub broadcasting: Option<props::Broadcasting>,
    /// The users' notifications, when the panel keeps them: the bell in the header shows the prop
    /// `unreadDatabaseNotificationsCount` and opens the drawer, which asks for the optional infinite
    /// scroll prop `databaseNotifications`.
    pub database_notifications: Option<DatabaseNotifications>,
    /// The panel's assistant, for a user who may open it while a provider serves it.
    pub assistant: Option<AssistantPanel>,
    /// The global search, when the panel searches its resources' records: the command palette then
    /// searches them as the user types, from the top bar's search field or a key binding.
    pub global_search: Option<GlobalSearch>,
    /// Where a guest logs in, which the error page links to. Only a guest receives it.
    pub login_url: Option<String>,
    /// Where a member confirms it's them, which the dialog over an action that requires it asks. The
    /// panel's own URL, since `path` may be the current tenant's. Left out on a page of a host that doesn't
    /// answer it, whose runs lead to the confirm page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_confirmation_url: Option<String>,
    /// After how many seconds without an activity the panel logs a member out. The renderer warns them a
    /// minute before. Absent on a panel without a limit.
    pub idle_timeout: Option<u64>,
    /// The seconds until the panel ends the member's login, whatever they do. The renderer warns them a
    /// minute before. Absent on a panel without such a limit.
    pub login_seconds_left: Option<u64>,
    /// Whether the renderer tells the server that the member is active, with `POST {path}/idle` at most
    /// once a minute: a panel of the application has an `idleTimeout`, this one or another that the same
    /// login opens.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub reports_activity: bool,
    /// What the sidebar, the command palette and a link back to the home dashboard call it, when it has a
    /// `title` or a `navigation_label` of its own. None for a guest, and for a dashboard named by the
    /// catalog's `pages.dashboard.title`.
    pub home_label: Option<String>,
    /// Where the logo leads, and the panel's own path then sends the user, when it isn't the panel's
    /// path: a panel without a home dashboard has no Dashboard item then. `Some(None)`, in a panel that
    /// sets one, when the user has none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub home_url: Option<Option<String>>,
    /// Whether the pages leave out their breadcrumbs.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_breadcrumbs: bool,
    /// How wide the pages' content is at most, unless a resource or a page sets its own, or the
    /// renderer's width, `7xl`.
    pub max_content_width: Option<Width>,
    /// How wide the login pages' content is at most, or the renderer's width, `sm`.
    pub simple_page_max_content_width: Option<Width>,
    /// The panel's own wording of the toast of a request that failed outside a page, by status, such
    /// as a save that the server refused with a `413` before the panel saw it. The renderer words the
    /// statuses this leaves out.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "by_status")]
    pub error_notifications: BTreeMap<u16, ErrorNotification>,
    /// Whether a request that failed outside a page shows Inertia's error dialog rather than a toast.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_error_notifications: bool,
    /// Where the toasts show, the bottom end of the page unless set.
    #[serde(default, skip_serializing_if = "NotificationsPosition::is_bottom_end")]
    pub notifications_position: NotificationsPosition,
    /// Whether the password inputs of the panel's own forms leave out the button that shows what the
    /// user typed.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_revealable_passwords: bool,
    /// The tenant whose records the page shows, in a panel with tenants, which keys what the browser
    /// keeps per user and heads the sidebar's tenant menu. `Some(None)`, in a panel with tenants, on a
    /// page that shows a guest or a user of none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub tenant: Option<Option<PanelTenant>>,
}

/// The current tenant of a panel with tenants, such as the publication whose posts the page lists.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelTenant {
    /// The tenant's name, such as "The Forge".
    pub name: String,
    /// The tenant's avatar, or none for its initials.
    pub avatar_url: Option<String>,
    /// The line above the name, such as "Current publication".
    pub label: Option<String>,
    /// The tenant's home in the panel, which tells it apart from the user's other tenants.
    pub url: String,
    /// The tenant menu, at the top of the sidebar, or none in a panel without one.
    pub menu: Option<TenantMenu>,
}

/// The tenant menu: the user's other tenants, which the optional shared prop `tenants` holds once the
/// menu opens, then the host's items and the links to the tenant's profile, its billing and the
/// registration of a new tenant, each when the panel has it.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TenantMenu {
    /// Whether the menu leaves out the list of the user's tenants, so that it never asks for
    /// `tenants`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_switcher: bool,
    /// The host's items that the user may see: links, and actions that post to
    /// `{tenant}/tenant-menu/actions/{name}`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<MenuItem>,
    /// The link to the tenant's profile page, for a user who may edit the tenant.
    pub profile: Option<MenuItem>,
    /// The link to the tenant's billing, in a panel with a billing provider.
    pub billing: Option<MenuItem>,
    /// The link to the page that registers a new tenant, for a user who may create one.
    pub registration: Option<MenuItem>,
    /// The drawings of the items' icons.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

mod by_status {
    use std::collections::BTreeMap;

    use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

    pub fn serialize<S: Serializer, V: Serialize>(map: &BTreeMap<u16, V>, serializer: S) -> Result<S::Ok, S::Error> {
        map.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>, V: Deserialize<'de>>(
        deserializer: D,
    ) -> Result<BTreeMap<u16, V>, D::Error> {
        BTreeMap::<String, V>::deserialize(deserializer)?
            .into_iter()
            .map(|(status, value)| {
                let status = status
                    .parse()
                    .map_err(|_| de::Error::custom(format_args!("`{status}` isn't a status")))?;
                Ok((status, value))
            })
            .collect()
    }
}

/// An ES module that registers the host's or a plugin's components and pages. One that lists none of them loads with
/// every page of the panel's layout; one that lists them loads with a page that shows one of them, before the page
/// renders.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetModule {
    /// Its URL, at its content hash.
    pub url: String,
    /// The components that it registers, which a page shows as a custom component or in a render hook.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<String>,
    /// The custom pages that it registers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<String>,
    /// The URLs of the stylesheets that load with it, before what it registers renders.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stylesheets: Vec<String>,
}

/// The mark of the environment that the application runs in, which tells its pages from another's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentIndicator {
    /// The environment's name, such as `Staging`.
    pub label: String,
    /// The color of the badge and of the line along the top of the window.
    pub color: Color,
}

/// The wording of the toast of a failed request.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorNotification {
    /// The toast's heading.
    pub title: String,
    /// The text under the heading.
    pub body: Option<String>,
}

/// How the panel shows the users' notifications.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseNotifications {
    /// How often the bell reloads the unread count, in milliseconds, or never without one.
    pub polling_interval: Option<u64>,
    /// Where the bell sits, in the header unless set.
    #[serde(default, skip_serializing_if = "DatabaseNotificationsPosition::is_topbar")]
    pub position: DatabaseNotificationsPosition,
}

/// How the command palette searches the panel's records.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearch {
    /// How long the palette waits for the user to stop typing before it searches, in milliseconds.
    pub debounce: u64,
    /// The keyboard shortcuts that open the palette, in one string, each apart by a space, as UI SDK
    /// takes them: `mod+k`. The top bar's search field shows the first.
    #[serde(with = "crate::components::key_binding::spaced")]
    pub key_bindings: Vec<KeyBinding>,
}
