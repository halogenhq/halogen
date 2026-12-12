//! Rust types for Halogen's schema, page props and notifications.
//!
//! Builders in `halogen` produce these types for Inertia responses. [`PageComponent`] identifies each
//! page, and [`props`] defines its payload. Applications can import them through `halogen::schema`.
//!
//! # Example
//!
//! Read a notification from its wire representation:
//!
//! ```
//! use halogen_schema::{Notification, Status};
//!
//! let notification: Notification = serde_json::from_str(
//!     r#"{"title":"Product saved","status":"success"}"#,
//! )?;
//! assert_eq!(notification.status, Status::Success);
//! Ok::<(), serde_json::Error>(())
//! ```
//!
//! The [schema reference](https://halogenhq.dev/docs/main/shared/schema) describes the JSON Schema
//! contract that validates these types and generates the browser's TypeScript types.
//!
//! # Versions
//!
//! Every [`Resource`] and [`Page`] carries the schema [`VERSION`] as `v`, which changes only when the
//! shape of the schema breaks. Version 1 is frozen: its keys are the contract that renderers and
//! plugin components depend on. It includes the keys reserved for later features, which are absent
//! until a feature sets them: [`Table::live`] and [`NavigationItem::live`], [`Action::queued`] and
//! [`Action::key_bindings`], the `version` of an edited record and [`Flash::conflict`]. It also
//! includes the write events that the panel dispatches, `halogen::events::RecordCreated`,
//! `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`, with their `FieldChange`s.
//!
//! Within a version, a change only adds keys that a payload may leave out. From 1.0 on, a key that is
//! renamed keeps its old name for one minor release: the field reads it as a `#[serde(alias)]`, the
//! renderer reads both, and the upgrade guide says what to change. The renderer also renders the version before the
//! current one: `conformance/corpus/v{n}`, at the repository's root, holds a corpus of every built-in in each of its
//! states, which every backend's builders reproduce and every renderer renders for each version through
//! `@halogenhq/conformance`, and which CI keeps read-only once frozen.

#![warn(missing_docs, missing_debug_implementations)]

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use serde_json::{Map, Value};

mod action;
mod activity;
mod ai;
mod color;
mod components;
pub mod contract;
#[cfg(test)]
mod corpus;
mod custom;
mod discussion;
mod expr;
mod flash;
mod form_state;
mod global_search;
mod icon;
pub mod names;
mod navigation;
mod notification;
mod page;
pub mod props;
mod render_hook;
mod width;

pub use action::{
    Action, ActionGroup, ActionItem, ActionModal, ActionSize, ActionView, BuiltinActionName, BulkOutcome,
    DropdownPlacement, IconPosition, Outcome, RecordActionState, RecordOutcome, SlideOverPosition,
};
pub use activity::{ActivityChange, ActivityEntry, ActivityKind, ActivityOrigin, ActivityOriginKind, ActivityPage};
pub use ai::{AiScope, ConsentResource, ConsentScope, OauthAuthorizeProps, OauthClientInfo};
pub use color::Color;
pub use components::*;
pub use discussion::{Discussion, DiscussionMessage, DiscussionPosted, DiscussionThread, DiscussionUser};
pub use expr::{Expr, Operand};
pub use flash::{Conflict, Flash};
pub use form_state::{FieldPatch, FormActionResult, FormStatePatch};
pub use global_search::{
    GlobalSearchResult, GlobalSearchResultAction, GlobalSearchResultDetail, GlobalSearchResultGroup,
};
pub use icon::{Icon, IconAlias, LUCIDE_VERSION};
pub use navigation::{
    Breadcrumb, CreatableResource, Density, MenuItem, NavigationBadge, NavigationGroup, NavigationItem, ScreenSize,
    Sidebar, SidebarCollapsible, SubNavigationItem, SubNavigationPosition, ThemeMode, UserMenu, UserMenuPosition,
};
pub use notification::{
    DatabaseNotification, DatabaseNotificationsPosition, Notification, NotificationDuration, NotificationsPosition,
    Status,
};
pub use page::PageComponent;
pub use render_hook::{RenderHook, RenderHookComponent};
pub use width::Width;

/// The schema version carried by every [`Resource`] and [`Page`] as `v`. Version 1 is frozen, as
/// the [crate documentation](crate#versions) describes.
pub const VERSION: u32 = 1;

/// The `v` marker of a payload. It always serializes as [`VERSION`] and rejects any other version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Version;

impl Serialize for Version {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(VERSION)
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match u32::deserialize(deserializer)? {
            VERSION => Ok(Version),
            v => Err(de::Error::custom(format_args!(
                "unsupported schema version {v}, expected {VERSION}"
            ))),
        }
    }
}

/// The panel shared with every page.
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand_logo: Option<String>,
    /// The logo shown in dark mode instead of `brandLogo`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark_mode_brand_logo: Option<String>,
    /// The logo's height, a CSS length such as `2rem`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand_logo_height: Option<String>,
    /// The logo that the sidebar shows collapsed to its icons, such as a square mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand_logo_collapsed: Option<String>,
    /// The user attribute that the login form asks for, such as `email`.
    pub login_field: String,
    /// The BCP 47 tag of the locale whose messages the page shows, such as `en` or `pt-BR`.
    pub locale: String,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_menu: Option<UserMenu>,
    /// The theme of a user who hasn't chosen one, the system's unless set.
    #[serde(default, skip_serializing_if = "ThemeMode::is_system")]
    pub default_theme_mode: ThemeMode,
    /// How much room the controls, rows and sections take: `comfortable` unless the panel sets
    /// `compact`.
    #[serde(default)]
    pub density: Density,
    /// Whether the user menu leaves out the theme choice, so that every page has the default theme.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_theme_switcher: bool,
    /// Whether leaving a form with unsaved changes asks first.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub unsaved_changes_alerts: bool,
    /// Whether an item has a badge, which the page then asks for as the optional prop
    /// `navigationBadges`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub has_navigation_badges: bool,
    /// The URLs of the host's ES modules that register its components and pages, which the
    /// renderer loads before the first page of the panel's layout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_modules: Vec<String>,
    /// The icons that replace the panel's own, by the place they show in.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub icons: BTreeMap<IconAlias, Icon>,
    /// The components of the asset modules that render in the layout's [`RenderHook`]s, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub render_hooks: Vec<RenderHookComponent>,
    /// How the browser connects to the panel's broadcasts, when the panel broadcasts its writes over
    /// Reverb: the lists then refresh as their records change, and the user's notifications reach
    /// each panel they have open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broadcasting: Option<props::Broadcasting>,
    /// The users' notifications, when the panel keeps them: the bell in the header shows the prop
    /// `unreadDatabaseNotificationsCount` and opens the drawer, which asks for the optional infinite
    /// scroll prop `databaseNotifications`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_notifications: Option<DatabaseNotifications>,
    /// The global search, when the panel searches its resources' records: the command palette then
    /// searches them as the user types, from the top bar's search field or a key binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub global_search: Option<GlobalSearch>,
    /// Where a guest logs in, which the error page links to. Only a guest receives it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_url: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_width: Option<Width>,
    /// How wide the login pages' content is at most, or the renderer's width, `sm`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelTenant {
    /// The tenant's name, such as "The Forge".
    pub name: String,
    /// The tenant's avatar, or none for its initials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// The line above the name, such as "Current publication".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The tenant's home in the panel, which tells it apart from the user's other tenants.
    pub url: String,
    /// The tenant menu, at the top of the sidebar, or none in a panel without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<TenantMenu>,
}

