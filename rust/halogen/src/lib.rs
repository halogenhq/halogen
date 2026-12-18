//! Open-source admin panels for Laravel Rust and Laravel Go, declared in typed code and guarded by your policies.
//!
//! This crate provides the Laravel Rust panel, typed resource builders, policy checks and request handlers.
//! Start with [`Panel`], declare resource forms in [`form`] and lists in [`table`], and verify requests with [`testing`].
//!
//! Read the [installation guide](https://halogenhq.dev/rust/docs/0.x/getting-started/installation)
//! to register a panel and the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources)
//! to connect models, policies, forms and tables.
//!
//! A patch may add an optional field to a public struct that has [`Default`], so end a literal of one
//! with `..Default::default()`. It adds no field to a struct without it, as the
//! [support policy](https://halogenhq.dev/docs/0.x/shared/support-policy) says.

#![warn(missing_docs, missing_debug_implementations)]

pub mod action;
pub mod activity_log;
pub mod ai;
pub mod api;
pub mod assistant;
pub mod auth;
mod boot;
pub mod broadcast;
pub mod cluster;
pub mod collaboration;
mod console;
pub mod csp;
pub mod custom;
mod custom_elements;
mod dashboard;
mod database_notifications;
#[cfg(feature = "dev-mcp")]
pub(crate) mod dev_mcp;
mod dialog_options;
pub mod discussions;
pub mod entries;
mod errors;
pub mod events;
pub mod export;
pub mod form;
pub mod global_search;
mod hash;
mod hooks;
mod http;
pub mod i18n;
mod icon_nodes;
mod icon_set;
pub mod import;
#[doc(hidden)]
pub mod macro_support;
pub mod mail;
mod mcp;
mod model_column;
mod model_database;
mod navigation;
mod notification;
mod options;
mod page;
mod panel;
mod panel_id;
mod panel_user;
mod placement;
mod plugin;
mod public_file;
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
pub mod store;
pub mod table;
pub mod tenancy;
pub mod testing;
mod theme;
mod time;
mod trace;
mod url;
pub mod widgets;
mod workplace;

pub use action::{
    Action, ActionDefinition, ActionResult, BulkAction, BulkCollectionAction, Fail, Input, RowPatch, Skip,
};
pub use cluster::Cluster;
pub use custom_elements::CustomElements;
pub use dashboard::Dashboard;
pub use database_notifications::{Database, DatabaseNotificationPage, NotifiableKey};
pub use discussions::{DiscussionChannel, DiscussionReason};
pub use halogen_macros::{
    AccessTokenStore, Action, ActivityLogStore, Blocks, Cluster, CollaborationDraftStore, ConversationStore,
    DatabaseNotificationStore, DiscussionStore, HasColor, HasDescription, HasIcon, HasLabel, HasOptions, Input,
    OauthStore, Row, SavedViewStore, ScreenStore, ability, page, relation_manager, resource,
};
pub use halogen_schema as schema;
pub use halogen_schema::{
    Color, DatabaseNotificationsPosition, Density, Icon, IconAlias, Key, KeyBinding, NotificationsPosition, ScreenSize,
    Status, SubNavigationPosition, ThemeMode, UserMenuPosition, Width,
};
pub use hooks::{RelationManagerHooks, ResourceHooks, StoreHooks};
pub use http::middleware::is_session_read_only;
pub use icon_set::IconSet;
pub use model_column::{
    Boolean, Code, DateTime, FileNames, FilePath, HasRelation, HoldsValue, IntoModelColumns, LocaleMap, ModelColumn,
    MorphColumn, Numeric, Position, RichContent, Searchable, SliderValue, Ternary, Text, TextInputValue, TextList,
    TextMap, Time, TimeOfDay,
};
pub use navigation::{Badge, MenuItem, NavigationBuilder, NavigationGroup, NavigationItem, NavigationParent, Sidebar};
pub use notification::{Notification, NotificationAction};
pub use options::{EnumColumn, HasColor, HasDescription, HasIcon, HasLabel, HasOptions};
pub use page::{
    NestedResource, Page, PageOptions, PageStore, PageTable, PanelPage, RecordPage, SubNavigation, SubNavigationPage,
};
pub use panel::{
    AbilitySubject, AnyPanel, AuthorizeWith, ByName, Colors, Font, HalogenServiceProvider, IntoAbility, NamedAbility,
    Panel, PanelAbility, PolicyAbility, ThemeColor, Unnamed, any_user, panel, user_name,
};
pub use panel_id::{Admin, PanelId, is_panel};
pub use panel_user::PanelUser;
pub use placement::Placement;
pub use plugin::{AssetModule, ModuleTarget, Plugin, RendererId, plugin};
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
