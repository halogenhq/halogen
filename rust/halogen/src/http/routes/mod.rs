mod assistant;
mod screens;

use std::any::TypeId;
use std::sync::Arc;

use laravel::cookie::EncryptCookies;
use laravel::head::{Head, Robots};
use laravel::http::middleware::{LimitBody, LimitUploads, PreventStaleDatabaseReads, Throttle, ValidateSignature};
use laravel::http::{Method, MiddlewareGroup};
use laravel::inertia;
use laravel::prelude::*;
use laravel::routing::Handler;
use laravel::session::StartSession;

use crate::ai::Mcp;
use crate::ai::admission::PER_NETWORK;
use crate::api::handlers::not_allowed;
use crate::cluster::InCluster;
use crate::collaboration;
use crate::custom::{CustomPage, KeepParams};
use crate::dashboard::Dashboard;
use crate::file_details::{PDF_PATH, show_pdf};
use crate::http::handlers::modal_forms::transfer_options::{self, Exports, Imports};
use crate::http::handlers::option_forms::{Host, hosts};
use crate::http::handlers::{
    access_tokens, action_files, action_runs, activity, activity_restores, ai_clients, app_authentication, assets,
    auth, authorization_server, bulk_action_runs, column_updates, dashboard, dashboard_layouts, database_notifications,
    devices, discussion_mail, discussions, email_authentication, email_authentication_codes, exports, field_options,
    filter_options, form_action_runs, form_states, global_search, idle, imports, locales, manifest, modal_forms,
    multi_factor_challenge, multi_factor_provider_actions, multi_factor_set_up, oauth_clients, oauth_consents,
    oauth_tokens, option_forms, page_action_runs, pages, password_confirmations, passwords, protected_resource,
    recovery_codes, relation_managers, relation_pages, reorderings, resource_action_runs, resources, saved_views,
    select_tables, tenant_menu_actions, undo, uploads, user_menu_actions,
};
use crate::http::middleware::{
    AccountGates, AllowGuests, AllowRequiredSetUp, Authenticate, COOKIE, HandleInertiaRequests, IdentifyTenant,
    PageResponse, PreventRequestsDuringMaintenance, ReadSession, RedirectIfAuthenticated, ReportMaintenance,
    RequestContext, RequireRecentConfirmation, RequireTenantSubscription, SCHEME_COOKIE, SET_UP_PATH, SessionEnded,
    SessionLoaded, WriteSession, compression,
};
use crate::http::precognition::{self, HandlePrecognitiveRequests};
use crate::import::{Importer, MAX_BYTES};
use crate::navigation::SIDEBAR_COOKIE;
use crate::page::{AnyPage, Page, PanelPage};
use crate::panel::files::upload_limit;
use crate::public_file::PublicFile;
use crate::renderer::namespace;
use crate::rich_content;
use crate::tenancy::{PARENT, PARENT_KEY};
use crate::{Panel, Renderer, csp};
use crate::{PanelId, PanelUser};

// A fixed segment beats a resource's or a page's `/{slug}` for the methods that it takes, so a slug among them would
// lose those pages to the panel's route. `layout` is the home dashboard's. `assistant` and `screens` are the
// assistant's, whose routes come in a patch, which can't take a slug that a resource may have.
pub(crate) const PANEL_SEGMENTS: [&str; 30] = [
    "api",
    "logout",
    "auth",
    "email-change",
    "impersonation",
    "uploads",
    "verify-email",
    "password",
    "confirm-password",
    "database-notifications",
    "devices",
    "idle",
    "multi-factor-authentication",
    "queued-runs",
    "global-search",
    "mcp",
    "oauth",
    "access-tokens",
    "ai-clients",
    "locale",
    "lang",
    "broadcasting",
    "user-menu",
    "tenant-menu",
    "csp-reports",
    "ready",
    "assistant",
    "screens",
    "saved-views",
    "layout",
];

// No page of a record may take one of them.
pub(crate) const RECORD_SEGMENTS: [&str; 13] = [
    "edit",
    "action-modal",
    "expansion",
    "record-view",
    "peek",
    "columns",
    "fields",
    "actions",
    "relations",
    "discussion",
    "access-tokens",
    "ai-clients",
    "activity",
];

// Whether no page of a record, nested resource or lens may take `segment`: one of the record's own routes, `create`,
// which a nested resource's create page answers beside its parent's record, or `action-downloads`, which the Go
// implementation's download links hold under a record, so that a slug that boots in one implementation boots in
// the other.
pub(crate) fn is_record_segment(segment: &str) -> bool {
    RECORD_SEGMENTS.contains(&segment) || ["create", "action-downloads"].contains(&segment)
}

// No tenant's slug may take one of them.
pub(crate) const TENANT_ROOT_SEGMENTS: [&str; 6] = [
    "new",
    "login",
    "register",
    "forgot-password",
    "reset-password",
    "manifest.webmanifest",
];

// The routes of the features that the panel's builder turns on, which it keeps until the panel routes,
// and the pages that a module outside `http` links to.
pub(crate) use crate::http::handlers::account_deletions::routes as account_deletion;
pub(crate) use crate::http::handlers::activity::index as activity_page;
pub(crate) use crate::http::handlers::auth::{page_routes as login_page, routes as login};
pub(crate) use crate::http::handlers::email_changes::{
    links as email_change_links, revert_routes as email_change_revert, verify_routes as email_change_verify,
};
pub(crate) use crate::http::handlers::impersonations::{
    impersonator, link as impersonation_link, start_routes as impersonation_start, stop_routes as impersonation_stop,
};
#[cfg(feature = "passkeys")]
pub(crate) use crate::http::handlers::passkey_logins::routes as passkey_login;
pub(crate) use crate::http::handlers::password_resets::routes as password_reset;
pub(crate) use crate::http::handlers::registrations::routes as registration;
pub(crate) use crate::http::handlers::social_logins::routes as social_login;
pub(crate) use crate::http::handlers::verification::{
    Verification, VerifyPage, VerifyPages, verify_page, verify_page_route,
};

pub(crate) fn dashboard_routes<D: Dashboard, I: PanelId>(route: &mut Router, path: &str, is_home: bool) {
    if !is_home {
        route.get(path, dashboard::page::<D, I>);
    }
    route
        .get(&format!("{path}/fields/{{field}}/options"), dashboard::options::<D, I>)
        .without_middleware::<WriteSession>();
    route
        .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<D, I>)
        .middleware(HandlePrecognitiveRequests);
    page_download_route::<D, I>(route, path);
    page_modal_routes::<D, I>(route, path);
}