/// The tenant menu: the user's other tenants, which the optional shared prop `tenants` holds once the
/// menu opens, then the host's items and the links to the tenant's profile, its billing and the
/// registration of a new tenant, each when the panel has it.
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<MenuItem>,
    /// The link to the tenant's billing, in a panel with a billing provider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<MenuItem>,
    /// The link to the page that registers a new tenant, for a user who may create one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration: Option<MenuItem>,
}

/// A map by status, whose JSON keys are strings, which serde reads as numbers only from the JSON
/// itself: a page's props type that flattens the shared ones buffers them first.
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

/// The wording of the toast of a failed request.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorNotification {
    /// The toast's heading.
    pub title: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// How the panel shows the users' notifications.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseNotifications {
    /// How often the bell reloads the unread count, in milliseconds, or never without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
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

/// A model managed by a panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    /// The schema version, always [`VERSION`].
    pub v: Version,
    /// The URL segment of the resource's pages, such as `blog-posts`.
    pub slug: String,
    /// What one record is called, such as "blog post".
    pub model_label: String,
    /// What the records are called, such as "blog posts".
    pub plural_model_label: String,
    /// The label of the resource's link in the sidebar, such as "Blog Posts".
    pub navigation_label: String,
    /// The column whose value identifies a record in the resource's URLs, such as `id` or `slug`.
    pub record_route_key_name: String,
    /// The attribute that names a record in titles and messages, when the resource has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_title_attribute: Option<String>,
    /// The create and edit form.
    pub form: Form,
    /// What the View page shows of a record, when the resource has an infolist, rather than its
    /// form read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub infolist: Option<Infolist>,
    /// The list page's table.
    pub table: Table,
    /// How wide the content of the resource's pages is at most, or the panel's `maxContentWidth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_width: Option<Width>,
    /// Whether the create and edit pages keep the form's buttons in a bar at the bottom of the
    /// window, which says whether the form has unsaved changes.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub form_actions_are_sticky: bool,
    /// How many milliseconds the edit page waits after the user's last change before it saves the
    /// form on its own, when the resource autosaves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autosave: Option<u32>,
    /// The pages above a nested resource's own, which its breadcrumbs start with: its parent's list
    /// and its parent record. A nested resource's `slug` is then its path under the panel, below its
    /// parent record's, such as `meetups/12/agenda-items`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<Breadcrumb>,
}

/// The key under which a record carries its title, as its resource's `record_title` writes it,
/// beside its attributes, for a resource whose title isn't one attribute. No model column can be
/// named so.
pub const RECORD_TITLE: &str = "$title";

/// What a page shows above its content in place of its defaults, each part that is set: the title
/// of the browser's tab, the heading, which follows the title unless set, the line under the
/// heading, and the page's own breadcrumb, the last.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageHeading {
    /// The title of the browser's tab, and the heading unless the heading is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The page's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The line under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subheading: Option<String>,
    /// The last breadcrumb, which names the page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breadcrumb: Option<String>,
}

impl PageHeading {
    /// Whether no part is set, so that the page shows its defaults.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// A page of the panel besides the resources', such as its settings: a form of fields, entries and
/// layouts, which it submits when it has a submit handler, and the actions in its header.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    /// The schema version, always [`VERSION`].
    pub v: Version,
    /// The URL segment of the page, under the panel's path.
    pub slug: String,
    /// The page's heading and title.
    pub title: String,
    /// The line under the page's heading, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subheading: Option<String>,
    /// The page's form, of fields, entries and layouts.
    pub form: Form,
    /// Whether the page submits its form. A page that doesn't shows its form read-only.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub has_submit: bool,
    /// The label of the form's submit button, which says what submitting does: "Save changes" when
    /// the page sets none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_label: Option<String>,
    /// Why the user may not submit the page's form, which shows above the form, read-only and without
    /// its submit button, when the page submits but its `authorize_submit` denies the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit_denial: Option<String>,
    /// The actions in the page's header, which run on no record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub header_actions: Vec<ActionItem>,
    /// How wide the page's content is at most, or the panel's `maxContentWidth`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_content_width: Option<Width>,
}

/// The create and edit form of a resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Form {
    /// The columns that the form lays its components out in. Each spans all of them unless it sets
    /// its `columnSpan`.
    pub columns: Responsive<u8>,
    /// How wide the form is at most. Without it, the form fills the page's content width.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<Width>,
    /// Whether the form lists the headings of its sections that show above them, as links that
    /// jump to each one.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub table_of_contents: bool,
    /// Whether the record can't be saved as it stands, as a resource's `form_locked` or the form's
    /// `disabled_when` decides. The renderer then offers no Save and no save shortcut, since the
    /// server refuses the save with a `409`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub locked: bool,
    /// The form's fields, entries and layouts, in order.
    pub components: Vec<Component>,
}

/// What the View page shows of a record: entries, and layouts that hold them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Infolist {
    /// The columns that the infolist lays its components out in. Each spans all of them unless it
    /// sets its `columnSpan`.
    pub columns: Responsive<u8>,
    /// The infolist's entries and layouts, in order.
    pub components: Vec<Component>,
}

