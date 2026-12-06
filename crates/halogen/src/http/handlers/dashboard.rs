use laravel::inertia::{self, Page, Props};
use laravel::prelude::*;

use crate::Panel;
use crate::http::PanelUser;
use crate::schema::PageComponent;

/// The panel's home page, `GET {panel}`: its dashboard's widgets that the user may see, with the
/// dashboard's filters that the query string sets, validated. A panel without a dashboard links to
/// its pages.
pub async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Page> {
    let props = match &panel.dashboard {
        Some(dashboard) => {
            dashboard
                .props(&panel, &user, request.uri().query().unwrap_or_default())
                .await?
        }
        None => Props::new(),
    };
    Ok(inertia::render(PageComponent::Dashboard, props).without_ssr())
}
