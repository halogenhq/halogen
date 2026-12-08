use laravel::inertia::{self, Props};
use laravel::prelude::*;

use super::field_options::parent;
use crate::Panel;
use crate::PanelId;
use crate::dashboard::{self, AnyDashboard, Dashboard};
use crate::http::PanelUser;
use crate::schema::{PageComponent, SelectOption};

/// The panel's home page, `GET {panel}`: its home dashboard, the one whose slug is empty, under its
/// policy, with the widgets that the user may see and the filters that the query string sets,
/// validated. A panel without one sends the user to its [`home_url`](Panel::home_url), or else links
/// to its pages.
pub async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    let props = match (&panel.dashboard, &panel.home_url) {
        (Some(dashboard), _) => {
            dashboard.authorize(&user).await?.authorize()?;
            dashboard
                .props(&panel, &user, request.uri().query().unwrap_or_default())
                .await?
        }
        (None, Some(home)) => return Ok(Redirect::to(home.to_string()).into_response()),
        (None, None) => Props::new(),
    };
    Ok(inertia::render(PageComponent::Dashboard, props)
        .without_ssr()
        .into_response())
}

/// A dashboard at a slug of its own, `GET {panel}/{slug}`, under its policy, as the home page shows
/// its own.
pub async fn page<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
    request: Request,
) -> laravel::Result<inertia::Page> {
    let dashboard = dashboard::find::<D>(&panel)?;
    D::authorize(&user).await?.authorize()?;
    let props = dashboard
        .props(&panel, &user, request.uri().query().unwrap_or_default())
        .await?;
    Ok(inertia::render(PageComponent::Dashboard, props).without_ssr())
}

/// The options of a dashboard's filter that loads them, `GET {dashboard}/fields/{field}/options`,
/// under the dashboard's policy, which answers `[{ "value", "label" }]`, as a resource's field does:
///
/// - a relationship select's are the records of its related model's resource that its search finds,
///   `?search=ann`, within that resource's query scope, for a user whom it allows to `view_any`;
/// - a select whose options follow other filters gets them for their values: `?parent=3`, or
///   `?parent[]=3&parent[]=en` for several, in order.
///
/// A filter hidden from the user, or one they may not change, is a `403`, and any other field a
/// `404`.
pub async fn options<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
    Params(field): Params<String>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let dashboard = dashboard::find::<D>(&panel)?;
    D::authorize(&user).await?.authorize()?;
    let search = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let options = dashboard
        .options(&panel, &user, &field, search.as_deref(), parent(&request))
        .await?;
    Ok(Json(options))
}
