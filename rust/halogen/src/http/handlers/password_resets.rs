use laravel::auth::{Authenticatable, Passwords, ResetPasswordEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::accounts::timebox::Timebox;
use crate::accounts::{
    EMAIL, REQUEST_PASSWORD_RESET_PATH, RESET_PASSWORD_PATH, RequestPasswordReset, RequestPasswordResetFields,
    ResetPassword, ResetPasswordFields, login_key, validate,
};
use crate::events::{PasswordReset, PasswordResetRequested, dispatch_security};
use crate::form::{Form, FormSpec, Wording};
use crate::http::handlers::auth::throttled;
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::mail::Reader;
use crate::panel::AnyPanel;
use crate::resource::{Write, WriteKind};
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

const REQUEST_LIMIT: Limit = Limit::per_minute(2);

const RESET_LIMIT: Limit = Limit::per_minute(2);

pub(crate) fn routes<Q, R, I: PanelId>(route: &mut Router)
where
    Q: RequestPasswordReset,
    R: ResetPassword<User = Q::User>,
    for<'a> &'a Q::User: Into<Address>,
{
    route.get(REQUEST_PASSWORD_RESET_PATH, show_forgot_password::<Q, I>);
    route.post(REQUEST_PASSWORD_RESET_PATH, send_reset_link::<Q, I>);
    route.get(&format!("{RESET_PASSWORD_PATH}/{{token}}"), show_reset_password::<R, I>);
    route.post(RESET_PASSWORD_PATH, reset_password::<R, I>);
}

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub(crate) struct NewPassword {
    token: Option<String>,
    password: Option<Password>,
}

impl NewPassword {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field("token", [words.rule("validation.required", Rule::required())])
            .field(
                "password",
                [
                    words.rule("validation.required", Rule::required()),
                    Rule::password(),
                    words.rule("validation.confirmed", Rule::confirmed()),
                ],
            ))
    }
}

