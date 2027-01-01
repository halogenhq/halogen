//! Admin panels for Laravel Rust. A [`Panel`] registers resources, checks access and serves
//! the pages that its [`Renderer`] draws from Inertia props.
//!
//! # Quick start
//!
//! 1. Run `cargo add halogen` with a renderer's crate in the application. Keep its database driver enabled.
//! 2. Add `halogen::HalogenServiceProvider::<R>::new()`, with the renderer's type as `R`, to the providers in
//!    `src/app.rs` and run `laravel halogen:install`. Replace the installer provider with `admin::panel()`.
//! 3. Set the admission policy passed to [`Panel::new`]. Keep `.renderer::<R>()` on the panel.
//! 4. Declare the model and policy with `#[halogen::resource]` on an implementation of [`ResourceHooks`].
//!    Bind [`form::TextInput`] and [`table::TextColumn`] to the same model column, such as `Product::name`.
//! 5. Register the resource with `.resource::<ProductResource>()`. Run the generated panel boot test
//!    and check allowed and denied requests.
//!
//! See [installation](https://halogenhq.dev/rust/docs/0.x/getting-started/installation) for the provider
//! setup and [the product quickstart](https://halogenhq.dev/rust/docs/0.x/getting-started/quickstart)
//! for a complete resource and its tests.
//!
//! # Module map
//!
//! | Task | Start with |
//! |---|---|
//! | Decide who can enter and which records they can reach | [`accounts`], [`tenancy`], [`PanelUser`] |
//! | Declare a resource and its relationships | [`ResourceHooks`], [`relation_manager::RelationManagers`], [`store`] |
//! | Edit, list and display records | [`form`], [`table`], [`entries`] |
//! | Run actions, transfer data and observe writes | [`action`], [`import`], [`export`], [`events`] |
//! | Build pages and extend the panel | [`Page`], [`widgets`], [`Plugin`], [`custom`], [`i18n`] |
//! | Give clients scoped access | [`ai`], [`api`], [`assistant`] |
//! | Check responses and side effects | [`testing`], [`schema`] |
//!
//! End public struct literals that implement [`Default`] with `..Default::default()`. The
//! [support policy](https://halogenhq.dev/rust/docs/0.x/prologue/support-policy) allows a patch to add
//! optional fields to those structs. It keeps the fields of structs without `Default` fixed.

#![warn(missing_docs, missing_debug_implementations)]
// With Laravel's `s3`, the futures of a release build nest deeper than Rust 1.99's default of 128.
#![recursion_limit = "256"]

pub mod accounts;
pub mod action;
pub mod activity_log;
pub mod ai;
pub mod api;
pub mod assistant;
mod boot;
pub mod broadcast;
mod cache_lock;
pub mod cluster;
mod codes;
pub mod collaboration;
mod console;
mod contrast;
pub mod csp;
pub mod custom;
mod custom_elements;
mod dashboard;
mod dashboard_layouts;
mod database_notifications;
#[cfg(feature = "dev-mcp")]
pub(crate) mod dev_mcp;
mod dialog_options;
pub mod discussions;
pub mod entries;
mod errors;
pub mod events;
pub mod export;
mod file_details;
pub mod form;
pub mod global_search;
mod hash;
mod hooks;
mod http;
pub mod i18n;
mod icon_nodes;
mod icon_set;
pub mod import;
mod list_cell;
#[doc(hidden)]
pub mod macro_support;
pub mod mail;
mod mcp;
mod model_column;
mod model_database;
mod model_type;
mod navigation;
mod notification;
mod offered;
mod options;
mod page;
mod panel;
mod panel_id;
mod panel_user;
mod placement;
mod plugin;
mod progress;
mod public_file;
pub mod public_network;
#[cfg(test)]
mod ready;
mod record_links;
pub mod records;
mod redaction;
pub mod relation_manager;
mod render_hook;
mod renderer;
mod resource;
mod resource_url;
pub mod rich_content;
mod saved_views;
pub mod screens;
mod site;
mod sparkline;
pub mod store;
pub mod table;
pub mod tenancy;
pub mod testing;
mod theme;
mod trace;
mod url;
mod version;
pub mod widgets;
mod workplace;

