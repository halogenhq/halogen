use laravel::inertia::{self, Props};
use laravel::prelude::*;

use super::field_options::{parent, search};
use crate::PanelId;
use crate::dashboard::{self, AnyDashboard, Dashboard};
use crate::schema::{PageComponent, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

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
        return if panel.tenancy.domain.is_some() && request.header("x-inertia").is_some() {
            Ok(inertia::location(home)?.into_response())
        } else {
            Ok(Redirect::to(home).into_response())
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

pub(crate) async fn home<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Response> {
    home_page(&panel, &user, &request).await
}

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

pub(crate) async fn options<D: Dashboard, I: PanelId>(
    panel: Inject<Panel<D::User, I>>,
    Authenticated(user): Authenticated<D::User>,
    Params(Segments(field)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let dashboard = dashboard::find::<D>(&panel)?;
    D::authorize(&user).await?.authorize()?;
    let search = search(&request);
    let options = dashboard
        .options(&panel, &user, &field, search.as_deref(), parent(&request))
        .await?;
    Ok(Json(options))
}