pub(crate) async fn show_forgot_password<Q: RequestPasswordReset, I: PanelId>(
    panel: Inject<Panel<Q::User, I>>,
) -> Page {
    let form = request_form::<Q>(&panel).to_schema();
    inertia::render(
        PageComponent::AuthRequestPasswordReset,
        props! {
            iconNodes => icon_nodes::of(&form),
            form,
            url => request_url(&panel),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
}

// The answer, invalid input included, waits for the panel's `timebox`, so that its time tells nothing either.
pub(crate) async fn send_reset_link<Q, I: PanelId>(
    panel: Inject<Panel<Q::User, I>>,
    passwords: Passwords<Q::User>,
    mut request: Request,
) -> laravel::Result<Redirect>
where
    Q: RequestPasswordReset,
    for<'a> &'a Q::User: Into<Address>,
{
    let timebox = Timebox::start(panel.auth.timebox);
    let key = format!("halogen.password_reset.request:{}", request.ip_network());
    if let Err(too_many) = rate_limit::attempt(&key, REQUEST_LIMIT).await? {
        return Err(throttled(&panel, EMAIL, &too_many));
    }
    let requested = request_link::<Q>(&panel, &passwords, &mut request).await;
    timebox.wait().await;
    requested?;

    Notification::new(panel.trans("auth.password_reset.request.sent", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}

async fn request_link<Q>(
    panel: &AnyPanel<Q::User>,
    passwords: &Passwords<Q::User>,
    request: &mut Request,
) -> laravel::Result<()>
where
    Q: RequestPasswordReset,
    for<'a> &'a Q::User: Into<Address>,
{
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let (data, values) = validate(
        &request_form::<Q>(panel),
        Write::sent(WriteKind::Form, input, Precognition::current()),
    )
    .await?;
    let email = validated_email(&values).await?;
    Q::authenticate(data, request).await?;
    dispatch_security(PasswordResetRequested {
        panel: panel.path.to_string(),
        email: email.to_owned(),
        ip: request.ip().to_string(),
    })
    .await;

    // A denial is an error, so that Laravel forgets the token and tells no listener of a link. It isn't reported.
    let sent = passwords
        .send_reset_link_with(email, async |user, token| {
            panel.access.rule.check(&user).await?.authorize()?;
            let url = reset_url(panel, &token, email);
            let reader = Reader::of(&user).await?;
            mail::to(&user)
                .locale(&reader.locale)
                .queue(ResetPasswordEmail { url, token })
                .await
        })
        .await;
    if let Err(error) = sent {
        laravel::report(error);
    }
    Ok(())
}

pub(crate) async fn show_reset_password<R: ResetPassword, I: PanelId>(
    panel: Inject<Panel<R::User, I>>,
    passwords: Passwords<R::User>,
    Params(token): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let query = request.uri().query().unwrap_or_default().as_bytes();
    let email = form_urlencoded::parse(query)
        .find(|(name, _)| name == EMAIL)
        .map(|(_, email)| email.into_owned())
        .unwrap_or_default();
    let is_valid = match passwords.validate(&email, &token).await? {
        Some(user) => panel.access.rule.check(&user).await?.allowed(),
        None => false,
    };
    let form = reset_form::<R>(&panel).to_schema();
    Ok(inertia::render(
        PageComponent::AuthResetPassword,
        props! {
            iconNodes => icon_nodes::of(&form),
            form,
            url => panel.url(RESET_PASSWORD_PATH),
            token,
            email,
            isExpired => !is_valid,
            requestPasswordResetUrl => request_url(&panel),
        },
    )
    .without_ssr())
}

pub(crate) async fn reset_password<R: ResetPassword, I: PanelId>(
    panel: Inject<Panel<R::User, I>>,
    passwords: Passwords<R::User>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let email = input.get(EMAIL).and_then(Value::as_str).unwrap_or_default();
    for key in [
        format!("halogen.password_reset.reset:{}", request.ip_network()),
        format!("halogen.password_reset.reset:{}", login_key(email)),
    ] {
        if let Err(too_many) = rate_limit::attempt(&key, RESET_LIMIT).await? {
            return Err(throttled(&panel, EMAIL, &too_many));
        }
    }
    // Validated first, so that the passwords stay out of the input flashed back with the errors.
    let NewPassword {
        token: Some(token),
        password: Some(password),
    } = request.validate().await?
    else {
        return Err(laravel::abort(422));
    };
    // The email is read-only, so the form keeps none: it is the link's, as the token was made for it.
    let write = Write::sent(WriteKind::Form, input.clone(), Precognition::current());
    let (data, _) = validate(&reset_form::<R>(&panel), write).await?;
    let email = validated_email(&input).await?;
    R::authenticate(data, &request).await?;

    let user = match passwords.validate(email, &token).await? {
        Some(user) if panel.access.rule.check(&user).await?.allowed() => user,
        _ => {
            return Err(InvalidInput::new()
                .with(EMAIL, panel.trans("auth.password_reset.reset.invalid", &[]))
                .into());
        }
    };
    passwords.reset(email, &token, &password).await?;
    dispatch_security(PasswordReset {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;

    Notification::new(panel.trans("auth.password_reset.reset.done", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::to(panel.login_url()))
}

pub(crate) fn request_form<Q: RequestPasswordReset>(panel: &AnyPanel<Q::User>) -> FormSpec {
    Q::form(Form::new().columns(1), RequestPasswordResetFields::new(panel)).into()
}

pub(crate) fn reset_form<R: ResetPassword>(panel: &AnyPanel<R::User>) -> FormSpec {
    R::form(Form::new().columns(1), ResetPasswordFields::new(panel)).into()
}

fn request_url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.url(REQUEST_PASSWORD_RESET_PATH)
}

async fn validated_email(input: &Map<String, Value>) -> laravel::Result<&str> {
    Rules::new()
        .field(EMAIL, [Rule::required(), Rule::string()])
        .validate(input)
        .await?;
    Ok(input.get(EMAIL).and_then(Value::as_str).unwrap_or_default())
}

fn reset_url<U: PanelUser>(panel: &AnyPanel<U>, token: &str, email: &str) -> String {
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair(EMAIL, email)
        .finish();
    panel.url(&format!("{RESET_PASSWORD_PATH}/{token}?{query}"))
}
