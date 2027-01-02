//! The events of a panel's writes (D25), which audit logs, notifications and plugins listen to.
//!
//! A resource dispatches [`RecordCreated`], [`RecordUpdated`] and [`RecordDeleted`] after each write
//! of a record, [`ActionRan`] after each run of an action on one, and [`BulkActionRan`] after each
//! record that a bulk action ran on, inside the write's database transaction when the panel has one. A listener marked
//! `#[listener(at_dispatch)]` then runs inside it too, so that its own writes, such as an audit row,
//! commit or roll back with the record. Other listeners run once the transaction commits. One that fails after the
//! record is saved, which without a transaction is any listener, is reported, and the write still answers as saved.
//!
//! ```ignore
//! use halogen::events::RecordUpdated;
//! use laravel::event::{Event, listener};
//!
//! #[listener(at_dispatch)]
//! pub async fn audit(event: Event<RecordUpdated>) -> laravel::Result<()> {
//!     for change in &event.changes {
//!         // Store `event.actor`, `event.resource`, `event.key` and the change...
//!     }
//!     Ok(())
//! }
//! ```
//!
//! The events aren't generic over the model, so that a plugin can listen to the writes of every
//! resource. Only the panel's own writes dispatch them, and those always write one record at a time:
//! a bulk action, such as the bulk delete, writes each record on its own.
//!
//! A delete for good takes the files of the record's file fields with it once it commits, and
//! [`FilesNotDeleted`] follows with those that the disk kept.
//!
//! [`PageSaved`] follows the save of a schema page's form, such as the application's settings, in the
//! same way, and the run of an action on no record dispatches [`ResourceActionRan`], [`PageActionRan`]
//! or [`PanelActionRan`], by where the action shows.
//!
//! Each carries its [`Origin`]: the panel's own pages, an AI client through the panel's MCP server,
//! a client of its HTTP API, the panel's assistant, or a user who acts as the actor, which all write
//! through the same handlers.
//!
//! # Queued actions
//!
//! [`QueuedActionStarted`] follows when the first job of an action on the queue begins, and
//! [`QueuedActionEnded`] once its jobs ran or its user cancelled it. They share the run's ID. A listener
//! that fails is reported, and the run goes on.
//!
//! # Security events
//!
//! The panel also dispatches a [`SecurityEvent`] at each edge that a security trail records, and
//! logs it through `tracing` at the level its type names, with the panel, the user's key or the
//! login typed, and the address, but never a password or a record's values:
//!
//! | Event | When | Logged at |
//! |---|---|---|
//! | [`LoginFailed`] | A login that the panel refused, for its [`LoginFailure`] | `warn` |
//! | [`SecondFactorFailed`] | A wrong code, recovery code or passkey at the login's second step | `warn` |
//! | [`SecondFactorChanged`] | A user turned a second factor on or off, or added or removed a passkey | `info` |
//! | [`RecoveryCodesRegenerated`] | A user replaced their recovery codes | `info` |
//! | [`Lockout`] | A login over the throttle of its login or of its network | `warn` |
//! | [`LoggedIn`] | A login, or the first page that a user opens after one on a page of the application's | `info` |
//! | [`LoggedOut`] | A logout | `info` |
//! | [`PasswordResetRequested`] | A request for a reset link, whether or not the address has an account | `info` |
//! | [`PasswordReset`] | A new password set through a reset link | `info` |
//! | [`PasswordChanged`] | A user changed their password on the profile | `info` |
//! | [`LoggedOutForInactivity`] | A user who did nothing for as long as the panel allows, once their browser asks for a page again | `info` |
//! | [`LoginExpired`] | A login that lasted for as long as the panel allows, once their browser asks for a page again | `info` |
//! | [`OtherDevicesLoggedOut`] | A user logged out their other devices on the profile | `info` |
//! | [`AuthorizationDenied`] | A `403` to a logged-in user, or a denied save that goes back to its form | `warn` |
//! | [`ExportDownloaded`] | The download of a streamed export or of a queued export's file | `info` |
//! | [`ImportStarted`] | An import that the panel queued | `info` |
//! | [`ImportEnded`] | An import that finished, failed or was cancelled | `info`, or `warn` for one that failed |
//! | [`Registered`] | A guest's sign-up through the panel's registration | `info` |
//! | [`EmailChangeRequested`] | A user asked to change their email address, which waits for its link | `info` |
//! | [`EmailChanged`] | A new email address verified through its link | `info` |
//! | [`EmailChangeReverted`] | The old address's link that undid or blocked a change | `warn` |
//! | [`ImpersonationStarted`] | A user who began to act as another | `warn` |
//! | [`ImpersonationStopped`] | A user who stopped acting as another | `info` |
//! | [`AccountDeleted`] | A user who deleted their own account from the profile | `warn` |
//! | [`AccessTokenCreated`] | A user created a personal access token | `info` |
//! | [`AccessTokenRevoked`] | A user, or an admin, revoked a personal access token | `info` |
//! | [`AiClientAuthorized`] | A user, or an organization's identity provider, granted an AI client access | `info` |
//! | [`AiClientRevoked`] | A user, or an admin, revoked an AI client's access | `info` |
//! | [`AiScopeElevated`] | A user granted an AI client scopes it didn't have | `info` |
//! | [`AiGrantRefused`] | The authorization server refused an identity provider's grant | `warn` |
//! | [`AiToolCalled`] | An AI client or the assistant called one of the panel's tools | `info` |
//!
//! They run their listeners as they are dispatched, outside any transaction. A listener that fails
//! is reported, and the request goes on. [`AccountDeleted`] is the exception: the deletion's
//! transaction dispatches it before the user's row goes, so that a listener marked
//! `#[listener(at_dispatch)]` still finds the user, and the others run once it commits.
//!
//! Beside them, the panel dispatches Laravel's own events, `laravel::auth::events`, once for each
//! login, sign-up and reset, so that a listener of the application's hears the panel's as it hears the
//! website's:
//!
//! - A login attempt dispatches `AttemptingLogin`, then `LoggedIn` or `LoginFailed`, and one over the
//!   throttle dispatches `LoginThrottled` alone. A login through a provider carries the provider's ID
//!   for the user, such as `github:1234`. `LoginFailed` names its user only when the panel's access rule
//!   denied one, since Laravel doesn't tell a package whose password was wrong.
//! - A sign-up dispatches `Registered`, then `LoggedIn`.
//! - Starting and stopping an impersonation dispatch `LoggedIn`, as any use of Laravel's guard does.
//!   The hidden context holds [`ACTOR`] then, and at no other login of the panel's.

