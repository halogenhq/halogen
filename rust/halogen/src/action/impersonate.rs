//! The action that acts as another user, on the records of a resource of the panel's users.

use laravel::auth::Access;
use laravel::prelude::*;
use laravel::url;

use super::{Action, ActionDefinition, ActionName, ActionResult};
use crate::auth::{HasImpersonation, user_param};
use crate::http::handlers::impersonations;
use crate::resource::ModelResource;
use crate::{Icon, PanelId};

/// How long the link that the run leads to works: the run itself sends the browser there.
const LINK_SECONDS: i64 = 60;

/// Acts as the record's user, as Filament's impersonation plugins do: the panel then shows what that
/// user sees, with a banner that offers to stop, until the impersonator stops. It runs on the records
/// of a resource whose model is the panel's user, in a panel with
/// [`impersonation`](crate::Panel::impersonation), without which the panel fails to boot, naming the
/// resource:
///
/// ```ignore
/// fn record_actions(actions: Actions<Self>) -> Actions<Self> {
///     actions.add::<EditAction>().add::<ImpersonateAction>()
/// }
/// ```
///
/// It shows to the users whom [`can_impersonate`](HasImpersonation::can_impersonate) allows, on the
/// records that [`can_be_impersonated`](HasImpersonation::can_be_impersonated) allows and the panel's
/// access rule lets in, but never on the user's own record. Its run leads the browser to a signed
/// link of a minute, for the user who ran it, where the switch happens.
#[derive(Debug)]
pub struct ImpersonateAction;

impl ActionName for ImpersonateAction {
    const NAME: &'static str = "impersonate";
}

impl<R, U> Action<R> for ImpersonateAction
where
    R: ModelResource<Model = U, User = U>,
    U: HasImpersonation,
{
    type Input = ();

    fn definition(definition: ActionDefinition<U>) -> ActionDefinition<U> {
        definition.icon(Icon::VenetianMask)
    }

    async fn authorize(user: &U, record: &U) -> laravel::Result<Access> {
        let panel = crate::panel::current::<U>().await?;
        let denied = |key| Ok(Access::deny(panel.trans(key, &[])));
        if !user.can_impersonate() {
            return denied("auth.impersonation.denied");
        }
        if user.auth_id() == record.auth_id() || !record.can_be_impersonated() {
            return denied("auth.impersonation.protected");
        }
        if !panel.access.rule.check(record).await?.allowed() {
            return denied("auth.impersonation.no_access");
        }
        Ok(Access::allow())
    }

    async fn handle(record: &mut U, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let panel = crate::panel::current::<U>().await?;
        let routes = panel
            .auth
            .impersonation
            .ok_or_else(|| laravel::Error::msg("`ImpersonateAction` needs the panel's `impersonation()`"))?;
        Ok(ActionResult::none().redirect_external((routes.link)(user_param(record)?)?))
    }
}

/// The signed link that starts impersonating the user `user` in the panel `I`, which the run leads to.
pub(crate) fn link<U: HasImpersonation, I: PanelId>(user: String) -> laravel::Result<String> {
    url::temporary_signed_route(impersonations::store::<U, I>, LINK_SECONDS.seconds(), user)
}