impl Infolist {
    /// The keys of its lazy sections, nested ones included, each once.
    pub fn lazy_sections(&self) -> Vec<&str> {
        fn collect<'a>(component: &'a str, props: &'a Map<String, Value>, keys: &mut Vec<&'a str>) {
            if let ("Section", Some(Value::String(key))) = (component, props.get("lazy"))
                && !keys.contains(&key.as_str())
            {
                keys.push(key);
            }
            let children = props.get("children").and_then(Value::as_array).into_iter().flatten();
            for child in children.filter_map(Value::as_object) {
                if let Some(Value::String(component)) = child.get("component") {
                    collect(component, child, keys);
                }
            }
        }
        let mut keys = Vec::new();
        for component in &self.components {
            collect(&component.component, &component.props, &mut keys);
        }
        keys
    }
}

/// A form component, such as a field or a layout.
///
/// The model is open so that plugins can add components: `component` names the renderer, for
/// example `TextInput`, and every other key is a prop, for example `name`, `label` or `hiddenOn`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Component {
    /// The name of the renderer, such as `TextInput`.
    pub component: String,
    /// The component's props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// The page a form is shown on, for props such as `hiddenOn`. The View page shows it read-only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    /// The create page.
    Create,
    /// The edit page.
    Edit,
    /// The View page.
    View,
}

impl Operation {
    /// The operation's name, as the schema writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
            Self::View => "view",
        }
    }
}

/// The list page of a resource.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Table {
    /// The columns, in order.
    pub columns: Vec<Column>,
    /// The filters, read from `filter[name]=value`.
    pub filters: Vec<Filter>,
    /// The actions on each row.
    pub record_actions: Vec<ActionItem>,
    /// The actions on the selected rows, above the table.
    pub toolbar_actions: Vec<ActionItem>,
    /// The actions in the table's header, such as create.
    pub header_actions: Vec<ActionItem>,
    /// Refreshes the records as they change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<Live>,
    /// The sort of a list whose query asks for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_sort: Option<DefaultSort>,
    /// The levels of the default sort after `defaultSort`, which order the records that it orders
    /// alike, in turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub default_sort_then: Vec<DefaultSort>,
    /// Whether the create page offers "Create & create another".
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub create_another: bool,
    /// Whether the table can be searched: it has a column to search in. Otherwise the page shows no
    /// search input.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub searchable: bool,
    /// The labels that the search input's default placeholder names, in order, when they aren't
    /// those of the columns marked `searchable`: the table also searches model columns that no
    /// column shows, or, empty, it searches through a method of the resource's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_labels: Option<Vec<String>>,
    /// The search input's placeholder, in the place of the default that names the searched columns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_placeholder: Option<String>,
    /// How long the search input waits after the last keystroke before it searches, in
    /// milliseconds: 500 without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_debounce: Option<u64>,
    /// Whether the search input searches only as it loses the focus or the user presses Enter,
    /// rather than as the user types.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub search_on_blur: bool,
    /// How the search matches the searchable columns, when not by the text that they contain.
    #[serde(default, skip_serializing_if = "SearchMode::is_contains")]
    pub search_mode: SearchMode,
    /// The groups that the user may group the records by, `group=name`, each of which keeps its
    /// records together under a row of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<TableGroup>,
    /// The group of a list whose query names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_group: Option<DefaultSort>,
    /// The tab that is open until the user opens another, rather than the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_tab: Option<String>,
    /// The import that writes the list's records from a CSV file, which the built-in `import` action
    /// opens wherever the resource places it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub importer: Option<Importer>,
    /// The export of the list's records, or of the selected ones, which the built-in `export`
    /// action's dialog chooses the columns and the kind of file of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exporter: Option<Exporter>,
    /// The page sizes that the per-page selector offers, the only ones a request may ask for.
    #[serde(default)]
    pub pagination_page_options: Vec<u64>,
    /// The page size of a request that asks for none, or for one that isn't offered.
    #[serde(default)]
    pub default_pagination_page_option: u64,
    /// The most records that a bulk action runs on. The list offers to select every matching
    /// record only when they are no more.
    #[serde(default)]
    pub max_selectable_records: u64,
    /// Whether the list leaves out the offer to select every matching record.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub select_current_page_only: bool,
    /// Whether the per-page selector offers "All", the page size of `maxSelectableRecords`, which
    /// `paginationPageOptions` then holds.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub all_pagination_page_option: bool,
    /// Whether the list shows its records on one page, of up to `maxSelectableRecords`, with no
    /// page sizes, and previous and next only when more records match.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_pagination: bool,
    /// Whether the pages' links lead to the first and the last page as well.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub extreme_pagination_links: bool,
    /// The most records that the list counts: past it, the total reads as this many and more, and
    /// the list has no last page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count_limit: Option<u64>,
    /// Whether the list pages by cursor and loads the next page as its end scrolls into view, the
    /// records of each joining those above them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub infinite_scroll: bool,
    /// Whether the browser sorts and searches the records, which the list receives all at once, up
    /// to `maxSelectableRecords`, while its filters and tabs still ask the server.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub client_side: bool,
    /// Whether the rows can be selected without a bulk action that allows them, for the record
    /// actions that read the selection.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub selectable: bool,
    /// Whether the browser forgets the list's search, filters, sort and page once the user leaves
    /// it, rather than returning to them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_query_persistence: bool,
    /// Whether the list loads its records after its page, which paints the table's frame and
    /// placeholders of its rows at once, for a table whose query is slow.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub is_lazy_loaded: bool,
    /// Whether the list offers no Views menu, though the panel keeps saved views.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_saved_views: bool,
    /// How dense the rows are until the viewer chooses, compact without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<TableDensity>,
    /// Where the column manager opens, a dropdown without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_manager_layout: Option<ColumnManagerLayout>,
    /// How many columns the column manager lists the table's columns in, one without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub column_manager_columns: Option<u8>,
    /// The tabs above the list, each of which keeps the records it matches. The `tab` query string
    /// names the open one, and the first is open without it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<TableTab>,
    /// Where the filters show: behind a Filters button that counts the active ones and opens a
    /// popover, a bottom sheet on a phone, unless the table sets another layout.
    #[serde(default)]
    pub filters_layout: FiltersLayout,
    /// How many columns of equal width the filters take at each size of their container, each with
    /// its label above its control. Unless the table sets them, as many of four columns as keep 14rem
    /// each: one in a popover, a sheet or an aside, and up to four above a wide table.
    pub filters_form_columns: Responsive<u8>,
    /// Whether the filters wait for an Apply button rather than filtering the list as each changes.
    /// Without it, the filters of a popover, a modal and a sheet wait, and those beside the list
    /// don't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defer_filters: Option<bool>,
    /// How wide the filters' popover or modal is at most, set on every table: unless the table sets a
    /// width, `sm` for a popover and `lg` for a modal. The filters' columns follow the width it
    /// leaves them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters_form_width: Option<Width>,
    /// How tall the filters' popover or modal grows before it scrolls, a CSS length such as `32rem`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters_form_max_height: Option<String>,
    /// How the filters form lays the filters out in grids and sections, by name. The filters that
    /// no part names follow them, in the form's own columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub filters_form_schema: Vec<FiltersFormComponent>,
    /// What the list says when it has no records at all, rather than none that match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state_heading: Option<String>,
    /// The text under the empty state's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state_description: Option<String>,
    /// The icon of the empty state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state_icon: Option<Icon>,
    /// How often the list reloads its records, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polling_interval: Option<u64>,
    /// Whether the list offers its viewer to pause and resume the polling, which the browser keeps
    /// per user.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub polling_toggle: bool,
    /// Where the row actions show, after the other columns without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_actions_position: Option<RecordActionsPosition>,
    /// The heading above the table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heading: Option<String>,
    /// The text under the table's heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether every other row is tinted, which helps the eye follow a wide row.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub striped: bool,
    /// Whether lines part the columns as they part the rows.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub column_borders: bool,
    /// Whether a phone shows the table's rows as rows of cells, which scroll sideways, rather than
    /// as cards of label and value pairs.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub without_stacked_on_mobile: bool,
    /// How each record lays its columns out as a card, rather than as a row of cells, on every
    /// screen. The table then has no header, and sorts through a select.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns_layout: Vec<ColumnLayout>,
    /// How many cards of the columns layout show side by side at each size of their container, one without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_grid: Option<Responsive<u8>>,
    /// The headings over groups of the columns.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub column_groups: Vec<ColumnGroup>,
    /// Whether the table is read-only for the user: it offers no actions, and the server refuses
    /// a run of one.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub read_only: bool,
    /// Whether the user may put the records in order, which the list sends to
    /// `POST {panel}/{resource}/reorderings` as the route keys of every record in their new order.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub reorderable: bool,
    /// The names of the list page's header actions that the empty state offers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub empty_state_actions: Vec<String>,
    /// A host's component in the place of the empty state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty_state_component: Option<EmptyStateComponent>,
    /// What a click on a row does: it opens the row's URL without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_click: Option<RecordClick>,
    /// Whether a row's URL opens in a new tab.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub open_record_url_in_new_tab: bool,
    /// What an expanded row shows of its record, whose entries load as the row expands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expansion: Option<Infolist>,
    /// Whether expanding a row collapses the one expanded before.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub expand_single: bool,
}

