use std::any::type_name;
use std::fmt::Debug;

use laravel::event::EventFake;

use crate::events::{
    AccessTokenCreated, AccessTokenRevoked, AccountDeleted, ActionRan, AiClientAuthorized, AiClientRevoked,
    AiGrantRefused, AiScopeElevated, AiToolCalled, AiToolOutcome, AuthorizationDenied, BulkActionRan,
    EmailChangeRequested, EmailChangeReverted, EmailChanged, ExportDownloaded, FilesNotDeleted, ImpersonationStarted,
    ImpersonationStopped, ImportEnd, ImportEnded, ImportStarted, Lockout, LoggedIn, LoggedOut, LoggedOutForInactivity,
    LoginExpired, LoginFailed, LoginFailure, OtherDevicesLoggedOut, PageActionRan, PageSaved, PanelActionRan,
    PasswordChanged, PasswordConfirmationFailed, PasswordConfirmed, PasswordReset, PasswordResetRequested,
    QueuedActionEnd, QueuedActionEnded, QueuedActionStarted, RecordCreated, RecordDeleted, RecordUpdated,
    RecoveryCodesRegenerated, Registered, ResourceActionRan, SecondFactorChanged, SecondFactorFailed, SecurityEvent,
    WriteEvent,
};

/// Assert that the panel dispatched a write event of type `E` that `matches`, as the framework's
/// event fake recorded it:
///
/// ```ignore
/// use halogen::events::RecordUpdated;
/// use laravel::event;
///
/// let events = event::fake();
/// app.halogen().update::<PostResource>(post.id, json!({ "title": "New" })).acting_as(&ann).await;
/// assert_write_event::<RecordUpdated>(&events, |event| {
///     event.resource == "posts" && event.change("title").is_some_and(|change| change.new == "New")
/// });
/// ```
///
/// Inside a database transaction, the fake records an event when the transaction commits, so a
/// write that rolled back dispatched none.
///
/// # Panics
///
/// Panics when no recorded event of type `E` matches, listing those that were recorded.
#[track_caller]
pub fn assert_write_event<E: WriteEvent>(events: &EventFake, matches: impl Fn(&E) -> bool) {
    assert_dispatched("write", events, matches);
}

/// Assert that the panel dispatched a security event of type `E` that `matches`, as the framework's
/// event fake recorded it:
///
/// ```ignore
/// use halogen::events::LoginFailed;
/// use laravel::event;
///
/// let events = event::fake();
/// app.post("/admin/login").json(json!({ "email": "ann@example.com", "password": "wrong" })).await;
/// assert_security_event::<LoginFailed>(&events, |event| event.login == "ann@example.com");
/// ```
///
/// # Panics
///
/// Panics when no recorded event of type `E` matches, listing those that were recorded.
#[track_caller]
pub fn assert_security_event<E: SecurityEvent>(events: &EventFake, matches: impl Fn(&E) -> bool) {
    assert_dispatched("security", events, matches);
}

#[track_caller]
fn assert_dispatched<E: Debug + Send + Sync + 'static>(kind: &str, events: &EventFake, matches: impl Fn(&E) -> bool) {
    let recorded = events.dispatched::<E>();
    assert!(
        recorded.iter().any(|event| matches(event)),
        "expected a `{}` {kind} event matching the predicate; recorded {} of them: {:#?}",
        type_name::<E>(),
        recorded.len(),
        recorded.iter().map(|event| &**event).collect::<Vec<&E>>(),
    );
}

/// An event of [`events`](crate::events) for the test of a listener, which only the panel builds otherwise:
///
/// ```ignore
/// use halogen::events::{FieldChange, RecordUpdated};
/// use halogen::testing::prelude::*;
///
/// let mut event = RecordUpdated::fixture();
/// event.resource = "products".to_owned();
/// event.key = json!(kettle.id);
/// event.changes = vec![FieldChange::new("stock", 3, 0)];
/// app.listener(unfeature_sold_out, event).await?;
/// ```
pub trait EventFixture: super::sealed::Sealed + Sized {
    /// The event as the panel at `/admin` dispatches it, with every other field empty: the test sets those that its
    /// listener reads.
    fn fixture() -> Self;
}

macro_rules! fixtures {
    ($($event:ident { $($field:ident $(: $value:expr)?),* })*) => {
        $(
            impl super::sealed::Sealed for $event {}

            impl EventFixture for $event {
                fn fixture() -> Self {
                    Self {
                        panel: "/admin".to_owned(),
                        $($field: fixtures!(@value $($value)?),)*
                    }
                }
            }
        )*
    };
    (@value) => {
        Default::default()
    };
    (@value $value:expr) => {
        $value
    };
}

fixtures! {
    RecordCreated { resource, key, title, actor, origin, changes }
    RecordUpdated { resource, key, title, actor, origin, changes }
    RecordDeleted { resource, key, title, actor, origin, changes }
    FilesNotDeleted { resource, key, title, actor, origin, changes }
    ActionRan { resource, key, title, actor, origin, action, changes, action_changes }
    BulkActionRan { resource, key, title, actor, origin, action, changes, action_changes, batch }
    ResourceActionRan { resource, actor, origin, action }
    PageActionRan { page, actor, origin, action }
    PanelActionRan { actor, origin, action }
    PageSaved { page, actor, origin, changes }
    LoginFailed { login, reason: LoginFailure::Credentials, ip }
    SecondFactorChanged { actor, factor, enabled, ip }
    RecoveryCodesRegenerated { actor, ip }
    SecondFactorFailed { actor, factor, ip, repeated }
    Lockout { login, ip }
    LoggedIn { actor, ip, remembered }
    LoggedOut { actor }
    PasswordResetRequested { email, ip }
    PasswordReset { actor, ip }
    PasswordChanged { actor, ip }
    OtherDevicesLoggedOut { actor, ip }
    LoggedOutForInactivity { actor, ip }
    LoginExpired { actor, ip }
    AuthorizationDenied { actor, origin, method, path }
    ExportDownloaded { resource, actor, file }
    QueuedActionStarted { run, tenant, resource, page, action, label, actor, origin, records }
    QueuedActionEnded { run, tenant, resource, page, action, label, actor, origin, records, succeeded, end: QueuedActionEnd::Finished }
    ImportEnded { resource, actor, end: ImportEnd::Finished, written, refused }
    ImportStarted { resource, actor, rows }
    Registered { actor, ip }
    EmailChangeRequested { actor, ip }
    EmailChanged { actor, ip }
    EmailChangeReverted { actor, ip }
    AccountDeleted { actor, ip }
    ImpersonationStarted { actor, impersonated, ip }
    ImpersonationStopped { actor, impersonated, ip }
    PasswordConfirmed { actor, ip }
    PasswordConfirmationFailed { actor, ip }
    AccessTokenCreated { actor, token, name, grant, expires_at: laravel::now().timestamp(), ip }
    AccessTokenRevoked { actor, user, token, name, ip }
    AiClientAuthorized { actor, client, grant, issuer, name, ip }
    AiClientRevoked { actor, user, client, name, ip }
    AiScopeElevated { actor, client, added, name, ip }
    AiGrantRefused { issuer, client, reason, ip }
    AiToolCalled { actor, origin, tenant, tool, resource, records, outcome: AiToolOutcome::Answered }
}