pub(crate) fn dashboard_layout_routes<D: Dashboard, I: PanelId>(route: &mut Router, path: &str) {
    route.put(&format!("{path}/layout"), dashboard_layouts::update::<D, I>);
    route.delete(&format!("{path}/layout"), dashboard_layouts::destroy::<D, I>);
}

fn page_download_route<P: PanelPage, I: PanelId>(route: &mut Router, path: &str) {
    route
        .get(
            &format!("{path}/actions/downloads/{{token}}"),
            page_action_runs::downloads::show::<P, I>,
        )
        .middleware(ValidateSignature);
}

fn page_modal_routes<P: PanelPage, I: PanelId>(route: &mut Router, path: &str) {
    route
        .post(
            &format!("{path}/actions/{{action}}/form-state"),
            modal_forms::page_actions::store::<P, I>,
        )
        .middleware(precognition::throttle())
        .without_middleware::<WriteSession>();
    route
        .get(
            &format!("{path}/actions/{{action}}/fields/{{field}}/options"),
            modal_forms::page_actions::index::<P, I>,
        )
        .without_middleware::<WriteSession>();
}

pub(crate) fn schema_page_routes<P: Page, I: PanelId>(route: &mut Router, path: &str) {
    route.get(path, pages::show::<P, I>);
    if P::HAS_SUBMIT {
        route
            .patch(path, pages::update::<P, I>)
            .middleware(HandlePrecognitiveRequests);
    }
    route
        .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P, I>)
        .middleware(HandlePrecognitiveRequests);
    page_download_route::<P, I>(route, path);
    page_modal_routes::<P, I>(route, path);
    if P::HAS_SUBMIT {
        route.post(
            &format!("{path}/form-actions/{{action}}"),
            form_action_runs::pages::store::<P, I>,
        );
        route
            .post(&format!("{path}/form-state"), form_states::pages::store::<P, I>)
            .middleware(precognition::throttle())
            .without_middleware::<WriteSession>();
        route
            .get(&format!("{path}/fields/{{field}}/options"), pages::options::<P, I>)
            .without_middleware::<WriteSession>();
    }
    if P::HAS_DISCUSSIONS {
        route
            .without_middleware::<WriteSession>()
            .group(|route| discussions::page_routes::<P, I>(route, path));
    }
}

pub(crate) fn custom_page_routes<P: CustomPage, I: PanelId>(route: &mut Router, path: &str, has_handlers: bool) {
    let register = |route: &mut Router| {
        route.get(path, crate::custom::show::<P, I>);
        route
            .post(&format!("{path}/actions/{{action}}"), page_action_runs::store::<P, I>)
            .middleware(HandlePrecognitiveRequests);
        page_download_route::<P, I>(route, path);
        if has_handlers {
            route.post(&format!("{path}/{{handler}}"), crate::custom::handle::<P, I>);
        }
    };
    match KeepParams::of(path) {
        Some(keep) => route.middleware(keep).group(register),
        None => register(route),
    }
}

// A route answers before the framework's asset route, which serves a package's files only when no route matches.
pub(crate) fn assets<R: Renderer>(route: &mut Router) {
    route
        .get(&format!("/vendor/{}/{{*path}}", namespace(R::ID)), assets::show::<R>)
        .middleware(compression());
}

// At the file's own URL, where a route answers before the framework's static files, which go out uncompressed and with
// no `Cache-Control`.
pub(crate) fn public_file(route: &mut Router, file: PublicFile) {
    let url = file.url().to_owned();
    route
        .get(&url, move |request: Request| assets::public(file, request))
        .middleware(compression());
}

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    match &panel.domain {
        Some(domain) => route.domain(domain).group(|route| mount(route, panel)),
        None => mount(route, panel),
    }
}

#[cfg(feature = "passkeys")]
pub(crate) const PASSKEY_ENDPOINTS_PATH: &str = "/.well-known/passkey-endpoints";

// A password manager asks for it without the user's cookies, at the root of the panel's host.
#[cfg(feature = "passkeys")]
pub(crate) fn passkey_endpoints<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    use crate::http::handlers::passkey_logins::endpoints;
    let endpoints = |route: &mut Router| {
        route
            .get(PASSKEY_ENDPOINTS_PATH, endpoints::<U, I>)
            .middleware(Throttle::per_minute(60).bucket("halogen.passkey-endpoints"));
    };
    match &panel.domain {
        Some(domain) => route.domain(domain).group(endpoints),
        None => endpoints(route),
    }
}

// The panel lets the user, or a guest, in, then its `auth_middleware` and `gates` run. Without `auth_middleware`
// between them, the gates let the user in themselves, which saves a middleware's stack.
fn admitted<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    gates: Option<AccountGates<U, I>>,
    guests: bool,
) -> MiddlewareGroup {
    let middleware = panel.http.auth_middleware.clone();
    match (gates, middleware) {
        (Some(gates), None) if guests => MiddlewareGroup::new().with(gates.admitting_guests()),
        (Some(gates), None) => MiddlewareGroup::new().with(gates.admitting_members()),
        (gates, middleware) => {
            let group = if guests {
                MiddlewareGroup::new().with(AllowGuests(Authenticate(panel.clone())))
            } else {
                MiddlewareGroup::new().with(Authenticate(panel.clone()))
            };
            let group = match middleware {
                Some(middleware) => group.with(middleware),
                None => group,
            };
            match gates {
                Some(gates) => group.with(gates),
                None => group,
            }
        }
    }
}

