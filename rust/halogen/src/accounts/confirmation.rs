// The session's entries name their user, so that an impersonation inherits neither the impersonator's confirmation nor
// their login.

use laravel::auth::Authenticatable;
use laravel::context;
use laravel::hash::PasswordHash;
use laravel::session::Session;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::PanelUser;
use crate::accounts::{idle, logins, marks};
use crate::http::precognition::Precognition;
use crate::panel::AnyPanel;
use crate::schema;

pub(crate) const PATH: &str = "/confirm-password";

// As Laravel's `auth.password_timeout`.
pub(crate) const DEFAULT_TIMEOUT_SECONDS: i64 = 3 * 3600;

pub(crate) const CONFIRMED: &str = "halogen.password_confirmed";

// When the user last logged in with their own credentials, which neither a remember cookie nor an impersonation does.
pub(crate) const LOGGED_IN: &str = "halogen.logged_in";

const RECENT: &str = "halogen.password_confirmation.recent";

// The page that a confirmation returns to. `url.intended` stays for the gates, so that a user who sets up a required
// factor still reaches the page that they wanted.
pub(crate) const RETURN: &str = "halogen.password_confirmation.return";

const REQUIRED: &str = "halogen.password_confirmation.required";

// The request's form gave the user's current password, or showed the field and the user left it blank.
const GIVEN: &str = "halogen.password_confirmation.given";

const BLANK: &str = "halogen.password_confirmation.blank";

const RESUME: &str = "halogen.password_confirmation.resume";

#[derive(Serialize, Deserialize)]
pub(crate) struct Confirmed {
    pub(crate) user: Value,
    pub(crate) user_type: String,
    pub(crate) at: i64,
}

impl Confirmed {
    pub(crate) fn now<U: Authenticatable>(user: &U) -> laravel::Result<Self> {
        Ok(Self {
            user: serde_json::to_value(user.auth_id())?,
            user_type: marks::declared::<U>().to_owned(),
            at: laravel::now().timestamp().as_second(),
        })
    }
}

#[derive(Serialize, Deserialize)]
struct Resume {
    // The path of the page that it resumes on, or any without one.
    page: Option<String>,
    query: Vec<(String, String)>,
}

// A panel without a password login has users who have only the others.
pub(crate) fn password_of<'a, U: PanelUser>(panel: &AnyPanel<U>, user: &'a U) -> Option<&'a PasswordHash> {
    user.auth_password().filter(|_| panel.auth.password_login)
}

// A user with neither a password nor a second factor has only their login to show.
pub(crate) async fn is_recent<U: PanelUser>(panel: &AnyPanel<U>, session: &Session, user: &U) -> laravel::Result<bool> {
    Ok(is_within_timeout(panel, session, CONFIRMED, user).await?
        || (password_of(panel, user).is_none()
            && !has_second_factor(panel, user)
            && is_within_timeout(panel, session, LOGGED_IN, user).await?))
}

// The login stands for the confirmation where the panel forces the set-up on it. Anywhere else, a stolen session could
// turn a factor of its own on and confirm with that.
pub(crate) async fn can_set_up_required_factor<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    user: &U,
) -> laravel::Result<bool> {
    let Some(mfa) = &panel.auth.multi_factor_authentication else {
        return Ok(false);
    };
    Ok(!mfa.is_enabled(user)
        && is_within_timeout(panel, session, LOGGED_IN, user).await?
        && mfa.is_required(user).await?)
}

pub(crate) fn confirm<U: Authenticatable>(session: &Session, user: &U) -> laravel::Result<()> {
    note(session, CONFIRMED, user)
}

/// Records that `user` just logged in, as the panel's own login page does, for an application whose
/// own login page logs the panel's users in
/// ([`Panel::without_login`](crate::Panel::without_login)). Call it after `auth.login(&user)`:
///
/// ```ignore
/// auth.login(&user).await?;
/// halogen::accounts::record_login(&session, &user)?;
/// ```
///
/// Until [`Panel::password_confirmation`](crate::Panel::password_confirmation)'s timeout passes, the
/// login stands for a confirmation when the panel forces the user to set up their first second
/// factor, and for a user who has neither a password nor a second factor to confirm with. A panel with
/// an [`idle_timeout`](crate::Panel::idle_timeout) or a
/// [`login_lifetime`](crate::Panel::login_lifetime) counts from it, and refuses a login without one.
/// The first panel that the user opens then dispatches [`LoggedIn`](crate::events::LoggedIn).
pub fn record_login<U: Authenticatable>(session: &Session, user: &U) -> laravel::Result<()> {
    idle::forget_end(session);
    logins::forget::<U>(session);
    note(session, LOGGED_IN, user)
}

fn note<U: Authenticatable>(session: &Session, key: &str, user: &U) -> laravel::Result<()> {
    session.put(&marks::key::<U>(key), Confirmed::now(user)?);
    Ok(())
}