/// An import of a list's records from a CSV file or an Excel workbook, whose dialog maps the file's
/// columns to the importer's. `GET {panel}/{resource}/imports/example` downloads a CSV file of its
/// columns' labels and examples.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Importer {
    /// The columns that the import writes, in the dialog's order.
    pub columns: Vec<ImportColumn>,
    /// The most rows that a file may hold.
    pub max_rows: u64,
    /// The rows above the header, such as a sheet's title, which the dialog skips as the import does
    /// before it reads the header's cells. Blank rows count for nothing.
    #[serde(default, skip_serializing_if = "components::is_zero")]
    pub header_offset: u64,
}

/// An export of a list's records, whose dialog chooses its columns and its kind of file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exporter {
    /// The columns that the file may have, in its order.
    pub columns: Vec<ExportColumn>,
    /// The IDs of the kinds of file that the dialog offers, the first chosen until the user picks
    /// another: `csv` and `xlsx`, which the renderer names, and a host's or a plugin's own.
    pub formats: Vec<String>,
    /// The names of the kinds of file that the renderer doesn't name, by ID, as a plugin's
    /// `json-lines` is "JSON Lines".
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub format_labels: BTreeMap<String, String>,
}

/// A column that an export may write, which the dialog offers as a checkbox.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportColumn {
    /// The column's name, which the request's `columns` lists.
    pub name: String,
    /// The column's header in the file.
    pub label: String,
    /// Whether the dialog starts with the column checked.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub is_selected: bool,
}

/// A column that an import writes, which the dialog maps to a column of the file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportColumn {
    /// The record attribute that the column writes, the key of the request's `mapping`.
    pub name: String,
    /// The column's label, which the dialog matches the file's headers with.
    pub label: String,
    /// Whether the import needs a column of the file for it.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub is_mapping_required: bool,
    /// More headers that the dialog maps to the column, beside its label and name, ignoring case.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guesses: Vec<String>,
    /// The value that the example CSV file shows for the column.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
}

/// A tab above a list, which keeps the records that its filters match.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableTab {
    /// The tab's value in the `tab` query string.
    pub name: String,
    /// The tab's text.
    pub label: String,
    /// The icon before the tab's text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    /// Whether the tab shows how many records it keeps, which the list page's `tabCounts` holds.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub badge_count: bool,
    /// The color of the tab's badge, gray without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge_color: Option<Color>,
}

/// A group that a table's records may be grouped by: its records follow each other, in the group's
/// order, under a row that names their group.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableGroup {
    /// The group's value in the `group` query string.
    pub name: String,
    /// The group's text in the list's grouping control, as in "Stage".
    pub label: String,
    /// Whether each group's row collapses and expands its records.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsible: bool,
    /// Whether the groups are days, whose titles are ISO 8601 dates that the renderer shows in the
    /// panel's locale.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub date: bool,
    /// Whether choosing the group orders the groups from the highest value down, as the days of a
    /// queue newest first.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub descending: bool,
}

/// Where a table shows its filters, under Filament's names. Where the table's container is too
/// narrow for a layout beside or above the records, the layout becomes the Filters button, while the
/// active filters' chips stay above the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FiltersLayout {
    /// In a popover behind a Filters button, the default.
    #[default]
    Dropdown,
    /// In a modal behind a Filters button.
    Modal,
    /// Above the table, side by side.
    AboveContent,
    /// Above the table, behind a Filters button that shows and hides them.
    AboveContentCollapsible,
    /// Below the table, side by side.
    BelowContent,
    /// In a sidebar before the table, at its start.
    BeforeContent,
    /// In a sidebar after the table, at its end.
    AfterContent,
    /// In a sidebar before the table, which a Filters button shows and hides.
    BeforeContentCollapsible,
    /// In a sidebar after the table, which a Filters button shows and hides.
    AfterContentCollapsible,
}

