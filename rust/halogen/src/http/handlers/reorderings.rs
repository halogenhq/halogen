use laravel::prelude::*;

use crate::PanelId;
use crate::http::PanelUser;
use crate::resource::Reordering;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel};

/// The order that the user put a reorderable list's records in, which the resource's reorder
/// validates against its table.
#[laravel::input]
pub(crate) struct ReorderingInput {
    /// The route keys of every record of the list, in their new order.
    keys: Vec<String>,
}

/// Puts the records of a [`reorderable`](crate::table::Table::reorderable) list in order:
/// `POST {panel}/{resource}/reorderings` with `{ "keys" }`, the route keys of every record that the
/// user's scope holds, in the order that the list shows them.
///
/// It goes back without a toast, as the list already shows the order. When the keys aren't every
/// record of the scope, as when one was added since the list loaded, it writes nothing and goes back
/// with a toast that tells so, over the list's fresh rows. The policy's `reorder` is a `403`, and a
/// key that names no record of the scope a `404`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Json(input): Json<ReorderingInput>,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let writes = resource.writes().ok_or_else(|| laravel::abort(404))?;
    match writes.reorder(&user, input.keys).await? {
        Reordering::Reordered => {}
        // Inertia reads a 409 as a version or location change, so the list's change goes back with
        // a toast, and the list's fresh rows show the records in their order.
        Reordering::Changed => {
            Notification::new(panel.trans("table.reorder.changed", &[]))
                .status(Status::Danger)
                .send()?;
        }
    }
    Ok(Redirect::back())
}