use std::collections::BTreeMap;

use laravel::context::Context;
use laravel::event::Event;
use laravel::queue::Queueable;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ai::Grant;
use crate::i18n::Label;
use crate::macro_support::dispatch;
use crate::schema::SelectOption;

/// The hidden [context](laravel::context) value that holds the key of the user a panel request is
/// for, as JSON. `Authenticate` adds it, so the jobs and workflows that a resource's hooks start
/// read it too: `laravel::context::get_hidden::<i64>(halogen::events::ACTOR)`.
pub const ACTOR: &str = "halogen.actor";

/// The hidden context value that holds the path of the panel a request is for, such as `/admin`.
pub const PANEL: &str = "halogen.panel";

/// The hidden context value that holds the [`Origin`] of a request's writes, as JSON, which the
/// panel's MCP server, its HTTP API, its assistant and an impersonation keep for their requests, so the
/// jobs and workflows that a write starts read it too. Without one, the writes are the panel's own.
pub const ORIGIN: &str = "halogen.origin";

const IP: &str = "halogen.ip";

pub(crate) fn enter_ip(request: &laravel::http::Request) {
    laravel::context::add_hidden(IP, request.ip().to_string());
}

// For what a host's own code may call outside a request too.
pub(crate) fn current_ip() -> Option<String> {
    Context::current().and_then(|_| laravel::context::get_hidden(IP))
}

/// Where a write comes from (D25, D49): the panel's own pages, an AI client through the panel's MCP
/// server, a client of its HTTP API, the panel's assistant, or a user who acts as the actor. The write
/// events, [`AuthorizationDenied`] and [`AiToolCalled`] carry it, and the activity log shows it, as
/// "Minh Nguyen via Claude". It names a credential by its ID, never by its secret.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Origin {
    /// The panel's own pages, and work that no call of another origin started.
    #[default]
    Panel,
    /// An AI client, through the panel's MCP server.
    Mcp {
        /// The client's name, such as `Claude`: its OAuth registration's, or its personal access
        /// token's.
        client: String,
        /// The ID of the access token that the call carried.
        token: String,
    },
    /// A client of the panel's HTTP API.
    Api {
        /// The client's name: its OAuth registration's, or its personal access token's.
        client: String,
        /// The ID of the access token that the call carried.
        token: String,
    },
    /// The panel's assistant, for the user who is signed in.
    Assistant {
        /// The ID of the conversation in which the user approved the write.
        conversation: String,
    },
    /// Another user, who acts as the actor on the panel's own pages.
    Impersonation {
        /// The key of the user who impersonates.
        impersonator: Value,
    },
}

impl Origin {
    /// The origin of the current request's writes, or of the work that one queued, as [`ORIGIN`]
    /// holds it: [`Origin::Panel`] when it holds none, and outside a request.
    pub fn current() -> Self {
        if Context::current().is_none() {
            return Self::Panel;
        }
        laravel::context::get_hidden(ORIGIN).unwrap_or_default()
    }

    pub(crate) fn enter(&self) {
        laravel::context::add_hidden(ORIGIN, self);
    }
}

/// What a [`FieldChange`] shows instead of a value that the model keeps secret: a
/// `laravel::hash::PasswordHash` or `laravel::crypt::Encrypted` column, or one the model doesn't
/// serialize.
pub const MASKED: &str = "[redacted]";

