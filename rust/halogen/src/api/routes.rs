// Without the catch-all, the router would hand an unknown API path to the pages' `/{resource}`, whose guest answer is
// the login page. No parameter fits beside a catch-all, so each resource's path is fixed.

use laravel::http::MiddlewareGroup;
use laravel::http::middleware::{LimitBody, Throttle};
use laravel::prelude::*;

use super::auth::{AuthenticateApi, METADATA_PATH, metadata};
use super::handlers::{self, Place, RouteParams, panel_actions, runs, search};
use super::openapi;
use crate::http::middleware::ReportMaintenance;
use crate::panel::AnyPanel;
use crate::records::file_places;
use crate::{Panel, PanelId, PanelUser};

// The limits per user narrow it once the credential is read (D49).
const PER_NETWORK: u32 = 600;

const MAX_BODY: usize = 4 << 20;

// Their fixed paths beat `/{resource}`, so a resource that the API opens takes none of them as its slug.
pub(crate) const SEGMENTS: [&str; 3] = ["actions", "runs", "search"];

// Under a record's path, so a resource nested under one that serves files takes another slug.
pub(crate) const FILES: &str = "files";

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    let Some(api) = &panel.ai.api else {
        return;
    };
    let tenancy = &panel.tenancy;
    // A panel with tenants serves its API under each tenant, through the tenant's path or its host.
    let (domain, path) = match (tenancy.is_enabled(), tenancy.domain.as_deref()) {
        (true, Some(domain)) => (Some(domain.to_owned()), format!("{}/api", panel.url_prefix())),
        (true, None) => (None, format!("{}{}/api", panel.url_prefix(), tenancy.route_path())),
        (false, _) => (None, format!("{}/api", panel.url_prefix())),
    };
    let (has_search, has_actions) = (api.has_search, !api.actions.is_empty());
    let served = served(panel);
    let stack = MiddlewareGroup::new()
        .with(Throttle::per_minute(PER_NETWORK).bucket("halogen.api"))
        .with(LimitBody::bytes(MAX_BODY))
        .with(ReportMaintenance)
        .with(AuthenticateApi(panel.clone()));
    let register = |route: &mut Router| {
        route
            .get(&format!("{METADATA_PATH}{path}"), metadata::<U, I>)
            .middleware(Throttle::per_minute(60).bucket("halogen.api-metadata"));
        route.prefix(&path).middleware(stack).group(|route| {
            route.get("/openapi.json", openapi::show::<U, I>);
            if has_search {
                route.get("/search", search::index::<U, I>);
            }
            if has_actions {
                route.post("/actions/{action}", panel_actions::store::<U, I>);
            }
            for (place, opens) in &served {
                resource_routes::<U, I>(route, place, opens);
            }
            if served.iter().any(|(_, opens)| opens.actions) {
                route.any("/runs/{id}", runs::show::<U, I>);
            }
            // A path that the API has no route for answers its `404` past the credential's check,
            // whatever the method, rather than falling through to the panel's pages.
            route.any("/", missing);
            route.any("/{*path}", missing);
        });
    };
    match domain {
        Some(domain) => route.domain(&domain).group(register),
        None => register(route),
    }
}

#[derive(Debug, Clone, Copy)]
struct Opens {
    actions: bool,
    files: bool,
    relationships: bool,
}

fn served<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<(Place, Opens)> {
    panel
        .resources
        .iter()
        .filter(|resource| openapi::is_first(panel, &***resource))
        .filter_map(|resource| {
            let access = resource.schema().api_access();
            if !access.is_open() {
                return None;
            }
            let slug = resource.identity().slug();
            let place = match resource.identity().parent_model() {
                Some(_) => Place::new(slug, Some(panel.parent_of(&**resource)?.identity().slug())),
                None => Place::new(slug, None),
            };
            let opens = Opens {
                actions: access.has_actions(),
                files: !file_places(resource.schema(), access).is_empty(),
                relationships: !access.relation_managers().is_empty(),
            };
            Some((place, opens))
        })
        .collect()
}

fn resource_routes<U: PanelUser, I: PanelId>(route: &mut Router, place: &Place, opens: &Opens) {
    let base = place.path();
    let at = place.clone();
    route.any(
        &base,
        move |panel: Inject<Panel<U, I>>, Params(params): Params<RouteParams>, request: Request| {
            let place = at.clone();
            async move { handlers::collection(panel, place, params, request).await }
        },
    );
    let at = place.clone();
    route.any(
        &format!("{base}/{{key}}"),
        move |panel: Inject<Panel<U, I>>, Params(params): Params<RouteParams>, request: Request| {
            let place = at.clone();
            async move { handlers::record(panel, place, params, request).await }
        },
    );
    if opens.actions {
        let at = place.clone();
        route.any(
            &format!("{base}/actions/{{action}}"),
            move |panel: Inject<Panel<U, I>>, Params(params): Params<RouteParams>, request: Request| {
                let place = at.clone();
                async move { handlers::actions(panel, place, params, request).await }
            },
        );
    }
    if opens.files {
        let at = place.clone();
        route.any(
            &format!("{base}/{{key}}/{FILES}/{{file}}"),
            move |panel: Inject<Panel<U, I>>, Params(params): Params<RouteParams>, request: Request| {
                let place = at.clone();
                async move { handlers::files(panel, place, params, request).await }
            },
        );
    }
    if opens.relationships {
        let at = place.clone();
        route.any(
            &format!("{base}/{{key}}/relationships/{{relation}}"),
            move |panel: Inject<Panel<U, I>>, Params(params): Params<RouteParams>, request: Request| {
                let place = at.clone();
                async move { handlers::relationships(panel, place, params, request).await }
            },
        );
    }
}

async fn missing() -> laravel::Error {
    laravel::abort(404)
}
