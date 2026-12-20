use laravel::auth::events as laravel_events;
use laravel::auth::{Auth, Authenticatable};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
use serde_json::{Map, Value};

use crate::auth::{AuthSlugs, NewAccount, Registration, RegistrationFields, confirmation, login_key, validate};
use crate::events::{Registered, dispatch_reported, dispatch_security};
use crate::form::{Form, FormSpec, Wording};
use crate::http::handlers::auth::throttled;
use crate::http::handlers::{dashboard, verification};
use crate::http::network::ip_network;
use crate::http::precognition::Precognition;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::{Write, WriteKind};
use crate::schema::PageComponent;
use crate::{Panel, auth};
use crate::{PanelId, PanelUser};

const NETWORK_LIMIT: Limit = Limit::per_minute(2);

const LOGIN_LIMIT: Limit = Limit::per_minute(2);

pub(crate) fn routes<P: Registration, I: PanelId>(route: &mut Router, slugs: &AuthSlugs) {
    let path = format!("/{}", slugs.registration);
    route.get(&path, create::<P, I>);
    route.post(&path, store::<P, I>);
}

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub(crate) struct NewPassword {
    password: Password,
}

impl NewPassword {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "password",
            [
                words.rule("validation.required", Rule::required()),
                Rule::password(),
                words.rule("validation.confirmed", Rule::confirmed()),
            ],
        ))
    }
}

pub(crate) async fn create<P: Registration, I: PanelId>(panel: Inject<Panel<P::User, I>>) -> Page {
    let form = form::<P>(&panel).to_schema();
    inertia::render(
        PageComponent::AuthRegister,
        props! {
            iconNodes => icon_nodes::of(&form),
            form,
            url => url(&panel),
            loginUrl => panel.login_url(),
        },
    )
    .without_ssr()
}

// The form's fields and the password are validated together, so that every error shows at once.
pub(crate) async fn store<P: Registration, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    auth: Auth<P::User>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    let login_field = <P::User as Authenticatable>::LOGIN_FIELD;
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let login = input.get(login_field).and_then(Value::as_str).unwrap_or_default();
    for (key, limit) in [
        (
            format!("halogen.registration.ip:{}|{}", panel.path, ip_network(&request)),
            NETWORK_LIMIT,
        ),
        (
            format!("halogen.registration:{}|{}", panel.path, login_key(login)),
            LOGIN_LIMIT,
        ),
    ] {
        if let Err(too_many) = rate_limit::attempt(&key, limit).await? {
            return Err(throttled(&panel, login_field, &too_many));
        }
    }
    // Validated first, so that the passwords stay out of the input flashed back with the errors.
    let password = request.validate::<NewPassword>().await;
    let form = validate(
        &form::<P>(&panel),
        Write::sent(WriteKind::Form, input, Precognition::current()),
    )
    .await;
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
    dispatch_reported(laravel_events::Registered { user: user.clone() }).await;
    auth.login(&user).await?;
    confirmation::record_login(request.session()?, &user)?;
    dispatch_security(Registered {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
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

// The form words a blank password, so its message wins over the password rules' own. A confirmation fails on the
// password, as Laravel's `confirmed` rule reports it.
fn every_error(form: Option<laravel::Error>, password: Option<ValidationError>) -> laravel::Error {
    let mut errors = InvalidInput::new();
    for error in form.into_iter().chain(password.map(laravel::Error::from)) {
        let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
            return error;
        };
        let named: Vec<String> = errors.errors().keys().cloned().collect();
        for (field, messages) in invalid.errors() {
            if field == "password_confirmation" || named.contains(field) {
                continue;
            }
            for message in messages {
                errors.add(field.clone(), message.clone());
            }
        }
    }
    errors.into()
}

fn form<P: Registration>(panel: &AnyPanel<P::User>) -> FormSpec {
    P::form(Form::new().columns(1), RegistrationFields::new(panel)).into()
}

pub(crate) fn url<U: PanelUser>(panel: &AnyPanel<U>) -> String {
    panel.url(&format!("/{}", panel.auth.slugs.registration))
}