async fn is_within_timeout<U: PanelUser>(
    panel: &AnyPanel<U>,
    session: &Session,
    key: &str,
    user: &U,
) -> laravel::Result<bool> {
    let Some(confirmed) = session.get::<Confirmed>(&marks::key::<U>(key)) else {
        return Ok(false);
    };
    let age = laravel::now().timestamp().as_second() - confirmed.at;
    Ok(age < panel.auth.password_confirmation_timeout
        && marks::is_user(&confirmed.user, Some(&confirmed.user_type), user).await?)
}

fn has_second_factor<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> bool {
    let mfa = panel.auth.multi_factor_authentication.as_ref();
    mfa.is_some_and(|mfa| mfa.is_enabled(user))
}

pub(crate) fn note_recent(recent: bool) {
    context::add_hidden(RECENT, recent);
}

pub(crate) fn is_noted_recent() -> bool {
    context::Context::current().is_some() && context::get_hidden::<bool>(RECENT) == Some(true)
}

// A check runs nothing, and a queued run's job inherits the note of the request that queued it, so neither is refused.
pub(crate) async fn require<U: Send + Sync + 'static>(
    action: &schema::Action,
    record: Option<(&str, &str)>,
    check: Option<&Precognition>,
) -> laravel::Result<()> {
    if !action.requires_password_confirmation || check.is_some() {
        return Ok(());
    }
    if context::Context::current().is_none() || context::get_hidden::<bool>(RECENT) == Some(true) {
        return Ok(());
    }
    let panel = crate::panel::current::<U>().await?;
    if let Some((slug, key)) = record {
        let query = vec![
            ("action".to_owned(), action.name.clone()),
            ("record".to_owned(), key.to_owned()),
        ];
        let page = Some(format!("{}/{slug}", panel.base_path()));
        context::add_hidden(RESUME, Resume { page, query });
    }
    Err(refuse(&panel))
}

// What the form that asks for the password of a user who has none that the panel takes needs instead.
pub(crate) async fn require_recent<U: Send + Sync + 'static>() -> laravel::Result<()> {
    if context::Context::current().is_none() || is_noted_recent() {
        return Ok(());
    }
    let panel = crate::panel::current::<U>().await?;
    Err(refuse(&panel))
}

pub(crate) fn note_given() {
    if context::Context::current().is_some() {
        context::add_hidden(GIVEN, true);
    }
}

pub(crate) fn is_given() -> bool {
    context::Context::current().is_some() && context::get_hidden::<bool>(GIVEN) == Some(true)
}

pub(crate) fn note_blank(field: &str, message: String) {
    if context::Context::current().is_some() {
        context::add_hidden(BLANK, (field, message));
    }
}

/// Asks the user to confirm that it's them before the code that follows, such as in a page's `submit`:
///
/// ```ignore
/// if profile.email != user.email {
///     halogen::accounts::require_password_confirmation::<User>().await?;
/// }
/// ```
///
/// The current password that the request's form took confirms it, and so does a confirmation within
/// [`Panel::password_confirmation`](crate::Panel::password_confirmation)'s timeout.
///
/// # Errors
///
/// [`InvalidInput`] on the form's field for the current password that the user left blank, and else a
/// `423`, which sends them to confirm, then back.
pub async fn require_password_confirmation<U: PanelUser>() -> laravel::Result<()> {
    if context::Context::current().is_none() {
        return Err(laravel::abort(423));
    }
    if is_given() || is_noted_recent() {
        return Ok(());
    }
    match context::get_hidden::<(String, String)>(BLANK) {
        Some((field, message)) => Err(InvalidInput::new().with(field, message).into()),
        None => require_recent::<U>().await,
    }
}

// The page opens again with `name` in its query.
pub(crate) fn refuse_and_resume<U>(panel: &AnyPanel<U>, name: &str) -> laravel::Error {
    let query = vec![(name.to_owned(), "1".to_owned())];
    context::add_hidden(RESUME, Resume { page: None, query });
    refuse(panel)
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
    let resumes = |resume: &Resume| resume.page.as_deref().is_none_or(|page| page == path);
    let Some(resume) = context::get_hidden::<Resume>(RESUME).filter(resumes) else {
        return laravel::url::to(page);
    };
    let mut pairs = form_urlencoded::Serializer::new(String::new());
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        if resume.query.iter().all(|(resumed, _)| *resumed != name) {
            pairs.append_pair(&name, &value);
        }
    }
    let query = pairs.extend_pairs(&resume.query).finish();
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
    // A browser reads `//` and `/\` as the start of another host.
    page.starts_with('/')
        && !page.starts_with("//")
        && !page.contains('\\')
        && page
            .strip_prefix(panel.trim_end_matches('/'))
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
        assert!(is_under("/orders?page=2", "/"));
        assert!(is_under("/", "/"));
        for page in ["//evil.test/x", "/\\evil.test/x", "?page=2"] {
            assert!(!is_under(page, "/"), "{page}");
        }
    }
}
