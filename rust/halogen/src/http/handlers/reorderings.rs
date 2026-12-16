use laravel::prelude::*;

use crate::broadcast::gathered;
use crate::resource::Reordering;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel};
use crate::{PanelId, PanelUser};

#[laravel::input]
pub(crate) struct ReorderingInput {
    keys: Vec<String>,
}

// Keys that aren't every record of the scope, as when one was added since the list loaded, write nothing.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Json(input): Json<ReorderingInput>,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let writes = resource.writes().ok_or_else(|| laravel::abort(404))?;
    match gathered(writes.reorder(&user, input.keys)).await? {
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
