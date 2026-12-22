// A user who turned a second factor on confirms with it, since they protect their account with what they hold rather
// than what they know.

use laravel::cache;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::validation::{InvalidInput, Rule, Rules};

use crate::PanelId;
use crate::auth::confirmation::{self, PATH};
use crate::auth::multi_factor_authentication as mfa;
use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::events::{PasswordConfirmationFailed, PasswordConfirmed, dispatch_security};
use crate::form::Wording;
use crate::http::handlers::auth::{TURN_SECONDS, throttled};
use crate::http::handlers::multi_factor_challenge::code_sent;
use crate::http::network::ip_network;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::schema::props::{MultiFactorChallengeInput, MultiFactorChallengeProvider};
use crate::{Panel, PanelUser};

const CONFIRMATION_LIMIT: Limit = Limit::per_minute(5);

// Across networks, so that a session's thief can't guess a code from many of them. Each answer counts until a right one.
const USER_CONFIRMATIONS: u32 = 20;
const USER_CONFIRMATION_MINUTES: i64 = 10;

pub(crate) fn routes<U: PanelUser, I: PanelId>(route: &mut Router) {
    route.get(PATH, show::<U, I>);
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
    recovery_code: Option<String>,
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
) -> laravel::Result<Page> {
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
    Ok(inertia::render(
        PageComponent::AuthConfirmPassword,
        props! {
            url => panel.url(PATH),
            providers => providers,
            provider => provider.map(|provider| provider.id()),
            resendUrl => resend_url,
            passkeyOptions => passkey_options,
            cancelUrl => cancel_url,
            hasPassword => user.auth_password().is_some(),
            hasRecovery => has_recovery,
        },
    )
    .without_ssr())
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let answer: ConfirmAnswer = request.validate().await?;
    let session = request.session()?;
    let enabled = second_factors(&panel, &user);
    let recovery_code = answer.recovery_code.as_deref().map(str::trim).unwrap_or_default();
    let field = match (enabled.is_empty(), recovery_code) {
        (true, _) => "password",
        (false, "") => "code",
        (false, _) => "recovery_code",
    };

    let ip = request.ip().to_string();
    let network = ip_network(&request);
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
    let confirmed = cache::lock(
        &format!("halogen.password_confirmation.turn:{network}"),
        TURN_SECONDS.seconds(),
    )?
    .block(TURN_SECONDS.seconds())
    .get(async || {
        if let Err(too_many) = rate_limit::check(&network_key, panel.auth.login_rate_limit).await? {
            return Err(throttled(&panel, field, &too_many));
        }
        let confirmed = verify(&panel, &user, &enabled, &session.id(), &answer).await?;
        if !confirmed {
            rate_limit::hit(&network_key, panel.auth.login_rate_limit).await?;
        }
        Ok(confirmed)
    })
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
    Ok(Redirect::to(
        session
            .pull::<String>(confirmation::RETURN)
            .unwrap_or_else(|| panel.url("")),
    ))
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
        return Ok(match user.auth_password() {
            Some(hash) if !password.is_empty() => laravel::hash::check(password, hash).await,
            _ => false,
        });
    }
    let recovery_code = answer.recovery_code.as_deref().map(str::trim).unwrap_or_default();
    if let Some(mfa) = &panel.auth.multi_factor_authentication
        && !recovery_code.is_empty()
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
    ) -> laravel::Result<Redirect> {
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
        code_sent(&panel, &prepared)?;
        mfa::note_prepared(session, provider.id(), true);
        Ok(Redirect::back())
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
