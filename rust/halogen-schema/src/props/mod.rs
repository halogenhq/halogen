//! The props of the panel's pages: what every page shares, [`SharedProps`], and what each
//! [`PageComponent`](crate::PageComponent) receives besides, such as [`ResourcesIndexProps`].
//!
//! The contract's `pages.schema.json` and `shared.schema.json` describe them, and
//! `halogen::testing` reads every page that a test receives into its page's type, so that a key
//! renamed on the server fails the test that reads the page. Each page type flattens
//! [`SharedProps`] and names each of its own props, those that the server computes lazily included.
//! A prop that a visit leaves out reads as its default: a partial reload sends the props it asks
//! for, a deferred or optional prop comes with a later request, and the browser keeps a `once` prop
//! it has. Record attributes are a JSON map ([`ResourceRecord`]), and a table's records are the
//! framework's paginator as it emits it, which the contract names `Records`.

mod ai_access;
mod auth;
mod pages;
mod resources;
mod screens;

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub use ai_access::{
    AccessTokenItem, AiAccessState, AiClientItem, AiClientServer, AiGrantSummary, AiResourceOption, AiTenantOption,
    CreatedAccessToken, NewAccessTokenOptions,
};
pub use auth::{
    AccountDeletionState, AppAuthenticationSecret, AppAuthenticationState, AuthConfirmPasswordProps,
    AuthEmailVerificationPromptProps, AuthLoginProps, AuthMultiFactorChallengeProps, AuthRegisterProps,
    AuthRequestPasswordResetProps, AuthResetPasswordProps, AuthSetUpRequiredMultiFactorAuthenticationProps, Device,
    DeviceKind, DevicesState, EmailAuthenticationState, IdleStatus, MultiFactorAuthenticationProviderState,
    MultiFactorAuthenticationState, MultiFactorChallengeInput, MultiFactorChallengeProvider, PasswordConfirmation,
    PasswordConfirmationStatus, RegisteredPasskey, SocialLoginProvider,
};
pub use pages::{
    ActionRecord, DashboardProps, ErrorDenial, ErrorProps, HiddenResource, HomeGuide, PageError, PagesShowProps,
};
pub use resources::{
    ActivityIndexProps, BoardColumnRecords, BulkActionNames, BulkActionRun, BulkSelection, CalendarView,
    ColumnSummaries, FileDetails, FileDetailsByPath, FileUrls, FileViewer, FilterValue, ListLayout, NamedImage,
    OptionLabel, OptionLabels, RecordAbilities, RecordAbility, RecordActionStates, RecordGroup, RecordKeyedProps,
    RecordModal, RecordNavigation, RecordParents, RecordPeek, RecordUrls, RecordVersions, RecordView,
    RelationManagerTab, RelationManagerTable, RelationManagerTables, ResourcesCreateProps, ResourcesEditProps,
    ResourcesIndexProps, ResourcesRelatedProps, ResourcesViewProps, SavedView, SavedViewLink, SavedViewWrite,
    SavedViews, SortLevel, TableLayout, TableQuery, TableState, TableSummaries,
};
pub use screens::{ScreensIndexProps, ScreensShowProps};

use crate::{DatabaseNotification, IconNodes, NavigationBadge, Notification, Panel, PanelUser};

/// The props that every page of the panel shares.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedProps {
    /// The panel, with the sidebar and the user menu of a member.
    #[serde(default)]
    pub panel: Panel,
    /// The drawings of the icons that the page's own props name, such as a header action's. What loads or is
    /// kept apart from the page carries its own: `resource`, the sidebar, the user menu, the records, the
    /// widgets and the notifications.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
    /// The logged-in user.
    #[serde(default)]
    pub auth: Auth,
    /// The badges of the sidebar's items, by URL, once they load after the page: only a panel with
    /// badges has them.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub navigation_badges: Option<Option<BTreeMap<String, NavigationBadge>>>,
    /// How many of the user's notifications are unread, which every page of a panel that keeps them
    /// carries: `null` when the store failed to count them, which the server reported, and which
    /// hides the bell.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub unread_database_notifications_count: Option<Option<u64>>,
    /// The user's notifications, newest first, once the drawer asks for them: the pages it has
    /// scrolled through.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub database_notifications: Option<Option<DatabaseNotificationPage>>,
    /// The props of the render hooks' components above the page's content that each visit computes for
    /// the user on the page, with its resource and its record, by their `propsKey`. A component scoped
    /// to resources or pages has props on those alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_hook_props: Option<BTreeMap<String, Value>>,
    /// The props of the other render hooks' components that each visit computes for the user on the
    /// page, by their `propsKey`, once a page that shows one of them asks for them. A component scoped
    /// to resources has props on those resources' pages alone.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub render_hook_props: Option<Option<BTreeMap<String, Value>>>,
    /// The queued actions, imports and exports that the user started in this panel and tenant and that
    /// go on, and those that ended within the last minute.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub queued_runs: Option<Option<Vec<QueuedRun>>>,
    /// The user's other tenants, once the tenant menu asks for them as it opens, so that a visit never
    /// reads the user's memberships: only a panel with a tenant switcher has them.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub tenants: Option<Option<Vec<TenantItem>>>,
}

