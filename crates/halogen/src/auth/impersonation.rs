//! Impersonation, which [`Panel::impersonation`](crate::Panel::impersonation) turns on: a user whom
//! [`HasImpersonation::can_impersonate`] allows acts as another through
//! [`ImpersonateAction`](crate::action::ImpersonateAction), and a banner on every page offers to stop.
//!
//! The session keeps only the impersonator's key, under [`IMPERSONATOR`], while the guard logs the
//! impersonated user in; stopping logs the impersonator back in and forgets the key.

use std::future::Future;

use laravel::routing::Router;
use laravel::session::Session;

use crate::auth::multi_factor_authentication as mfa;
use crate::http::PanelUser;

/// The session key that holds the impersonator's key, as JSON, while they act as another user.
pub(crate) const IMPERSONATOR: &str = "halogen.impersonator";

/// A user who may act as another, or be acted as, through a panel's
/// [`ImpersonateAction`](crate::action::ImpersonateAction).
///
/// By default nobody impersonates, and a user who may impersonate others is never impersonated, so
/// that an admin's account is never acted as:
///
/// ```ignore
/// impl HasImpersonation for User {
///     fn can_impersonate(&self) -> bool {
///         self.is_admin()
///     }
///
///     async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
///         User::find(id).await
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't impersonate or be impersonated",
    note = "implement `halogen::auth::HasImpersonation` for `{Self}`"
)]
pub trait HasImpersonation: PanelUser + Sized {
    /// Whether the user may act as others. No one, unless the host says otherwise.
    fn can_impersonate(&self) -> bool {
        false
    }

    /// Whether others may act as the user: anyone who may not impersonate others, unless the host
    /// says otherwise.
    fn can_be_impersonated(&self) -> bool {
        !self.can_impersonate()
    }

    /// The user with the ID `id`, read again from the database: the impersonated user as the action's
    /// link opens, and the impersonator as they stop.
    fn find_for_impersonation(id: Self::Id) -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// The key of the user who impersonates in this session, if anyone does.
pub(crate) fn impersonator<U: PanelUser>(session: &Session) -> Option<U::Id> {
    session.get::<U::Id>(IMPERSONATOR)
}

/// Whether the session's user acts as someone else.
pub(crate) fn is_impersonating(session: &Session) -> bool {
    session.has(IMPERSONATOR)
}

/// Keeps `impersonator`'s key in the session, and marks `impersonated`'s second factor as passed: the
/// impersonator passed their own to get here.
pub(crate) fn begin<U: PanelUser>(session: &Session, impersonator: &U, impersonated: &U) -> laravel::Result<()> {
    session.put(IMPERSONATOR, impersonator.auth_id());
    mfa::pass(session, impersonated)
}

/// Forgets the impersonator's key, and marks their own second factor as passed again.
pub(crate) fn end<U: PanelUser>(session: &Session, impersonator: &U) -> laravel::Result<()> {
    session.forget(IMPERSONATOR);
    mfa::pass(session, impersonator)
}

/// The routes of a panel's impersonation, which [`Panel::impersonation`](crate::Panel::impersonation)
/// captures where the user type's bound holds.
#[derive(Clone, Copy)]
pub(crate) struct ImpersonationRoutes {
    /// The action's signed link, among the logged-in routes.
    pub(crate) start: fn(&mut Router),
    /// "Stop impersonating", which needs only a login.
    pub(crate) stop: fn(&mut Router),
    /// The signed link that starts impersonating the user whose route parameter it takes, for a
    /// minute, in the panel that registered the routes.
    pub(crate) link: fn(String) -> laravel::Result<String>,
}
