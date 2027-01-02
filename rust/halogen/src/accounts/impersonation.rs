use std::future::Future;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::crypt::Encrypter;
use laravel::http::Request;
use laravel::routing::Router;
use laravel::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::PanelUser;
use crate::accounts::{logins, multi_factor_authentication as mfa};
use crate::events::ORIGIN;
use crate::hash::keyed_hash;
use crate::http::middleware::{panel_access, request_auth};
use crate::panel::{self, AnyPanel, Panels};
use crate::resource::BoxFuture;

pub(crate) const IMPERSONATOR: &str = "halogen.impersonator";

pub(crate) const IMPERSONATION: &str = "halogen.impersonation";

#[derive(Serialize, Deserialize)]
pub(crate) struct Impersonation {
    // The panel's `channel_path` and the user acted as, which the test kit, whose session names neither, leaves out.
    panel: Option<String>,
    impersonated: Option<Value>,
    // Of the impersonator, whose own sessions a change of their password ends.
    password: Option<String>,
    // Whether they had passed their second factor, which they get back as they stop.
    has_passed: bool,
}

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
    note = "implement `halogen::accounts::HasImpersonation` for `{Self}`"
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

// The key of the one who acts as `user`. The host may have logged another user in over the session, whom the impersonation
// has nothing to do with.
pub(crate) fn impersonator_of<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
) -> laravel::Result<Option<Value>> {
    match Impersonation::of(panel, session) {
        Some(impersonation) if impersonation.is_as(user)? => Ok(session.get(IMPERSONATOR)),
        _ => Ok(None),
    }
}

// A panel with a guard of the host's has no impersonation.
pub(crate) fn is_impersonating<U>(panel: &AnyPanel<U>, session: &Session) -> bool {
    panel.auth.guard.is_none() && session.has(IMPERSONATOR)
}

pub(crate) async fn begin<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    impersonator: &U,
    impersonated: &U,
) -> laravel::Result<()> {
    let impersonation = Impersonation {
        panel: Some(panel.channel_path()),
        impersonated: Some(serde_json::to_value(impersonated.auth_id())?),
        password: password_hash(impersonator)?,
        has_passed: mfa::has_passed(session, impersonator).await?,
    };
    mfa::forget_passed::<U>(session);
    session.put(IMPERSONATOR, impersonator.auth_id());
    session.put(IMPERSONATION, impersonation);
    logins::keep_told(session, impersonator)
}

pub(crate) async fn end<U: PanelUser>(
    session: &Session,
    impersonation: &Impersonation,
    impersonator: &U,
) -> laravel::Result<()> {
    session.forget(IMPERSONATOR);
    session.forget(IMPERSONATION);
    laravel::context::forget_hidden(ORIGIN);
    if impersonation.has_passed {
        return mfa::pass(session, impersonator).await;
    }
    mfa::forget_passed::<U>(session);
    Ok(())
}

// The panel that an impersonation started in let the impersonator in, whose check covers the user's there alone.
pub(crate) async fn has_passed_challenge<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
) -> laravel::Result<bool> {
    if mfa::has_passed(session, user).await? {
        return Ok(true);
    }
    match Impersonation::of(panel, session) {
        Some(impersonation) => Ok(impersonation.is_in(panel) && impersonation.is_as(user)?),
        None => Ok(false),
    }
}

impl Impersonation {
    pub(crate) fn of<U>(panel: &AnyPanel<U>, session: &Session) -> Option<Self> {
        match panel.auth.guard {
            Some(_) => None,
            None => session.get(IMPERSONATION),
        }
    }

    pub(crate) fn seeded<U: Authenticatable>(impersonator: &U) -> laravel::Result<Self> {
        Ok(Self {
            panel: None,
            impersonated: None,
            password: password_hash(impersonator)?,
            has_passed: true,
        })
    }

