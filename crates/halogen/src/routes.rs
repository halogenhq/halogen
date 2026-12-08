use std::any::TypeId;
use std::sync::Arc;

use laravel::cookie::EncryptCookies;
use laravel::head::{Head, Robots};
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::{LimitBody, LimitUploads, Throttle, ValidateSignature};
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::PanelId;
use crate::cluster::InCluster;
use crate::collaboration;
use crate::http::PanelUser;
use crate::http::handlers::{
    action_runs, activity, app_authentication, assets, auth, bulk_action_runs, column_updates, dashboard,
    database_notifications, discussions, email_authentication, email_authentication_codes, exports, field_options,
    filter_options, form_action_runs, form_states, global_search, imports, manifest, multi_factor_challenge,
    multi_factor_set_up, password_confirmations, passwords, recovery_codes, relation_managers, relation_pages,
    resource_action_runs, resources, saved_views, tenant_menu_actions, undo, uploads, user_menu_actions,
};
use crate::http::middleware::{
    AllowGuests, Authenticate, COOKIE, EnsureMultiFactorAuthenticationIsEnabled, HandleAppearance,
    HandleInertiaRequests, IdentifyTenant, PageExpired, RedirectIfAuthenticated, RequireMultiFactorChallenge,
    RequirePasswordConfirmation, RequireVerifiedEmail, SCHEME_COOKIE, SET_UP_PATH, SetLocale, compression,
};
use crate::http::precognition::{self, HandlePrecognitiveRequests};
use crate::import::{Importer, MAX_BYTES};
use crate::navigation::SIDEBAR_COOKIE;
use crate::page::AnyPage;
use crate::renderer::namespace;
use crate::rich_content;
use crate::{Panel, Renderer, csp};

/// The renderer `R`'s bundle, compressed, at `/vendor/halogen-{id}/*`. A route answers before the
/// framework's asset route, which serves a package's files only when no route matches.
pub fn assets<R: Renderer>(route: &mut Router) {
    route
        .get(&format!("/vendor/{}/{{*path}}", namespace(R::ID)), assets::show::<R>)
        .middleware(compression());
}

/// The routes of the panel `I`, on its domain when it has one.
pub fn routes<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    match &panel.domain {
        Some(domain) => route.domain(domain).group(|route| mount(route, panel)),
        None => mount(route, panel),
    }
}

