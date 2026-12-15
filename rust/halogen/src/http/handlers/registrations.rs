//! The panel's registration, which [`Panel::registration`] adds: guests sign up through the page
//! `P`'s form, and its [`register`](Registration::register) creates the user.

use laravel::auth::{Auth, Authenticatable};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidationError};
use serde_json::{Map, Value};

use crate::auth::{AuthSlugs, NewAccount, Registration, RegistrationFields, validate};
use crate::events::{Registered, dispatch_security};
use crate::form::Form;
use crate::http::handlers::auth::throttled;
use crate::http::handlers::{dashboard, verification};
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::{Panel, auth};
use crate::{PanelId, PanelUser};

/// Sign-ups from one IP address, as in Filament's `Register`.
const IP_LIMIT: Limit = Limit::per_minute(2);

/// Sign-ups with one login, from any address.
const LOGIN_LIMIT: Limit = Limit::per_minute(2);

/// Adds the guest routes of the registration page `P`, at the panel's registration slug.
pub(crate) fn routes<P: Registration, I: PanelId>(route: &mut Router, slugs: &AuthSlugs) {
    let path = format!("/{}", slugs.registration);
    route.get(&path, create::<P, I>);
    route.post(&path, store::<P, I>);
}

#[laravel::input]
#[validate(anyone)]
pub(crate) struct NewPassword {
    #[validate(required, password, confirmed)]
    password: Password,
}

/// The sign-up page, `GET {panel}/register`, with its form and a link to the login: the panel's, or
/// with [`without_login`](Panel::without_login) its own path, where the application's login page
/// takes a returning user.
pub(crate) async fn create<P: Registration, I: PanelId>(panel: Inject<Panel<P::User, I>>) -> Page {
    inertia::render(
        PageComponent::AuthRegister,
        props! {
            form => form::<P>(&panel).to_schema(),
            url => url(&panel),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
}

/// Signs a guest up, `POST {panel}/register`: the form's fields, and the password against its
/// confirmation and the password rules, are validated together, so that every error shows at once,
/// then the page's [`register`](Registration::register) creates the user, whom the panel logs in. With [`email_verification`](Panel::email_verification),
/// the prompt follows and sends the new address a link, and the panel stays closed until it is
/// opened, after which the link's page returns the user to the panel's home. Over the limit of the
/// address or of the login, the login field names the seconds to wait.
pub(crate) async fn store<P: Registration, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    auth: Auth<P::User>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let login_field = <P::User as Authenticatable>::LOGIN_FIELD;
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let login = input.get(login_field).and_then(Value::as_str).unwrap_or_default();
    let ip = request.ip().to_string();
    for (key, limit) in [
        (format!("halogen.registration.ip:{}|{ip}", panel.path), IP_LIMIT),
        (
            format!("halogen.registration:{}|{}", panel.path, login.trim().to_lowercase()),
            LOGIN_LIMIT,
        ),
    ] {
        if let Err(too_many) = rate_limit::attempt(&key, limit).await? {
            return Err(throttled(&panel, login_field, &too_many));
        }
    }
    // Validated first, so that the passwords stay out of the input flashed back with the errors.
    let password = request.validate::<NewPassword>().await;
    let form = validate(&form::<P>(&panel), input).await;
    let (NewPassword { password }, (data, values)) = match (password, form) {
        (Ok(password), Ok(form)) => (password, form),
        (password, form) => return Err(every_error(form.err(), password.err())),
    };
    let text = |key: &str| values.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let account = NewAccount {
        name: text(auth::registration::NAME),
        login: text(login_field),
        password,
        data,
    };
    let user = P::register(account, &request).await?;
    auth.login(&user).await?;
    dispatch_security(Registered {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip,
    })
    .await;
    let home = laravel::url::route(dashboard::show::<P::User, I>, ())?;
    if panel.auth.verification.is_some() {
        let session = request.session()?;
        session.put(verification::SEND_LINK, true);
        // The application's page that the link opens returns to the intended page, which the user
        // never asked for on their way from the sign-up to the prompt.
        session.put("url.intended", home);
        return Ok(Redirect::to(panel.url("/verify-email")));
    }
    Ok(Redirect::to(home))
}

/// The form's errors and the password's together, so that the guest sees every field to fix at
/// once, or the first failure that isn't a field's, such as a check that couldn't run.
fn every_error(form: Option<laravel::Error>, password: Option<ValidationError>) -> laravel::Error {
    let mut errors = InvalidInput::new();
    for error in form.into_iter().chain(password.map(laravel::Error::from)) {
        let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
            return error;
        };
        for (field, messages) in invalid.errors() {
            for message in messages {
                errors.add(field.clone(), message.clone());
            }
        }
    }
    errors.into()
}

/// The registration page `P`'s form, in the request's locale.
fn form<P: Registration>(panel: &AnyPanel<P::User>) -> Form<P::Data> {
    P::form(Form::new().columns(1), RegistrationFields::new(panel))
}

/// Where the sign-up form posts.
pub(crate) fn url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.url(&format!("/{}", panel.auth.slugs.registration))
}