fn mount<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>) {
    // Outside every middleware that answers on its own, so that the maintenance page, a 419 and a 423 carry it too.
    let csp = csp::SendContentSecurityPolicy::new(
        Arc::clone(&panel.http.content_security_policy),
        panel.url_prefix().to_owned(),
    );
    let stack = MiddlewareGroup::new()
        .with(compression())
        .with(csp)
        // The browser writes the theme's and the sidebar's cookies, which the server reads as they are.
        .with(EncryptCookies::except([COOKIE, SCHEME_COOKIE, SIDEBAR_COOKIE]))
        .with(PreventRequestsDuringMaintenance(panel.clone()))
        // Around the session, which is read before the request and written back after it.
        .with(WriteSession(panel.http.session_lock))
        .with(ReadSession)
        .with(StartSession)
        .with(PreventStaleDatabaseReads::default());
    let stack = match &panel.auth.guard {
        Some(guard) => stack.with((guard.middleware)()),
        None => stack,
    };
    let web = stack
        .with(SessionLoaded(panel.erased()))
        .with(SessionEnded::<U>::new())
        .with(RequestContext(panel.clone()))
        .with(inertia::middleware(HandleInertiaRequests::new(panel.clone())))
        .with(PageResponse(panel.clone()))
        .with(panel.http.middleware.clone())
        // Only the uploads and the imports take a file, and each route sets its own limit, so that a multipart body
        // elsewhere is no larger than the text that `LimitBody` allows.
        .with(LimitUploads::megabytes(2));
    let head = Head::new()
        .exact_title(panel.brand())
        .title_template(format!("%s · {}", panel.brand()))
        .robots([Robots::NoIndex, Robots::NoFollow]);
    let (login, authenticate, guest) = (
        panel.auth.login.map(|routes| {
            if panel.auth.password_login {
                routes
            } else {
                login_page::<U, I>
            }
        }),
        admitted(panel, None, false),
        RedirectIfAuthenticated(panel.clone()),
    );
    let pages = panel.pages.clone();
    let (password_reset, verification, changes_password) = (
        panel.auth.password_reset,
        panel.auth.verification,
        panel.auth.profile.is_some() && panel.auth.changes_password(),
    );
    let logs_out_devices = changes_password && panel.auth.devices;
    let (registration, email_change, impersonation) = (
        panel.auth.registration,
        panel.auth.email_change,
        panel.auth.impersonation,
    );
    let social_login = panel.auth.social_login.as_ref().map(|social| social.routes);
    let passkey_login = panel.auth.passkey_login;
    let account_deletion = panel
        .auth
        .account_deletion
        .as_ref()
        .zip(panel.auth.profile)
        .map(|(deletion, profile)| (deletion.routes, profile.page));
    let mail_profile = panel
        .auth
        .profile
        .filter(|_| panel.switches_discussion_mail())
        .map(|profile| profile.page);
    let has_database_notifications = panel.notifications.database.is_some();
    let has_servers = panel.ai.mcp.is_some() || panel.ai.api.is_some();
    let has_oauth = has_servers && panel.ai.oauth.is_some();
    let ai = AiRoutes {
        has_account: has_servers && (panel.ai.access_tokens.is_some() || has_oauth),
        has_oauth,
        has_registration: has_oauth && panel.ai.has_registration,
    };
    let has_saved_views = panel.features.saved_views.is_some();
    let has_dashboard_layouts = panel.features.dashboard_layouts.is_some();
    let has_assistant = panel.ai.assistant.is_some();
    let has_screens = has_assistant && panel.ai.screens.is_some();
    let has_locales = !panel.localization.translator.offered().is_empty();
    let has_global_search = panel.global_search_schema().is_some();
    let has_activity_page = panel
        .features
        .activity_log
        .as_ref()
        .is_some_and(|log| log.page.is_some());
    let has_activity_export = panel
        .features
        .activity_log
        .as_ref()
        .is_some_and(|log| log.export.is_some());
    let host_routes = panel.http.routes.clone();
    let authenticated_routes = panel.http.authenticated_routes.clone();
    let channels = panel.http.broadcasting.then(|| crate::broadcast::channels(panel));
    let mut clusters: Vec<&'static str> = panel
        .resources
        .iter()
        .filter_map(|resource| Some(resource.identity().cluster()?.slug))
        .collect();
    clusters.sort_unstable();
    clusters.dedup();
    // A session that logged in elsewhere meets the challenge before the panel's pages, and a user whom the panel
    // requires a second factor of sets one up first. The challenge, the set-up and the logout are exempt from the
    // gates that lead to them, so that no user is sent in a loop.
    let challenged = admitted(panel, Some(AccountGates::without_set_up(panel.clone())), false);
    // Every change of a user's second factors asks for a recent confirmation.
    let required_set_up = MiddlewareGroup::new().with(AllowRequiredSetUp(panel.clone()));
    let confirmed = required_set_up.clone().with(RequireRecentConfirmation(panel.clone()));
    let factor_changes = FactorChanges {
        confirmed,
        required_set_up,
    };
    let panel_routes = admitted(panel, Some(AccountGates::new(panel.clone())), false);
    // A panel with guest access opens its resources' lists and View pages to guests, whom the gates let
    // through, and whom each page authorizes under the resource's policy.
    let guest_routes = (panel.auth.guest_access && !panel.tenancy.is_enabled())
        .then(|| admitted(panel, Some(AccountGates::new(panel.clone())), true));
    let tenancy = panel.tenancy.is_enabled().then(|| TenantRoutes {
        path: panel.tenancy.route_path(),
        domain: panel.tenancy.domain.as_deref().map(str::to_owned),
        middleware: panel.tenancy.middleware.clone(),
        registration: panel.tenancy.registration.map(|page| page.page),
        billing: panel.tenancy.billing_path(),
    });
    let identify = MiddlewareGroup::new().with(IdentifyTenant(panel.clone()));
    let subscription = panel.tenancy.billing.is_some().then(|| Subscription {
        panel: panel.clone(),
        requires: panel.tenancy.requires_subscription,
        exempt: [
            panel.auth.profile.map(|profile| profile.page),
            panel.tenancy.profile.map(|page| page.page),
        ]
        .into_iter()
        .flatten()
        .collect(),
    });
    let multi_factor_authentication = panel
        .auth
        .multi_factor_authentication
        .as_ref()
        .map(|mfa| MultiFactorRoutes {
            app: mfa.app.is_some(),
            email: mfa.email.is_some(),
            #[cfg(feature = "passkeys")]
            passkeys: mfa.passkeys.is_some(),
            hosted: mfa.hosted.iter().any(|hosted| !hosted.actions.is_empty()),
        });
    // An import's form holds its file, the largest that an import of the panel reads, and a mapping.
    let largest_import = panel
        .resources
        .iter()
        .filter_map(|resource| resource.imports().and_then(|imports| imports.importer()))
        .chain(panel.resources.iter().flat_map(|resource| {
            let managers = resource.schema().relation_managers().iter();
            managers.filter_map(|tab| tab.manager().importer())
        }))
        .map(Importer::max_bytes);
    let import_uploads = largest_import.max().unwrap_or(MAX_BYTES).saturating_add(1 << 20);
    let import_uploads = LimitUploads::bytes(usize::try_from(import_uploads).unwrap_or(usize::MAX));
    let upload_limit = upload_limit(panel);

    if let Some(mcp) = &panel.ai.mcp {
        mcp_routes::<U, I>(route, panel.url_prefix(), mcp_middleware(mcp));
        tenant_mcp_route(route, panel, mcp_middleware(mcp));
    }
    if ai.has_oauth {
        oauth_routes::<U, I>(route, panel.url_prefix(), ai);
    }
    crate::api::routes::routes::<U, I>(route, panel);

    // A probe has no session, and only learns whether the checks pass and the panel isn't down.
    if panel.http.readiness.is_some() {
        route
            .get(
                &format!("{}/ready", panel.url_prefix()),
                crate::console::doctor::readiness::ready::<U, I>,
            )
            .middleware(MiddlewareGroup::new().with(ReportMaintenance));
    }

    // A panel without pages serves its MCP server, its API and its probe alone.
    if !panel.has_ui {
        return;
    }

    // The messages are the same for everyone, and a PDF's URL holds its own authorization, so the routes have no session
    // and none of its cookies. A tenant's page asks for them on the host that it answers on.
    let sessionless = |route: &mut Router| {
        route.get(&format!("{}{PDF_PATH}", panel.url_prefix()), show_pdf);
        route
            .get(
                &format!("{}/lang/{{file}}", panel.url_prefix()),
                assets::catalog::<U, I>,
            )
            .middleware(compression());
    };
    sessionless(route);
    if let Some(domain) = &panel.tenancy.domain {
        route.domain(domain).group(sessionless);
    }

    // Browsers send the reports without the page's cookies or CSRF token, so the route has no session.
    if panel.http.content_security_policy.reports_to_panel() {
        route
            .post(
                &format!("{}{}", panel.url_prefix(), csp::REPORTS_PATH),
                csp::store_report,
            )
            .middleware(
                MiddlewareGroup::new()
                    .with(Throttle::per_minute(60).bucket("halogen.csp-reports"))
                    .with(LimitBody::bytes(64 * 1024)),
            );
    }

    route
        .prefix(&panel.path)
        .middleware(web)
        .with_head(head)
        .group(move |route| {
            // What a guest uses, the login page's form among them.
            route.without_middleware::<SessionEnded<U>>().group(|route| {
                // The browser fetches the manifest without the user's cookies.
                route.get("/manifest.webmanifest", manifest::show::<U, I>);
                // A guest switches the language of the login page too.
                if has_locales {
                    route.put("/locale", locales::update::<U, I>);
                }
                // The host's fixed paths beat the resources' `/{resource}`. They keep the application's upload limit.
                route.without_middleware::<LimitUploads>().group(|route| {
                    for register in &host_routes {
                        register(route);
                    }
                });
                route.middleware(guest).group(|route| {
                    for routes in [login, passkey_login, password_reset, registration]
                        .into_iter()
                        .flatten()
                    {
                        routes(route);
                    }
                    if let Some(routes) = social_login {
                        routes(route);
                    }
                });
                // The old address's link, which works for whoever opens it, logged in or not.
                if let Some(email_change) = email_change {
                    (email_change.revert)(route);
                }
                if multi_factor_authentication.is_some() {
                    multi_factor_challenge_routes::<U, I>(route);
                }
            });

            route.middleware(authenticate.clone()).group(|route| {
                // Who logs out leaves the page, whether or not the session has ended.
                route
                    .post("/logout", auth::logout::<U, I>)
                    .without_middleware::<SessionEnded<U>>();
                idle::routes::<U, I>(route);
                // The prompt's own routes, which an unverified user may reach.
                if let Some(verification) = verification {
                    (verification.routes)(route);
                }
                // An impersonated user who hasn't verified their address or set up a second factor still stops.
                if let Some(impersonation) = impersonation {
                    (impersonation.stop)(route);
                }
            });

            // A user confirms it's them to set up the second factor that the panel requires.
            route.middleware(challenged).group(|route| {
                password_confirmations::routes::<U, I>(route);
                if let Some(multi_factor_authentication) = multi_factor_authentication {
                    multi_factor_authentication.routes::<U, I>(route, &factor_changes);
                }
            });

            if let Some(guest_routes) = guest_routes.clone() {
                let readable = route.without_middleware::<SessionEnded<U>>().middleware(guest_routes);
                readable.group(|route| {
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
                if ai.has_oauth {
                    route.get(oauth_consents::PATH, oauth_consents::create::<U, I>);
                    route.post(oauth_consents::PATH, oauth_consents::store::<U, I>);
                }
                if let Some(email_change) = email_change {
                    (email_change.verify)(route);
                }
                if let Some(impersonation) = impersonation {
                    (impersonation.start)(route);
                }
                if let Some(channels) = &channels {
                    route
                        .post("/broadcasting/auth", channels.clone())
                        .without_middleware::<WriteSession>();
                }
                route.without_middleware::<LimitUploads>().group(|route| {
                    for register in &authenticated_routes {
                        register(route);
                    }
                });
                let has_readable_routes = guest_routes.is_none();
                // What a panel's pages read and write, under its tenant when it has tenants. A tenant whose
                // subscription the panel or a page or a resource requires gets past the user's account alone.
                let panel_gate = || subscription.as_ref().and_then(Subscription::panel);
                let panel_pages = |route: &mut Router, pages: &[Arc<dyn AnyPage<U>>]| {
                    account_routes::<U, I>(
                        route,
                        upload_limit,
                        changes_password,
                        logs_out_devices,
                        has_database_notifications,
                        ai,
                    );
                    guarded(route, panel_gate(), |route| {
                        if has_assistant {
                            assistant::routes::<U, I>(route);
                        }
                        if has_screens {
                            screens::routes::<U, I>(route);
                        }
                        if has_activity_page {
                            route.get("/activity", activity::index::<U, I>);
                            route.get("/activity/filters/user_id/options", activity::actor_options::<U, I>);
                        }
                        if has_activity_export {
                            route.post("/activity/exports", activity::store_export::<U, I>);
                            route
                                .get("/activity/exports/stream", activity::exports::show::<U, I>)
                                .middleware(ValidateSignature);
                        }
                        if has_saved_views {
                            route
                                .get("/saved-views", saved_views::index::<U, I>)
                                .without_middleware::<WriteSession>();
                        }
                        if has_global_search {
                            route
                                .get("/global-search", global_search::index::<U, I>)
                                .middleware(global_search::throttle())
                                .without_middleware::<WriteSession>();
                        }
                    });
                    // A page's fixed path beats the resources' `/{resource}`, whose slugs the panel keeps apart.
                    for page in pages {
                        let gate = subscription
                            .as_ref()
                            .and_then(|subscription| subscription.page(&**page));
                        guarded(route, gate, |route| {
                            page.routes(route);
                            if let Some(dashboard) = page.as_dashboard().filter(|_| has_dashboard_layouts) {
                                dashboard.layout_routes(route);
                            }
                        });
                        if let Some((routes, profile)) = account_deletion
                            && profile == page.page_type()
                        {
                            routes(route, &format!("/{}", page.slug()));
                        }
                        if mail_profile == Some(page.page_type()) {
                            route.put(
                                &format!("/{}/discussion-mail", page.slug()),
                                discussion_mail::update::<U, I>,
                            );
                        }
                    }
                    let resources = |route: &mut Router| {
                        let gate = subscription.as_ref().map(Subscription::resources);
                        guarded(route, gate, |route| {
                            if has_readable_routes {
                                readable_resource_routes::<U, I>(route);
                            }
                            resource_routes::<U, I>(route, has_saved_views, import_uploads);
                        });
                    };
                    resources(route);
                    let gate = subscription.as_ref().map(Subscription::resources);
                    guarded(route, gate, signed_resource_routes::<U, I>);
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
                        // tenant, then the tenant's, under its path or on its host.
                        let (outside, inside): (Vec<_>, Vec<_>) = pages
                            .iter()
                            .cloned()
                            .partition(|page| tenancy.registration == Some(page.page_type()));
                        route.middleware(identify.clone()).group(|route| {
                            account_routes::<U, I>(
                                route,
                                upload_limit,
                                changes_password,
                                logs_out_devices,
                                has_database_notifications,
                                ai,
                            );
                            for page in &outside {
                                page.routes(route);
                            }
                        });
                        let group = match &tenancy.domain {
                            Some(domain) => route.domain(domain),
                            None => route.prefix(&tenancy.path),
                        };
                        group
                            .middleware(identify.clone())
                            .middleware(tenancy.middleware.clone())
                            .group(|route| {
                                guarded(route, panel_gate(), |route| {
                                    route.get("/", dashboard::home::<U, I>);
                                });
                                // The renderer posts these under the page's path, which is the tenant's.
                                route
                                    .post("/logout", auth::logout::<U, I>)
                                    .without_middleware::<SessionEnded<U>>();
                                idle::routes::<U, I>(route);
                                if has_locales {
                                    route.put("/locale", locales::update::<U, I>);
                                }
                                // The tenant's channels, which a user hears under a tenant that they belong to alone.
                                if let Some(channels) = &channels {
                                    route
                                        .post("/broadcasting/auth", channels.clone())
                                        .without_middleware::<WriteSession>();
                                }
                                if let Some(multi_factor_authentication) = multi_factor_authentication {
                                    multi_factor_authentication.routes::<U, I>(route, &factor_changes);
                                }
                                route
                                    .post("/tenant-menu/actions/{action}", tenant_menu_actions::store::<U, I>)
                                    .middleware(HandlePrecognitiveRequests);
                                route
                                    .post(
                                        "/tenant-menu/actions/{action}/form-state",
                                        modal_forms::tenant_menu_actions::store::<U, I>,
                                    )
                                    .middleware(precognition::throttle())
                                    .without_middleware::<WriteSession>();
                                route
                                    .get(
                                        "/tenant-menu/actions/{action}/fields/{field}/options",
                                        modal_forms::tenant_menu_actions::index::<U, I>,
                                    )
                                    .without_middleware::<WriteSession>();
                                if let Some(billing) = &tenancy.billing {
                                    route.get(billing, crate::tenancy::show_billing::<U, I>);
                                }
                                panel_pages(route, &inside);
                            });
                    }
                }
                route.fallback(async || laravel::abort(404));
            });
        });
}

