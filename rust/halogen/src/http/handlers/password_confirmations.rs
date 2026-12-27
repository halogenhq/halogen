// A user who turned a second factor on confirms with it, since they protect their account with what they hold rather
// than what they know.

use laravel::hash::Password;
use laravel::http::{StatusCode, header};
use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};

use crate::PanelId;
use crate::accounts::confirmation::{self, PATH};
use crate::accounts::multi_factor_authentication as mfa;
use crate::accounts::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::cache_lock::locked;
use crate::events::{PasswordConfirmationFailed, PasswordConfirmed, dispatch_security};
use crate::form::Wording;
use crate::http::handlers::auth::{TURN_SECONDS, throttled};
use crate::http::handlers::multi_factor_challenge::code_sent;
use crate::http::middleware::WriteSession;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::schema::props::{
    MultiFactorChallengeInput, MultiFactorChallengeProvider, PasswordConfirmation, PasswordConfirmationStatus,
};
use crate::{Panel, PanelUser};

const CONFIRMATION_LIMIT: Limit = Limit::per_minute(5);

// Across networks, so that a session's thief can't guess a code from many of them. Each answer counts until a right one.
const USER_CONFIRMATIONS: u32 = 20;
const USER_CONFIRMATION_MINUTES: i64 = 10;

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get(PATH, show::<U, I>);
    route
        .get(&format!("{PATH}/status"), status::<U, I>)
        .without_middleware::<WriteSession>();
    route.post(PATH, store::<U, I>);
    route.post(&format!("{PATH}/codes"), codes::store::<U, I>);
}

