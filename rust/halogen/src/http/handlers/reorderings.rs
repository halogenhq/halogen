use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::broadcast::gathered;
use crate::resource::Reordering;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel};
use crate::{PanelId, PanelUser};

// The resource validates the input once the policy has answered. An order of others than the scope's records, as when
// one was added since the list loaded, writes nothing.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let writes = resource.writes().ok_or_else(|| laravel::abort(404))?;
    let related = panel.related_resources(&**resource);
    let refused = match gathered(writes.reorder(&user, input, &related)).await? {
        Reordering::Reordered => None,
        Reordering::Changed => Some(panel.trans("table.reorder.changed", &[])),
        Reordering::Stale => {
            let label = resource.schema().declared().model_label;
            Some(panel.trans("actions.changed_since_opened", &[("label", &label)]))
        }
    };
    // Inertia reads a 409 as a version or location change, so what changed goes back with a toast, and the list's fresh
    // rows show the records in their order.
    if let Some(message) = refused {
        Notification::new(message).status(Status::Danger).send()?;
    }
    Ok(Redirect::back())
}