    pub(crate) fn is_in<U: PanelUser>(&self, panel: &AnyPanel<U>) -> bool {
        self.panel.as_ref().is_none_or(|path| *path == panel.channel_path())
    }

    pub(crate) fn is_as<U: PanelUser>(&self, user: &U) -> laravel::Result<bool> {
        let id = serde_json::to_value(user.auth_id())?;
        Ok(self
            .impersonated
            .as_ref()
            .is_none_or(|impersonated| *impersonated == id))
    }

    // The panel that it started in, where it stops too.
    async fn origin<U: PanelUser>(&self) -> laravel::Result<Option<(Arc<AnyPanel<U>>, ImpersonationRoutes<U>)>> {
        let panels = laravel::resolve::<Panels>().await?.all::<U>();
        Ok(panels
            .into_iter()
            .filter(|panel| self.is_in(panel))
            .find_map(|panel| Some((panel.clone(), panel.auth.impersonation?))))
    }

    pub(crate) async fn stop_url<U: PanelUser>(
        &self,
        panel: &AnyPanel<U>,
        user: &U,
    ) -> laravel::Result<Option<String>> {
        if !self.is_as(user)? {
            return Ok(None);
        }
        if self.is_in(panel) {
            return Ok(Some(panel.root_url("/impersonation")));
        }
        Ok(self
            .origin::<U>()
            .await?
            .map(|(panel, _)| panel.root_url("/impersonation")))
    }

    // Whether the impersonator could still start it: their password is the one they logged in with, and the host and
    // the panel still let them.
    async fn is_allowed<U: PanelUser>(&self, id: Value) -> laravel::Result<bool> {
        let Some((panel, routes)) = self.origin::<U>().await? else {
            return Ok(false);
        };
        let Some(impersonator) = (routes.impersonator)(id).await? else {
            return Ok(false);
        };
        if password_hash(&impersonator)? != self.password {
            return Ok(false);
        }
        // The host's rule may ask for its panel, which the request hasn't entered yet.
        laravel::context::add_hidden(panel::CURRENT, panel.name());
        Ok(panel_access(&panel, &impersonator).await?.allowed())
    }
}

fn password_hash<U: Authenticatable>(user: &U) -> laravel::Result<Option<String>> {
    let Some(hash) = user.auth_password() else {
        return Ok(None);
    };
    let encrypter = Encrypter::from_config(&laravel::config().app)?;
    Ok(Some(keyed_hash(&encrypter, hash.as_str())))
}

// Laravel's guard ends the sessions of a user whose password changed by the user logged in, who is the impersonated one
// here. So this ends an impersonation whose impersonator lost their own session meanwhile.
pub(crate) async fn end_refused<U: PanelUser>(panel: &AnyPanel<U>, request: Request) -> laravel::Result<Request> {
    let session = request.session()?.clone();
    let Some(id) = session.get::<Value>(IMPERSONATOR) else {
        return Ok(request);
    };
    let (request, auth) = request_auth::<U>(request).await?;
    let Some(user) = auth.user().await? else {
        return Ok(request);
    };
    let is_allowed = match Impersonation::of(panel, &session) {
        // The host logged another user in over the session, whom the impersonation has nothing to do with.
        Some(impersonation) if !impersonation.is_as(&user)? => return Ok(request),
        Some(impersonation) => impersonation.is_allowed::<U>(id).await?,
        None => false,
    };
    if !is_allowed {
        auth.logout_current_device().await?;
    }
    Ok(request)
}

pub(crate) struct ImpersonationRoutes<U> {
    pub(crate) start: fn(&mut Router),
    pub(crate) stop: fn(&mut Router),
    // To act as the user of the first key, for the one of the second alone.
    pub(crate) link: fn(String, String) -> laravel::Result<String>,
    // The user of the key, while they may impersonate.
    pub(crate) impersonator: fn(Value) -> BoxFuture<'static, Option<U>>,
}

impl<U> Clone for ImpersonationRoutes<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for ImpersonationRoutes<U> {}
