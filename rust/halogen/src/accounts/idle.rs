// How long the user logged in has done nothing. The session keeps the time for all of the application's panels, and each
// ends the login after its own limit.

use laravel::http::Request;
use laravel::session::Session;
use serde_json::Value;

use crate::PanelUser;
use crate::accounts::confirmation::{Confirmed, LOGGED_IN};
use crate::accounts::impersonation::{IMPERSONATOR, Impersonation};
use crate::accounts::marks;
use crate::events::{LoggedOutForInactivity, dispatch_security};
use crate::http::middleware::{is_session_read_only, request_auth};
use crate::panel::{self, AnyPanel, Panels};

pub(crate) const PATH: &str = "/idle";

pub(crate) const SHORTEST_SECONDS: u64 = 120;

const ACTIVE: &str = "halogen.active";

const ENDED: &str = "halogen.idle_logout";

// Where Laravel's session guard keeps its user.
const GUARD: &str = "_auth.web";

// One whom the application logs in for each request, as a test does, with whom the session held. They aren't in it, though
// another user may be, and are never idle.
#[derive(Clone)]
pub(crate) struct Acting {
    id: Value,
    held: Held,
}

// The user that the session logs in, with their password's fingerprint, and the one who acts as them.
type Held = [Option<Value>; 2];

fn held(session: &Session) -> Held {
    [session.get(GUARD), session.get(IMPERSONATOR)]
}

fn is_held<U: PanelUser>(session: &Session, user: &U) -> laravel::Result<bool> {
    let id = serde_json::to_value(user.auth_id())?;
    Ok(session.get::<Value>(GUARD).is_some_and(|held| held["id"] == id))
}

#[derive(Clone)]
struct HasEnded;

// Whether the request came too late for its login.
pub(crate) fn has_ended(request: &Request) -> bool {
    request.extension::<HasEnded>().is_some()
}

// Whether a panel that the login opens has a limit, which the user's work in this one counts for.
pub(crate) async fn is_counted<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<bool> {
    if panel.auth.idle_timeout.is_some() {
        return Ok(true);
    }
    let panels = laravel::resolve::<Panels>().await?.all::<U>();
    Ok(panels.iter().any(|panel| panel.auth.idle_timeout.is_some()))
}

// Counts the request, or ends the login that it came too late for.
pub(crate) async fn check<U: PanelUser>(panel: &AnyPanel<U>, request: Request) -> laravel::Result<Request> {
    if !is_counted(panel).await? {
        return Ok(request);
    }
    let (mut request, auth) = request_auth::<U>(request).await?;
    let Some(user) = auth.user().await? else {
        return Ok(request);
    };
    let session = request.session()?.clone();
    let id = at_the_keyboard(&session, &user)?;
    if !is_held(&session, &user)? {
        let held = held(&session);
        request.extensions_mut().insert(Acting { id, held });
        return Ok(request);
    }
    let active_at = active_at::<U>(&session, &id);
    let is_activity = !is_session_read_only(&request) && !request.prefetch();
    let limit = panel.auth.idle_timeout;
    let Some(limit) = limit.filter(|limit| active_at.is_none_or(|at| since(at) >= *limit)) else {
        if is_activity && active_at.is_some() {
            put_active::<U>(&session, id);
        }
        return Ok(request);
    };
    request.extensions_mut().insert(HasEnded);
    // The session stays as it was, for the visit that follows.
    if active_at.is_some() && !is_activity {
        return Ok(request);
    }
    auth.logout_current_device().await?;
    if active_at.is_some() {
        session.put(ENDED, limit);
        // A listener of the host's may ask for its panel, which the request hasn't entered yet.
        laravel::context::add_hidden(panel::CURRENT, panel.name());
        dispatch_security(LoggedOutForInactivity {
            panel: panel.path.to_string(),
            actor: id,
            ip: request.ip().to_string(),
        })
        .await;
    }
    Ok(request)
}

pub(crate) fn acting(request: &Request) -> Option<Acting> {
    request.extension().cloned()
}

// An impersonation and a change of password put one who acts in the session, whose time counts from there.
pub(crate) fn start<U: PanelUser>(session: &Session, acting: Option<Acting>) {
    if let Some(acting) = acting.filter(|acting| session.has(GUARD) && held(session) != acting.held) {
        put_active::<U>(session, acting.id);
    }
}

fn put_active<U: PanelUser>(session: &Session, id: Value) {
    let active = Confirmed {
        user: id,
        user_type: Some(marks::declared::<U>().to_owned()),
        at: now(),
    };
    session.put(&marks::key::<U>(ACTIVE), active);
}

// Of a login that `check` let through.
pub(crate) fn seconds_left<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
) -> laravel::Result<Option<u64>> {
    let Some(limit) = panel.auth.idle_timeout else {
        return Ok(None);
    };
    let id = at_the_keyboard(session, user)?;
    let left = limit - active_at::<U>(session, &id).map_or(0, since);
    Ok(Some(u64::try_from(left).unwrap_or_default().max(1)))
}

// The limit that ended this browser's last login.
pub(crate) fn ended_after(session: &Session) -> Option<u64> {
    session.get(ENDED)
}

pub(crate) fn forget_end(session: &Session) {
    session.forget(ENDED);
}

// None where a "Remember me" cookie alone made the login.
fn active_at<U: PanelUser>(session: &Session, id: &Value) -> Option<i64> {
    let at = |mark: Option<Confirmed>| {
        mark.filter(|mark| mark.user == *id && mark.user_type.as_deref() == Some(marks::declared::<U>()))
            .map(|mark| mark.at)
    };
    let active = at(session.get(&marks::key::<U>(ACTIVE)));
    let logged_in = at(marks::get::<U, Confirmed>(session, LOGGED_IN));
    active.max(logged_in)
}

// The one who acts as another, or the user themselves.
fn at_the_keyboard<U: PanelUser>(session: &Session, user: &U) -> laravel::Result<Value> {
    match (session.get::<Value>(IMPERSONATOR), Impersonation::of(session)) {
        (Some(id), Some(impersonation)) if impersonation.is_as(user)? => Ok(id),
        _ => Ok(serde_json::to_value(user.auth_id())?),
    }
}

fn since(at: i64) -> i64 {
    (now() - at).max(0)
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}
