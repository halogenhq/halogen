use laravel::http::{Middleware, Next, StatusCode};
use laravel::prelude::*;

use crate::auth::confirmation;
use crate::http::PanelUser;
use crate::{Admin, Panel, PanelId};

/// Tells the panel's actions whether the logged-in user confirmed it's them within the panel's
/// [`password_confirmation`](Panel::password_confirmation) timeout, and sends a visit whose run of an
/// action that [requires it](crate::ActionDefinition::requires_password_confirmation) answered `423`
/// to the confirm page, which returns to the page the run came from once it passes, as Laravel's
/// `RequirePassword` does. A request that expects JSON keeps its `423`.
pub(crate) struct RequirePasswordConfirmation<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RequirePasswordConfirmation<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(user) = request.user::<U>().await? else {
            return Ok(next.run(request).await);
        };
        let session = request.session()?.clone();
        let recent = confirmation::is_recent(&session, &user, self.0.auth.password_confirmation_timeout)?;
        confirmation::note_recent(recent);
        let visit = request.header("x-inertia").is_some() || !request.expects_json();
        let referer = request.header("referer").map(str::to_owned);
        let response = next.run(request).await;
        if recent || !visit || response.status() != StatusCode::LOCKED {
            return Ok(response);
        }
        session.put("url.intended", confirmation::return_to(&self.0, referer.as_deref()));
        // A 303, so that the browser follows the run's `POST` with a `GET`, to the confirm page under the panel's own
        // path, outside any tenant.
        self.0
            .redirect_to_own_page(self.0.root_url(confirmation::PATH), StatusCode::SEE_OTHER)
    }
}