/// A part of a table's filters form, which lays out the filters it names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FiltersFormComponent {
    /// The filters in columns of equal width at each size of their container.
    Grid(FiltersFormGrid),
    /// The filters under a heading, in columns of their own.
    Section(FiltersFormSection),
}

/// A grid of a table's filters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormGrid {
    /// How many columns the filters take at each size of their container.
    pub columns: Responsive<u8>,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}

/// A section of a table's filters, under a heading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltersFormSection {
    /// The section's heading.
    pub heading: String,
    /// The text under the heading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// How many columns the filters take at each size of their container, one without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<Responsive<u8>>,
    /// Whether the heading folds the section away.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub collapsible: bool,
    /// The names of the filters, in order.
    pub filters: Vec<String>,
}

/// How a table's search matches the searchable columns (D41).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SearchMode {
    /// Each word of the search is contained in one of the columns, as a `like` that no index can
    /// help finds it.
    #[default]
    Contains,
    /// As `Contains`, through the trigram indexes of PostgreSQL's `pg_trgm` on the text columns.
    Trigram,
    /// The search's words in the full-text index of the text columns, the most relevant records
    /// first.
    FullText,
    /// The keys that the model's search engine finds, of which the list shows those that it holds,
    /// up to the engine's limit: the totals are approximate.
    Engine,
}

impl SearchMode {
    /// Whether the search matches the text that the columns contain, as it does by default.
    pub fn is_contains(&self) -> bool {
        *self == Self::Contains
    }

    /// Whether a search orders the records that it finds by relevance while the list asks for no
    /// sort.
    pub fn orders_by_relevance(self) -> bool {
        self == Self::FullText
    }
}

/// How much room a table's rows take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TableDensity {
    /// Rows of the panel's row height, which fit the most records in view.
    Compact,
    /// Taller rows and controls, which read and tap more easily.
    Comfortable,
}

/// Where a table's column manager opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ColumnManagerLayout {
    /// A dropdown under its button.
    Dropdown,
    /// A modal, for a table with many columns.
    Modal,
}

/// Where a table's row actions show. They stay in view as the other columns scroll sideways.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RecordActionsPosition {
    /// In a column after every other, the default.
    AfterColumns,
    /// In a column after the selection's checkboxes and before the others.
    BeforeColumns,
    /// In a column before every other, the selection's checkboxes included.
    BeforeCells,
}

/// A column a table is sorted by when its query asks for no sort, or the group it is grouped by
/// when its query names none, and the direction.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultSort {
    /// The name of the column the table is sorted by, or of the group.
    pub column: String,
    /// Whether the sort runs from the highest value down.
    pub descending: bool,
}

/// How a page refreshes what it shows when records change: by default it offers a refresh, and
/// with `auto` it refreshes at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    /// Whether the page refreshes at once, rather than offering a refresh.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub auto: bool,
}

/// A table column. `component` names the renderer, for example `TextColumn`, and the remaining
/// keys are its props.
///
/// The model is open so that plugins can add columns. Halogen's own are a [`BuiltinColumn`], with
/// typed props, which converts into this.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Column {
    /// The name of the renderer, such as `TextColumn`.
    pub component: String,
    /// The column the cell shows, which is also the record's key.
    pub name: String,
    /// The header's text.
    pub label: String,
    /// Whether the header sorts the table by the column.
    pub sortable: bool,
    /// Whether the table's search looks in the column.
    pub searchable: bool,
    /// Whether the column has a search of its own under its header, `search_columns[name]=..`.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub searchable_individually: bool,
    /// Whether the user can hide and show the column.
    pub toggleable: bool,
    /// The props of every column that the table lays out, as [`ColumnBase`] describes them.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub toggled_hidden_by_default: bool,
    /// How the header and the cells align their content. It defaults to the start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alignment: Option<Alignment>,
    /// The column's CSS width, as in `"1%"` or `"12rem"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<String>,
    /// The size of the table's container from which the column shows. Below it, the column is hidden.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_from: Option<ContainerSize>,
    /// Text shown on hover or focus of the header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header_tooltip: Option<String>,
    /// Whether the header wraps onto more lines rather than widen the column.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub wrap_header: bool,
    /// Where the cells' content sits within the height of their rows. It defaults to the middle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vertical_alignment: Option<VerticalAlignment>,
    /// Whether the column takes the width that the others leave, in the table and in a split.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub grow: bool,
    /// The place the column takes on a record's card, or none to leave it off the card.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardRole>,
    /// The renderer's own props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// A table filter, read from `filter[name]=value`. `component` names the renderer, for example
/// `TernaryFilter`, and the remaining keys are its props.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    /// The name of the renderer, such as `SelectFilter`.
    pub component: String,
    /// The filter's key in `filter[name]`.
    pub name: String,
    /// The filter's label.
    pub label: String,
    /// The renderer's own props, by their camelCase names.
    #[serde(flatten)]
    pub props: Map<String, Value>,
}

/// The props of a `QueryBuilder` filter, whose rules the query string carries as
/// `filter[name][..]`: rules keyed by position, each either a constraint's rule,
/// `{constraint, operator, value}`, or an "or" block, `{or: {..}}`, whose groups, keyed by position,
/// are rules of their own. An operator ending in `.inverse` keeps the records that the operator
/// doesn't.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryBuilderProps {
    /// What the rules may constrain, in the order the builder offers them.
    pub constraints: Vec<QueryConstraint>,
    /// The most rules that the tree holds, counting each constraint's rule but not the blocks.
    pub max_rules: u32,
    /// How deep the tree nests: the builder's own rules are at depth 1, and each "or" block's
    /// groups one deeper.
    pub max_depth: u32,
}

/// A constraint that a query builder's rule may apply, on a column of the table's model or a
/// relation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryConstraint {
    /// The constraint's name in a rule's `constraint`.
    pub name: String,
    /// What the builder calls it.
    pub label: String,
    /// What kind of value the constraint compares, which picks its input.
    pub kind: QueryConstraintKind,
    /// The operators that a rule may apply, in the order the builder offers them.
    pub operators: Vec<QueryOperator>,
    /// The choices of a select constraint, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<SelectOption>,
}

