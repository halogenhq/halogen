// Outside the guest and logged-in groups, since it serves both: a challenge that the password step left in the session,
// and a user logged in elsewhere.

use laravel::auth::Auth;
use laravel::http::header;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};

use crate::accounts::multi_factor_authentication::{self as mfa, PendingChallenge, PendingState};
use crate::accounts::{
    Challenge, ChallengeInput, MultiFactorAuthentication, Prepared, attempt_challenge, confirmation, impersonation,
};
use crate::events::{LoggedIn, SecondFactorChanged, SecondFactorFailed, dispatch_security};
use crate::form::Wording;
use crate::http::handlers::dashboard;
use crate::http::middleware::panel_access;
use crate::http::throttled_toast;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::schema::props::{MultiFactorChallengeInput, MultiFactorChallengeProvider};
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

pub(crate) const PATH: &str = "/multi-factor-authentication/challenge";

#[laravel::query]
pub(crate) struct ChallengeQuery {
    provider: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct ChallengeAnswer {
    provider: Option<String>,
    code: Option<String>,
    recovery_code: Sometimes<Option<String>>,
}

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub(crate) struct ResendCode {
    provider: String,
}

impl ResendCode {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field("provider", [words.rule("validation.required", Rule::required())]))
    }
}

enum Challenged<U> {
    Pending(U, PendingChallenge),
    LoggedIn(U),
}

impl<U> Challenged<U> {
    fn user(&self) -> &U {
        match self {
            Self::Pending(user, _) | Self::LoggedIn(user) => user,
        }
    }
}

// The email provider mails its code once; a passkey's ceremony starts on every visit, since each takes its own.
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
    let resend_url = (mfa::prepared(session, provider.id()) == Some(true)).then(|| panel.url(&format!("{PATH}/codes")));
    Ok(inertia::render(
        PageComponent::AuthMultiFactorChallenge,
        props! {
            providers => providers,
            provider => provider.id(),
            url => panel.url(PATH),
            resendUrl => resend_url,
            passkeyOptions => passkey_options,
            hasRecovery => mfa.has_recovery(user),
            isLoggedIn => matches!(challenged, Challenged::LoggedIn(_)),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
    .into_response())
}

// The user is read again and must have the password hash that the password step read.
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

    let (passed, factor) = match &answer.recovery_code {
        Sometimes::Present(Some(code)) => (mfa.verify_recovery_code(user, code).await?, "recovery_code"),
        _ => {
            let enabled = mfa.enabled(user);
            let provider = match answer.provider.as_deref() {
                Some(id) => enabled.iter().find(|provider| provider.id() == id),
                None => enabled.first(),
            };
            let code = answer.code.as_deref().unwrap_or_default();
            let session_id = session.id();
            let passed = match provider {
                Some(provider) if !code.is_empty() => {
                    provider
                        .verify(Challenge::new(user, &panel.path, &session_id), code)
                        .await?
                }
                _ => false,
            };
            (passed, provider.map_or("", |provider| provider.id()))
        }
    };
    if !passed {
        dispatch_security(SecondFactorFailed {
            panel: panel.path.to_string(),
            actor: serde_json::to_value(user.auth_id())?,
            factor: factor.to_owned(),
            ip: request.ip().to_string(),
            repeated: mfa::note_failed(session, user)?,
        })
        .await;
        // The framework reads an empty recovery code as null: a wrong one, whose error shows where the user types it.
        let (field, key) = match answer.recovery_code {
            Sometimes::Present(_) => ("recovery_code", "auth.multi_factor.challenge.invalid_recovery_code"),
            Sometimes::Missing => ("code", "auth.multi_factor.challenge.invalid"),
        };
        return Err(InvalidInput::new().with(field, panel.trans(key, &[])).into());
    }

    if let Challenged::Pending(user, pending) = &challenged {
        auth.login(user).remember(pending.remember).await?;
        confirmation::record_login(session, user)?;
        dispatch_security(LoggedIn {
            panel: panel.path.to_string(),
            actor: serde_json::to_value(user.auth_id())?,
            ip: request.ip().to_string(),
            remembered: false,
        })
        .await;
    }
    mfa::pass(session, challenged.user()).await?;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()).into_response())
}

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

pub(crate) fn code_sent<U: PanelUser>(panel: &AnyPanel<U>, prepared: &Prepared) -> laravel::Result<()> {
    match prepared {
        Prepared::CodeSent => Notification::new(panel.trans("auth.multi_factor.challenge.code_sent", &[]))
            .status(Status::Success)
            .send(),
        Prepared::Throttled { retry_after } => {
            throttled_toast(panel, u128::from(*retry_after))?;
            Err(laravel::abort(429).with_header(header::RETRY_AFTER, (*retry_after).max(1)))
        }
        // An app and a passkey send no code.
        Prepared::Ready | Prepared::Options(_) => Err(laravel::abort(404)),
    }
}

pub(crate) fn multi_factor_authentication<U>(panel: &AnyPanel<U>) -> laravel::Result<&MultiFactorAuthentication<U>> {
    panel
        .auth
        .multi_factor_authentication
        .as_deref()
        .ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn factor_changed<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    request: &Request,
    factor: &str,
    enabled: bool,
) -> laravel::Result<()> {
    dispatch_security(SecondFactorChanged {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        factor: factor.to_owned(),
        enabled,
        ip: request.ip().to_string(),
    })
    .await;
    Ok(())
}

pub(crate) async fn attempt<U: PanelUser>(panel: &AnyPanel<U>, user: &U) -> laravel::Result<()> {
    let id = serde_json::to_string(&user.auth_id())?;
    match attempt_challenge(&panel.path, &id).await? {
        Ok(()) => Ok(()),
        Err(too_many) => {
            throttled_toast(panel, too_many.retry_after().as_millis().div_ceil(1000))?;
            Err(too_many.into())
        }
    }
}

async fn challenged<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    mfa: &MultiFactorAuthentication<U>,
    request: &Request,
    session: &Session,
) -> laravel::Result<Result<Challenged<U>, Response>> {
    if let Some(user) = request.user::<U>().await? {
        panel_access(panel, &user).await?.authorize()?;
        if !mfa.is_enabled(&user) || impersonation::has_passed_challenge(panel, session, &user).await? {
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

fn spent<U: PanelUser, T>(panel: &AnyPanel<U>, session: &Session) -> laravel::Result<Result<T, Response>> {
    mfa::forget(session);
    Notification::new(panel.trans("auth.multi_factor.challenge.expired", &[]))
        .status(Status::Warning)
        .send()?;
    Ok(Err(Redirect::to(panel.login_url()).into_response()))
}
