use laravel::prelude::*;
use laravel::routing::Router;

// The assistant's routes, under the panel's path or its tenant's. Each answers `404` until its handler takes its place.
pub(super) fn routes(route: &mut Router) {
    let conversations = "/assistant/conversations";
    let conversation = format!("{conversations}/{{conversation}}");
    route.get(conversations, missing);
    route.post(conversations, missing);
    route.get(&conversation, missing);
    route.patch(&conversation, missing);
    route.delete(&conversation, missing);
    route.post(&format!("{conversation}/messages"), missing);
    route.post(&format!("{conversation}/approvals"), missing);
    route.get(&format!("{conversation}/run"), missing);
    route.delete(&format!("{conversation}/run"), missing);
    route.get(&format!("{conversation}/calls/{{call}}"), missing);
    route.get(&format!("{conversation}/calls/{{call}}/screen"), missing);
    route.get(&format!("{conversation}/calls/{{call}}/screen/{{part}}"), missing);
}

pub(super) async fn missing() -> laravel::Result<Response> {
    Err(laravel::abort(404))
}