#[laravel::query]
pub(crate) struct ConfirmQuery {
    provider: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct ConfirmAnswer {
    password: Option<Password>,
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

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Query(query): Query<ConfirmQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let session = request.session()?;
    let cancel_url = session
        .get::<String>(confirmation::RETURN)
        .unwrap_or_else(|| panel.url(""));
    let enabled = second_factors(&panel, &user);
    let provider = query
        .provider
        .as_deref()
        .and_then(|id| enabled.iter().find(|provider| provider.id() == id))
        .or(enabled.first())
        .copied();

    let mut passkey_options = None;
    if let Some(provider) = provider
        && !request.prefetch()
    {
        let session_id = session.id();
        let challenge = Challenge::new(&user, &panel.path, &session_id);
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
    let mfa = panel.auth.multi_factor_authentication.as_ref();
    let has_recovery = mfa.is_some_and(|mfa| mfa.has_recovery(&user));
    let resend_url = provider
        .filter(|provider| mfa::prepared(session, provider.id()) == Some(true))
        .map(|_| panel.url(&format!("{PATH}/codes")));
    let confirmation = PasswordConfirmation {
        url: panel.url(PATH),
        providers,
        provider: Some(provider.map(|provider| provider.id().to_owned())),
        resend_url: Some(resend_url),
        passkey_options,
        cancel_url,
        has_password: confirmation::password_of(&panel, &user).is_some(),
        has_recovery,
    };
    // The dialog over an action asks for the page's props alone.
    if is_fetch(&request) {
        return Ok(([(header::CACHE_CONTROL, "no-store")], Json(confirmation)).into_response());
    }
    Ok(inertia::render(PageComponent::AuthConfirmPassword, confirmation)
        .without_ssr()
        .into_response())
}

fn is_fetch(request: &Request) -> bool {
    request.expects_json() && request.header("x-inertia").is_none()
}

async fn status<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Response> {
    let confirmed = confirmation::is_recent(&panel, &session, &user).await?;
    let status = PasswordConfirmationStatus { confirmed };
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(status)).into_response())
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Response> {
    request.load_input().await?;
    let answer: ConfirmAnswer = request.validate().await?;
    let session = request.session()?;
    let enabled = second_factors(&panel, &user);
    // The framework reads an empty recovery code as null: a wrong one, whose error shows where the user types it.
    let field = match (enabled.is_empty(), &answer.recovery_code) {
        (true, _) => "password",
        (false, Sometimes::Missing) => "code",
        (false, Sometimes::Present(_)) => "recovery_code",
    };

    let ip = request.ip().to_string();
    let network = request.ip_network();
    let actor = serde_json::to_value(user.auth_id())?;
    // An answer counts against the user's limit before it's verified, and a network's answers take turns, since only
    // a wrong one counts against its limit, so that answers sent at once outrun neither.
    let own_key = format!("halogen.password_confirmation:{}|{actor}|{network}", panel.path);
    if let Err(too_many) = rate_limit::attempt(&own_key, CONFIRMATION_LIMIT).await? {
        return Err(throttled(&panel, field, &too_many));
    }
    let user_key = format!("halogen.password_confirmation.user:{}|{actor}", panel.path);
    let user_limit = Limit::per(USER_CONFIRMATIONS, USER_CONFIRMATION_MINUTES.minutes());
    if let Err(too_many) = rate_limit::attempt(&user_key, user_limit).await? {
        return Err(throttled(&panel, field, &too_many));
    }
    let network_key = format!("halogen.password_confirmation.ip:{network}");
    let confirmed = locked(
        &format!("halogen.password_confirmation.turn:{network}"),
        TURN_SECONDS,
        async || {
            if let Err(too_many) = rate_limit::check(&network_key, panel.auth.login_rate_limit).await? {
                return Err(throttled(&panel, field, &too_many));
            }
            let confirmed = verify(&panel, &user, &enabled, &session.id(), &answer).await?;
            if !confirmed {
                rate_limit::hit(&network_key, panel.auth.login_rate_limit).await?;
            }
            Ok(confirmed)
        },
    )
    .await?;
    if !confirmed {
        dispatch_security(PasswordConfirmationFailed {
            panel: panel.path.to_string(),
            actor,
            ip,
        })
        .await;
        let key = match field {
            "password" => "auth.password_confirmation.invalid",
            "recovery_code" => "auth.multi_factor.challenge.invalid_recovery_code",
            _ => "auth.multi_factor.challenge.invalid",
        };
        return Err(InvalidInput::new().with(field, panel.trans(key, &[])).into());
    }

    rate_limit::clear(&own_key).await?;
    rate_limit::clear(&user_key).await?;
    confirmation::confirm(session, &user)?;
    mfa::forget(session);
    dispatch_security(PasswordConfirmed {
        panel: panel.path.to_string(),
        actor,
        ip,
    })
    .await;
    // The page to return to stays for a visit that waits on the confirm page, in another tab.
    if is_fetch(&request) {
        return Ok(StatusCode::CREATED.into_response());
    }
    let page = session.pull::<String>(confirmation::RETURN);
    Ok(Redirect::to(page.unwrap_or_else(|| panel.url(""))).into_response())
}

async fn verify<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    enabled: &[&dyn MultiFactorAuthenticationProvider<U>],
    session_id: &str,
    answer: &ConfirmAnswer,
) -> laravel::Result<bool> {
    if enabled.is_empty() {
        let password = answer.password.as_ref().map_or("", Password::as_str);
        return Ok(match confirmation::password_of(panel, user) {
            Some(hash) if !password.is_empty() => laravel::hash::check(password, hash).await,
            _ => false,
        });
    }
    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && let Sometimes::Present(Some(recovery_code)) = &answer.recovery_code
    {
        return mfa.verify_recovery_code(user, recovery_code).await;
    }
    let provider = match answer.provider.as_deref() {
        Some(id) => enabled.iter().find(|provider| provider.id() == id),
        None => enabled.first(),
    };
    match (provider, answer.code.as_deref().unwrap_or_default()) {
        (None, _) | (_, "") => Ok(false),
        (Some(provider), code) => {
            provider
                .verify(Challenge::new(user, &panel.path, session_id), code)
                .await
        }
    }
}

pub(crate) mod codes {
    use super::*;

    pub(crate) async fn store<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        mut request: Request,
    ) -> laravel::Result<Response> {
        request.load_input().await?;
        let resend: ResendCode = request.validate().await?;
        let session: &Session = request.session()?;
        let provider = second_factors(&panel, &user)
            .into_iter()
            .find(|provider| {
                provider.id() == resend.provider && matches!(provider.input(), ChallengeInput::Code { .. })
            })
            .ok_or_else(|| laravel::abort(404))?;
        let session_id = session.id();
        let prepared = provider
            .prepare(Challenge::new(&user, &panel.path, &session_id))
            .await?;
        // The dialog tells it itself, where a flashed toast would wait for the next page.
        let tells = is_fetch(&request) && matches!(prepared, Prepared::CodeSent);
        if !tells {
            code_sent(&panel, &prepared)?;
        }
        mfa::note_prepared(session, provider.id(), true);
        if tells {
            return Ok(StatusCode::ACCEPTED.into_response());
        }
        Ok(Redirect::back().into_response())
    }
}

fn second_factors<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
) -> Vec<&'a dyn MultiFactorAuthenticationProvider<U>> {
    panel
        .auth
        .multi_factor_authentication
        .as_deref()
        .map(|mfa| mfa.enabled(user))
        .unwrap_or_default()
}