/// The panel's routes under its path.
fn mount<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    // The browser writes the theme's and the sidebar's cookies, which the server reads as they are.
    let web = MiddlewareGroup::new()
        .with(compression())
        .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE]))
        .with(StartSession)
        .with(SetLocale(panel.clone()))
        .with(HandleAppearance(panel.branding.theme))
        .with(inertia::middleware(HandleInertiaRequests(panel.clone())))
        .with(PageExpired(panel.clone()))
        .with(panel.middleware.clone());
    let head = Head::new()
        .exact_title(panel.brand())
        .title_template(format!("%s · {}", panel.brand()))
        .robots([Robots::NoIndex, Robots::NoFollow]);
    let (login, authenticate, guest) = (
        panel.login,
        MiddlewareGroup::new()
            .with(Authenticate(panel.clone()))
            .with(panel.auth_middleware.clone()),
        RedirectIfAuthenticated(panel.clone()),
    );
    let pages = panel.pages.clone();
    let (password_reset, verification, has_profile) =
        (panel.password_reset, panel.verification, panel.profile.is_some());
    let (registration, email_change, impersonation) = (panel.registration, panel.email_change, panel.impersonation);
    let social_login = panel.social_login.as_ref().map(|social| social.routes);
    let slugs = panel.auth_slugs.clone();
    let has_database_notifications = panel.database_notifications.is_some();
    let has_saved_views = panel.saved_views.is_some();
    let has_global_search = panel.global_search_schema().is_some();
    let has_activity_page = panel.activity_log.as_ref().is_some_and(|log| log.page.is_some());
    let host_routes = panel.routes.clone();
    let authenticated_routes = panel.authenticated_routes.clone();
    let channels = panel.broadcasting.then(|| crate::broadcast::channels(panel));
    let mut clusters: Vec<&'static str> = panel
        .resources
        .iter()
        .filter_map(|resource| Some(resource.cluster()?.slug))
        .collect();
    clusters.sort_unstable();
    clusters.dedup();
    // A session that logged in elsewhere meets the challenge before the panel's pages, and a user whom the panel
    // requires a second factor of sets one up first. The challenge, the set-up and the logout are exempt from the
    // gates that lead to them, so that no user is sent in a loop.
    let challenged = authenticate
        .clone()
        .with(RequireVerifiedEmail(panel.clone()))
        .with(RequireMultiFactorChallenge(panel.clone()));
    let gates = MiddlewareGroup::new()
        .with(RequireVerifiedEmail(panel.clone()))
        .with(RequireMultiFactorChallenge(panel.clone()))
        .with(EnsureMultiFactorAuthenticationIsEnabled(panel.clone()))
        .with(RequirePasswordConfirmation(panel.clone()));
    let panel_routes = authenticate.clone().with(gates.clone());
    // A panel with guest access opens its resources' lists and View pages to guests, whom the gates let
    // through, and whom each page authorizes under the resource's policy.
    let guest_routes = (panel.guest_access && !panel.tenancy.is_enabled()).then(|| {
        MiddlewareGroup::new()
            .with(AllowGuests(Authenticate(panel.clone())))
            .with(panel.auth_middleware.clone())
            .with(gates)
    });
    let tenancy = panel.tenancy.is_enabled().then(|| TenantRoutes {
        path: panel.tenancy.route_path(),
        middleware: panel.tenancy.middleware.clone(),
        registration: panel.tenancy.registration.map(|page| page.page),
    });
    let identify = MiddlewareGroup::new().with(IdentifyTenant(panel.clone()));
    let multi_factor_authentication = panel.multi_factor_authentication.as_ref().map(|mfa| MultiFactorRoutes {
        app: mfa.app.is_some(),
        email: mfa.email.is_some(),
        #[cfg(feature = "passkeys")]
        passkeys: mfa.passkeys.is_some(),
    });
    // An import's form holds its file, the largest that an import of the panel reads, and a mapping.
    let largest_import = panel
        .resources
        .iter()
        .filter_map(|resource| resource.importer())
        .map(Importer::max_bytes);
    let import_uploads = largest_import.max().unwrap_or(MAX_BYTES).saturating_add(1 << 20);
    let import_uploads = LimitUploads::bytes(usize::try_from(import_uploads).unwrap_or(usize::MAX));

    // Browsers send the reports without the page's cookies or CSRF token, so the route has no session.
    if panel.content_security_policy.reports_to_panel() {
        route
            .post(&format!("{}{}", panel.path, csp::REPORTS_PATH), csp::store_report)
            .middleware(
                MiddlewareGroup::new()
                    .with(Throttle::per_minute(60).bucket("halogen.csp-reports"))
                    .with(LimitBody::bytes(64 * 1024)),
            );
    }

    // A probe has no session, and only learns whether the checks pass.
    if panel.has_readiness_route {
        route
            .get(&format!("{}/ready", panel.path), crate::console::doctor::ready::<U, I>)
            .middleware(Throttle::per_minute(6).bucket("halogen.ready"));
    }

    route
        .prefix(&panel.path)
        .middleware(web)
        .with_head(head)
        .group(move |route| {
            // The browser fetches the manifest without the user's cookies.
            route.get("/manifest.webmanifest", manifest::show::<U, I>);
            // The host's fixed paths beat the resources' `/{resource}`.
            for register in &host_routes {
                register(route);
            }
            route.middleware(guest).group(|route| {
                for routes in [login, password_reset, registration].into_iter().flatten() {
                    routes(route, &slugs);
                }
                if let Some(routes) = social_login {
                    routes(route);
                }
            });
            // The old address's link, which works for whoever opens it, logged in or not.
            if let Some(email_change) = email_change {
                (email_change.revert)(route);
            }

            route.middleware(authenticate.clone()).group(|route| {
                route.post("/logout", auth::logout::<U, I>);
                // The prompt's own routes, which an unverified user may reach.
                if let Some(verification) = verification {
                    (verification.routes)(route);
                }
                // An impersonated user who hasn't verified their address or set up a second factor still stops.
                if let Some(impersonation) = impersonation {
                    (impersonation.stop)(route);
                }
            });

            if let Some(multi_factor_authentication) = multi_factor_authentication {
                multi_factor_challenge_routes::<U, I>(route);
                route
                    .middleware(challenged)
                    .group(|route| multi_factor_authentication.routes::<U, I>(route));
            }

            if let Some(guest_routes) = guest_routes.clone() {
                route.middleware(guest_routes).group(|route| {
                    readable_resource_routes::<U, I>(route);
                    for &slug in &clusters {
                        route
                            .prefix(&format!("/{slug}"))
                            .middleware(InCluster(slug))
                            .group(readable_resource_routes::<U, I>);
                    }
                });
            }

            route.middleware(panel_routes).group(|route| {
                route.get("/", dashboard::show::<U, I>);
                password_confirmations::routes::<U, I>(route);
                if let Some(email_change) = email_change {
                    (email_change.verify)(route);
                }
                if let Some(impersonation) = impersonation {
                    (impersonation.start)(route);
                }
                if let Some(channels) = channels {
                    route.post("/broadcasting/auth", channels);
                }
                for register in &authenticated_routes {
                    register(route);
                }
                let has_readable_routes = guest_routes.is_none();
                // What a panel's pages read and write, under its tenant when it has tenants.
                let panel_pages = |route: &mut Router, pages: &[Arc<dyn AnyPage<U>>]| {
                    account_routes::<U, I>(route, has_profile, has_database_notifications);
                    if has_activity_page {
                        route.get("/activity", activity::index::<U, I>);
                    }
                    if has_global_search {
                        route
                            .get("/global-search", global_search::index::<U, I>)
                            .middleware(global_search::throttle());
                    }
                    // A page's fixed path beats the resources' `/{resource}`, whose slugs the panel keeps apart.
                    for page in pages {
                        page.routes(route);
                    }
                    let resources = |route: &mut Router| {
                        if has_readable_routes {
                            readable_resource_routes::<U, I>(route);
                        }
                        resource_routes::<U, I>(route, has_saved_views, import_uploads);
                    };
                    resources(route);
                    signed_resource_routes::<U, I>(route);
                    // A cluster's resources answer under its prefix, whose fixed segment beats `/{resource}`.
                    for &slug in &clusters {
                        route
                            .prefix(&format!("/{slug}"))
                            .middleware(InCluster(slug))
                            .group(resources);
                    }
                };
                match &tenancy {
                    None => panel_pages(route, &pages),
                    Some(tenancy) => {
                        // The routes of the user's own and the page that registers a tenant, outside any
                        // tenant, then the tenant's.
                        let (outside, inside): (Vec<_>, Vec<_>) = pages
                            .iter()
                            .cloned()
                            .partition(|page| tenancy.registration == Some(page.page_type()));
                        route.middleware(identify.clone()).group(|route| {
                            account_routes::<U, I>(route, has_profile, has_database_notifications);
                            for page in &outside {
                                page.routes(route);
                            }
                        });
                        route
                            .prefix(&tenancy.path)
                            .middleware(identify.clone())
                            .middleware(tenancy.middleware.clone())
                            .group(|route| {
                                route.get("/", dashboard::home::<U, I>);
                                // The renderer posts these under the page's path, which is the tenant's.
                                route.post("/logout", auth::logout::<U, I>);
                                if let Some(multi_factor_authentication) = multi_factor_authentication {
                                    multi_factor_authentication.routes::<U, I>(route);
                                }
                                route
                                    .post("/tenant-menu/actions/{action}", tenant_menu_actions::store::<U, I>)
                                    .middleware(HandlePrecognitiveRequests);
                                panel_pages(route, &inside);
                            });
                    }
                }
                route.fallback(async || laravel::abort(404));
            });
        });
}

