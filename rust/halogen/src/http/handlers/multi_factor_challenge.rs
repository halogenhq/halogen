//! The multi-factor challenge, `{panel}/multi-factor-authentication/challenge`: the second step of a
//! login, once the password passed, and the step that a session logged in elsewhere in the
//! application meets before it reaches the panel.
//!
//! It answers outside the panel's guest and logged-in groups, since it serves both: a challenge that
//! the password step left in the session, or else the logged-in user's. Every answer counts against
//! the user's 5 attempts a minute before it is checked, as Filament's `MultiFactorChallenge` counts
//! them, whichever provider it is for.

use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::session::Session;
use laravel::validation::InvalidInput;

use crate::PanelId;
use crate::auth::multi_factor_authentication::{self as mfa, PendingChallenge, PendingState};
use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthentication, Prepared, attempt_challenge};
use crate::events::{LoggedIn, dispatch_security};
use crate::http::PanelUser;
use crate::http::handlers::dashboard;
use crate::http::middleware::panel_access;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::schema::props::{MultiFactorChallengeInput, MultiFactorChallengeProvider};
use crate::{Notification, Panel, Status};

/// The challenge's path under the panel's.
pub(crate) const PATH: &str = "/multi-factor-authentication/challenge";

#[laravel::query]
pub(crate) struct ChallengeQuery {
    /// The provider that the user chose, or else the first that they turned on.
    provider: Option<String>,
}

/// The answer to a challenge: a provider's code, or a passkey's assertion as its JSON, or one of the
/// user's recovery codes.
#[laravel::input]
#[validate(anyone)]
pub(crate) struct ChallengeAnswer {
    provider: Option<String>,
    code: Option<String>,
    recovery_code: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct ResendCode {
    #[validate(required)]
    provider: String,
}

/// The user whom the challenge asks.
enum Challenged<U> {
    /// A user whose password passed, whom nobody logged in yet.
    Pending(U, PendingChallenge),
    /// A user who logged in elsewhere in the application.
    LoggedIn(U),
}

impl<U> Challenged<U> {
    fn user(&self) -> &U {
        match self {
            Self::Pending(user, _) | Self::LoggedIn(user) => user,
        }
    }
}

/// The challenge's page, `GET {panel}/multi-factor-authentication/challenge`, which asks for the
/// chosen provider's answer. As it opens on a provider, it gets the provider ready once: the email
/// provider mails a code, and a passkey's ceremony starts on every visit, since each takes its own.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Query(query): Query<ChallengeQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let mfa = multi_factor_authentication(&panel)?;
    let session = request.session()?;
    let challenged = match challenged(&panel, mfa, &request, session).await? {
        Ok(challenged) => challenged,
        Err(elsewhere) => return Ok(elsewhere),
    };
    let user = challenged.user();
    let enabled = mfa.enabled(user);
    let Some(&provider) = query
        .provider
        .as_deref()
        .and_then(|id| enabled.iter().find(|provider| provider.id() == id))
        .or(enabled.first())
    else {
        return Ok(Redirect::intended(dashboard::show::<U, I>, ()).into_response());
    };

    let session_id = session.id();
    let challenge = Challenge::new(user, &panel.path, &session_id);
    let mut passkey_options = None;
    if !request.prefetch() {
        match provider.input() {
            ChallengeInput::Passkey => {
                if let Prepared::Options(options) = provider.prepare(challenge).await? {
                    passkey_options = Some(options);
                }
            }
            ChallengeInput::Code { .. } if mfa::prepared(session, provider.id()).is_none() => {
                let prepared = provider.prepare(challenge).await?;
                let sends_codes = matches!(prepared, Prepared::CodeSent | Prepared::Throttled { .. });
                mfa::note_prepared(session, provider.id(), sends_codes);
            }
            ChallengeInput::Code { .. } => {}
        }
    }