/// A form field whose column a write changed, with its value before and after. A create's values
/// were `null` before, and a delete's are `null` after. A secret value is [`MASKED`], unless it is
/// `null`. A `#[belongs_to_many]` field's values are the keys of the records it links, as text.
///
/// The activity log keeps an action's [`ActionChange`] as one too, under the change's name and with its label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FieldChange {
    /// The field's name.
    pub field: String,
    /// The label of an action's own change, which the activity log shows: none for a form field's, which the form
    /// labels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The value before the write.
    pub old: Value,
    /// The value after the write.
    pub new: Value,
    /// The titles of the records that either value names, as the writer's form showed them, by the field or by the path
    /// of a select in a list's items. The activity log keeps them, and an event has none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub labels: BTreeMap<String, Vec<SelectOption>>,
}

impl FieldChange {
    /// The change of `field` from `old` to `new`.
    pub fn new(field: impl Into<String>, old: impl Into<Value>, new: impl Into<Value>) -> Self {
        Self {
            field: field.into(),
            old: old.into(),
            new: new.into(),
            ..Self::default()
        }
    }
}

/// What an action changed beyond its record's columns, such as the roles that it gave a user through another
/// package's table, as its `handle` reports it with [`action::changed`](crate::action::changed): its name and its
/// label, with its value before and after the run.
///
/// ```ignore
/// action::changed(ActionChange::new("roles", "Roles", json!(before), json!(after)))?;
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ActionChange {
    /// What changed, such as `roles`.
    pub name: String,
    /// Its label in the locale of the run's request, such as "Roles".
    pub label: String,
    /// The value before the run.
    pub old: Value,
    /// The value after the run.
    pub new: Value,
}

impl ActionChange {
    /// The change of `name`, labelled `label`, from `old` to `new`.
    pub fn new(name: impl Into<String>, label: impl Into<Label>, old: impl Into<Value>, new: impl Into<Value>) -> Self {
        Self {
            name: name.into(),
            label: label.into().text(),
            old: old.into(),
            new: new.into(),
        }
    }

    /// Masks the values of a secret: each that isn't `null` is [`MASKED`], and the activity log shows that it
    /// changed alone.
    pub fn secret(mut self) -> Self {
        for value in [&mut self.old, &mut self.new] {
            if !value.is_null() {
                *value = Value::String(MASKED.to_owned());
            }
        }
        self
    }
}

macro_rules! write_event {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
        #[non_exhaustive]
        pub struct $name {
            /// The path of the panel, such as `/admin`.
            pub panel: String,
            /// The resource's slug, such as `posts`.
            pub resource: String,
            /// The record's key, such as `42`.
            pub key: Value,
            /// The record's title, which its resource gives it. None without one, and for a column whose type or
            /// whose model keeps its value secret.
            #[serde(default)]
            pub title: Option<String>,
            /// The key of the user who wrote the record.
            pub actor: Value,
            /// Where the write comes from.
            pub origin: Origin,
            /// The columns of the form's fields that the write changed.
            pub changes: Vec<FieldChange>,
        }

        impl $name {
            /// The change of `field`, if the write changed it.
            pub fn change(&self, field: &str) -> Option<&FieldChange> {
                self.changes.iter().find(|change| change.field == field)
            }
        }

        impl WriteEvent for $name {}
    };
}

write_event!(
    /// A panel created a record. Its changes hold the value of each of the form's fields.
    RecordCreated
);

write_event!(
    /// A panel updated a record. Its changes hold the fields whose columns the update changed.
    RecordUpdated
);

write_event!(
    /// A panel deleted a record. Its changes hold the value each of the form's fields had.
    RecordDeleted
);

write_event!(
    /// Files of a record that a panel deleted stay on their disk, since the disk refused to delete them or the database
    /// couldn't tell whether another record holds them. Its changes hold the paths of each field, in the items of a
    /// list as the record held them. The panel dispatches it once the delete commits, and reports each error.
    FilesNotDeleted
);