pub use action::{
    Action, ActionDefinition, ActionResult, BulkAction, BulkCollectionAction, Fail, Input, RevealedValues, RowPatch,
    Skip,
};
pub use cluster::Cluster;
pub use custom_elements::CustomElements;
pub use dashboard::Dashboard;
pub use dashboard_layouts::PlacedWidget;
pub use database_notifications::{Database, DatabaseNotificationPage, NotifiableKey};
pub use discussions::{DiscussionChannel, DiscussionReason};
pub use halogen_macros::{
    AccessTokenStore, Action, ActivityLogStore, Blocks, Cluster, CollaborationDraftStore, ConversationStore,
    DashboardLayoutStore, DatabaseNotificationStore, DiscussionMuteStore, DiscussionStore, HasColor, HasDescription,
    HasIcon, HasLabel, HasOptions, Input, OauthStore, Row, SavedViewStore, ScreenStore, ability, page,
    relation_manager, resource,
};
pub use halogen_schema as schema;
pub use halogen_schema::props::NamedImage;
pub use halogen_schema::{
    Color, DatabaseNotificationsPosition, Density, Icon, IconAlias, Key, KeyBinding, NotificationsPosition, ScreenSize,
    Status, SubNavigationPosition, ThemeMode, UserMenuPosition, Width,
};
pub use hooks::{RelationManagerHooks, ResourceHooks, StoreHooks};
pub use http::middleware::is_session_read_only;
pub use icon_set::IconSet;
pub use model_column::{
    Boolean, Code, DateTime, FileNames, FilePath, HasRelation, HoldsValue, IntoModelColumns, LocaleMap, ModelColumn,
    MorphColumn, Numeric, Position, RichContent, Searchable, SliderValue, StandardCode, Ternary, Text, TextInputValue,
    TextList, TextMap, TextPairs, Time, TimeOfDay,
};
pub use navigation::{Badge, MenuItem, NavigationBuilder, NavigationGroup, NavigationItem, NavigationParent, Sidebar};
pub use notification::{Notification, NotificationAction};
pub use options::{EnumColumn, HasColor, HasDescription, HasIcon, HasLabel, HasOptions};
pub use page::{
    NestedResource, Page, PageOptions, PageStore, PageTable, PanelPage, RecordPage, SubNavigation, SubNavigationPage,
};
pub use panel::{
    AbilitySubject, AnyPanel, AuthorizeWith, ByName, Colors, EnvironmentIndicator, Font, HalogenServiceProvider,
    IntoAbility, NamedAbility, Panel, PanelAbility, PolicyAbility, ThemeColor, Unnamed, any_user, can_open_a_panel,
    panel, panel_url_for, user_name,
};
pub use panel_id::{Admin, PanelId, is_panel};
pub use panel_user::{PanelUser, user};
pub use placement::Placement;
pub use plugin::{AssetModule, ModuleTarget, Plugin, RendererId, plugin, plugin_now};
pub use record_links::{RecordLink, record_links};
pub use render_hook::RenderHook;
pub use render_hook::{HookComponent, HookPage, HookRegistration};
pub use renderer::Renderer;
pub use resource::{
    ColumnValues, CreateWrite, DeleteWrite, ErasedRecord, Lens, ModelQuery, ModelResource, PanelColumn, PanelFilter,
    RecordAbility, RecordLessPage, ReplacedCreate, ReplacedDelete, ReplacedSave, Resource, ResourceAbility,
    ResourceAdditions, ResourceConfiguration, ResourceIdentity, SaveWrite, SoftDeletes, reaches_nothing,
};
pub use resource_url::{RedirectPage, ResourcePage};
pub use saved_views::{NewSavedView, SavedViewChanges};
pub use tenancy::{BillingProvider, HasTenants, Tenant};
pub use theme::Theme;

/// The JSON types in the signatures of a [`Resource`]'s capabilities, which the code that `#[halogen::resource]`
/// generates names through Halogen, so that the host needn't depend on `serde_json` or `serde`.
pub mod json {
    pub use serde::de::DeserializeOwned;
    /// For the `Serialize` impls of the row structs that `#[halogen::resource]` generates.
    pub use serde::{Serialize, Serializer};
    pub use serde_json::{Map, from_str, from_value, to_value};

    /// The JSON Schema 2020-12 of a value that a write takes or a read returns, as a field's, a
    /// filter's and an input's `json_schema` give it: inline, without `$schema` or `$ref`.
    pub use schemars::Schema;

    /// What gives an input's member that no form field writes its schema, such as a map or a struct
    /// that derives `schemars::JsonSchema`.
    pub use schemars::JsonSchema;

    // An alias rather than a re-export: re-exporting the enum makes its `String` variant visible,
    // and compiler errors then spell `String` as `std::string::String`.
    /// A JSON value.
    pub type Value = serde_json::Value;
}
