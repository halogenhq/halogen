// A user who turned a second factor on confirms with it, since they protect their account with what they hold rather
// than what they know.

use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::session::Session;
use laravel::validation::InvalidInput;

use crate::PanelId;
use crate::auth::confirmation::{self, PATH};
use crate::auth::multi_factor_authentication as mfa;
use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::events::{PasswordConfirmationFailed, PasswordConfirmed, dispatch_security};
use crate::http::handlers::auth::throttled;
use crate::http::handlers::dashboard;
use crate::http::handlers::multi_factor_challenge::code_sent;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::schema::props::{MultiFactorChallengeInput, MultiFactorChallengeProvider};
use crate::{Panel, PanelUser};

const CONFIRMATION_LIMIT: Limit = Limit::per_minute(5);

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
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct ResendCode {
    #[validate(required)]
    provider: String,
}

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Query(query): Query<ConfirmQuery>,
    request: Request,
) -> laravel::Result<Page> {
    let session = request.session()?;
    let cancel_url = session.get::<String>("url.intended").unwrap_or_else(|| panel.url(""));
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
    let field = if enabled.is_empty() { "password" } else { "code" };

    let ip = request.ip().to_string();
    let actor = serde_json::to_value(user.auth_id())?;
    let buckets = [
        (
            format!("halogen.password_confirmation:{}|{actor}|{ip}", panel.path),
            CONFIRMATION_LIMIT,
        ),
        (
            format!("halogen.password_confirmation.ip:{ip}"),
            panel.auth.login_rate_limit,
        ),
    ];
    for (key, limit) in &buckets {
        if let Err(too_many) = rate_limit::check(key, *limit).await? {
            return Err(throttled(&panel, field, &too_many));
        }
    }

    let confirmed = if enabled.is_empty() {
        let password = answer.password.as_ref().map_or("", Password::as_str);
        match user.auth_password() {
            Some(hash) if !password.is_empty() => laravel::hash::check(password, hash).await,
            _ => false,
        }
    } else {
        let provider = match answer.provider.as_deref() {
            Some(id) => enabled.iter().find(|provider| provider.id() == id),
            None => enabled.first(),
        };
        let code = answer.code.as_deref().unwrap_or_default();
        let session_id = session.id();
        match provider {
            Some(provider) if !code.is_empty() => {
                provider
                    .verify(Challenge::new(&user, &panel.path, &session_id), code)
                    .await?
            }
            _ => false,
        }
    };
    if !confirmed {
        for (key, limit) in &buckets {
            rate_limit::hit(key, *limit).await?;
        }
        dispatch_security(PasswordConfirmationFailed {
            panel: panel.path.to_string(),
            actor,
            ip,
        })
        .await;
        let key = match field {
            "password" => "auth.password_confirmation.invalid",
            _ => "auth.multi_factor.challenge.invalid",
        };
        return Err(InvalidInput::new().with(field, panel.trans(key, &[])).into());
    }

    rate_limit::clear(&buckets[0].0).await?;
    confirmation::confirm(session, &user)?;
    mfa::forget(session);
    dispatch_security(PasswordConfirmed {
        panel: panel.path.to_string(),
        actor,
        ip,
    })
    .await;
    Ok(Redirect::intended(dashboard::show::<U, I>, ()))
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