/// The routes of the logged-in user's own: their uploads, queued runs, user menu's actions, password
/// and notifications. A panel with tenants has them under each tenant, whose pages post to them, and
/// under its own path for the pages outside any tenant.
fn account_routes<U: PanelUser, I: PanelId>(route: &mut Router, has_profile: bool, has_database_notifications: bool) {
    route.post("/uploads", uploads::store::<U, I>);
    route.delete("/queued-runs/{id}", action_runs::queued::destroy::<U>);
    route
        .post("/user-menu/actions/{action}", user_menu_actions::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    if has_profile {
        route.put("/password", passwords::update::<U, I>);
    }
    if has_database_notifications {
        route.patch("/database-notifications", database_notifications::all::update::<U, I>);
        route.delete("/database-notifications", database_notifications::all::destroy::<U, I>);
        route.patch("/database-notifications/{id}", database_notifications::update::<U, I>);
        route.delete("/database-notifications/{id}", database_notifications::destroy::<U, I>);
    }
}

/// How a panel with tenants routes them: the path of their segment under the panel's, their
/// middleware, and the page that registers a tenant, which answers outside any tenant.
struct TenantRoutes {
    path: String,
    middleware: MiddlewareGroup,
    registration: Option<TypeId>,
}

/// The multi-factor challenge's routes, outside the guest and logged-in groups: the challenge serves
/// a user whose password passed, whom nobody logged in yet, as well as a session that logged in
/// elsewhere in the application.
fn multi_factor_challenge_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    let path = multi_factor_challenge::PATH;
    route.get(path, multi_factor_challenge::show::<U, I>);
    route.post(path, multi_factor_challenge::store::<U, I>);
    route.post(&format!("{path}/codes"), multi_factor_challenge::codes::store::<U, I>);
}