fn account_routes<U: PanelUser, I: PanelId>(
    route: &mut Router,
    upload_limit: Option<LimitUploads>,
    changes_password: bool,
    logs_out_devices: bool,
    has_database_notifications: bool,
    ai: AiRoutes,
) {
    let uploads = route
        .post("/uploads", uploads::store::<U, I>)
        .middleware(uploads::AuthorizeUpload::<U, I>::new())
        .without_middleware::<LimitUploads>()
        .without_middleware::<WriteSession>();
    // The application's own limit holds without one.
    if let Some(limit) = upload_limit {
        uploads.middleware(limit);
    }
    route.delete("/queued-runs/{id}", action_runs::queued::destroy::<U>);
    route.post("/queued-runs/files", action_files::store::<U, I>);
    route
        .post("/user-menu/actions/{action}", user_menu_actions::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .post(
            "/user-menu/actions/{action}/form-state",
            modal_forms::user_menu_actions::store::<U, I>,
        )
        .middleware(precognition::throttle())
        .without_middleware::<WriteSession>();
    route
        .get(
            "/user-menu/actions/{action}/fields/{field}/options",
            modal_forms::user_menu_actions::index::<U, I>,
        )
        .without_middleware::<WriteSession>();
    if changes_password {
        route.put("/password", passwords::update::<U, I>);
    }
    if logs_out_devices {
        route.delete("/devices", devices::destroy::<U, I>);
    }
    if has_database_notifications {
        route.patch("/database-notifications", database_notifications::all::update::<U, I>);
        route.delete("/database-notifications", database_notifications::all::destroy::<U, I>);
        route.patch("/database-notifications/{id}", database_notifications::update::<U, I>);
        route.delete("/database-notifications/{id}", database_notifications::destroy::<U, I>);
    }
    if ai.has_account {
        access_tokens::routes::<U, I>(route);
    }
    if ai.has_account && ai.has_oauth {
        ai_clients::routes::<U, I>(route);
    }
}

#[derive(Clone, Copy)]
struct AiRoutes {
    has_account: bool,
    has_oauth: bool,
    has_registration: bool,
}

fn mcp_middleware(mcp: &Mcp) -> MiddlewareGroup {
    MiddlewareGroup::new()
        .with(Throttle::per_minute(mcp.rate_limit.max(PER_NETWORK)).bucket("halogen.mcp"))
        .with(LimitBody::bytes(4 << 20))
        .with(ReportMaintenance)
}

fn tenant_mcp_route<U: PanelUser, I: PanelId>(route: &mut Router, panel: &Panel<U, I>, middleware: MiddlewareGroup) {
    let tenancy = &panel.tenancy;
    if !tenancy.is_enabled() {
        return;
    }
    // Each tenant's URL has its own metadata, since a client checks that it names the very URL that it called.
    let metadata = |route: &mut Router, path: &str| {
        route
            .get(
                &format!("/.well-known/oauth-protected-resource{path}"),
                protected_resource::show::<U, I>,
            )
            .middleware(Throttle::per_minute(60).bucket("halogen.mcp-metadata"));
    };
    match tenancy.domain.as_deref() {
        Some(domain) => {
            let path = format!("{}/mcp", panel.url_prefix());
            route.domain(domain).group(|route| {
                metadata(route, &path);
                post_alone(route, &path, protected_resource::store::<U, I>, middleware);
            });
        }
        None => {
            let path = format!("{}{}/mcp", panel.url_prefix(), tenancy.route_path());
            metadata(route, &path);
            post_alone(route, &path, protected_resource::store::<U, I>, middleware);
        }
    }
}

// The router looks for each method apart, so without the `405` the pages' `/{resource}` would take a `GET`, whose guest
// answer is the login page.
fn post_alone<H, T>(route: &mut Router, path: &str, handler: H, middleware: MiddlewareGroup)
where
    H: Handler<T>,
    T: 'static,
{
    route.post(path, handler).middleware(middleware);
    let others = [Method::GET, Method::PUT, Method::PATCH, Method::DELETE];
    route.on(&others, path, refuse_other_methods);
}

async fn refuse_other_methods() -> laravel::Error {
    not_allowed("POST")
}

fn mcp_routes<U: PanelUser, I: PanelId>(route: &mut Router, path: &str, middleware: MiddlewareGroup) {
    route
        .get(
            &format!("/.well-known/oauth-protected-resource{path}/mcp"),
            protected_resource::show::<U, I>,
        )
        .middleware(Throttle::per_minute(60).bucket("halogen.mcp-metadata"));
    post_alone(
        route,
        &format!("{path}/mcp"),
        protected_resource::store::<U, I>,
        middleware,
    );
}

// The authorization server, which issues the tokens of the MCP server and of the HTTP API.
fn oauth_routes<U: PanelUser, I: PanelId>(route: &mut Router, path: &str, ai: AiRoutes) {
    route
        .get(
            &format!("/.well-known/oauth-authorization-server{path}"),
            authorization_server::show::<U, I>,
        )
        .middleware(Throttle::per_minute(60).bucket("halogen.oauth-metadata"));
    let endpoint = |bucket: &'static str, per_minute: u32| {
        MiddlewareGroup::new()
            .with(Throttle::per_minute(per_minute).bucket(bucket))
            .with(LimitBody::bytes(64 * 1024))
            .with(ReportMaintenance)
    };
    post_alone(
        route,
        &format!("{path}/oauth/token"),
        oauth_tokens::store::<U, I>,
        endpoint("halogen.oauth-token", 60),
    );
    post_alone(
        route,
        &format!("{path}/oauth/revoke"),
        oauth_tokens::destroy::<U, I>,
        endpoint("halogen.oauth-revoke", 60),
    );
    if ai.has_registration {
        post_alone(
            route,
            &format!("{path}/oauth/register"),
            oauth_clients::store::<U, I>,
            endpoint("halogen.oauth-register", 10),
        );
    }
}

