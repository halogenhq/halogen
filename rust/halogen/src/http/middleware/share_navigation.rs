use laravel::http::Method;
use laravel::prelude::*;

use crate::PanelUser;
use crate::accounts::impersonation;
use crate::http::middleware::{is_held, panel_access, request_user};
use crate::http::partial;
use crate::panel::AnyPanel;

/// Whom the panel's sidebar is for: a user that the panel lets in, or a guest of a panel that guests read.
pub(crate) enum Viewer<U> {
    Member(U),
    Guest,
}

impl<U: PanelUser> Viewer<U> {
    // The verification prompt, the second factor's challenge and set-up, a denied user's error page and a request that
    // maintenance holds share the panel's props too, and a partial reload of one may ask for any of them, so none of
    // those gets a user's data.
    pub(crate) async fn of(panel: &AnyPanel<U>, request: &Request) -> laravel::Result<Option<Self>> {
        let Some(user) = request_user::<U>(request).await? else {
            return Ok((panel.auth.guest_access && !is_held(request)).then_some(Self::Guest));
        };
        let is_verified = panel
            .auth
            .verification
            .is_none_or(|verification| (verification.is_verified)(&user));
        let is_let_in = is_verified
            && panel_access(panel, &user).await?.allowed()
            && passes_second_factor(panel, request, &user).await?;
        Ok(is_let_in.then_some(Self::Member(user)))
    }

    pub(crate) fn member(&self) -> Option<&U> {
        match self {
            Self::Member(user) => Some(user),
            Self::Guest => None,
        }
    }
}

// As `AccountGates` asks for it.
async fn passes_second_factor<U: PanelUser>(panel: &AnyPanel<U>, request: &Request, user: &U) -> laravel::Result<bool> {
    let Some(multi_factor_authentication) = &panel.auth.multi_factor_authentication else {
        return Ok(true);
    };
    if multi_factor_authentication.is_enabled(user) {
        return impersonation::has_passed_challenge(panel, request.session()?, user).await;
    }
    Ok(!multi_factor_authentication.is_required(user).await?)
}

// A request for JSON gets no page, and a partial reload that asks for none of the panel computes none of it.
pub(super) fn takes_navigation(request: &Request) -> bool {
    if request.header("x-inertia").is_none() {
        return *request.method() == Method::GET && !request.expects_json();
    }
    partial::named(request).is_none_or(|mut props| props.any(|prop| prop == "panel"))
}