/// The providers of the panel's multi-factor authentication, whose management routes it registers.
#[derive(Clone, Copy)]
struct MultiFactorRoutes {
    app: bool,
    email: bool,
    #[cfg(feature = "passkeys")]
    passkeys: bool,
}

impl MultiFactorRoutes {
    /// The set-up page's route and those of each provider's management, which the profile's section
    /// and the set-up page post to.
    fn routes<U: PanelUser, I: PanelId>(self, route: &mut Router) {
        route.get(SET_UP_PATH, multi_factor_set_up::show::<U, I>);
        let base = "/multi-factor-authentication";
        if self.app {
            route.get(&format!("{base}/app/create"), app_authentication::create::<U, I>);
            route.post(&format!("{base}/app"), app_authentication::store::<U, I>);
            route.delete(&format!("{base}/app"), app_authentication::destroy::<U, I>);
            route.post(&format!("{base}/app/recovery-codes"), recovery_codes::store::<U, I>);
        }
        if self.email {
            route.post(
                &format!("{base}/email/codes"),
                email_authentication_codes::store::<U, I>,
            );
            route.post(&format!("{base}/email"), email_authentication::store::<U, I>);
            route.delete(&format!("{base}/email"), email_authentication::destroy::<U, I>);
        }
        #[cfg(feature = "passkeys")]
        if self.passkeys {
            use crate::http::handlers::passkeys;
            route.get(&format!("{base}/passkeys/create"), passkeys::create::<U, I>);
            route.post(&format!("{base}/passkeys"), passkeys::store::<U, I>);
            route.delete(&format!("{base}/passkeys/{{id}}"), passkeys::destroy::<U, I>);
        }
    }
}

/// The routes of the signed links to a resource's files, at `/{resource}` under the panel's path
/// alone: a link to a cluster's resource carries its whole slug, as `website%2Fredirects`, in that
/// one segment, since a handler that answered under each cluster's prefix too would have no single
/// URL to sign.
fn signed_resource_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route
        .get("/{resource}/exports/streams/{token}", exports::streams::show::<U, I>)
        .middleware(ValidateSignature);
    route
        .get(
            "/{resource}/action-downloads/{token}",
            action_runs::downloads::show::<U, I>,
        )
        .middleware(ValidateSignature);
}

/// The routes of the resources' lists and View pages, at `/{resource}` under the panel's path or a
/// cluster's prefix, which a panel with guest access opens to guests.
fn readable_resource_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get("/{resource}", resources::index::<U, I>);
    route.get("/{resource}/{key}", resources::show::<U, I>);
}