    let providers: Vec<MultiFactorChallengeProvider> = enabled
        .iter()
        .map(|provider| MultiFactorChallengeProvider {
            id: provider.id().to_owned(),
            label: provider.label().map_or_else(
                || panel.trans(&format!("auth.multi_factor.{}.label", provider.id()), &[]),
                |label| label.text(),
            ),
            input: match provider.input() {
                ChallengeInput::Code { length } => MultiFactorChallengeInput::Code { length },
                ChallengeInput::Passkey => MultiFactorChallengeInput::Passkey,
            },
        })
        .collect();
    // A user who spent every recovery code has none to offer.
    let has_recovery = mfa
        .app
        .as_ref()
        .is_some_and(|app| app.is_recoverable() && app.is_enabled(user) && app.remaining_recovery_codes(user) > 0);
    let resend_url = (mfa::prepared(session, provider.id()) == Some(true)).then(|| panel.url(&format!("{PATH}/codes")));
    Ok(inertia::render(
        PageComponent::AuthMultiFactorChallenge,
        props! {
            providers => providers,
            provider => provider.id(),
            url => panel.url(PATH),
            resendUrl => resend_url,
            passkeyOptions => passkey_options,
            hasRecovery => has_recovery,
            isLoggedIn => matches!(challenged, Challenged::LoggedIn(_)),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
    .into_response())
}

/// Checks the challenge's answer, `POST {panel}/multi-factor-authentication/challenge`, `{ provider,
/// code }` or `{ recovery_code }`, after counting the attempt: the 6th in a minute is a `429` with a
/// toast. A challenge after the password reloads the user and needs the same password hash as the
/// password step read; then the provider, which the user must still have on, checks the answer. A
/// wrong one is a `422` on the field that held it. A right one logs the user in, with `remember` as
/// the login asked, and marks the session as having passed the challenge.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    mut request: Request,
) -> laravel::Result<Response> {
    let mfa = multi_factor_authentication(&panel)?;
    request.load_input().await?;
    let answer: ChallengeAnswer = request.validate().await?;
    let session = request.session()?;
    let challenged = match challenged(&panel, mfa, &request, session).await? {
        Ok(challenged) => challenged,
        Err(elsewhere) => return Ok(elsewhere),
    };
    let user = challenged.user();
    attempt(&panel, user).await?;

    let passed = match answer.recovery_code.as_deref().filter(|code| !code.trim().is_empty()) {
        Some(code) => match &mfa.app {
            Some(app) if app.is_enabled(user) => app.verify_recovery_code(user, code).await?,
            _ => false,
        },
        None => {
            let enabled = mfa.enabled(user);
            let provider = match answer.provider.as_deref() {
                Some(id) => enabled.iter().find(|provider| provider.id() == id),
                None => enabled.first(),
            };
            let code = answer.code.as_deref().unwrap_or_default();
            let session_id = session.id();
            match provider {
                Some(provider) if !code.is_empty() => {
                    provider
                        .verify(Challenge::new(user, &panel.path, &session_id), code)
                        .await?
                }
                _ => false,
            }
        }
    };
    if !passed {
        let (field, key) = match answer.recovery_code {
            Some(_) => ("recovery_code", "auth.multi_factor.challenge.invalid_recovery_code"),
            None => ("code", "auth.multi_factor.challenge.invalid"),
        };
        return Err(InvalidInput::new().with(field, panel.trans(key, &[])).into());
    }

    if let Challenged::Pending(user, pending) = &challenged {
        auth.login(user).remember(pending.remember).await?;
        dispatch_security(LoggedIn {
            panel: panel.path.to_string(),
            actor: serde_json::to_value(user.auth_id())?,
            ip: request.ip().to_string(),
        })
        .await;
    }
    mfa::pass(session, challenged.user())?;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()).into_response())
}

/// Sends a new code, `POST {panel}/multi-factor-authentication/challenge/codes`, for a provider that
/// sends its codes, as email authentication does, which limits how often.
pub(crate) mod codes {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        mut request: Request,
    ) -> laravel::Result<Response> {
        let mfa = multi_factor_authentication(&panel)?;
        request.load_input().await?;
        let resend: ResendCode = request.validate().await?;
        let session = request.session()?;
        let challenged = match challenged(&panel, mfa, &request, session).await? {
            Ok(challenged) => challenged,
            Err(elsewhere) => return Ok(elsewhere),
        };
        let user = challenged.user();
        let provider = mfa
            .enabled(user)
            .into_iter()
            .find(|provider| {
                provider.id() == resend.provider && matches!(provider.input(), ChallengeInput::Code { .. })
            })
            .ok_or_else(|| laravel::abort(404))?;
        let session_id = session.id();
        let prepared = provider.prepare(Challenge::new(user, &panel.path, &session_id)).await?;
        code_sent(&panel, &prepared)?;
        mfa::note_prepared(session, provider.id(), true);
        Ok(Redirect::back().into_response())
    }
}

