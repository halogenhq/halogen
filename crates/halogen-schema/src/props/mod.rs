//! The props of the panel's pages: what every page shares, [`SharedProps`], and what each
//! [`PageComponent`](crate::PageComponent) receives besides, such as [`ResourcesIndexProps`].
//!
//! They are the wire's contract, from one source: the TypeScript that a renderer reads is generated
//! from them, and `halogen::testing` reads every page that a test receives into its page's type, so
//! that a key renamed on either side fails a build or a test. Each page type flattens
//! [`SharedProps`] and names each of its own props, those that the server computes lazily included;
//! its TypeScript holds its own props alone, since Inertia adds the shared ones that
//! `sharedPageProps` types. A prop that a visit leaves out reads as its default: a partial reload
//! sends the props it asks for, a deferred or optional prop comes with a later request, and the
//! browser keeps a `once` prop it has. Record attributes are a JSON map ([`ResourceRecord`]), and a
//! table's records are the framework's paginator as it emits it, which the TypeScript names
//! `Records`.

/// The TypeScript of a map of props keyed by name, `$map`, which a page flattens by its name.
#[cfg(test)]
macro_rules! keyed_props_ts {
    ($map:ident, $key:ty, $value:ty, $docs:literal) => {
        impl ts_rs::TS for $map {
            type WithoutGenerics = Self;
            type OptionInnerType = Self;

            fn docs() -> Option<String> {
                Some(concat!("/**\n * ", $docs, "\n */\n").into())
            }

            fn name(_: &ts_rs::Config) -> String {
                stringify!($map).into()
            }

            fn inline(cfg: &ts_rs::Config) -> String {
                <std::collections::BTreeMap<$key, $value> as ts_rs::TS>::name(cfg)
            }

            fn inline_flattened(cfg: &ts_rs::Config) -> String {
                Self::name(cfg)
            }

            fn decl(cfg: &ts_rs::Config) -> String {
                format!("type {} = {};", Self::name(cfg), Self::inline(cfg))
            }

            fn decl_concrete(cfg: &ts_rs::Config) -> String {
                Self::decl(cfg)
            }

            fn visit_dependencies(visitor: &mut impl ts_rs::TypeVisitor) {
                visitor.visit::<$key>();
                visitor.visit::<$value>();
            }

            fn output_path() -> Option<std::path::PathBuf> {
                Some(concat!(stringify!($map), ".ts").into())
            }
        }
    };
}

mod ai_access;
mod auth;
mod pages;
mod resources;

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
#[cfg(test)]
use ts_rs::TS;

pub use ai_access::{
    AccessTokenItem, AiAccessState, AiClientItem, AiGrantSummary, AiResourceOption, CreatedAccessToken,
    NewAccessTokenOptions,
};
pub use auth::{
    AppAuthenticationSecret, AppAuthenticationState, AuthConfirmPasswordProps, AuthEmailVerificationPromptProps,
    AuthLoginProps, AuthMultiFactorChallengeProps, AuthRegisterProps, AuthRequestPasswordResetProps,
    AuthResetPasswordProps, AuthSetUpRequiredMultiFactorAuthenticationProps, EmailAuthenticationState,
    MultiFactorAuthenticationState, MultiFactorChallengeInput, MultiFactorChallengeProvider, RegisteredPasskey,
    SocialLoginProvider,
};
pub use pages::{DashboardProps, ErrorProps, PageError, PagesShowProps};
pub use resources::{
    ActivityIndexProps, BulkActionNames, FileUrls, FilterValue, OptionLabel, OptionLabels, RecordAbilities,
    RecordAbility, RecordActionStates, RecordGroup, RecordKeyedProps, RecordModal, RecordUrls, RecordVersions,
    RelationManagerTab, RelationManagerTable, RelationManagerTables, ResourcesCreateProps, ResourcesEditProps,
    ResourcesIndexProps, ResourcesRelatedProps, ResourcesViewProps, SavedView, SavedViews, SortLevel, TableLayout,
    TableQuery, TableState,
};

use crate::{DatabaseNotification, NavigationBadge, Panel, PanelUser};