macro_rules! action_event {
    ($(#[$doc:meta])* $name:ident $({ $($(#[$own_doc:meta])* $own:ident: $type:ty,)* })?) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
        #[non_exhaustive]
        pub struct $name {
            /// The path of the panel, such as `/admin`.
            pub panel: String,
            /// The resource's slug, such as `posts`.
            pub resource: String,
            /// The record's key, such as `42`.
            pub key: Value,
            /// The record's title, which its resource gives it. None without one, and for a column whose type or
            /// whose model keeps its value secret.
            #[serde(default)]
            pub title: Option<String>,
            /// The key of the user who ran the action.
            pub actor: Value,
            /// Where the run comes from.
            pub origin: Origin,
            /// The action's wire name, such as `publish`.
            pub action: String,
            /// The columns of the form's fields that the action changed.
            pub changes: Vec<FieldChange>,
            /// What the action reported that it changed beyond the record's columns, in the order it reported
            /// them. An undo puts the form's fields back alone.
            #[serde(default)]
            pub action_changes: Vec<ActionChange>,
            $($($(#[$own_doc])* pub $own: $type,)*)?
        }

        impl $name {
            /// The change of `field`, if the action changed it.
            pub fn change(&self, field: &str) -> Option<&FieldChange> {
                self.changes.iter().find(|change| change.field == field)
            }
        }

        impl WriteEvent for $name {}
    };
}

action_event!(
    /// A panel ran an action on a record (D26). Its changes hold the form's fields whose columns the
    /// action changed.
    ActionRan
);

action_event!(
    /// A panel ran a bulk action on one of the selected records, inside that record's transaction.
    /// A run on several records dispatches one for each record it ran on, and none for a record that
    /// it skipped or that rolled back. Its changes hold the form's fields whose columns the action
    /// changed.
    BulkActionRan {
        /// What the events of one run share, such as `01K3V6ZJ8Q4M5N7P9R2S4T6V8X`.
        #[serde(default)]
        batch: String,
    }
);

/// A user ran an action of a resource on no record, such as one of its list's header.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ResourceActionRan {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`.
    pub resource: String,
    /// The key of the user who ran the action.
    pub actor: Value,
    /// Where the run comes from.
    pub origin: Origin,
    /// The action's wire name, such as `sync-partner-feed`.
    pub action: String,
}

impl WriteEvent for ResourceActionRan {}

/// A user ran a header action of a schema page, a custom page or a dashboard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PageActionRan {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The page's slug, under its cluster's, such as `website/settings`, and empty for the home
    /// dashboard.
    pub page: String,
    /// The key of the user who ran the action.
    pub actor: Value,
    /// Where the run comes from.
    pub origin: Origin,
    /// The action's wire name, such as `purge-cache`.
    pub action: String,
}

impl WriteEvent for PageActionRan {}

/// A user ran an action of the panel itself, such as one of its user menu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PanelActionRan {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who ran the action.
    pub actor: Value,
    /// Where the run comes from.
    pub origin: Origin,
    /// The action's wire name, such as `clear-my-drafts`.
    pub action: String,
}

impl WriteEvent for PanelActionRan {}

/// A user saved the form of a schema page, such as the application's settings. Its changes hold the
/// form's fields whose values the save changed from what the page's
/// [`mount`](crate::Page::mount) gave, each from `null` on a page without one, as
/// [`submit`](crate::Page::submit) received them. A password is [`MASKED`], as is a list whose items
/// hold one, and the user's current password isn't among them. A save that changes no field dispatches
/// none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PageSaved {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The page's slug, under its cluster's, such as `website/settings`.
    pub page: String,
    /// The key of the user who saved it.
    pub actor: Value,
    /// Where the save comes from.
    pub origin: Origin,
    /// The form's fields that the save changed.
    pub changes: Vec<FieldChange>,
}

impl PageSaved {
    /// The change of `field`, if the save changed it.
    pub fn change(&self, field: &str) -> Option<&FieldChange> {
        self.changes.iter().find(|change| change.field == field)
    }
}

impl WriteEvent for PageSaved {}

/// One of the write events, which
/// [`assert_write_event`](crate::testing::assert_write_event) asserts.
pub trait WriteEvent: std::fmt::Debug + Send + Sync + 'static {}

/// One of the security events, which [`assert_security_event`](crate::testing::assert_security_event)
/// asserts. Each logs itself at its documented level as the panel dispatches it.
pub trait SecurityEvent: std::fmt::Debug + Send + Sync + 'static {
    /// Writes the event to the log, without a password or a record's values.
    fn log(&self);
}

/// Why the panel refused a login. The login page never says which, so that it tells no one who has an
/// account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LoginFailure {
    /// A wrong password, or a login, a social account or a passkey that no user has.
    Credentials,
    /// The user proved who they are, and the panel's access rule denies them.
    PanelAccess,
    /// The login page's own check refused the login before its password was checked.
    LoginPage,
}

impl LoginFailure {
    // `denied` proved who they are.
    pub(crate) fn of<U>(denied: Option<&U>) -> Self {
        denied.map_or(Self::Credentials, |_| Self::PanelAccess)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Credentials => "credentials",
            Self::PanelAccess => "panel_access",
            Self::LoginPage => "login_page",
        }
    }
}

/// The panel refused a login, for its [`LoginFailure`]. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct LoginFailed {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The login typed, such as an email address, a social account's, such as `github:1234`, or `passkey` for a
    /// login with a passkey, which names none.
    pub login: String,
    /// Why the login was refused.
    pub reason: LoginFailure,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for LoginFailed {
    fn log(&self) {
        tracing::warn!(
            panel = %self.panel,
            login = %self.login,
            reason = self.reason.as_str(),
            ip = %self.ip,
            "Panel login failed"
        );
    }
}

