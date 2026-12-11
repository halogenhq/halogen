//! Step-up confirmation, which an action asks for with
//! [`requires_password_confirmation`](crate::ActionDefinition::requires_password_confirmation): the
//! user confirms it's them, with their password or else their second factor, and the session keeps
//! when they did, for the panel's [`password_confirmation`](crate::Panel::password_confirmation)
//! timeout, as Laravel's `password.confirm` middleware keeps `auth.password_confirmed_at`.
//!
//! Nothing is stored but the session's own entry, which names the user, so that an impersonation
//! doesn't inherit the impersonator's confirmation. The panel's middleware notes in the request's
//! hidden context whether the confirmation is recent, which the actions' runs read, and turns a run
//! that needs one into a visit of the confirm page, which returns to the page once it passes.

use laravel::context;
use laravel::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::http::PanelUser;
use crate::http::precognition::Precognition;
use crate::panel::AnyPanel;
use crate::schema;

/// The confirm page's path under the panel's.
pub(crate) const PATH: &str = "/confirm-password";

/// How long a confirmation lasts unless the panel sets it: three hours, as Laravel's
/// `auth.password_timeout`.
pub(crate) const DEFAULT_TIMEOUT_SECONDS: i64 = 3 * 3600;

/// The session key of the user's last confirmation.
pub(crate) const CONFIRMED: &str = "halogen.password_confirmed";

/// The hidden context value that tells the actions' runs whether the request's session confirmed
/// its user recently.
const RECENT: &str = "halogen.password_confirmation.recent";

/// The hidden context value of the record action whose run needed a confirmation, which the confirm
/// page opens again once it passes.
const RESUME: &str = "halogen.password_confirmation.resume";

/// The session's last confirmation: whose, and when, in seconds since the Unix epoch.
#[derive(Serialize, Deserialize)]
pub(crate) struct Confirmed {
    pub(crate) user: Value,
    pub(crate) at: i64,
}

/// A record action whose run needed a confirmation: the path of its resource's list, where a deep
/// link opens its modal on the record again.
#[derive(Serialize, Deserialize)]
struct Resume {
    list: String,
    action: String,
    record: String,
}

/// Whether `user` confirmed it's them in this session within the last `timeout` seconds.
pub(crate) fn is_recent<U: PanelUser>(session: &Session, user: &U, timeout: i64) -> laravel::Result<bool> {
    let user = serde_json::to_value(user.auth_id())?;
    Ok(session.get::<Confirmed>(CONFIRMED).is_some_and(|confirmed| {
        confirmed.user == user && laravel::now().timestamp().as_second() - confirmed.at < timeout
    }))
}

/// Notes that `user` confirmed it's them now.
pub(crate) fn confirm<U: PanelUser>(session: &Session, user: &U) -> laravel::Result<()> {
    let confirmed = Confirmed {
        user: serde_json::to_value(user.auth_id())?,
        at: laravel::now().timestamp().as_second(),
    };
    session.put(CONFIRMED, confirmed);
    Ok(())
}

/// Tells the request's actions whether its user confirmed it's them recently.
pub(crate) fn note_recent(recent: bool) {
    context::add_hidden(RECENT, recent);
}

/// Whether the panel's middleware noted that the request's user confirmed it's them recently, as a
/// step that asks for a recent confirmation of its own, such as a new personal access token, reads.
pub(crate) fn is_noted_recent() -> bool {
    context::Context::current().is_some() && context::get_hidden::<bool>(RECENT) == Some(true)
}

/// Refuses a run of `action` with a `423` when the action
/// [requires a password confirmation](crate::ActionDefinition::requires_password_confirmation) and
/// the request's user hasn't confirmed it's them within the panel's timeout. A record action names
/// its resource's slug and the record's route key in `record`, so that a run from the list returns
/// there with the action's modal open again on the record, as a deep link opens it.
///
/// A Precognition request runs nothing, and a queued run's job inherits the note of the request that
/// queued it, so neither is refused.
pub(crate) async fn require<U: Send + Sync + 'static>(
    action: &schema::Action,
    record: Option<(&str, &str)>,
) -> laravel::Result<()> {
    if !action.requires_password_confirmation || Precognition::current().is_some() {
        return Ok(());
    }
    if context::Context::current().is_none() || context::get_hidden::<bool>(RECENT) == Some(true) {
        return Ok(());
    }
    let panel = crate::panel::current::<U>().await?;
    if let Some((slug, key)) = record {
        let resume = Resume {
            list: format!("{}/{slug}", panel.base_path()),
            action: action.name.clone(),
            record: key.to_owned(),
        };
        context::add_hidden(RESUME, resume);
    }
    Err(laravel::abort_with(
        423,
        panel.trans("auth.password_confirmation.required", &[]),
    ))
}

/// The page that the confirm page returns to once it passes, after a run from `referer` that needed
/// a confirmation: the page itself, when it is one of the panel's, with the modal of a record action
/// run from its resource's list open again on its record, or else the panel's home.
pub(crate) fn return_to<U: PanelUser>(panel: &AnyPanel<U>, referer: Option<&str>) -> String {
    let Some(page) = referer.map(path_and_query).filter(|page| is_under(page, &panel.path)) else {
        return panel.url("");
    };
    let (path, query) = page.split_once('?').unwrap_or((page, ""));
    let Some(resume) = context::get_hidden::<Resume>(RESUME).filter(|resume| resume.list == path) else {
        return laravel::url::to(page);
    };
    let mut pairs = form_urlencoded::Serializer::new(String::new());
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        if name != "action" && name != "record" {
            pairs.append_pair(&name, &value);
        }
    }
    let query = pairs
        .append_pair("action", &resume.action)
        .append_pair("record", &resume.record)
        .finish();
    laravel::url::to(&format!("{path}?{query}"))
}

/// A URL's path and query, without its scheme, host and fragment, so that a forged `Referer` can't
/// lead to another site.
fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("/", |start| &rest[start..]),
        None => url,
    }
}

/// Whether the page at `page`, a path and query, is the panel's at `panel` or below it.
fn is_under(page: &str, panel: &str) -> bool {
    page.strip_prefix(panel)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?']))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_referer_leads_back_only_within_the_panel() {
        assert_eq!(
            path_and_query("https://forge.test/admin/staff?page=2#top"),
            "/admin/staff?page=2"
        );
        assert_eq!(path_and_query("https://forge.test"), "/");
        assert!(is_under("/admin/staff?page=2", "/admin"));
        assert!(is_under("/admin", "/admin"));
        assert!(is_under("/admin?tab=all", "/admin"));
        assert!(!is_under("/administrators", "/admin"));
        assert!(!is_under("//evil.test/admin", "/admin"));
    }
}
