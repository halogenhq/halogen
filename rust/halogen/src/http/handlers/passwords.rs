use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::accounts::current_password::throttle_current_password;
use crate::events::{PasswordChanged, dispatch_security};
use crate::form::Wording;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct UpdatePassword {
    current_password: Password,
    password: Password,
}

impl UpdatePassword {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field(
                "current_password",
                [
                    words.rule("validation.required", Rule::required()),
                    words.rule("validation.current_password", Rule::current_password()),
                ],
            )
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

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    throttle_current_password(&panel, &user).await?;
    request.load_input().await?;
    let form: UpdatePassword = request.validate().await?;
    auth.update_password(&form.password).await?;
    dispatch_security(PasswordChanged {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Notification::new(panel.trans("auth.profile.password.updated", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