/// What kind of value a query builder's constraint compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum QueryConstraintKind {
    /// Text, compared ignoring case.
    Text,
    /// A number.
    Number,
    /// A date, or a date and time, compared by days.
    Date,
    /// A boolean.
    Boolean,
    /// One of a list of choices.
    Select,
    /// The records that a relation relates.
    Relationship,
}

/// An operator of a query builder's constraint. Each has its inverse too, `{operator}.inverse`,
/// which keeps the records that the operator doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryOperator {
    /// The text contains the rule's text.
    Contains,
    /// The text starts with the rule's text.
    StartsWith,
    /// The text ends with the rule's text.
    EndsWith,
    /// The value equals the rule's.
    Equals,
    /// The number is at least the rule's.
    IsMin,
    /// The number is at most the rule's.
    IsMax,
    /// The date is after the rule's day.
    IsAfter,
    /// The date is before the rule's day.
    IsBefore,
    /// The date is on the rule's day.
    IsDate,
    /// The date is in the rule's month, `YYYY-MM`.
    IsMonth,
    /// The date is in the rule's year.
    IsYear,
    /// The boolean is true.
    IsTrue,
    /// The value is one of the rule's choices.
    Is,
    /// The column holds a value, or the relation relates a record.
    IsFilled,
}

impl QueryOperator {
    /// The operator's name in a rule's `operator`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Contains => "contains",
            Self::StartsWith => "starts_with",
            Self::EndsWith => "ends_with",
            Self::Equals => "equals",
            Self::IsMin => "is_min",
            Self::IsMax => "is_max",
            Self::IsAfter => "is_after",
            Self::IsBefore => "is_before",
            Self::IsDate => "is_date",
            Self::IsMonth => "is_month",
            Self::IsYear => "is_year",
            Self::IsTrue => "is_true",
            Self::Is => "is",
            Self::IsFilled => "is_filled",
        }
    }
}