struct TenantRoutes {
    path: String,
    domain: Option<String>,
    middleware: MiddlewareGroup,
    registration: Option<TypeId>,
    billing: Option<String>,
}

struct Subscription<U, I: PanelId> {
    panel: Panel<U, I>,
    requires: bool,
    exempt: Vec<TypeId>,
}

impl<U: PanelUser, I: PanelId> Subscription<U, I> {
    fn panel(&self) -> Option<RequireTenantSubscription<U, I>> {
        self.requires
            .then(|| RequireTenantSubscription::route(self.panel.clone()))
    }

    fn page(&self, page: &dyn AnyPage<U>) -> Option<RequireTenantSubscription<U, I>> {
        let required =
            !self.exempt.contains(&page.page_type()) && page.requires_tenant_subscription().unwrap_or(self.requires);
        required.then(|| RequireTenantSubscription::route(self.panel.clone()))
    }

    fn resources(&self) -> RequireTenantSubscription<U, I> {
        RequireTenantSubscription::resources(self.panel.clone())
    }
}

fn guarded<U: PanelUser, I: PanelId>(
    route: &mut Router,
    gate: Option<RequireTenantSubscription<U, I>>,
    register: impl FnOnce(&mut Router),
) {
    match gate {
        Some(gate) => route.middleware(gate).group(register),
        None => register(route),
    }
}

