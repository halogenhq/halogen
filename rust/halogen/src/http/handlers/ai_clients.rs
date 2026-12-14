//! The AI clients that a user connected through the panel's OAuth server: Revoke on their own
//! profile, at `{panel}/ai-clients/{id}`, and an admin's Revoke on a user's View page, at
//! `{panel}/{resource}/{key}/ai-clients/{id}`, under the resource's policy's `revoke_ai_access`.
//! Each forgets the user's consent and stops the client's tokens at their next request.

use laravel::prelude::*;

use crate::ai::Oauth;
use crate::ai::account;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel, PanelId};

/// Adds the route of the user's own connected clients, among the routes of their account.
pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(&format!("{}/{{id}}", account::CLIENTS), destroy::<U, I>);
}

/// Adds the route of an admin's Revoke on a user's View page, among the resources' routes.
pub(crate) fn record_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(
        &format!("/{{resource}}/{{key}}{}/{{id}}", account::CLIENTS),
        records::destroy::<U, I>,
    );
}

/// Revokes the access of one of the user's connected clients, `DELETE {panel}/ai-clients/{id}`, then
/// goes back with a toast. A client the user never let in is a `404`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    server(&panel)?.revoke_client(&user, &user, &id).await?;
    revoked(&panel)
}

/// An admin's Revoke on a user's View page.
pub(crate) mod records {
    use laravel::prelude::*;

    use super::{revoked, server};
    use crate::ai::account;
    use crate::http::PanelUser;
    use crate::tenancy::Segments;
    use crate::{Panel, PanelId};

    /// Revokes the access of a client of the user whom the record is,
    /// `DELETE {panel}/{resource}/{key}/ai-clients/{id}`, on behalf of the logged-in admin, under the
    /// record's View page's policy and the policy's `revoke_ai_access`, then goes back with a toast.
    pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, id))): Params<Segments<(String, String, String)>>,
    ) -> laravel::Result<Redirect> {
        let oauth = server(&panel)?;
        let resource = &panel.resource_at(&user, &slug).await?;
        let member = account::member(&**resource, &user, &key).await?;
        oauth.revoke_client(&user, &member, &id).await?;
        revoked(&panel)
    }
}

/// The panel's authorization server, or a `404` when the panel has none.
fn server<U>(panel: &AnyPanel<U>) -> laravel::Result<&Oauth<U>> {
    panel.ai.oauth.as_ref().ok_or_else(|| laravel::abort(404))
}

/// Goes back to the page that revoked a client, with a toast that says so.
fn revoked<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<Redirect> {
    Notification::new(panel.trans("ai.clients.revoked", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
