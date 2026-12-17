use laravel::routing::Router;

use super::WriteSession;
use crate::http::handlers::{conversations, screen_calls};
use crate::{PanelId, PanelUser};

// The assistant's routes, under the panel's path or its tenant's. A running answer holds no lock on the session.
pub(super) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    let conversations = "/assistant/conversations";
    let conversation = format!("{conversations}/{{conversation}}");
    route.without_middleware::<WriteSession>().group(|route| {
        route.get(conversations, conversations::index::<U, I>);
        route.post(conversations, conversations::store::<U, I>);
        route.get(&conversation, conversations::show::<U, I>);
        route.patch(&conversation, conversations::update::<U, I>);
        route.delete(&conversation, conversations::destroy::<U, I>);
        route.post(&format!("{conversation}/messages"), conversations::message::<U, I>);
        route.post(&format!("{conversation}/approvals"), conversations::approvals::<U, I>);
        route.get(&format!("{conversation}/run"), conversations::run::<U, I>);
        route.delete(&format!("{conversation}/run"), conversations::stop::<U, I>);
        route.get(&format!("{conversation}/calls/{{call}}"), conversations::call::<U, I>);
        route.get(
            &format!("{conversation}/calls/{{call}}/screen/{{part}}"),
            screen_calls::part::<U, I>,
        );
    });
    // A screen's page ages the flash, as any page does.
    route.get(
        &format!("{conversation}/calls/{{call}}/screen"),
        screen_calls::show::<U, I>,
    );
}
