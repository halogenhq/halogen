use std::future::Future;

use laravel::routing::Router;
use laravel::session::Session;

use crate::PanelUser;
use crate::auth::multi_factor_authentication as mfa;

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

pub(crate) fn impersonator<U: PanelUser>(session: &Session) -> Option<U::Id> {
    session.get::<U::Id>(IMPERSONATOR)
}

pub(crate) fn is_impersonating(session: &Session) -> bool {
    session.has(IMPERSONATOR)
}

pub(crate) fn begin<U: PanelUser>(session: &Session, impersonator: &U, impersonated: &U) -> laravel::Result<()> {
    session.put(IMPERSONATOR, impersonator.auth_id());
    mfa::pass(session, impersonated)
}

pub(crate) fn end<U: PanelUser>(session: &Session, impersonator: &U) -> laravel::Result<()> {
    session.forget(IMPERSONATOR);
    mfa::pass(session, impersonator)
}

#[derive(Clone, Copy)]
pub(crate) struct ImpersonationRoutes {
    pub(crate) start: fn(&mut Router),
    pub(crate) stop: fn(&mut Router),
    pub(crate) link: fn(String) -> laravel::Result<String>,
}