/// A chip above a list that says what a custom filter keeps, which the filter's `indicators` give
/// for its value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterIndicator {
    /// What the chip says.
    pub label: String,
    /// Whether the chip offers to remove what it says: the field it names, or else the whole
    /// filter.
    #[serde(default, skip_serializing_if = "components::is_false")]
    pub removable: bool,
    /// The field of the filter's form that removing the chip clears.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;
    use serde_json::json;

    use super::*;
    use crate::components::{entry, field};

    pub(crate) fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: T) -> Value {
        let json = serde_json::to_value(&value).unwrap();
        assert_eq!(serde_json::from_value::<T>(json.clone()).unwrap(), value);
        json
    }

    fn props(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    pub(crate) fn resource() -> Resource {
        Resource {
            v: Version,
            slug: "users".into(),
            model_label: "user".into(),
            plural_model_label: "users".into(),
            navigation_label: "Users".into(),
            record_route_key_name: "id".into(),
            record_title_attribute: Some("name".into()),
            form: Form {
                columns: Columns::from(2).into(),
                max_width: None,
                table_of_contents: false,
                locked: false,
                components: vec![Component {
                    component: "TextInput".into(),
                    props: props(json!({
                        "name": "password",
                        "label": "Password",
                        "required": true,
                        "hiddenOn": ["edit"],
                        "visibleWhen": { "op": "filled", "field": "email" },
                    })),
                }],
            },
            infolist: Some(Infolist {
                columns: Columns::from(2).into(),
                components: vec![
                    TextEntry {
                        entry: entry("email"),
                        ..TextEntry::default()
                    }
                    .into(),
                ],
            }),
            table: Table {
                columns: vec![Column {
                    component: "TextColumn".into(),
                    name: "created_at".into(),
                    label: "Created at".into(),
                    sortable: true,
                    searchable: false,
                    toggleable: true,
                    props: props(json!({ "format": "since" })),
                    ..Column::default()
                }],
                filters: vec![Filter {
                    component: "TernaryFilter".into(),
                    name: "verified".into(),
                    label: "Email verified".into(),
                    props: Map::new(),
                }],
                record_actions: vec![ActionItem::from(Action {
                    name: "publish".into(),
                    label: "Publish".into(),
                    color: Some(Color::Success),
                    requires_confirmation: true,
                    ..Action::default()
                })],
                toolbar_actions: vec![],
                header_actions: vec![],
                live: None,
                default_sort: Some(DefaultSort {
                    column: "created_at".into(),
                    descending: true,
                }),
                create_another: true,
                searchable: true,
                importer: Some(Importer {
                    columns: vec![ImportColumn {
                        name: "email".into(),
                        label: "Email".into(),
                        is_mapping_required: true,
                        ..ImportColumn::default()
                    }],
                    max_rows: 10_000,
                    header_offset: 0,
                }),
                exporter: None,
                pagination_page_options: vec![10, 25, 50],
                default_pagination_page_option: 25,
                max_selectable_records: 1000,
                select_current_page_only: true,
                selectable: true,
                without_query_persistence: true,
                density: Some(TableDensity::Comfortable),
                column_manager_layout: Some(ColumnManagerLayout::Modal),
                column_manager_columns: Some(2),
                tabs: vec![TableTab {
                    name: "verified".into(),
                    label: "Verified".into(),
                    icon: None,
                    badge_count: true,
                    badge_color: None,
                }],
                filters_layout: FiltersLayout::AboveContent,
                filters_form_columns: Responsive::default().at(ContainerSize::Sm, 2),
                empty_state_heading: Some("No users".into()),
                empty_state_description: None,
                empty_state_icon: Some(Icon::Users),
                polling_interval: Some(5000),
                record_actions_position: Some(RecordActionsPosition::BeforeCells),
                heading: Some("Members".into()),
                record_click: Some(RecordClick::Select),
                expand_single: true,
                ..Table::default()
            },
            max_content_width: Some(Width::Full),
            form_actions_are_sticky: true,
            autosave: Some(3000),
            breadcrumbs: vec![Breadcrumb {
                title: "Teams".into(),
                url: Some("/admin/teams".into()),
            }],
        }
    }

    #[test]
    fn resource_round_trips_with_camel_case_keys() {
        let json = round_trip(resource());
        assert_eq!(json["v"], json!(1));
        assert_eq!(json["pluralModelLabel"], json!("users"));
        assert_eq!(json["recordTitleAttribute"], json!("name"));
        assert_eq!(json["formActionsAreSticky"], json!(true));
        assert_eq!(json["autosave"], json!(3000));
        assert_eq!(
            json["breadcrumbs"],
            json!([{ "title": "Teams", "url": "/admin/teams" }])
        );
        assert_eq!(json["form"]["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(json["form"]["components"][0]["component"], json!("TextInput"));
        assert_eq!(json["form"]["components"][0]["hiddenOn"], json!(["edit"]));
        assert_eq!(json["infolist"]["components"][0]["component"], json!("TextEntry"));
        assert_eq!(json["table"]["columns"][0]["format"], json!("since"));
        assert_eq!(json["table"]["recordActions"][0]["requiresConfirmation"], json!(true));
        assert_eq!(json["table"]["recordActions"][0]["color"], json!("success"));
        assert_eq!(json["table"]["toolbarActions"], json!([]));
        assert_eq!(json["table"]["headerActions"], json!([]));
        assert!(json["table"]["recordActions"][0].get("icon").is_none());
        assert!(json["table"].get("live").is_none());
        assert_eq!(
            json["table"]["defaultSort"],
            json!({ "column": "created_at", "descending": true })
        );
        assert_eq!(json["table"]["createAnother"], json!(true));
        assert_eq!(json["table"]["searchable"], json!(true));
        assert_eq!(
            json["table"]["importer"],
            json!({ "columns": [{ "name": "email", "label": "Email", "isMappingRequired": true }], "maxRows": 10_000 })
        );
        assert_eq!(json["table"]["paginationPageOptions"], json!([10, 25, 50]));
        assert_eq!(json["table"]["defaultPaginationPageOption"], json!(25));
        assert_eq!(json["table"]["maxSelectableRecords"], json!(1000));
        assert_eq!(json["table"]["selectCurrentPageOnly"], json!(true));
        assert_eq!(json["table"]["selectable"], json!(true));
        assert_eq!(json["table"]["withoutQueryPersistence"], json!(true));
        assert_eq!(json["table"]["density"], json!("comfortable"));
        assert_eq!(json["table"]["columnManagerLayout"], json!("modal"));
        assert_eq!(json["table"]["columnManagerColumns"], json!(2));
        assert_eq!(
            json["table"]["tabs"],
            json!([{ "name": "verified", "label": "Verified", "badgeCount": true }])
        );
        assert_eq!(json["table"]["filtersLayout"], json!("aboveContent"));
        assert_eq!(json["table"]["emptyStateHeading"], json!("No users"));
        assert!(json["table"].get("emptyStateDescription").is_none());
        assert_eq!(json["table"]["emptyStateIcon"], json!("users"));
        assert_eq!(json["table"]["pollingInterval"], json!(5000));
        assert_eq!(json["maxContentWidth"], json!("full"));
        assert!(
            serde_json::to_value(Table::default())
                .unwrap()
                .get("searchable")
                .is_none()
        );
        assert!(json.get("navigationIcon").is_none());
    }

    #[test]
    fn every_resource_payload_carries_the_version() {
        assert_eq!(serde_json::to_value(Resource::default()).unwrap()["v"], json!(VERSION));
        assert_eq!(round_trip(resource())["v"], json!(VERSION));
    }

    #[test]
    fn the_panel_shares_its_brand_name_and_navigation() {
        let panel = round_trip(Panel {
            path: "/admin".into(),
            brand_name: "Halogen".into(),
            brand_logo: Some("/logo.svg".into()),
            login_field: "email".into(),
            locale: "pt-BR".into(),
            timezone: "Asia/Ho_Chi_Minh".into(),
            formatting_locale: "vi-VN".into(),
            navigation: vec![NavigationGroup {
                items: vec![NavigationItem {
                    label: "Users".into(),
                    url: "/admin/users".into(),
                    icon: Some(Icon::Users),
                    active_pattern: "/admin/users*".into(),
                    ..NavigationItem::default()
                }],
                ..NavigationGroup::default()
            }],
            ..Panel::default()
        });
        assert_eq!(panel["brandName"], json!("Halogen"));
        assert_eq!(panel["brandLogo"], json!("/logo.svg"));
        assert!(panel.get("darkModeBrandLogo").is_none() && panel.get("brandLogoHeight").is_none());
        assert_eq!(panel["loginField"], json!("email"));
        assert_eq!(panel["locale"], json!("pt-BR"));
        assert_eq!(panel["timezone"], json!("Asia/Ho_Chi_Minh"));
        assert_eq!(panel["formattingLocale"], json!("vi-VN"));
        assert_eq!(panel["navigation"][0]["items"][0]["icon"], json!("users"));
        assert!(panel.get("userMenu").is_none() && panel.get("unsavedChangesAlerts").is_none());
        assert!(panel.get("defaultThemeMode").is_none() && panel.get("withoutThemeSwitcher").is_none());
        assert!(panel.get("hasNavigationBadges").is_none() && panel.get("creatableResources").is_none());
        assert_eq!(panel["density"], json!("comfortable"));
    }

    #[test]
    fn the_panel_shares_its_user_menu_and_its_unsaved_changes_alerts() {
        let panel = round_trip(Panel {
            user_menu: Some(UserMenu {
                position: UserMenuPosition::Sidebar,
                groups: vec![vec![MenuItem {
                    label: "Profile".into(),
                    url: Some("/profile".into()),
                    icon: Some(Icon::User),
                    ..MenuItem::default()
                }]],
            }),
            default_theme_mode: ThemeMode::Dark,
            density: Density::Compact,
            without_theme_switcher: true,
            unsaved_changes_alerts: true,
            ..Panel::default()
        });
        assert_eq!(panel["density"], json!("compact"));
        assert_eq!(
            panel["userMenu"],
            json!({
                "position": "sidebar",
                "groups": [[{ "label": "Profile", "url": "/profile", "icon": "user" }]],
            })
        );
        assert_eq!(panel["defaultThemeMode"], json!("dark"));
        assert_eq!(panel["withoutThemeSwitcher"], json!(true));
        assert_eq!(panel["unsavedChangesAlerts"], json!(true));
    }

    #[test]
    fn the_panel_shares_how_it_polls_the_database_notifications_and_where_the_bell_sits() {
        let panel = |polling_interval, position| {
            round_trip(Panel {
                database_notifications: Some(DatabaseNotifications {
                    polling_interval,
                    position,
                }),
                ..Panel::default()
            })
        };
        assert_eq!(
            panel(Some(30_000), DatabaseNotificationsPosition::Topbar)["databaseNotifications"],
            json!({ "pollingInterval": 30_000 })
        );
        assert_eq!(
            panel(None, DatabaseNotificationsPosition::Sidebar)["databaseNotifications"],
            json!({ "position": "sidebar" })
        );
        assert!(round_trip(Panel::default()).get("databaseNotifications").is_none());
    }

    #[test]
    fn the_panel_shares_where_its_toasts_show_and_whether_passwords_reveal() {
        let panel = round_trip(Panel {
            notifications_position: NotificationsPosition::TopCenter,
            without_revealable_passwords: true,
            ..Panel::default()
        });
        assert_eq!(panel["notificationsPosition"], json!("top-center"));
        assert_eq!(panel["withoutRevealablePasswords"], json!(true));
        let default = round_trip(Panel::default());
        assert!(default.get("notificationsPosition").is_none() && default.get("withoutRevealablePasswords").is_none());
    }

    #[test]
    fn the_panel_shares_its_error_notifications_by_status_and_its_opt_outs() {
        let panel = round_trip(Panel {
            login_url: Some("/admin/login".into()),
            error_notifications: BTreeMap::from([(
                413,
                ErrorNotification {
                    title: "Too large".into(),
                    body: None,
                },
            )]),
            without_breadcrumbs: true,
            without_error_notifications: true,
            ..Panel::default()
        });
        assert_eq!(panel["loginUrl"], json!("/admin/login"));
        assert_eq!(panel["errorNotifications"], json!({ "413": { "title": "Too large" } }));
        assert_eq!(panel["withoutBreadcrumbs"], json!(true));
        assert_eq!(panel["withoutErrorNotifications"], json!(true));
        let default = round_trip(Panel::default());
        assert!(default.get("errorNotifications").is_none() && default.get("withoutBreadcrumbs").is_none());
    }

    #[test]
    fn the_panel_shares_its_global_search_with_the_palette_s_key_bindings() {
        let panel = round_trip(Panel {
            global_search: Some(GlobalSearch {
                debounce: 500,
                key_bindings: vec![KeyBinding::primary(Key::K), KeyBinding::new(Key::Slash)],
            }),
            ..Panel::default()
        });
        assert_eq!(
            panel["globalSearch"],
            json!({ "debounce": 500, "keyBindings": "mod+k /" })
        );
        assert!(round_trip(Panel::default()).get("globalSearch").is_none());
    }

    #[test]
    fn the_panel_shares_its_content_widths_by_tailwind_size() {
        let panel = round_trip(Panel {
            max_content_width: Some(Width::Full),
            simple_page_max_content_width: Some(Width::Large),
            ..Panel::default()
        });
        assert_eq!(panel["maxContentWidth"], json!("full"));
        assert_eq!(panel["simplePageMaxContentWidth"], json!("lg"));
        let default = round_trip(Panel::default());
        assert!(default.get("maxContentWidth").is_none() && default.get("simplePageMaxContentWidth").is_none());
    }

    #[test]
    fn operations_are_lowercase() {
        for operation in [Operation::Create, Operation::Edit, Operation::View] {
            assert_eq!(round_trip(operation), json!(operation.as_str()));
        }
    }

    #[test]
    fn a_live_table_refreshes_on_request_unless_auto() {
        assert_eq!(round_trip(Live::default()), json!({}));
        assert_eq!(round_trip(Live { auto: true }), json!({ "auto": true }));
    }

    #[test]
    fn rejects_other_versions_and_missing_versions() {
        let mut json = serde_json::to_value(resource()).unwrap();
        json["v"] = json!(2);
        let error = serde_json::from_value::<Resource>(json.clone()).unwrap_err();
        assert!(error.to_string().contains("unsupported schema version 2"));
        json.as_object_mut().unwrap().remove("v");
        assert!(serde_json::from_value::<Resource>(json).is_err());
    }

    #[test]
    fn components_and_expressions_round_trip() {
        let component = Component {
            component: "Plugin\\ColorPicker".into(),
            props: props(json!({ "swatches": 8 })),
        };
        assert_eq!(
            round_trip(component),
            json!({ "component": "Plugin\\ColorPicker", "swatches": 8 })
        );
        let expr = Expr::And {
            exprs: vec![
                Expr::IsTrue {
                    field: "published".into(),
                },
                Expr::Not {
                    expr: Box::new(Expr::IsIn {
                        field: "status".into(),
                        values: vec![json!("draft"), json!(2)],
                    }),
                },
            ],
        };
        assert_eq!(
            round_trip(expr),
            json!({ "op": "and", "exprs": [
                { "op": "isTrue", "field": "published" },
                { "op": "not", "expr": { "op": "isIn", "field": "status", "values": ["draft", 2] } },
            ] })
        );
        let featured = round_trip(BuiltinComponent::Toggle(Toggle {
            field: FieldBase {
                visible_when: Some(Expr::Filled { field: "title".into() }),
                disabled_when: Some(Expr::Eq {
                    field: "status".into(),
                    value: json!("archived"),
                }),
                ..field("featured")
            },
            ..Toggle::default()
        }));
        assert_eq!(featured["visibleWhen"], json!({ "op": "filled", "field": "title" }));
        assert_eq!(
            featured["disabledWhen"],
            json!({ "op": "eq", "field": "status", "value": "archived" })
        );
        assert!(featured.get("hiddenWhen").is_none() && featured.get("requiredWhen").is_none());
    }

    #[test]
    fn an_infolist_lists_its_lazy_sections_once_each() {
        let infolist: Infolist = serde_json::from_value(json!({
            "columns": { "default": 2 },
            "components": [
                { "component": "Section", "heading": "Activity", "lazy": "activity", "children": [
                    { "component": "Section", "heading": "Totals", "lazy": "totals", "children": [] },
                ] },
                { "component": "Section", "heading": "Details", "children": [] },
                { "component": "Tabs", "children": [
                    { "component": "Tab", "key": "more", "label": "More", "children": [
                        { "component": "Section", "heading": "Activity", "lazy": "activity", "children": [] },
                    ] },
                ] },
            ],
        }))
        .unwrap();
        assert_eq!(infolist.lazy_sections(), ["activity", "totals"]);
    }
}
