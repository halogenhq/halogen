use std::future::{pending, poll_fn};
use std::ops::ControlFlow;
use std::pin::pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::Poll;

use laravel::config::app::Environment;
use laravel::http::header::SET_COOKIE;
use laravel::http::{HeaderValue, Method, Middleware, Next};
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::run_guard::BeforeGuard;
use super::{BlockSession, is_held, request_user, tab_answers, unauthenticated};
use crate::PanelUser;
use crate::accounts::{guard, idle, impersonation};
use crate::macro_support::boxed;
use crate::panel::AnyPanel;

// The renderer sends it with a write and with a visit that the user starts on the page, such as a filter's. The browser
// copies a write's headers to the page that its redirect leads to, which shows the write's toast and so takes it out of
// the session.
const SAVE_SESSION: &str = "x-halogen-save-session";

// What a page shows once: Inertia's flash data, errors and history flags, and the errors that a validation flashed.
const FLASHED: [&str; 2] = ["inertia", "errors"];

// A route that only reads the session leaves it out, with `without_middleware`. On any other route, a reload that the
// page sends by itself, as a poll and a deferred prop's request are, and a Precognition request, which stops before the
// handler writes, read too.
pub(crate) struct WriteSession(pub(crate) Option<BlockSession>);

#[derive(Clone)]
struct Writes;

impl Middleware for WriteSession {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            if is_reload(&request) || request.is_attempting_precognition() {
                return Ok(next.run(request).await);
            }
            request.extensions_mut().insert(Writes);
            match &self.0 {
                Some(lock) => boxed(|| lock.handle(request, next)).await,
                None => Ok(next.run(request).await),
            }
        })
    }
}

fn is_reload(request: &Request) -> bool {
    *request.method() == Method::GET
        && request.header("x-inertia").is_some()
        && request.header("x-inertia-partial-component").is_some()
        && request.header(SAVE_SESSION).is_none()
}

// `StartSession` writes the whole session back after each request, which would undo what a write saved meanwhile and
// keep an idle tab's session alive. So a request that only reads takes the session from it once it has loaded, and
// drops it there, as the server drops the request of a browser that left.
pub(crate) struct ReadSession;

#[derive(Clone)]
struct ReadOnly;

// The guard changed the session of a request that only reads, so it is saved after all.
#[derive(Clone)]
struct Saved;

/// Whether the panel's request only reads its session, so that what it would write there is lost: a
/// reload that the page sends by itself, such as a poll or a deferred prop's, a Precognition request,
/// a read that answers JSON, an upload or a broadcast channel's authorization. A visit that the user
/// starts, such as a filter's, writes it. A panel's own middleware that writes the session asks first:
///
/// ```
/// # use laravel::prelude::*;
/// # fn note(request: &Request) -> laravel::Result<()> {
/// if !halogen::is_session_read_only(request) {
///     request.session()?.put("last_page", request.full_url());
/// }
/// # Ok(()) }
/// ```
#[must_use]
pub fn is_session_read_only(request: &Request) -> bool {
    is_sent_by_page(request) && request.extension::<Saved>().is_none()
}

// Whether the page sent the request by itself, whose user may have a form open.
pub(super) fn is_sent_by_page(request: &Request) -> bool {
    request.extension::<ReadOnly>().is_some()
}

impl Middleware for ReadSession {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            if request.extension::<Writes>().is_some() {
                return Ok(next.run(request).await);
            }
            request.extensions_mut().insert(ReadOnly);
            // A browser without a session gets one, which no other request holds yet.
            if request.cookie(&laravel::config().session.cookie).is_none() {
                return Ok(next.run(request).await);
            }
            match load(request, next).await {
                ControlFlow::Break(response) => Ok(response),
                ControlFlow::Continue((request, _)) if idle::has_ended(&request) => Ok(unauthenticated(&request)),
                ControlFlow::Continue((request, next)) => {
                    let mut response = boxed(|| read(request, next)).await?;
                    forget_csrf_cookie(&mut response);
                    Ok(response)
                }
            }
        })
    }
}

async fn read(request: Request, next: Next) -> laravel::Result<Response> {
    let session = request.session()?.clone();
    for key in FLASHED {
        session.forget(key);
    }
    let before = contents(&session);
    let route = format!("{} {}", request.method(), request.uri().path());
    let response = next.run(request).await;
    let written = changes(&before, &contents(&session));
    if !written.is_empty() {
        let error = laravel::Error::msg(format!(
            "`{route}` only reads the session, so what it wrote there is lost: {}. Write it in a visit or a write, or \
             ask `halogen::is_session_read_only` first",
            written.join(", ")
        ));
        let config = laravel::config();
        if config.app.debug || config.app.env == Environment::Testing {
            return Err(error);
        }
        laravel::report(error);
    }
    Ok(response)
}

type Rest = (Request, Next);

#[derive(Clone, Default)]
struct Loaded(Arc<Mutex<Option<Rest>>>);