/// One of the user's tenants in the tenant menu, which leads to the page that the user is on, under that
/// tenant.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TenantItem {
    /// The tenant's name.
    pub name: String,
    /// The tenant's avatar, or none for its initials.
    pub avatar_url: Option<String>,
    /// The page that the user is on, under this tenant, or the tenant's home where that page has no
    /// counterpart, as for a record of the current tenant.
    pub url: String,
}

/// A queued action, an import or an export that the user started, as every page follows it until it ends.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QueuedRun {
    /// The run's ID, the same from its start to its end.
    pub id: String,
    /// The action's label, such as "Unsubscribe", or the transfer's, such as "Import Subscribers".
    pub label: String,
    /// How many records or rows it runs on: 0 for an action on no record, whose title is its label
    /// alone.
    pub records: u64,
    /// How much of it has run, from 0 to 100. Absent while it waits, and where it has no parts to
    /// count, such as an action on no record.
    pub progress: Option<u8>,
    /// Whether the user cancelled it. The job that runs still finishes before the run ends.
    pub is_cancelled: bool,
    /// Whether the queue has started none of its jobs yet.
    pub is_waiting: bool,
    /// The command of a worker that takes it. In debug mode alone, while it waits.
    pub worker_command: Option<String>,
    /// The URL that cancels it, with a `DELETE`. Absent once it ended or was cancelled, and for an
    /// export.
    pub cancel_url: Option<String>,
    /// How it went, as the user's database notification says it. Absent while the run goes on.
    pub notification: Option<Notification>,
}

/// How the browser of a panel that broadcasts connects to its Reverb server, which speaks the Pusher
/// protocol: the application's key, never its secret, the server's host and port, and the panel's
/// route that authorizes the private channels.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Broadcasting {
    /// The application's key, `REVERB_APP_KEY`.
    pub key: String,
    /// The server's host, such as `localhost`.
    pub ws_host: String,
    /// The server's port, such as `8080`.
    pub ws_port: u16,
    /// Whether the connection is encrypted, `wss`.
    pub force_tls: bool,
    /// The URL that authorizes a subscription to a private channel of the page shown, the panel's
    /// `{panel}/broadcasting/auth`, or under a tenant the tenant's `{panel}/{tenant}/broadcasting/auth`.
    pub auth_endpoint: String,
}

/// A user on a record's presence channel, as the others who have the record open see them: what the
/// panel shows of them, never their email address.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceMember {
    /// The ID that the session stores.
    pub id: Value,
    /// The user's name.
    pub name: String,
    /// The URL of the user's avatar, when they have one.
    pub avatar_url: Option<String>,
}

/// What a form tells the others on its record's presence channel as the user moves between its
/// fields: the path of the field they are in, or none once they leave it, and never its value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldFocus {
    /// The field's path, such as `title`.
    pub path: Option<String>,
}

/// The logged-in user, as every page shares them.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Auth {
    /// The user, or none for a guest.
    #[serialize_always]
    pub user: Option<PanelUser>,
    /// The impersonation that the user is in, when another user acts as them.
    pub impersonation: Option<Impersonation>,
}

/// Another user's acting as the logged-in user, which every page's banner shows with a way to stop.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Impersonation {
    /// Where "Return to your account" sends its `DELETE`.
    pub stop_url: String,
}

/// A page of the user's notifications, an infinite scroll prop whose cursors travel apart from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DatabaseNotificationPage {
    /// The page's notifications, newest first.
    pub data: Vec<DatabaseNotification>,
    /// The drawings of the icons that the page's notifications name.
    #[serde(default, skip_serializing_if = "IconNodes::is_empty")]
    pub icon_nodes: IconNodes,
}

