use laravel::http::Method;
use laravel::prelude::*;

use crate::PanelUser;
use crate::http::middleware::{is_held, panel_access, request_user};
use crate::http::partial;
use crate::panel::AnyPanel;

/// Whom the panel's sidebar is for: a user that the panel lets in, or a guest of a panel that guests read.
pub(crate) enum Viewer<U> {
    Member(U),
    Guest,
}

impl<U: PanelUser> Viewer<U> {
    // The verification prompt, a denied user's error page and a request that maintenance holds share the panel's
    // props too, and a partial reload of one may ask for any of them, so none of those gets a user's data.
    pub(crate) async fn of(panel: &AnyPanel<U>, request: &Request) -> laravel::Result<Option<Self>> {
        let Some(user) = request_user::<U>(request).await? else {
            return Ok((panel.auth.guest_access && !is_held(request)).then_some(Self::Guest));
        };
        let is_verified = panel
            .auth
            .verification
            .is_none_or(|verification| (verification.is_verified)(&user));
        Ok((is_verified && panel_access(panel, &user).await?.allowed()).then_some(Self::Member(user)))
    }

    pub(crate) fn member(&self) -> Option<&U> {
        match self {
            Self::Member(user) => Some(user),
            Self::Guest => None,
        }
    }
}

// A request for JSON gets no page, and a partial reload that asks for none of the panel computes none of it.
pub(super) fn takes_navigation(request: &Request) -> bool {
    if request.header("x-inertia").is_none() {
        return *request.method() == Method::GET && !request.expects_json();
    }
    partial::named(request).is_none_or(|mut props| props.any(|prop| prop == "panel"))
}
