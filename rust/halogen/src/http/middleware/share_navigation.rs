use laravel::http::{Method, Middleware, Next};
use laravel::prelude::*;

use crate::http::middleware::{is_held, panel_access, request_user};
use crate::http::partial;
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::{Admin, Panel, PanelId, PanelUser, navigation};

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

// Inertia's middleware shares its props before `IdentifyTenant` runs, and a once prop's key is read before the prop
// is computed. So the navigation, whose items and key follow the tenant, is shared once the route has answered.
pub(crate) struct ShareNavigation<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for ShareNavigation<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let viewer = if takes_navigation(&request) {
                boxed(|| Viewer::of(&self.0, &request)).await?
            } else {
                None
            };
            let impersonated = request
                .session()
                .is_ok_and(crate::auth::impersonation::is_impersonating);
            let response = next.run(request).await;
            if let Some(viewer) = viewer
                && !response.status().is_redirection()
            {
                boxed(|| navigation::share_once(&self.0, viewer.member(), impersonated)).await?;
            }
            Ok(response)
        })
    }
}

// A request for JSON gets no page, and a partial reload that asks for none of the panel computes none of it.
fn takes_navigation(request: &Request) -> bool {
    if request.header("x-inertia").is_none() {
        return *request.method() == Method::GET && !request.expects_json();
    }
    partial::named(request).is_none_or(|mut props| props.any(|prop| prop == "panel"))
}