fn multi_factor_challenge_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    let path = multi_factor_challenge::PATH;
    route.get(path, multi_factor_challenge::show::<U, I>);
    route.post(path, multi_factor_challenge::store::<U, I>);
    route.post(&format!("{path}/codes"), multi_factor_challenge::codes::store::<U, I>);
}

#[derive(Clone, Copy)]
struct MultiFactorRoutes {
    app: bool,
    email: bool,
    #[cfg(feature = "passkeys")]
    passkeys: bool,
    hosted: bool,
}

// A provider's own actions require the confirmation themselves, once `authorize` lets the user run them.
struct FactorChanges {
    confirmed: MiddlewareGroup,
    required_set_up: MiddlewareGroup,
}

impl MultiFactorRoutes {
    fn routes<U: PanelUser, I: PanelId>(self, route: &mut Router, changes: &FactorChanges) {
        route.get(SET_UP_PATH, multi_factor_set_up::show::<U, I>);
        let base = "/multi-factor-authentication";
        route.middleware(changes.confirmed.clone()).group(|route| {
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
        });
        if self.hosted {
            route.middleware(changes.required_set_up.clone()).group(|route| {
                route
                    .post(
                        &format!("{base}/{{provider}}/actions/{{action}}"),
                        multi_factor_provider_actions::store::<U, I>,
                    )
                    .middleware(HandlePrecognitiveRequests);
                route
                    .post(
                        &format!("{base}/{{provider}}/actions/{{action}}/form-state"),
                        modal_forms::multi_factor_provider_actions::store::<U, I>,
                    )
                    .middleware(precognition::throttle())
                    .without_middleware::<WriteSession>();
                route
                    .get(
                        &format!("{base}/{{provider}}/actions/{{action}}/fields/{{field}}/options"),
                        modal_forms::multi_factor_provider_actions::index::<U, I>,
                    )
                    .without_middleware::<WriteSession>();
            });
        }
    }
}

// A cluster's resource carries its whole slug, as `website%2Fredirects`, in one segment: a handler under each cluster's
// prefix too would have no single URL to sign.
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
    route
        .get(
            "/{resource}/actions/downloads/{token}",
            resource_action_runs::downloads::show::<U, I>,
        )
        .middleware(ValidateSignature);
    route
        .get(
            "/{resource}/bulk-actions/downloads/{token}",
            bulk_action_runs::downloads::show::<U, I>,
        )
        .middleware(ValidateSignature);
}