/// A user turned one of their second factors on or off, or added or removed a passkey. Logged at
/// `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct SecondFactorChanged {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// `app`, `email` or `passkey`.
    pub factor: String,
    /// Whether the user turned it on, or added the passkey.
    pub enabled: bool,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for SecondFactorChanged {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            factor = %self.factor,
            enabled = self.enabled,
            ip = %self.ip,
            "Panel second factor changed"
        );
    }
}

/// A user replaced the recovery codes of their authenticator app, which the event never holds. The old
/// codes stopped working. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct RecoveryCodesRegenerated {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for RecoveryCodesRegenerated {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel recovery codes regenerated");
    }
}

/// The panel refused an answer to the login's second step. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct SecondFactorFailed {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user whose login asked for it.
    pub actor: Value,
    /// The ID of the factor, such as `app`, `email` or `passkey`, or `recovery_code`. It is empty for one that the
    /// user hasn't turned on.
    pub factor: String,
    /// The client's IP address.
    pub ip: String,
    /// Whether the panel refused an answer to the same challenge before. The activity log keeps the first one alone.
    #[serde(default)]
    pub repeated: bool,
}

impl SecurityEvent for SecondFactorFailed {
    fn log(&self) {
        tracing::warn!(
            panel = %self.panel,
            actor = %self.actor,
            factor = %self.factor,
            ip = %self.ip,
            "Panel second factor failed"
        );
    }
}

/// A login was refused before its password was checked, because the attempts of its login from the
/// network, or of the network whatever the login, are over the throttle. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct Lockout {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The login typed, such as an email address.
    pub login: String,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for Lockout {
    fn log(&self) {
        tracing::warn!(panel = %self.panel, login = %self.login, ip = %self.ip, "Panel login locked out");
    }
}

/// A user logged in to the panel, or came back to it with a remember cookie after their session ended.
/// Logged at `info`.
///
/// After a login on a page of the application's, or through a [`guard`](crate::Panel::guard), the
/// first page that the user opens in one of the application's panels dispatches it, once for the
/// session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct LoggedIn {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
    /// Whether a remember cookie logged the user in on the panel's own request. It is `false` for the
    /// login that asked for the cookie.
    pub remembered: bool,
}

impl SecurityEvent for LoggedIn {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            ip = %self.ip,
            remembered = self.remembered,
            "Panel login"
        );
    }
}

/// A user logged out of the panel. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct LoggedOut {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
}

impl SecurityEvent for LoggedOut {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, "Panel logout");
    }
}

/// A guest asked for a password reset link for an email address, which the panel answers alike whether
/// or not an account has it. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PasswordResetRequested {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The email address typed.
    pub email: String,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for PasswordResetRequested {
    fn log(&self) {
        tracing::info!(panel = %self.panel, email = %self.email, ip = %self.ip, "Panel password reset requested");
    }
}

/// A user set a new password through a reset link, which logs them out of their other sessions and
/// ends their access tokens and connected clients. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PasswordReset {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for PasswordReset {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel password reset");
    }
}

/// A user changed their password on the profile, which asks for the old one. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PasswordChanged {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for PasswordChanged {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel password changed");
    }
}

/// A user logged out every device but the one they are on from the profile, which asks for their
/// password. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct OtherDevicesLoggedOut {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for OtherDevicesLoggedOut {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel other devices logged out");
    }
}

/// The panel logged a user out because they did nothing for as long as its
/// [`idle_timeout`](crate::Panel::idle_timeout) allows. It is dispatched as their browser next asks for
/// a page or saves, so a browser that never comes back dispatches none. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct LoggedOutForInactivity {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key, or the key of the one who acted as them.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for LoggedOutForInactivity {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel logout for inactivity");
    }
}

/// The panel logged a user out because their login lasted for as long as its
/// [`login_lifetime`](crate::Panel::login_lifetime) allows. It is dispatched as their browser next asks
/// for a page or saves, so a browser that never comes back dispatches none. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct LoginExpired {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key, or the key of the one who acted as them.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for LoginExpired {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel login expired");
    }
}

/// The panel denied a logged-in user's request: a `403` from its access rule, a policy, a field they
/// may not change or a signed link that doesn't hold, or a save that the policy denies, which goes
/// back to its form with the denial as a toast. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AuthorizationDenied {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// Where the request comes from.
    pub origin: Origin,
    /// The request's method, such as `PATCH`.
    pub method: String,
    /// The request's path, such as `/admin/posts/42`, without its query string.
    pub path: String,
}

impl SecurityEvent for AuthorizationDenied {
    fn log(&self) {
        let (origin, client, impersonator) = match &self.origin {
            Origin::Panel => ("panel", None, None),
            Origin::Mcp { client, .. } => ("mcp", Some(client.as_str()), None),
            Origin::Api { client, .. } => ("api", Some(client.as_str()), None),
            Origin::Assistant { .. } => ("assistant", None, None),
            Origin::Impersonation { impersonator } => ("impersonation", None, Some(impersonator.to_string())),
        };
        tracing::warn!(
            panel = %self.panel,
            actor = %self.actor,
            origin,
            client,
            impersonator,
            method = %self.method,
            path = %self.path,
            "Panel authorization denied"
        );
    }
}

