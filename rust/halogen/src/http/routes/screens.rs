use laravel::routing::Router;

use super::assistant::missing;

// The saved screens' routes, under the panel's path or its tenant's. Each answers `404` until its handler takes its place.
pub(super) fn routes(route: &mut Router) {
    route.get("/screens", missing);
    route.post("/screens", missing);
    route.get("/screens/{screen}", missing);
    route.patch("/screens/{screen}", missing);
    route.delete("/screens/{screen}", missing);
    route.get("/screens/{screen}/{part}", missing);
}
