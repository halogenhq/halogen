use laravel::auth::{Auth, Authenticatable};
use laravel::axum::extract::FromRequestParts;
use laravel::axum::http;
use laravel::cache;
use laravel::cookie::Cookie;
use laravel::http::header::{REFRESH, RETRY_AFTER};
use laravel::http::{HeaderValue, Method, Middleware, Next, StatusCode};
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::hash::sha256_hex;
use crate::macro_support::boxed;
use crate::resource::BoxFuture;
use crate::schema::PageComponent;
use crate::schema::props::PageError;
use crate::{Admin, Panel, PanelId, PanelUser};

pub(crate) const KEY: &str = "halogen.maintenance";

pub(crate) const COOKIE: &str = "halogen_maintenance";

const BYPASS_HOURS: i64 = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Maintenance {
    pub(crate) secret: Option<String>,
    pub(crate) retry: Option<u64>,
    pub(crate) refresh: Option<u64>,
}

impl Maintenance {
    pub(crate) fn new(secret: Option<&str>, retry: Option<u64>, refresh: Option<u64>) -> Self {
        Self {
            secret: secret.map(sha256_hex),
            retry,
            refresh,
        }
    }

    pub(crate) async fn current() -> laravel::Result<Option<Self>> {
        cache::get(KEY).await
    }

    fn is_secret(&self, secret: &str) -> bool {
        self.secret
            .as_deref()
            .is_some_and(|hashed| bool::from(hashed.as_bytes().ct_eq(sha256_hex(secret).as_bytes())))
    }

    // Holds the secret's hash, so that a later `halogen:down` with another secret stops it.
    fn bypass(&self) -> Option<String> {
        let bypass = Bypass {
            expires_at: laravel::now().timestamp().as_second() + BYPASS_HOURS * 3600,
            secret: self.secret.clone()?,
        };
        serde_json::to_string(&bypass).ok()
    }

    fn is_bypassed(&self, value: Option<&str>) -> bool {
        let (Some(secret), Some(bypass)) = (
            self.secret.as_deref(),
            value.and_then(|value| serde_json::from_str::<Bypass>(value).ok()),
        ) else {
            return false;
        };
        bypass.expires_at > laravel::now().timestamp().as_second()
            && bool::from(bypass.secret.as_bytes().ct_eq(secret.as_bytes()))
    }

    fn headers(&self, mut response: Response) -> Response {
        for (name, seconds) in [(RETRY_AFTER, self.retry), (REFRESH, self.refresh)] {
            if let Some(seconds) = seconds {
                response.headers_mut().insert(name, HeaderValue::from(seconds));
            }
        }
        response
    }
}

#[derive(Serialize, Deserialize)]
struct Bypass {
    expires_at: i64,
    secret: String,
}

// Before the session and anything that reads the user, so that a migration of the users' table can't fail a request
// before it gets its `503`.
pub(crate) struct PreventRequestsDuringMaintenance<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PreventRequestsDuringMaintenance<U, P> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            let Some(maintenance) = Maintenance::current().await? else {
                return Ok(next.run(request).await);
            };
            let secret = request
                .uri()
                .path()
                .strip_prefix(self.0.path.trim_end_matches('/'))
                .and_then(|rest| rest.strip_prefix('/'));
            if *request.method() == Method::GET
                && let Some(secret) = secret
                && maintenance.is_secret(secret)
                && let Some(bypass) = maintenance.bypass()
            {
                let cookie = Cookie::new(COOKIE, bypass).max_age(BYPASS_HOURS.hours());
                return Ok(Redirect::to(self.0.root_url("")).with_cookie(cookie).into_response());
            }
            if !maintenance.is_bypassed(request.cookie(COOKIE).as_deref()) {
                request.extensions_mut().insert(Held(maintenance));
            }
            Ok(next.run(request).await)
        })
    }
}

#[derive(Clone)]
struct Held(Maintenance);

pub(crate) fn is_held(request: &Request) -> bool {
    request.extension::<Held>().is_some()
}

// A held request's `503` shows no user, so that it answers while a migration changes the users' table.
pub(crate) fn request_user<U: Authenticatable>(request: &Request) -> BoxFuture<'_, Option<U>> {
    boxed(move || async move {
        if is_held(request) {
            Ok(None)
        } else {
            request.user::<U>().await
        }
    })
}

// For a middleware, which has no extractor.
pub(crate) async fn request_auth<U: Authenticatable>(request: Request) -> laravel::Result<(Request, Auth<U>)> {
    let (mut parts, body) = request.into_http().into_parts();
    let auth = Auth::<U>::from_request_parts(&mut parts, &()).await?;
    let request = Request::from_http(http::Request::from_parts(parts, body));
    Ok((request, auth))
}

// A held request's page, which Inertia's middleware draws, in place of the route's and before the CSRF check, so that
// a save gets the page rather than a `419`.
pub(super) fn maintenance_page<U: PanelUser, P: PanelId>(panel: &Panel<U, P>, request: &Request) -> Option<Response> {
    let Held(maintenance) = request.extension::<Held>().cloned()?;
    let response = if request.header("x-inertia").is_some() || !request.expects_json() {
        inertia::render(
            PageComponent::Error,
            Props::new().with(
                "error",
                PageError {
                    status: 503,
                    message: String::new(),
                },
            ),
        )
        .with_status(503)
        .without_ssr()
        .into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "message": panel.trans("errors.service_unavailable", &[]) })),
        )
            .into_response()
    };
    Some(maintenance.headers(response))
}

// For the routes without a session, which no bypass cookie lets through: the readiness probe, MCP calls and their OAuth
// requests.
pub(crate) struct ReportMaintenance;

impl Middleware for ReportMaintenance {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            match Maintenance::current().await? {
                Some(maintenance) => Ok(maintenance.headers(StatusCode::SERVICE_UNAVAILABLE.into_response())),
                None => Ok(next.run(request).await),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_secret_is_kept_hashed_and_checked_whole() {
        let maintenance = Maintenance::new(Some("deploy-4f1c"), Some(60), None);
        assert_ne!(maintenance.secret.as_deref(), Some("deploy-4f1c"));
        assert!(maintenance.is_secret("deploy-4f1c"));
        assert!(!maintenance.is_secret("deploy-4f1"));
        assert!(!maintenance.is_secret(""));
        assert!(!Maintenance::new(None, None, None).is_secret("deploy-4f1c"));
    }

    fn create() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = create)]
    async fn the_bypass_cookie_lets_a_browser_through_until_it_expires_or_the_secret_changes(app: Application) {
        app.freeze_time();
        let maintenance = Maintenance::new(Some("deploy-4f1c"), None, None);
        let cookie = maintenance.bypass();
        assert!(maintenance.is_bypassed(cookie.as_deref()));
        assert!(!maintenance.is_bypassed(None));
        assert!(!maintenance.is_bypassed(Some("{}")));
        assert!(
            !Maintenance::new(Some("deploy-9a2e"), None, None).is_bypassed(cookie.as_deref()),
            "a later `halogen:down` with another secret stops the cookie"
        );
        assert!(Maintenance::new(None, None, None).bypass().is_none());
        app.travel(13.hours());
        assert!(!maintenance.is_bypassed(cookie.as_deref()), "the cookie lasts 12 hours");
    }
}