/// A user downloaded an export: the CSV file of a streamed one, or the file of a queued one, which
/// `file` names. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ExportDownloaded {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`, or a relation manager's path under its owner record,
    /// such as `staff/7/relations/posts`.
    pub resource: String,
    /// The user's key.
    pub actor: Value,
    /// The name of a queued export's file, such as `01k7xrwx0e4cmfrgz8f5t0xfjn.xlsx`. None for a
    /// streamed export, which has no file.
    pub file: Option<String>,
}

impl SecurityEvent for ExportDownloaded {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            resource = %self.resource,
            actor = %self.actor,
            file = self.file.as_deref(),
            "Panel export downloaded"
        );
    }
}

/// The first job of a queued action began, once the panel let its user in again. It leaves out what the
/// action's modal took, which may hold a secret.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct QueuedActionStarted {
    /// The run's ID, a ULID, which its [`QueuedActionEnded`] holds too.
    pub run: String,
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The tenant that the action runs under, as [`tenancy::id`](crate::tenancy::id) names it, such as
    /// `Publication:3`.
    pub tenant: Option<String>,
    /// The resource's slug, such as `posts`, or a relation manager's path under its owner record,
    /// such as `staff/7/relations/posts`. `None` for an action of a page.
    pub resource: Option<String>,
    /// The page's slug, for an action of a page.
    pub page: Option<String>,
    /// The action's name, such as `unsubscribe-selected`.
    pub action: String,
    /// The action's label, in the words of the user who ran it.
    pub label: String,
    /// The key of the user who ran it.
    pub actor: Value,
    /// Where the run was asked for.
    pub origin: Origin,
    /// How many records it runs on, and 0 for an action on none.
    pub records: u64,
}

/// How the run of a queued action ended. One that failed or was cancelled keeps what it wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum QueuedActionEnd {
    /// It ran, though it may have skipped records.
    Finished,
    /// It did nothing of what its user asked for, or stopped on an error.
    Failed,
    /// Its user cancelled it.
    Cancelled,
}

/// The jobs of a queued action ran, or its user cancelled it. It has no [`QueuedActionStarted`] when
/// none of them began. Its fields read as those of that event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
#[allow(missing_docs)]
pub struct QueuedActionEnded {
    pub run: String,
    pub panel: String,
    pub tenant: Option<String>,
    pub resource: Option<String>,
    pub page: Option<String>,
    pub action: String,
    pub label: String,
    pub actor: Value,
    pub origin: Origin,
    pub records: u64,
    /// How many of `records` it ran on, without those that it skipped or failed on.
    pub succeeded: u64,
    /// How it ended.
    pub end: QueuedActionEnd,
}

/// How an import ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum ImportEnd {
    /// Each row of the file was written or refused.
    Finished,
    /// Its run stopped on an error. "Try again" resumes it while its files are kept, and it ends once more.
    Failed,
    /// Its user cancelled it.
    Cancelled,
}

/// An import ended, with the rows that it wrote and refused by then. Logged at `info`, or at `warn`
/// when it failed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ImportEnded {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`, or a relation manager's path under its owner record,
    /// such as `staff/7/relations/posts`.
    pub resource: String,
    /// The key of the user who started it.
    pub actor: Value,
    /// How it ended.
    pub end: ImportEnd,
    /// How many rows it wrote.
    pub written: u64,
    /// How many rows it refused, such as those that fail their validation.
    pub refused: u64,
}

impl SecurityEvent for ImportEnded {
    fn log(&self) {
        let Self {
            panel,
            resource,
            actor,
            end,
            written,
            refused,
        } = self;
        match end {
            ImportEnd::Failed => {
                tracing::warn!(%panel, %resource, %actor, written, refused, "Panel import failed");
            }
            ImportEnd::Finished => {
                tracing::info!(%panel, %resource, %actor, written, refused, "Panel import finished");
            }
            ImportEnd::Cancelled => {
                tracing::info!(%panel, %resource, %actor, written, refused, "Panel import cancelled");
            }
        }
    }
}

/// A user started an import, which the panel queued. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ImportStarted {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The resource's slug, such as `posts`, or a relation manager's path under its owner record,
    /// such as `staff/7/relations/posts`.
    pub resource: String,
    /// The user's key.
    pub actor: Value,
    /// How many rows the file holds.
    pub rows: u64,
}

impl SecurityEvent for ImportStarted {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            resource = %self.resource,
            actor = %self.actor,
            rows = self.rows,
            "Panel import started"
        );
    }
}

/// A guest signed up through the panel's registration, which logged them in. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct Registered {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The new user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for Registered {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel registration");
    }
}

/// A user asked to change their email address: the new one received a link to verify it, and the old
/// one a notice with a link to revert the change. The address stays as it was until the new one is
/// verified. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct EmailChangeRequested {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for EmailChangeRequested {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = self.ip.as_deref(), "Panel email change requested");
    }
}

