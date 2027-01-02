// How long the user logged in has done nothing, and how long their login has lasted. The session keeps both times for all
// of the application's panels, and each ends the login after its own limits.

use laravel::http::Request;
use laravel::session::Session;
use serde_json::Value;

use crate::PanelUser;
use crate::accounts::confirmation::{Confirmed, LOGGED_IN};
use crate::accounts::impersonation::{IMPERSONATOR, impersonator_of};
use crate::accounts::marks;
use crate::events::{LoggedOutForInactivity, LoginExpired, dispatch_security};
use crate::http::middleware::{is_session_read_only, request_auth};
use crate::panel::auth::Auth;
use crate::panel::{self, AnyPanel, Panels};
use crate::schema::props::IdleStatus;

pub(crate) const PATH: &str = "/idle";

pub(crate) const SHORTEST_SECONDS: u64 = 120;

const ACTIVE: &str = "halogen.active";

// When one whom the application logged in for a request came into the session, whose login nobody noted.
const ENTERED: &str = "halogen.entered";

const ENDED: &str = "halogen.idle_logout";

const EXPIRED: &str = "halogen.login_expired";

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

pub(crate) fn is_held<U: PanelUser>(session: &Session, user: &U) -> laravel::Result<bool> {
    let id = serde_json::to_value(user.auth_id())?;
    Ok(session.get::<Value>(GUARD).is_some_and(|held| held["id"] == id))
}

#[derive(Clone)]
struct HasEnded;

enum End {
    Idle(i64),
    Expired,
    // A "Remember me" cookie alone made the login, whose time nobody knows.
    Unknown,
}

fn end_of<U>(auth: &Auth<U>, active_at: Option<i64>, logged_in_at: Option<i64>) -> Option<End> {
    match (auth.idle_timeout, active_at) {
        (Some(limit), Some(at)) if since(at) >= limit => return Some(End::Idle(limit)),
        (Some(_), None) => return Some(End::Unknown),
        _ => {}
    }
    match (auth.login_lifetime, logged_in_at) {
        (Some(limit), Some(at)) if since(at) >= limit => Some(End::Expired),
        (Some(_), None) => Some(End::Unknown),
        _ => None,
    }
}

// Whether the request came too late for its login.
pub(crate) fn has_ended(request: &Request) -> bool {
    request.extension::<HasEnded>().is_some()
}

// Whether a panel that the login opens has a limit, which the user's work in this one counts for.
pub(crate) async fn is_counted<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<bool> {
    // A guard of the host's opens the panel, and no login of the session's.
    if panel.auth.guard.is_some() {
        return Ok(false);
    }
    if panel.auth.idle_timeout.is_some() {
        return Ok(true);
    }
    let panels = laravel::resolve::<Panels>().await?.all::<U>();
    Ok(panels.iter().any(|panel| panel.auth.idle_timeout.is_some()))
}

// Counts the request, or ends the login that it came too late for.
pub(crate) async fn check<U: PanelUser>(panel: &AnyPanel<U>, request: Request) -> laravel::Result<Request> {
    if panel.auth.login_lifetime.is_none() && !is_counted(panel).await? {
        return Ok(request);
    }
    let (mut request, auth) = request_auth::<U>(request).await?;
    let Some(user) = auth.user().await? else {
        return Ok(request);
    };
    let session = request.session()?.clone();
    let id = at_the_keyboard(panel, &session, &user)?;
    if !is_held(&session, &user)? {
        let held = held(&session);
        request.extensions_mut().insert(Acting { id, held });
        return Ok(request);
    }
    let active_at = active_at::<U>(&session, &id);
    let is_activity = !is_session_read_only(&request) && !request.prefetch();
    let Some(end) = end_of(&panel.auth, active_at, logged_in_at::<U>(&session, &id)) else {
        if is_activity && active_at.is_some() {
            put_active::<U>(&session, id);
        }
        return Ok(request);
    };
    request.extensions_mut().insert(HasEnded);
    // The session stays as it was, for the visit that follows.
    if !matches!(end, End::Unknown) && !is_activity {
        return Ok(request);
    }
    auth.logout_current_device().await?;
    // A listener of the host's may ask for its panel, which the request hasn't entered yet.
    laravel::context::add_hidden(panel::CURRENT, panel.name());
    let (panel, ip) = (panel.path.to_string(), request.ip().to_string());
    match end {
        End::Idle(limit) => {
            session.put(ENDED, limit);
            dispatch_security(LoggedOutForInactivity { panel, actor: id, ip }).await;
        }
        End::Expired => {
            session.put(EXPIRED, true);
            dispatch_security(LoginExpired { panel, actor: id, ip }).await;
        }
        End::Unknown => {}
    }
    Ok(request)
}

