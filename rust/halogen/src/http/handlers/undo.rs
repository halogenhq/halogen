use laravel::prelude::*;

use crate::Panel;
use crate::PanelId;
use crate::action::undo::{self, Undone};
use crate::http::PanelUser;
use crate::tenancy::Segments;

/// Undoes the run of an [undoable](crate::ActionDefinition::undoable) action, `POST
/// {panel}/{resource}/undo/{id}`, which the "Undo" under the run's toast posts, then goes back with a
/// toast that tells how it went.
///
/// The undo works once, for the user who ran the action, until its toast closes, within ten
/// minutes: a second one, another user's, a forgotten or expired one or one through another resource's URL is a
/// `404`. In one transaction, it
/// writes each record's values from before the run through the resource's update of those fields
/// alone, which checks the policy's `update`, the fields' rules and the record's version as the run
/// left it, and dispatches [`RecordUpdated`](crate::events::RecordUpdated). A record that changed
/// since the run keeps its values, as does one that the user may no longer write, and the toast
/// counts them.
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

/// Forgets the undo of a run, `DELETE {panel}/{resource}/undo/{id}`, once its toast closed without the
/// user picking "Undo", so that nothing undoes the run that no toast offers to undo any more. It
/// answers `204`, or `404` as [`store`] does for an undo that it wouldn't run.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Response> {
    undo::take(&user, panel.resource_at(&user, &slug).await?.identity().slug(), &id).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
