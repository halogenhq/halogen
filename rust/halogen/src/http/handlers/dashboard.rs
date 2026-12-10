use laravel::inertia::{self, Props};
use laravel::prelude::*;

use super::field_options::parent;
use crate::Panel;
use crate::PanelId;
use crate::dashboard::{self, AnyDashboard, Dashboard};
use crate::http::PanelUser;
use crate::schema::{PageComponent, SelectOption};
use crate::tenancy::Segments;

/// The panel's own path, `GET {panel}`: its home page, or in a panel with
/// [`tenant`](Panel::tenant)s, a redirect to the user's default tenant's home, as Filament's
/// `RedirectToTenantController`. A user without a tenant goes to the page that registers one when the
/// panel has it and they may open it, or else waits for someone to add them to one: a `403` whose
/// page says so. With a [tenant domain](Panel::tenant_domain), the tenant's home is on another
/// host, which an Inertia visit, such as the login's, reaches through a full page load
/// (`inertia::location`).
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    let Some(members) = panel.tenancy.members() else {
        return home_page(&panel, &user, &request).await;
    };
    if let Some(home) = members
        .default_segment(&user, panel.tenancy.attribute())
        .await?
        .and_then(|segment| panel.tenant_url(&segment, ""))
    {
        return match panel.tenancy.domain.is_some() && request.header("x-inertia").is_some() {
            true => Ok(inertia::location(home)?.into_response()),
            false => Ok(Redirect::to(home).into_response()),
        };
    }
    let registration = panel
        .tenancy
        .registration
        .and_then(|registration| panel.pages.iter().find(|page| page.page_type() == registration.page));
    match registration {
        Some(page) if page.can_access(&user).await? => {
            Ok(Redirect::to(panel.root_url(&format!("/{}", page.slug()))).into_response())
        }
        _ => Err(laravel::abort_with(403, panel.trans("tenancy.waiting", &[]))),
    }
}

/// A tenant's home page, `GET {panel}/{tenant}` in a panel with [`tenant`](Panel::tenant)s: the home
/// page of the panel under that tenant.
pub(crate) async fn home<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    home_page(&panel, &user, &request).await
}

/// The panel's home page: its home dashboard, the one whose slug is empty, under its policy, with the
/// widgets that the user may see and the filters that the query string sets, validated. A panel
/// without one sends the user to its [`home_url`](Panel::home_url), or else links to its pages.
async fn home_page<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    request: &Request,
) -> laravel::Result<Response> {
    let props = match &panel.dashboard {
        Some(dashboard) => {
            dashboard.authorize(user).await?.authorize()?;
            dashboard
                .props(panel, user, request.uri().query().unwrap_or_default())
                .await?
        }
        None => match panel.home_url_for(Some(user))? {
            Some(home) => return Ok(Redirect::to(home).into_response()),
            None => Props::new(),
        },
    };
    Ok(inertia::render(PageComponent::Dashboard, props)
        .without_ssr()
        .into_response())
}

/// A dashboard at a slug of its own, `GET {panel}/{slug}`, under its policy, as the home page shows
/// its own.
pub(crate) async fn page<D: Dashboard, I: PanelId>(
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
pub(crate) async fn options<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
    Params(Segments(field)): Params<Segments<String>>,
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
