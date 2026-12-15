use laravel::prelude::*;

use crate::ai::Oauth;
use crate::ai::account;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel, PanelId, PanelUser};

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(&format!("{}/{{id}}", account::CLIENTS), destroy::<U, I>);
}

pub(crate) fn record_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.delete(
        &format!("/{{resource}}/{{key}}{}/{{id}}", account::CLIENTS),
        records::destroy::<U, I>,
    );
}

// A client the user never let in is a `404`.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    server(&panel)?.revoke_client(&user, &user, &id).await?;
    revoked(&panel)
}

pub(crate) mod records {
    use laravel::prelude::*;

    use super::{revoked, server};
    use crate::ai::account;
    use crate::tenancy::Segments;
    use crate::{Panel, PanelId, PanelUser};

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

fn server<U>(panel: &AnyPanel<U>) -> laravel::Result<&Oauth<U>> {
    panel.ai.oauth.as_ref().ok_or_else(|| laravel::abort(404))
}

fn revoked<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<Redirect> {
    Notification::new(panel.trans("ai.clients.revoked", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
