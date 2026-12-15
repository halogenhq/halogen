use laravel::prelude::*;

use crate::PanelId;
use crate::action::undo::{self, Undone};
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

// In one transaction. A record that changed since the run, or that the user may no longer write, keeps its values.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let pending = undo::take(&user, resource.identity().slug(), &id).await?;
    let related = panel.related_resources(&**resource);
    let mut undone = Undone::default();
    resource
        .identity()
        .transaction(Box::pin(undo::restore(
            &**resource,
            &user,
            pending,
            &related,
            &mut undone,
        )))
        .await?;
    undone.toast(&panel, &resource.schema().declared()).send()?;
    Ok(Redirect::back().into_response())
}

// Nothing undoes a run that no toast offers to undo any more.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Response> {
    undo::take(&user, panel.resource_at(&user, &slug).await?.identity().slug(), &id).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
