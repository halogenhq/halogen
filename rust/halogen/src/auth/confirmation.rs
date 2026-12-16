// The session's entry names the user, so that an impersonation doesn't inherit the impersonator's confirmation.

use laravel::context;
use laravel::session::Session;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::PanelUser;
use crate::http::precognition::Precognition;
use crate::panel::AnyPanel;
use crate::schema;

pub(crate) const PATH: &str = "/confirm-password";

// As Laravel's `auth.password_timeout`.
pub(crate) const DEFAULT_TIMEOUT_SECONDS: i64 = 3 * 3600;

pub(crate) const CONFIRMED: &str = "halogen.password_confirmed";

const RECENT: &str = "halogen.password_confirmation.recent";

const REQUIRED: &str = "halogen.password_confirmation.required";

const RESUME: &str = "halogen.password_confirmation.resume";

#[derive(Serialize, Deserialize)]
pub(crate) struct Confirmed {
    pub(crate) user: Value,
    pub(crate) at: i64,
}

#[derive(Serialize, Deserialize)]
struct Resume {
    list: String,
    action: String,
    record: String,
}

pub(crate) fn is_recent<U: PanelUser>(session: &Session, user: &U, timeout: i64) -> laravel::Result<bool> {
    let user = serde_json::to_value(user.auth_id())?;
    Ok(session.get::<Confirmed>(CONFIRMED).is_some_and(|confirmed| {
        confirmed.user == user && laravel::now().timestamp().as_second() - confirmed.at < timeout
    }))
}

pub(crate) fn confirm<U: PanelUser>(session: &Session, user: &U) -> laravel::Result<()> {
    let confirmed = Confirmed {
        user: serde_json::to_value(user.auth_id())?,
        at: laravel::now().timestamp().as_second(),
    };
    session.put(CONFIRMED, confirmed);
    Ok(())
}

pub(crate) fn note_recent(recent: bool) {
    context::add_hidden(RECENT, recent);
}

pub(crate) fn is_noted_recent() -> bool {
    context::Context::current().is_some() && context::get_hidden::<bool>(RECENT) == Some(true)
}

// A Precognition request runs nothing, and a queued run's job inherits the note of the request that queued it, so
// neither is refused.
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
    Err(refuse(&panel))
}

pub(crate) fn refuse<U>(panel: &AnyPanel<U>) -> laravel::Error {
    context::add_hidden(REQUIRED, true);
    laravel::abort_with(423, panel.trans("auth.password_confirmation.required", &[]))
}

// A lock that stays taken answers `423` too, and no confirmation frees it.
pub(crate) fn is_required() -> bool {
    context::get_hidden::<bool>(REQUIRED) == Some(true)
}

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

// Without its scheme and host, so that a forged `Referer` can't lead to another site.
fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("/", |start| &rest[start..]),
        None => url,
    }
}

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
