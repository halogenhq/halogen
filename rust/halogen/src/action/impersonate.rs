use laravel::auth::Access;

use super::{ActionDefinition, ActionName, ActionOf, ActionResult};
use crate::Icon;
use crate::accounts::{HasImpersonation, user_param};
use crate::resource::ModelResource;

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
    const OWNER: &'static str = "ImpersonateAction";
}

impl<R, U> ActionOf<R> for ImpersonateAction
where
    R: ModelResource<Model = U, User = U>,
    U: HasImpersonation,
{
    type Model = U;
    type User = U;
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

    async fn handle(record: &mut U, user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let panel = crate::panel::current::<U>().await?;
        let routes = panel
            .auth
            .impersonation
            .ok_or_else(|| laravel::Error::msg("`ImpersonateAction` needs the panel's `impersonation()`"))?;
        Ok(ActionResult::none().redirect_external((routes.link)(user_param(record)?, user_param(user)?)?))
    }
}
