use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::Panel;
use crate::http::PanelUser;
use crate::http::handlers::dashboard;

const LOGIN_LIMIT: Limit = Limit::per_minute(5);

#[laravel::input]
#[validate(anyone)]
pub struct Credentials {
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// The login page, with a "Forgot password?" link when the panel has a
/// [`password_reset`](Panel::password_reset).
pub async fn show_login<U: PanelUser>(panel: Inject<Panel<U>>) -> Page {
    inertia::render(
        "Halogen/Auth/Login",
        props! { canResetPassword => panel.password_reset.is_some() },
    )
    .without_ssr()
}

pub async fn login<U: PanelUser>(
    panel: Inject<Panel<U>>,
    auth: Auth<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    request.load_input().await?;
    let credentials = request.parse::<Credentials>();
    let input: Map<String, Value> = request.parse()?;
    Rules::new()
        .field(U::LOGIN_FIELD, [Rule::required(), Rule::string()])
        .field("password", [Rule::required(), Rule::string()])
        .validate(&input)
        .await?;
    let credentials = credentials?;
    let login = input.get(U::LOGIN_FIELD).and_then(Value::as_str).unwrap_or_default();

    let key = format!("halogen.login:{}|{}", login.to_lowercase(), request.ip());
    rate_limit::check(&key, LOGIN_LIMIT).await??;
    let user = match auth.validate(login, &credentials.password).await? {
        Some(user) if panel.access.check(&user).await?.allowed() => user,
        _ => {
            rate_limit::hit(&key, LOGIN_LIMIT).await?;
            return Err(InvalidInput::new()
                .with(U::LOGIN_FIELD, panel.trans("auth.login.failed", &[]))
                .into());
        }
    };
    rate_limit::clear(&key).await?;

    auth.login(&user).remember(credentials.remember).await?;
    Ok(Redirect::intended(dashboard::show::<U>, ()))
}

pub async fn logout<U: PanelUser>(panel: Inject<Panel<U>>, auth: Auth<U>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia::clear_history()?;
    Ok(Redirect::to(panel.login_url()))
}
