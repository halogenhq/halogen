use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::cookie::Cookie;
use laravel::http::header::{REFRESH, RETRY_AFTER};
use laravel::http::{HeaderValue, Method, Middleware, Next, StatusCode};
use laravel::inertia::{self, Props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::http::PanelUser;
use crate::schema::PageComponent;
use crate::schema::props::PageError;
use crate::{Admin, Panel, PanelId};

/// The cache key of the marker that `halogen:down` writes and `halogen:up` removes.
pub(crate) const KEY: &str = "halogen.maintenance";

/// The cookie that lets a browser that opened the bypass link through, as Laravel's
/// `laravel_maintenance` does.
pub(crate) const COOKIE: &str = "halogen_maintenance";

/// How long the bypass cookie lets a browser through, as Laravel's.
const BYPASS_HOURS: i64 = 12;

/// The application's maintenance mode, which `halogen:down` turns on for every panel: what it was told,
/// with the bypass secret hashed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Maintenance {
    /// The SHA-256 of the bypass secret, in hexadecimal.
    pub(crate) secret: Option<String>,
    /// The seconds of the `Retry-After` header.
    pub(crate) retry: Option<u64>,
    /// The seconds after which a browser reloads the page, the `Refresh` header.
    pub(crate) refresh: Option<u64>,
}

impl Maintenance {
    pub(crate) fn new(secret: Option<&str>, retry: Option<u64>, refresh: Option<u64>) -> Self {
        Self {
            secret: secret.map(hash),
            retry,
            refresh,
        }
    }

    /// The maintenance mode in effect, if `halogen:down` turned it on.
    pub(crate) async fn current() -> laravel::Result<Option<Self>> {
        cache::get(KEY).await
    }

    /// Whether `secret` is the bypass secret.
    fn is_secret(&self, secret: &str) -> bool {
        self.secret
            .as_deref()
            .is_some_and(|hashed| bool::from(hashed.as_bytes().ct_eq(hash(secret).as_bytes())))
    }

    /// The bypass cookie's value, which expires with the cookie and holds the secret's hash, so that a
    /// later `halogen:down` with another secret stops it. `EncryptCookies` encrypts and signs it.
    fn bypass(&self) -> Option<String> {
        let bypass = Bypass {
            expires_at: laravel::now().timestamp().as_second() + BYPASS_HOURS * 3600,
            secret: self.secret.clone()?,
        };
        serde_json::to_string(&bypass).ok()
    }

    /// Whether the cookie's `value` lets its browser through: it hasn't expired and it carries the
    /// current secret.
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

    /// Adds the `Retry-After` and `Refresh` headers that `halogen:down` was given.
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

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}

/// Holds the panel's requests while `halogen:down` holds the application in maintenance, as Laravel's
/// `PreventRequestsDuringMaintenance` does, before the session and anything that reads the user, so
/// that a migration of the users' table can't fail a request before it gets its `503`.
/// `GET {panel}/{secret}` sets a cookie that lets its browser through for 12 hours, then leads to the
/// panel's home, and a browser with the cookie goes on as usual. Any other request goes on held:
/// [`RenderMaintenance`] answers it inside Inertia's middleware, and until then the locale and the
/// shared props read no user (see [`request_user`]).
pub(crate) struct PreventRequestsDuringMaintenance<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for PreventRequestsDuringMaintenance<U, P> {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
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
    }
}

/// The maintenance that holds a request, which [`PreventRequestsDuringMaintenance`] adds to it.
#[derive(Clone)]
struct Held(Maintenance);

/// Whether maintenance holds `request`, which then gets its `503` whatever it asks.
pub(crate) fn is_held(request: &Request) -> bool {
    request.extension::<Held>().is_some()
}

/// The user of `request`, or none while maintenance holds it: its `503` shows no user, so that it
/// answers while a migration changes the users' table.
pub(crate) async fn request_user<U: Authenticatable>(request: &Request) -> laravel::Result<Option<U>> {
    match is_held(request) {
        true => Ok(None),
        false => request.user::<U>().await,
    }
}

/// Answers a request that maintenance holds with `503 Service Unavailable`: a visit gets the error
/// page, as an Inertia response for an Inertia visit, and a request that expects JSON gets JSON in the
/// request's locale, each with the `Retry-After` and `Refresh` that `halogen:down` was given. It runs
/// inside Inertia's middleware, which draws the page, and before the CSRF check, so that a save gets
/// the page rather than a `419`.
pub(crate) struct RenderMaintenance<U, P: PanelId = Admin>(pub Panel<U, P>);

impl<U: PanelUser, P: PanelId> Middleware for RenderMaintenance<U, P> {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let Some(Held(maintenance)) = request.extension::<Held>().cloned() else {
            return Ok(next.run(request).await);
        };
        let response = match request.header("x-inertia").is_some() || !request.expects_json() {
            true => inertia::render(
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
            .into_response(),
            false => (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(serde_json::json!({ "message": self.0.trans("errors.service_unavailable", &[]) })),
            )
                .into_response(),
        };
        Ok(maintenance.headers(response))
    }
}

/// Answers a request outside the panel's session with a bare `503 Service Unavailable` and the
/// `Retry-After` while the application is in maintenance: the readiness route's probe, so that a
/// release waits for `halogen:up` before it takes traffic, an MCP client's call and its OAuth
/// requests. None has a session, so no bypass cookie lets it through.
pub(crate) struct ReportMaintenance;

impl Middleware for ReportMaintenance {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        match Maintenance::current().await? {
            Some(maintenance) => Ok(maintenance.headers(StatusCode::SERVICE_UNAVAILABLE.into_response())),
            None => Ok(next.run(request).await),
        }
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