/// The props that every page of the panel shares.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct SharedProps {
    /// The panel, with the sidebar and the user menu of a member.
    #[serde(default)]
    pub panel: Panel,
    /// The messages of the panel's locale, by key: Halogen's `en` catalog under the host's
    /// translations.
    #[serde(default)]
    pub translations: BTreeMap<String, String>,
    /// The logged-in user.
    #[serde(default)]
    pub auth: Auth,
    /// The badges of the sidebar's items, by URL, once they load after the page: only a panel with
    /// badges has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navigation_badges: Option<BTreeMap<String, NavigationBadge>>,
    /// How many of the user's notifications are unread, which every page of a panel that keeps them
    /// carries: `null` when the store failed to count them, which the server reported, and which
    /// hides the bell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread_database_notifications_count: Option<u64>,
    /// The user's notifications, newest first, once the drawer asks for them: the pages it has
    /// scrolled through.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub database_notifications: Option<DatabaseNotificationPage>,
    /// The props of the render hooks' components that each visit computes for the user, by their
    /// `propsKey`, once a page that shows one of them asks for them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub render_hook_props: Option<BTreeMap<String, Value>>,
    /// The user's runs of queued actions that go on, with their progress, and those that finished
    /// since the last visit, once: only a user who ran one has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queued_runs: Option<Vec<QueuedRun>>,
    /// The user's other tenants, once the tenant menu asks for them as it opens, so that a visit never
    /// reads the user's memberships: only a panel with a tenant switcher has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tenants: Option<Vec<TenantItem>>,
}

/// One of the user's tenants in the tenant menu, which leads to the page that the user is on, under that
/// tenant.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TenantItem {
    /// The tenant's name.
    pub name: String,
    /// The tenant's avatar, or none for its initials.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    /// The page that the user is on, under this tenant, or the tenant's home where that page has no
    /// counterpart, as for a record of the current tenant.
    pub url: String,
}

/// A run of a queued action that the user started, as the pages show its progress.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct QueuedRun {
    /// The run's batch.
    pub id: String,
    /// The action's label, such as "Unsubscribe".
    pub label: String,
    /// How many records it runs on.
    pub records: u64,
    /// How much of it has run, from 0 to 100.
    pub progress: u8,
    /// Whether every job of the run has run.
    pub is_finished: bool,
    /// Whether the user cancelled it.
    pub is_cancelled: bool,
    /// The URL that cancels it, with a `DELETE`.
    pub cancel_url: String,
}

/// How the browser of a panel that broadcasts connects to its Reverb server, which speaks the Pusher
/// protocol: the application's key, never its secret, the server's host and port, and the panel's
/// route that authorizes the private channels.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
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
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceMember {
    /// The ID that the session stores.
    #[cfg_attr(test, ts(type = "number | string"))]
    pub id: Value,
    /// The user's name.
    pub name: String,
    /// The URL of the user's avatar, when they have one.
    pub avatar_url: Option<String>,
}

/// What a form tells the others on its record's presence channel as the user moves between its
/// fields: the path of the field they are in, or none once they leave it, and never its value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(deny_unknown_fields)]
pub struct FieldFocus {
    /// The field's path, such as `title`.
    pub path: Option<String>,
}

/// The logged-in user, as every page shares them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(deny_unknown_fields)]
pub struct Auth {
    /// The user, or none for a guest.
    pub user: Option<PanelUser>,
    /// The impersonation that the user is in, when another user acts as them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub impersonation: Option<Impersonation>,
}

/// Another user's acting as the logged-in user, which every page's banner shows with a way to stop.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Impersonation {
    /// Where "Stop impersonating" sends its `DELETE`.
    pub stop_url: String,
}

/// A page of the user's notifications, an infinite scroll prop whose cursors travel apart from it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(deny_unknown_fields)]
pub struct DatabaseNotificationPage {
    /// The page's notifications, newest first.
    pub data: Vec<DatabaseNotification>,
}

/// A record's attributes, by column name, as the record's pages and tables receive them (D11).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
pub struct ResourceRecord(pub Map<String, Value>);

/// The name of the prop that holds a widget's data, `widget:{name}`, such as
/// `widget:posts-overview`. Each widget's data is a prop of its own, which loads apart from the page.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(test, derive(TS))]
#[cfg_attr(test, ts(type = "`widget:${string}`"))]
pub struct WidgetProp(String);

/// The name of the prop that holds a relation manager's table, `relationManager:{relation}`, such
/// as `relationManager:posts`. Each manager's table is a prop of its own, so that a partial reload
/// of one replaces it whole.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(test, derive(TS))]
#[cfg_attr(test, ts(type = "`relationManager:${string}`"))]
pub struct RelationManagerProp(String);

/// The data of a page's widgets, each under its prop, which loads apart from the page.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WidgetData(pub BTreeMap<WidgetProp, Value>);

#[cfg(test)]
keyed_props_ts!(
    WidgetData,
    WidgetProp,
    Value,
    "The data of a page's widgets, each under its prop, which loads apart from the page."
);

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
                "timezone": "UTC", "formattingLocale": "en", "navigation": [] },
            "auth": { "user": null },
            "requestPasswordResetUrl": "/admin/forgot-password",
        });
        let login: AuthLoginProps = serde_json::from_value(props.clone()).unwrap();
        assert_eq!(login.shared.panel.brand_name, "The Forge");
        assert_eq!(
            login.request_password_reset_url.as_deref(),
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
