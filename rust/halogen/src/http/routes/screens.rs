use laravel::routing::Router;

use crate::http::handlers::{screen_parts, screens};
use crate::{PanelId, PanelUser};

// The saved screens' routes, under the panel's path or its tenant's.
pub(super) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get("/screens", screens::index::<U, I>);
    route.post("/screens", screens::store::<U, I>);
    route.get("/screens/{screen}", screens::show::<U, I>);
    route.patch("/screens/{screen}", screens::update::<U, I>);
    route.delete("/screens/{screen}", screens::destroy::<U, I>);
    route.get("/screens/{screen}/{part}", screen_parts::show::<U, I>);
}