/// The routes of the resources' other pages and writes, at `/{resource}` under the panel's path or a
/// cluster's prefix.
fn resource_routes<U: PanelUser, I: PanelId>(route: &mut Router, has_saved_views: bool, import_uploads: LimitUploads) {
    route.get("/{resource}/create", resources::create::<U, I>);
    route.post("/{resource}/exports", exports::store::<U, I>);
    route.get("/{resource}/exports/{file}", exports::files::show::<U, I>);
    route
        .post("/{resource}/import", imports::store::<U, I>)
        .middleware(import_uploads);
    route.get("/{resource}/import/example", imports::example::show::<U, I>);
    if has_saved_views {
        route.post("/{resource}/saved-views", saved_views::store::<U, I>);
        route.patch("/{resource}/saved-views/{id}", saved_views::update::<U, I>);
        route.delete("/{resource}/saved-views/{id}", saved_views::destroy::<U, I>);
    }
    route.get("/{resource}/imports/{import}/failures", imports::failures::show::<U, I>);
    route
        .post("/{resource}", resources::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post("/{resource}/bulk-actions/{action}", bulk_action_runs::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.post("/{resource}/undo/{id}", undo::store::<U, I>);
    route.delete("/{resource}/undo/{id}", undo::destroy::<U, I>);
    route
        .post("/{resource}/actions/{action}", resource_action_runs::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post("/{resource}/form-state", form_states::store::<U, I>)
        .middleware(precognition::throttle());
    route.post("/{resource}/form-actions/{action}", form_action_runs::store::<U, I>);
    route.get("/{resource}/{key}/edit", resources::edit::<U, I>);
    route
        .patch("/{resource}/{key}", resources::update::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.patch("/{resource}/{key}/columns/{column}", column_updates::update::<U, I>);
    route.get(
        "/{resource}/{key}/fields/{field}/collaboration",
        collaboration::sync::show::<U, I>,
    );
    route.post(
        "/{resource}/{key}/fields/{field}/collaboration",
        collaboration::sync::update::<U, I>,
    );
    route
        .post("/{resource}/{key}/actions/{action}", action_runs::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post(
            "/{resource}/{key}/relations/{relation}",
            relation_managers::store::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route.get(
        "/{resource}/{key}/relations/{relation}/{related}",
        relation_managers::edit::<U, I>,
    );
    route
        .patch(
            "/{resource}/{key}/relations/{relation}/{related}",
            relation_managers::update::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route
        .post(
            "/{resource}/{key}/relations/{relation}/{related}/actions/{action}",
            relation_managers::actions::store::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route
        .post(
            "/{resource}/{key}/relations/{relation}/bulk-actions/{action}",
            relation_managers::bulk_actions::store::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route.post(
        "/{resource}/{key}/relations/{relation}/actions/{action}",
        relation_managers::links::store::<U, I>,
    );
    route.get(
        "/{resource}/{key}/relations/{relation}/actions/{action}/fields/{field}/options",
        relation_managers::links::index::<U, I>,
    );
    route.get(
        "/{resource}/{key}/relations/{relation}/fields/{field}/options",
        relation_managers::field_options::index::<U, I>,
    );
    route.get("/{resource}/{key}/discussion", discussions::index::<U, I>);
    route.post("/{resource}/{key}/discussion", discussions::store::<U, I>);
    route.get("/{resource}/{key}/discussion/mentions", discussions::mentions::<U, I>);
    route.patch("/{resource}/{key}/discussion/{message}", discussions::update::<U, I>);
    route.delete("/{resource}/{key}/discussion/{message}", discussions::destroy::<U, I>);
    // A record's own pages, its relation pages and the lists of the resources nested
    // under it, whose records' pages and writes follow.
    route.get("/{resource}/{key}/{page}", relation_pages::show::<U, I>);
    route
        .patch("/{resource}/{key}/{page}", relation_pages::update::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post("/{resource}/{key}/{page}", resources::nested::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.get("/{resource}/{key}/{page}/create", resources::nested::create::<U, I>);
    route.get("/{resource}/{key}/{page}/{record}", resources::nested::show::<U, I>);
    route.get(
        "/{resource}/{key}/{page}/{record}/edit",
        resources::nested::edit::<U, I>,
    );
    route
        .patch("/{resource}/{key}/{page}/{record}", resources::nested::update::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post(
            "/{resource}/{key}/{page}/{record}/actions/{action}",
            resources::nested::run_action::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route.get("/{resource}/fields/{field}/options", field_options::index::<U, I>);
    route.get("/{resource}/fields/{field}/option-form", field_options::create::<U, I>);
    route.post("/{resource}/fields/{field}/option-form", field_options::store::<U, I>);
    route.get(
        "/{resource}/fields/{field}/option-form/{key}",
        field_options::edit::<U, I>,
    );
    route.patch(
        "/{resource}/fields/{field}/option-form/{key}",
        field_options::update::<U, I>,
    );
    route.get("/{resource}/fields/{field}/mentions", rich_content::mentions::<U, I>);
    route.get(
        "/{resource}/fields/{field}/blocks/{block}",
        rich_content::block_form::<U, I>,
    );
    route.post(
        "/{resource}/fields/{field}/blocks/{block}",
        rich_content::block_preview::<U, I>,
    );
    route.post(
        "/{resource}/fields/{field}/blocks/{block}/preview",
        rich_content::stored_block_preview::<U, I>,
    );
    route.get("/{resource}/filters/{filter}/options", filter_options::index::<U, I>);
}