// Under their record, since a fixed segment beside `/{key}` would take the place of the record whose key it is.
fn readable_resource_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get("/{resource}", resources::index::<U, I>);
    view_routes::<U, I>(route);
}

fn view_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get("/{resource}/{key}", resources::show::<U, I>);
    route.without_middleware::<WriteSession>().group(|route| {
        route.get("/{resource}/{key}/expansion", resources::expansion::<U, I>);
        route.get("/{resource}/{key}/record-view", resources::record_view::<U, I>);
        route.get("/{resource}/{key}/peek", resources::peek::<U, I>);
    });
}

// The router takes one set of parameter names for each shape of path, so a nested resource's paths that have a record
// page's shape take its route.
fn resource_routes<U: PanelUser, I: PanelId>(route: &mut Router, has_saved_views: bool, import_uploads: LimitUploads) {
    collection_routes::<U, I>(route, has_saved_views, import_uploads);
    route
        .post("/{resource}", resources::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route
        .get("/{resource}/fields/{field}/options", field_options::index::<U, I>)
        .without_middleware::<WriteSession>();
    record_routes::<U, I>(route, import_uploads);
    record_page_routes::<U, I>(route);
    route
        .post("/{resource}/{key}/{page}", resources::store_nested::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.prefix(&format!("/{{{PARENT}}}/{{{PARENT_KEY}}}")).group(|route| {
        collection_routes::<U, I>(route, has_saved_views, import_uploads);
        view_routes::<U, I>(route);
        record_routes::<U, I>(route, import_uploads);
        record_page_routes::<U, I>(route);
    });
}

fn collection_routes<U: PanelUser, I: PanelId>(
    route: &mut Router,
    has_saved_views: bool,
    import_uploads: LimitUploads,
) {
    route.get("/{resource}/create", resources::create::<U, I>);
    route.post("/{resource}/exports", exports::store::<U, I>);
    route.get("/{resource}/exports/{file}", exports::files::show::<U, I>);
    route
        .post("/{resource}/imports", imports::store::<U, I>)
        .middleware(import_uploads)
        .middleware(imports::AuthorizeImport::<U, I>::new());
    route.get("/{resource}/imports/example", imports::example::show::<U, I>);
    if has_saved_views {
        route.post("/{resource}/saved-views", saved_views::store::<U, I>);
        route.patch("/{resource}/saved-views/{id}", saved_views::update::<U, I>);
        route.delete("/{resource}/saved-views/{id}", saved_views::destroy::<U, I>);
    }
    route.get("/{resource}/imports/{import}/failures", imports::failures::show::<U, I>);
    route.post("/{resource}/imports/retry/{import}", imports::retry::<U, I>);
    route
        .post("/{resource}/bulk-actions/{action}", bulk_action_runs::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.post("/{resource}/reorderings", reorderings::store::<U, I>);
    route.post("/{resource}/undo/{id}", undo::store::<U, I>);
    route
        .post("/{resource}/actions/{action}", resource_action_runs::store::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.post("/{resource}/form-actions/{action}", form_action_runs::store::<U, I>);
    option_form_saves::<U, I, hosts::ResourceForm>(route, "/{resource}");
    option_form_saves::<U, I, hosts::ResourceAction>(route, "/{resource}/actions/{action}");
    option_form_saves::<U, I, hosts::BulkAction>(route, "/{resource}/bulk-actions/{action}");
    // What the page's parts ask for, and what they write beside the session.
    route.without_middleware::<WriteSession>().group(|route| {
        route.delete("/{resource}/undo/{id}", undo::destroy::<U, I>);
        route
            .post("/{resource}/form-state", form_states::store::<U, I>)
            .middleware(precognition::throttle());
        route
            .post(
                "/{resource}/actions/{action}/form-state",
                modal_forms::resource_actions::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/actions/{action}/fields/{field}/options",
            modal_forms::resource_actions::index::<U, I>,
        );
        route
            .post(
                "/{resource}/bulk-actions/{action}/form-state",
                modal_forms::bulk_actions::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/bulk-actions/{action}/fields/{field}/options",
            modal_forms::bulk_actions::index::<U, I>,
        );
        route
            .post(
                "/{resource}/exports/form-state",
                transfer_options::store::<U, I, Exports>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/exports/fields/{field}/options",
            transfer_options::index::<U, I, Exports>,
        );
        route
            .post(
                "/{resource}/imports/form-state",
                transfer_options::store::<U, I, Imports>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/imports/fields/{field}/options",
            transfer_options::index::<U, I, Imports>,
        );
        option_form_reads::<U, I, hosts::ResourceForm>(route, "/{resource}");
        option_form_reads::<U, I, hosts::ResourceAction>(route, "/{resource}/actions/{action}");
        option_form_reads::<U, I, hosts::BulkAction>(route, "/{resource}/bulk-actions/{action}");
        route.get("/{resource}/fields/{field}/table", select_tables::show::<U, I>);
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
        route.get(
            "/{resource}/filters/{filter}/fields/{field}/options",
            filter_options::fields::index::<U, I>,
        );
        route.get("/{resource}/columns/{column}/options", column_updates::options::<U, I>);
    });
}

fn record_routes<U: PanelUser, I: PanelId>(route: &mut Router, import_uploads: LimitUploads) {
    route.get("/{resource}/{key}/edit", resources::edit::<U, I>);
    route
        .patch("/{resource}/{key}", resources::update::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    route.patch("/{resource}/{key}/columns/{column}", column_updates::update::<U, I>);
    route.post(
        "/{resource}/{key}/activity/{entry}/restore",
        activity_restores::store::<U, I>,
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
    route
        .post(
            "/{resource}/{key}/relations/{relation}/actions/{action}",
            relation_managers::links::store::<U, I>,
        )
        .middleware(HandlePrecognitiveRequests);
    route.post(
        "/{resource}/{key}/relations/{relation}/exports",
        exports::store_related::<U, I>,
    );
    route.get(
        "/{resource}/{key}/relations/{relation}/exports/{file}",
        exports::files::show_related::<U, I>,
    );
    route
        .post(
            "/{resource}/{key}/relations/{relation}/imports",
            imports::store_related::<U, I>,
        )
        .middleware(import_uploads)
        .middleware(imports::AuthorizeImport::<U, I>::new());
    route.get(
        "/{resource}/{key}/relations/{relation}/imports/example",
        imports::example::show_related::<U, I>,
    );
    route.get(
        "/{resource}/{key}/relations/{relation}/imports/{import}/failures",
        imports::failures::show_related::<U, I>,
    );
    route.post(
        "/{resource}/{key}/relations/{relation}/imports/retry/{import}",
        imports::retry_related::<U, I>,
    );
    option_form_saves::<U, I, hosts::RecordAction>(route, "/{resource}/{key}/actions/{action}");
    option_form_saves::<U, I, hosts::ManagerForm>(route, "/{resource}/{key}/relations/{relation}");
    option_form_saves::<U, I, hosts::ManagerRecordAction>(
        route,
        "/{resource}/{key}/relations/{relation}/{related}/actions/{action}",
    );
    option_form_saves::<U, I, hosts::ManagerBulkAction>(
        route,
        "/{resource}/{key}/relations/{relation}/bulk-actions/{action}",
    );
    access_tokens::record_routes::<U, I>(route);
    ai_clients::record_routes::<U, I>(route);
    // What the page's parts ask for, and what they write beside the session.
    route.without_middleware::<WriteSession>().group(|route| {
        option_form_reads::<U, I, hosts::RecordAction>(route, "/{resource}/{key}/actions/{action}");
        option_form_reads::<U, I, hosts::ManagerForm>(route, "/{resource}/{key}/relations/{relation}");
        option_form_reads::<U, I, hosts::ManagerRecordAction>(
            route,
            "/{resource}/{key}/relations/{relation}/{related}/actions/{action}",
        );
        option_form_reads::<U, I, hosts::ManagerBulkAction>(
            route,
            "/{resource}/{key}/relations/{relation}/bulk-actions/{action}",
        );
        route.get("/{resource}/{key}/action-modal", action_runs::modal::<U, I>);
        route
            .post(
                "/{resource}/{key}/actions/{action}/form-state",
                modal_forms::record_actions::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/{key}/actions/{action}/fields/{field}/options",
            modal_forms::record_actions::index::<U, I>,
        );
        route.get(
            "/{resource}/{key}/fields/{field}/collaboration",
            collaboration::sync::show::<U, I>,
        );
        route.post(
            "/{resource}/{key}/fields/{field}/collaboration",
            collaboration::sync::update::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/{related}",
            relation_managers::edit::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/{related}/action-modal",
            relation_managers::modal::<U, I>,
        );
        route
            .post(
                "/{resource}/{key}/relations/{relation}/exports/form-state",
                transfer_options::store_related::<U, I, Exports>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/{key}/relations/{relation}/exports/fields/{field}/options",
            transfer_options::index_related::<U, I, Exports>,
        );
        route
            .post(
                "/{resource}/{key}/relations/{relation}/imports/form-state",
                transfer_options::store_related::<U, I, Imports>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/{key}/relations/{relation}/imports/fields/{field}/options",
            transfer_options::index_related::<U, I, Imports>,
        );
        route
            .post(
                "/{resource}/{key}/relations/{relation}/form-state",
                relation_managers::form_states::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route
            .post(
                "/{resource}/{key}/relations/{relation}/{related}/actions/{action}/form-state",
                modal_forms::relation_manager_actions::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/{key}/relations/{relation}/{related}/actions/{action}/fields/{field}/options",
            modal_forms::relation_manager_actions::index::<U, I>,
        );
        route
            .post(
                "/{resource}/{key}/relations/{relation}/bulk-actions/{action}/form-state",
                modal_forms::relation_manager_bulk_actions::store::<U, I>,
            )
            .middleware(precognition::throttle());
        route.get(
            "/{resource}/{key}/relations/{relation}/bulk-actions/{action}/fields/{field}/options",
            modal_forms::relation_manager_bulk_actions::index::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/actions/{action}/fields/{field}/options",
            relation_managers::links::index::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/filters/{filter}/options",
            filter_options::relation_managers::index::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/filters/{filter}/fields/{field}/options",
            filter_options::relation_managers::fields::index::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/fields/{field}/options",
            relation_managers::field_options::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/actions/{action}/fields/{field}/table",
            select_tables::relation_manager_actions::show::<U, I>,
        );
        route.get(
            "/{resource}/{key}/relations/{relation}/fields/{field}/table",
            select_tables::relation_managers::show::<U, I>,
        );
        route.get(
            "/{resource}/{key}/activity/{entry}/restore",
            activity_restores::show::<U, I>,
        );
        route.get("/{resource}/{key}/discussion", discussions::index::<U, I>);
        route.post("/{resource}/{key}/discussion", discussions::store::<U, I>);
        route.get("/{resource}/{key}/discussion/mentions", discussions::mentions::<U, I>);
        route.patch("/{resource}/{key}/discussion/{message}", discussions::update::<U, I>);
        route.delete("/{resource}/{key}/discussion/{message}", discussions::destroy::<U, I>);
        route.post(
            "/{resource}/{key}/discussion/{message}/answer",
            discussions::answer::<U, I>,
        );
        route.post("/{resource}/{key}/discussion/{message}/mute", discussions::mute::<U, I>);
        route.delete(
            "/{resource}/{key}/discussion/{message}/mute",
            discussions::unmute::<U, I>,
        );
    });
}

fn option_form_reads<U: PanelUser, I: PanelId, H: Host>(route: &mut Router, form: &str) {
    route.get(
        &format!("{form}/fields/{{field}}/option-form"),
        option_forms::create::<U, I, H>,
    );
    route.get(
        &format!("{form}/fields/{{field}}/option-form/{{option}}"),
        option_forms::edit::<U, I, H>,
    );
}

fn option_form_saves<U: PanelUser, I: PanelId, H: Host>(route: &mut Router, form: &str) {
    route.post(
        &format!("{form}/fields/{{field}}/option-form"),
        option_forms::store::<U, I, H>,
    );
    route.patch(
        &format!("{form}/fields/{{field}}/option-form/{{option}}"),
        option_forms::update::<U, I, H>,
    );
}

fn record_page_routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get("/{resource}/{key}/{page}", relation_pages::show::<U, I>);
    route
        .patch("/{resource}/{key}/{page}", relation_pages::update::<U, I>)
        .middleware(HandlePrecognitiveRequests);
    // A fixed `fields` beats a nested record's key, so a record page's options sit beside its routes.
    route
        .get(
            "/{resource}/{key}/{page}/fields/{field}/options",
            relation_pages::options::<U, I>,
        )
        .without_middleware::<WriteSession>();
}

#[cfg(test)]
mod tests;