/// A user verified their new email address through its link, which made it theirs. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct EmailChanged {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for EmailChanged {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel email changed");
    }
}

/// The old address's link undid an email change, or blocked one that waited for its verification.
/// Logged at `warn`, since the owner of the old address didn't want the change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct EmailChangeReverted {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for EmailChangeReverted {
    fn log(&self) {
        tracing::warn!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel email change reverted");
    }
}

/// A user deleted their own account from the profile. The deletion's transaction dispatches it
/// before the user's row goes, and logs it at `warn` once it commits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AccountDeleted {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user whose account it was.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for AccountDeleted {
    fn log(&self) {
        tracing::warn!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel account deleted");
    }
}

/// A user began to act as another, whom the panel then shows them as. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ImpersonationStarted {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who impersonates.
    pub actor: Value,
    /// The key of the user impersonated.
    pub impersonated: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for ImpersonationStarted {
    fn log(&self) {
        tracing::warn!(
            panel = %self.panel,
            actor = %self.actor,
            impersonated = %self.impersonated,
            ip = %self.ip,
            "Panel impersonation started"
        );
    }
}

/// A user stopped acting as another, and is themselves again. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct ImpersonationStopped {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who impersonated.
    pub actor: Value,
    /// The key of the user impersonated.
    pub impersonated: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for ImpersonationStopped {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            impersonated = %self.impersonated,
            ip = %self.ip,
            "Panel impersonation stopped"
        );
    }
}

/// A user confirmed it's them on the confirm page, with their password or their second factor,
/// before an action that requires it. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PasswordConfirmed {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for PasswordConfirmed {
    fn log(&self) {
        tracing::info!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel password confirmed");
    }
}

/// A user answered the confirm page wrong: a password that isn't theirs, or a second factor's code
/// or passkey that doesn't pass. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct PasswordConfirmationFailed {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The user's key.
    pub actor: Value,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for PasswordConfirmationFailed {
    fn log(&self) {
        tracing::warn!(panel = %self.panel, actor = %self.actor, ip = %self.ip, "Panel password confirmation failed");
    }
}

/// A user created a personal access token, whose plain text the event never holds. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AccessTokenCreated {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who created the token, and whose it is.
    pub actor: Value,
    /// The token's ID.
    pub token: String,
    /// The token's name, such as `Claude Code`.
    pub name: String,
    /// What the token lets an AI client do.
    pub grant: Grant,
    /// When the token stops working.
    pub expires_at: Timestamp,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for AccessTokenCreated {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            token = %self.token,
            grant = %self.grant,
            expires_at = %self.expires_at,
            ip = self.ip.as_deref(),
            "Panel access token created"
        );
    }
}

/// A user revoked one of their personal access tokens, or ended it with a reset of their password, or
/// an admin revoked another user's. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AccessTokenRevoked {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who revoked the token.
    pub actor: Value,
    /// The key of the user whose token it was.
    pub user: Value,
    /// The token's ID.
    pub token: String,
    /// The token's name, such as `Claude Code`.
    pub name: String,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for AccessTokenRevoked {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            user = %self.user,
            token = %self.token,
            ip = self.ip.as_deref(),
            "Panel access token revoked"
        );
    }
}

/// An AI client gained access to a user's account: the user allowed it on the consent page, or an
/// organization's identity provider granted it, which `issuer` names. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AiClientAuthorized {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user whom the client acts as.
    pub actor: Value,
    /// The client's ID, such as the URL of its metadata document.
    pub client: String,
    /// What the client may do.
    pub grant: Grant,
    /// The identity provider that granted the access, or `None` for the user's consent.
    pub issuer: Option<String>,
    /// The name that the client gives itself, such as `Claude`.
    pub name: String,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for AiClientAuthorized {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            client = %self.client,
            grant = %self.grant,
            issuer = self.issuer.as_deref(),
            ip = self.ip.as_deref(),
            "Panel AI client authorized"
        );
    }
}

/// A user revoked an AI client's access to their account, or ended it with a reset of their password,
/// or an admin revoked it, which revoked the client's tokens. Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AiClientRevoked {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user who revoked the access.
    pub actor: Value,
    /// The key of the user whom the client acted as.
    pub user: Value,
    /// The client's ID.
    pub client: String,
    /// The name that the client gives itself, such as `Claude`.
    pub name: String,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for AiClientRevoked {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            user = %self.user,
            client = %self.client,
            ip = self.ip.as_deref(),
            "Panel AI client revoked"
        );
    }
}

/// A user granted an AI client scopes that its earlier consent left out, as a step-up asks. Logged
/// at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AiScopeElevated {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user whom the client acts as.
    pub actor: Value,
    /// The client's ID.
    pub client: String,
    /// The scopes that the step-up added.
    pub added: Grant,
    /// The name that the client gives itself, such as `Claude`.
    pub name: String,
    /// The client's IP address, or `None` outside a request.
    pub ip: Option<String>,
}

