//! The routes of the panel's API, outside the panel's `web` stack: no session, no CSRF check and no
//! Inertia, as the MCP server's routes. They answer at `{panel}/api`, or in a panel with tenants
//! under each tenant alone, at `{panel}/{tenant}/api` or at `{panel}/api` on the tenant's host.
//!
//! Every path under the API is the API's: one that no route takes answers the catch-all's `404`
//! past the credential's check, whatever the method. Without it the router, which backtracks to a
//! parameter that it skipped, would hand such a path to the pages' `/{resource}` routes, whose
//! guest answer is the login page. The router holds no parameter beside a catch-all at one depth,
//! and a framework fallback can't sit under a tenant's parameter beside the pages' own, so the
//! catch-all is a route, and a resource's routes go under its own fixed path, not a `{resource}`
//! parameter: `/{slug}`, `/{slug}/{key}`, `/{slug}/actions/{action}` and
//! `/{slug}/{key}/relationships/{relation}`, or a nested resource's under its parent's records,
//! `/{parent}/{parent_key}/{slug}`. Each takes every method, so that an operation that the resource
//! doesn't open is a `404` past the credential's check too (see [`handlers`](super::handlers)).

use laravel::http::MiddlewareGroup;
use laravel::http::middleware::{LimitBody, Throttle};
use laravel::prelude::*;

use super::auth::{AuthenticateApi, METADATA_PATH, metadata};
use super::handlers::{self, Place, RouteParams, panel_actions, runs, search};
use super::openapi;
use crate::http::PanelUser;
use crate::http::middleware::ReportMaintenance;
use crate::panel::AnyPanel;
use crate::{Panel, PanelId};

/// The calls that one address makes a minute before its credential is read (D49), which the limits
/// per credential and per user then narrow.
const PER_ADDRESS: u32 = 600;

/// The largest body that the API reads, as the MCP server's.
const MAX_BODY: usize = 4 << 20;

/// The API's own first segments, whose fixed paths beat a resource's `/{resource}`, so that a
/// resource that the API opens takes none of them as its slug.
pub(crate) const SEGMENTS: [&str; 3] = ["actions", "runs", "search"];

/// Registers the API of `panel`, which [`Panel::api`] turned on, and its protected resource's
/// metadata.
pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    let Some(api) = &panel.ai.api else {
        return;
    };
    let tenancy = &panel.tenancy;
    // A panel with tenants serves its API under each tenant, through the tenant's path or its host.
    let (domain, path) = match (tenancy.is_enabled(), tenancy.domain.as_deref()) {
        (true, Some(domain)) => (Some(domain.to_owned()), format!("{}/api", panel.path)),
        (true, None) => (None, format!("{}{}/api", panel.path, tenancy.route_path())),
        (false, _) => (None, format!("{}/api", panel.path)),
    };
    let (has_search, has_actions) = (api.has_search, !api.actions.is_empty());
    let served = served(panel);
    let stack = MiddlewareGroup::new()
        .with(Throttle::per_minute(PER_ADDRESS).bucket("halogen.api"))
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

/// What a resource that the API serves opens beyond its records' paths.
#[derive(Debug, Clone, Copy)]
struct Opens {
    actions: bool,
    relationships: bool,
}

/// The resources whose `ApiAccess` opens anything, each at its place: the first registration of each
/// type, as the global search reaches them, and a nested resource under its parent's records alone.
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
                relationships: !access.relation_managers().is_empty(),
            };
            Some((place, opens))
        })
        .collect()
}

/// Registers the paths of the resource at `place`, each for every method.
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

/// The answer to a path that the API has no route for.
async fn missing() -> laravel::Error {
    laravel::abort(404)
}
