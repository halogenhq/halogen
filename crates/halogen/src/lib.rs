//! Halogen: a type-safe admin panel framework for Laravel for Rust.
//!
//! Its guide ships with the crate, as Markdown in its `docs/` directory, which starts with
//! [Installation](https://github.com/halogenhq/halogen/blob/main/crates/halogen/docs/installation.md).

#![warn(missing_docs)]

pub mod action;
mod boot;
mod branding;
mod console;
pub mod csp;
pub mod custom;
mod dashboard;
mod database_notifications;
pub mod entries;
mod errors;
pub mod events;
pub mod export;
pub mod form;
mod http;
mod i18n;
pub mod import;
mod model_column;
mod navigation;
mod notification;
mod options;
mod page;
mod panel;
mod plugin;
pub mod relation_manager;
mod render_hook;
mod resource;
mod resource_url;
mod routes;
pub mod table;
pub mod testing;
mod trace;
mod url;
pub mod widgets;

pub use action::{Action, ActionDefinition, ActionResult, BulkAction, Input};
pub use branding::{Colors, ThemeColor};
pub use dashboard::Dashboard;
pub use database_notifications::{Database, DatabaseNotificationPage, DatabaseNotificationStore, NotifiableKey};
pub use halogen_macros::{
    Action, Blocks, HasLabel, HasOptions, Input, database_notification, page, relation_manager, resource,
};
pub use halogen_schema as schema;
pub use halogen_schema::{Color, Icon, Status, ThemeMode, UserMenuPosition, Width};
pub use http::handlers::passwords::check_current_password;
pub use model_column::{
    Boolean, DateTime, FilePath, HasKey, HasQuery, HasRelation, HasUniqueRule, KeyOf, ModelColumn, Numeric,
    RichContent, Searchable, Ternary, Text, TextInputValue, TextList, TextMap, Time,
};
pub use navigation::{Badge, MenuItem, NavigationGroup, NavigationItem, Sidebar};
pub use notification::{Notification, NotificationAction};
pub use options::{EnumColumn, HasLabel, HasOptions};
pub use page::Page;
pub use panel::{HalogenServiceProvider, Panel, any_user};
pub use plugin::{AssetModule, Plugin};
pub use render_hook::{HookComponent, RenderHook};
pub use resource::{
    Abilities, BoxFuture, FormRecord, IndexRecords, Labels, ModelResource, RecordAbility, RecordOptions, RecordPage,
    Resource, ResourcePolicy, SavedRecord, TableActions, TableQuery, Update, decode_key, edit_attributes,
    index_attributes, parse_key, version_token,
};
pub use resource_url::ResourcePage;
pub use trace::Trace;
pub use ts_rs::{self, TS};

/// The JSON types in [`Resource`]'s signatures, which the code that `#[halogen::resource]`
/// generates names through Halogen, so that the host needn't depend on `serde_json` or `serde`.
pub mod json {
    pub use serde::de::DeserializeOwned;
    /// For the `Serialize` impls of the row structs that `#[halogen::resource]` generates.
    pub use serde::{Serialize, Serializer};
    pub use serde_json::{Map, from_str, from_value, to_value};

    // An alias rather than a re-export: re-exporting the enum makes its `String` variant visible,
    // and compiler errors then spell `String` as `std::string::String`.
    /// A JSON value.
    pub type Value = serde_json::Value;
}
