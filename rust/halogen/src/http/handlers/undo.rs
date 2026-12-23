use std::sync::Arc;

use laravel::prelude::*;

use crate::action::undo::{self, PendingUndo, Undone};
use crate::assistant::undone;
use crate::broadcast::gathered;
use crate::macro_support::boxed;
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser, Resource};

// In one transaction. A record that changed since the run, or that the user may no longer write, keeps its values.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let pending = &undo::pending(&user, resource.identity().slug(), &id).await?;
    let undone = boxed(|| run(&panel, &user, resource, &id, pending));
    undone::marking(pending.origin.as_ref(), undone).await
}

async fn run<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    id: &str,
    pending: &PendingUndo,
) -> laravel::Result<Response> {
    undo::claim(id).await?;
    let related = panel.related_resources(&**resource);
    let mut undone = Undone::default();
    let mut is_refused = false;
    let mut is_marked = false;
    let actions = resource.actions();
    let restored = Box::pin(async {
        let mut restored = undo::restore(&**resource, user, pending, &related, &mut undone).await;
        if let (Ok(()), Some(origin)) = (&restored, &pending.origin) {
            match undone::mark(panel, user, origin, undone.run()).await {
                Ok(marked) => is_marked = marked,
                Err(error) if actions.has_transactions() => restored = Err(error),
                // The store keeps what it put back.
                Err(error) => laravel::report(error),
            }
        }
        is_refused = restored.is_err();
        restored
    });
    if let Err(error) = gathered(actions.transaction(restored)).await {
        // A commit that failed may have written, and a store has no transaction.
        if !is_refused || !actions.has_transactions() {
            return Err(error);
        }
        return match undo::give_back(id, pending).await {
            Ok(true) => Err(error.with_header("halogen-undo", "kept")),
            Ok(false) => Err(error),
            Err(failed) => {
                laravel::report(failed);
                Err(error)
            }
        };
    }
    if let Some(origin) = pending.origin.as_ref().filter(|_| is_marked) {
        undone::flash(origin, undone.run())?;
    }
    undone.toast(panel, &resource.schema().declared()).send()?;
    Ok(Redirect::back().into_response())
}

// Nothing undoes a run that no toast offers to undo any more.
pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, id))): Params<Segments<(String, String)>>,
) -> laravel::Result<Response> {
    undo::pending(&user, panel.resource_at(&user, &slug).await?.identity().slug(), &id).await?;
    undo::claim(&id).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