impl SecurityEvent for AiScopeElevated {
    fn log(&self) {
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            client = %self.client,
            added = %self.added,
            ip = self.ip.as_deref(),
            "Panel AI scope elevated"
        );
    }
}

/// The panel's authorization server refused an identity provider's grant for an AI client, and
/// issued nothing. It carries the reason, never the assertion. Logged at `warn`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AiGrantRefused {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The issuer that the assertion named, if it could be read.
    pub issuer: Option<String>,
    /// The client that presented the assertion.
    pub client: String,
    /// Why the grant was refused, such as `the assertion expired`.
    pub reason: String,
    /// The client's IP address.
    pub ip: String,
}

impl SecurityEvent for AiGrantRefused {
    fn log(&self) {
        tracing::warn!(
            panel = %self.panel,
            issuer = self.issuer.as_deref(),
            client = %self.client,
            reason = %self.reason,
            ip = %self.ip,
            "Panel AI grant refused"
        );
    }
}

/// What came of a tool's call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum AiToolOutcome {
    /// It read or wrote, or its run goes on in the queue.
    Answered,
    /// It waits for the user's yes, and wrote nothing. The call that follows it is an event of its own.
    Proposed,
    /// It was refused, such as for a record that the user may not read or a value that isn't valid.
    Refused,
    /// It failed on an error of the server, which is reported.
    Failed,
}

impl AiToolOutcome {
    fn as_str(self) -> &'static str {
        match self {
            Self::Answered => "answered",
            Self::Proposed => "proposed",
            Self::Refused => "refused",
            Self::Failed => "failed",
        }
    }
}

/// An AI client or the panel's assistant called one of the panel's tools, by what it did and on how many records. It
/// never holds what the call sent or what it read. A call over the rate limit reaches no tool, so it dispatches none.
/// Logged at `info`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Event, Queueable)]
#[non_exhaustive]
pub struct AiToolCalled {
    /// The path of the panel, such as `/admin`.
    pub panel: String,
    /// The key of the user whom the call acted as.
    pub actor: Value,
    /// The AI client with its token, or the assistant with its conversation.
    pub origin: Origin,
    /// The key of the tenant that the call ran under.
    pub tenant: Option<Value>,
    /// The tool's wire name, such as `list-records`.
    pub tool: String,
    /// The slug of the resource that the call named, such as `posts`. None for a tool over several, and for a slug that
    /// the panel doesn't have.
    pub resource: Option<String>,
    /// How many records it read or wrote, or asks to write.
    pub records: u64,
    /// What came of it.
    pub outcome: AiToolOutcome,
}

impl SecurityEvent for AiToolCalled {
    fn log(&self) {
        let (client, token) = match &self.origin {
            Origin::Mcp { client, token } | Origin::Api { client, token } => {
                (Some(client.as_str()), Some(token.as_str()))
            }
            Origin::Panel | Origin::Assistant { .. } | Origin::Impersonation { .. } => (None, None),
        };
        tracing::info!(
            panel = %self.panel,
            actor = %self.actor,
            client,
            token,
            tenant = self.tenant.as_ref().map(tracing::field::display),
            tool = %self.tool,
            resource = self.resource.as_deref(),
            records = self.records,
            outcome = self.outcome.as_str(),
            "Panel AI tool called"
        );
    }
}

pub(crate) async fn dispatch_security<E: SecurityEvent>(event: E) {
    event.log();
    dispatch_reported(event).await;
}

// A listener that fails is reported, so that the request goes on.
pub(crate) async fn dispatch_reported<E: Send + Sync + 'static>(event: E) {
    if let Err(error) = dispatch(event).await {
        laravel::report(error);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_origin_names_its_kind_and_is_the_panel_outside_a_request() {
        assert_eq!(Origin::current(), Origin::Panel);
        let mcp = Origin::Mcp {
            client: "Claude".into(),
            token: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into(),
        };
        assert_eq!(
            serde_json::to_value(&mcp).unwrap(),
            json!({ "kind": "mcp", "client": "Claude", "token": "01K7XRWX0E4CMFRGZ8F5T0XFJN" })
        );
        assert_eq!(
            serde_json::to_value(Origin::Assistant {
                conversation: "01K7XRWX0E4CMFRGZ8F5T0XFJN".into()
            })
            .unwrap(),
            json!({ "kind": "assistant", "conversation": "01K7XRWX0E4CMFRGZ8F5T0XFJN" })
        );
        let impersonation = Origin::Impersonation { impersonator: json!(1) };
        let kept = json!({ "kind": "impersonation", "impersonator": 1 });
        assert_eq!(serde_json::to_value(&impersonation).unwrap(), kept);
        assert_eq!(serde_json::from_value::<Origin>(kept).unwrap(), impersonation);
        assert_eq!(
            serde_json::from_value::<Origin>(json!({ "kind": "panel" })).unwrap(),
            Origin::Panel
        );
    }
}