impl Loaded {
    fn put(&self, rest: Rest) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(rest);
    }

    fn take(&self) -> Option<Rest> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

// Breaks with the response of a request that `SessionLoaded` didn't hand over, or whose session failed to load.
async fn load(mut request: Request, next: Next) -> ControlFlow<Response, Rest> {
    let loaded = Loaded::default();
    request.extensions_mut().insert(loaded.clone());
    let mut start = pin!(next.run(request));
    poll_fn(|context| match start.as_mut().poll(context) {
        Poll::Ready(response) => Poll::Ready(ControlFlow::Break(response)),
        Poll::Pending => loaded
            .take()
            .map_or(Poll::Pending, |rest| Poll::Ready(ControlFlow::Continue(rest))),
    })
    .await
}

// Right after `StartSession` and `PreventStaleDatabaseReads`, since it reads the user.
pub(crate) struct SessionLoaded<U>(pub(crate) Arc<AnyPanel<U>>);

impl<U: PanelUser> Middleware for SessionLoaded<U> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let mut request = request;
            let session = request.session()?.clone();
            let before = match request.extensions_mut().remove::<BeforeGuard>() {
                Some(BeforeGuard(contents)) => {
                    if let Some(user) = request_user::<U>(&request).await? {
                        guard::enter(&self.0, &session, &user, is_session_read_only(&request))?;
                    }
                    contents
                }
                None => contents(&session),
            };
            if !is_held(&request) {
                if impersonation::is_impersonating(&self.0, &session) {
                    request = boxed(|| impersonation::end_refused(&self.0, request)).await?;
                }
                request = boxed(|| idle::check(&self.0, request)).await?;
            }
            let has_ended = idle::has_ended(&request);
            if is_session_read_only(&request) {
                let loaded = request.extensions_mut().remove::<Loaded>();
                if has_ended {
                    let Some(loaded) = loaded else {
                        return Ok(unauthenticated(&request));
                    };
                    loaded.put((request, next));
                    return pending().await;
                }
                request_user::<U>(&request).await?;
                // The guard logged a remembered user in again, or out since their password changed
                // or their impersonator may no longer act as them, or the host's wrote the session, which is saved.
                if contents(&session) != before {
                    request.extensions_mut().insert(Saved);
                    return Ok(next.run(request).await);
                }
                let Some(loaded) = loaded else {
                    return boxed(|| read(request, next)).await;
                };
                loaded.put((request, next));
                return pending().await;
            }
            if !request.prefetch() {
                let acting = idle::acting(&request);
                let tab = tab_answers::take(&request, &session);
                let response = next.run(request).await;
                tab_answers::leave(tab, &session, &response);
                idle::start::<U>(&session, acting);
                if has_ended {
                    // The next to log in here may be someone else.
                    session.forget("url.intended");
                }
                return Ok(response);
            }
            if has_ended {
                return Ok(unauthenticated(&request));
            }
            // A prefetched page may never show, so what it would flash waits for the next visit.
            let flashed = FLASHED.map(|key| (key, session.pull::<Value>(key)));
            let response = next.run(request).await;
            for (key, value) in flashed {
                if let Some(value) = value {
                    session.put(key, value);
                }
            }
            session.reflash();
            Ok(response)
        })
    }
}

// A new version of the assets flashes the session's flash data again, which changes `_flash` alone. The other key is the
// mark of a panel's own `PreventStaleDatabaseReads`, which a request that only reads doesn't leave.
pub(super) fn contents(session: &Session) -> Map<String, Value> {
    let mut contents = session.all();
    contents.remove("_flash");
    contents.remove("_database_modified_at");
    contents
}

fn changes(before: &Map<String, Value>, after: &Map<String, Value>) -> Vec<String> {
    let added = after.keys().filter(|key| !before.contains_key(*key));
    before
        .keys()
        .chain(added)
        .filter(|key| before.get(*key) != after.get(*key))
        .map(|key| format!("`{key}`"))
        .collect()
}

// A read that lands after a login would put back the token of the session before it.
fn forget_csrf_cookie(response: &mut Response) {
    let headers = response.headers_mut();
    let cookies: Vec<HeaderValue> = headers
        .get_all(SET_COOKIE)
        .iter()
        .filter(|cookie| !cookie.as_bytes().starts_with(b"XSRF-TOKEN="))
        .cloned()
        .collect();
    headers.remove(SET_COOKIE);
    for cookie in cookies {
        headers.append(SET_COOKIE, cookie);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn map(value: Value) -> Map<String, Value> {
        serde_json::from_value(value).expect("an object")
    }

    #[test]
    fn the_keys_that_a_request_added_changed_or_removed_are_its_changes() {
        let before = map(json!({ "_token": "a", "kept": [1], "gone": true }));
        assert!(changes(&before, &before).is_empty());
        let after = map(json!({ "_token": "b", "kept": [1], "seen": 2 }));
        assert_eq!(changes(&before, &after), ["`_token`", "`gone`", "`seen`"]);
    }
}