/// Shows whether a provider's new code went out, or when the user may ask for another.
pub(crate) fn code_sent<U: PanelUser>(panel: &AnyPanel<U>, prepared: &Prepared) -> laravel::Result<()> {
    match prepared {
        Prepared::CodeSent => Notification::new(panel.trans("auth.multi_factor.challenge.code_sent", &[]))
            .status(Status::Success)
            .send(),
        Prepared::Throttled { retry_after } => {
            let seconds = usize::try_from(*retry_after).unwrap_or(usize::MAX).max(1);
            Notification::new(panel.trans_choice("auth.multi_factor.challenge.code_throttled", seconds))
                .status(Status::Warning)
                .send()
        }
        Prepared::Ready | Prepared::Options(_) => Ok(()),
    }
}

/// The panel's multi-factor authentication, without which its routes don't exist.
pub(crate) fn multi_factor_authentication<U>(panel: &AnyPanel<U>) -> laravel::Result<&MultiFactorAuthentication<U>> {
    panel
        .auth
        .multi_factor_authentication
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}

/// Counts an attempt at `user`'s challenge, which the panel's management of the providers shares:
/// the 6th in a minute is a `429`, with a toast that tells when to try again.
pub(crate) async fn attempt<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<()> {
    let id = serde_json::to_string(&user.auth_id())?;
    match attempt_challenge(&panel.path, &id).await? {
        Ok(()) => Ok(()),
        Err(too_many) => Err(too_many_attempts(panel, too_many)),
    }
}

fn too_many_attempts<U: PanelUser>(panel: &AnyPanel<U>, too_many: TooManyAttempts) -> laravel::Error {
    let seconds = too_many.retry_after().as_millis().div_ceil(1000).max(1);
    let toast = Notification::new(panel.trans("actions.throttled.title", &[]))
        .body(panel.trans("actions.throttled.body", &[("seconds", &seconds)]))
        .status(Status::Danger)
        .send();
    match toast {
        Ok(()) => too_many.into(),
        Err(error) => error,
    }
}

/// The user whom the challenge asks, or where the request goes instead: a logged-in user who passed
/// it, or has no provider on, goes on to the page they asked for, and a challenge that expired, or
/// whose user's password changed or turned every provider off, returns to the login page with a
/// toast.
async fn challenged<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    mfa: &MultiFactorAuthentication<U>,
    request: &Request,
    session: &Session,
) -> laravel::Result<Result<Challenged<U>, Response>> {
    if let Some(user) = request.user::<U>().await? {
        panel_access(panel, &user).await?.authorize()?;
        if !mfa.is_enabled(&user) || mfa::has_passed(session, &user)? {
            return Ok(Err(Redirect::intended(dashboard::show::<U, I>, ()).into_response()));
        }
        return Ok(Ok(Challenged::LoggedIn(user)));
    }
    let pending = match mfa::pending(session, &panel.path) {
        PendingState::Pending(pending) => pending,
        PendingState::None => return Ok(Err(Redirect::to(panel.login_url()).into_response())),
        PendingState::Expired => return spent(panel, session),
    };
    let id = serde_json::from_value(pending.user.clone())?;
    match mfa.find_user(id).await? {
        Some(user) if pending.has_password_of(&user) && mfa.is_enabled(&user) => {
            Ok(Ok(Challenged::Pending(user, pending)))
        }
        _ => spent(panel, session),
    }
}

/// Ends a challenge that can no longer pass, and returns to the login page with a toast.
fn spent<U: PanelUser, T>(panel: &AnyPanel<U>, session: &Session) -> laravel::Result<Result<T, Response>> {
    mfa::forget(session);
    Notification::new(panel.trans("auth.multi_factor.challenge.expired", &[]))
        .status(Status::Warning)
        .send()?;
    Ok(Err(Redirect::to(panel.login_url()).into_response()))
}