/// A record's attributes, by column name, as the record's pages and tables receive them (D11).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ResourceRecord(pub Map<String, Value>);

/// The name of the prop that holds a widget's data, `widget:{name}`, such as
/// `widget:posts-overview`. Each widget's data is a prop of its own, which loads apart from the page.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct WidgetProp(String);

/// The name of the prop that holds a relation manager's table, `relationManager:{relation}`, such
/// as `relationManager:posts`. Each manager's table is a prop of its own, so that a partial reload
/// of one replaces it whole.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct RelationManagerProp(String);

/// The data of a page's widgets, each under its prop, which loads apart from the page.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetData(pub BTreeMap<WidgetProp, Value>);

macro_rules! keyed_prop {
    ($prop:ident, $prefix:literal, $placeholder:literal, $what:literal) => {
        impl $prop {
            const PREFIX: &str = $prefix;
            const EXPECTED: &[&str] = &[concat!($prefix, $placeholder)];

            #[doc = concat!("The prop of the ", $what, " `name`.")]
            pub fn new(name: &str) -> Self {
                Self(format!("{}{name}", Self::PREFIX))
            }

            #[doc = concat!("The name of the ", $what, " whose prop it is.")]
            pub fn name(&self) -> &str {
                &self.0[Self::PREFIX.len()..]
            }

            /// The prop named `key`, when it is one.
            fn parse(key: &str) -> Option<Self> {
                key.strip_prefix(Self::PREFIX)
                    .filter(|name| !name.is_empty())
                    .map(Self::new)
            }
        }

        impl fmt::Display for $prop {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $prop {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let key = String::deserialize(deserializer)?;
                Self::parse(&key).ok_or_else(|| de::Error::unknown_field(&key, Self::EXPECTED))
            }
        }
    };
}

keyed_prop!(WidgetProp, "widget:", "{name}", "widget");
keyed_prop!(RelationManagerProp, "relationManager:", "{relation}", "relation");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_focus_carries_the_fields_path_and_never_its_value() {
        let focus = FieldFocus {
            path: Some("title".into()),
        };
        assert_eq!(round_trip(focus), json!({ "path": "title" }));
        assert_eq!(round_trip(FieldFocus::default()), json!({ "path": null }));
        let error = serde_json::from_value::<FieldFocus>(json!({ "path": "title", "value": "Hello" })).unwrap_err();
        assert!(error.to_string().starts_with("unknown field `value`"), "{error}");
    }

    #[test]
    fn a_keyed_prop_is_named_by_its_prefix() {
        let prop = WidgetProp::new("posts-overview");
        assert_eq!(round_trip(prop.clone()), json!("widget:posts-overview"));
        assert_eq!(prop.name(), "posts-overview");
        assert_eq!(RelationManagerProp::new("posts").to_string(), "relationManager:posts");
        for key in ["posts-overview", "widget:", "relationManager:posts"] {
            let error = serde_json::from_value::<WidgetProp>(json!(key)).unwrap_err();
            assert_eq!(
                error.to_string(),
                format!("unknown field `{key}`, expected `widget:{{name}}`")
            );
        }
    }

    #[test]
    fn a_page_reads_its_shared_props_and_denies_any_other() {
        let props = json!({
            "panel": { "path": "/admin", "brandName": "The Forge", "loginField": "email", "locale": "en",
                "catalogUrl": "/admin/lang/en.js",
                "timezone": "UTC", "formattingLocale": "en", "navigation": [] },
            "auth": { "user": null },
            "requestPasswordResetUrl": "/admin/forgot-password",
        });
        let login: AuthLoginProps = serde_json::from_value(props.clone()).unwrap();
        assert_eq!(login.shared.panel.brand_name, "The Forge");
        assert_eq!(serde_json::to_value(&login.shared.auth).unwrap(), props["auth"]);
        assert_eq!(
            login.request_password_reset_url.flatten().as_deref(),
            Some("/admin/forgot-password")
        );
        let mut renamed = props;
        let value = renamed
            .as_object_mut()
            .unwrap()
            .remove("requestPasswordResetUrl")
            .unwrap();
        renamed["requestPasswordResetUri"] = value;
        let error = serde_json::from_value::<AuthLoginProps>(renamed).unwrap_err();
        assert_eq!(error.to_string(), "unknown field `requestPasswordResetUri`");
    }
}