pub(crate) fn acting(request: &Request) -> Option<Acting> {
    request.extension().cloned()
}

// An impersonation and a change of password put one who acts in the session, whose time counts from there.
pub(crate) fn start<U: PanelUser>(session: &Session, acting: Option<Acting>) {
    if let Some(acting) = acting.filter(|acting| session.has(GUARD) && held(session) != acting.held) {
        note::<U>(session, ENTERED, acting.id.clone());
        put_active::<U>(session, acting.id);
    }
}

fn put_active<U: PanelUser>(session: &Session, id: Value) {
    note::<U>(session, ACTIVE, id);
}

fn note<U: PanelUser>(session: &Session, key: &str, id: Value) {
    let mark = Confirmed {
        user: id,
        user_type: marks::declared::<U>().to_owned(),
        at: now(),
    };
    session.put(&marks::key::<U>(key), mark);
}

// Of a login that `check` let through.
pub(crate) fn status<U: PanelUser>(panel: &AnyPanel<U>, session: &Session, user: &U) -> laravel::Result<IdleStatus> {
    let id = at_the_keyboard(panel, session, user)?;
    let left = |limit: Option<i64>, from: Option<i64>| {
        let left = limit? - from.map_or(0, since);
        Some(u64::try_from(left).unwrap_or_default().max(1))
    };
    Ok(IdleStatus {
        seconds_left: left(panel.auth.idle_timeout, active_at::<U>(session, &id)),
        login_seconds_left: left(panel.auth.login_lifetime, logged_in_at::<U>(session, &id)),
    })
}

// The limit that ended this browser's last login.
pub(crate) fn ended_after(session: &Session) -> Option<u64> {
    session.get(ENDED)
}

// Whether this browser's last login reached the panel's limit.
pub(crate) fn has_expired(session: &Session) -> bool {
    session.has(EXPIRED)
}

pub(crate) fn forget_end(session: &Session) {
    session.forget(ENDED);
    session.forget(EXPIRED);
}

// None where a "Remember me" cookie alone made the login.
fn active_at<U: PanelUser>(session: &Session, id: &Value) -> Option<i64> {
    noted_at::<U>(session, ACTIVE, id).max(logged_in_at::<U>(session, id))
}

fn logged_in_at<U: PanelUser>(session: &Session, id: &Value) -> Option<i64> {
    noted_at::<U>(session, LOGGED_IN, id).max(noted_at::<U>(session, ENTERED, id))
}

fn noted_at<U: PanelUser>(session: &Session, key: &str, id: &Value) -> Option<i64> {
    let mark: Option<Confirmed> = session.get(&marks::key::<U>(key));
    mark.filter(|mark| mark.user == *id && mark.user_type == marks::declared::<U>())
        .map(|mark| mark.at)
}

// The one who acts as another, or the user themselves.
pub(crate) fn at_the_keyboard<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
) -> laravel::Result<Value> {
    match impersonator_of(panel, session, user)? {
        Some(id) => Ok(id),
        None => Ok(serde_json::to_value(user.auth_id())?),
    }
}

fn since(at: i64) -> i64 {
    (now() - at).max(0)
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}
