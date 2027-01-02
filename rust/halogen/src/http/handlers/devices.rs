use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::accounts::current_password::throttle_current_password;
use crate::accounts::{confirmation, impersonation};
use crate::events::{OtherDevicesLoggedOut, dispatch_security};
use crate::form::Wording;
use crate::{Notification, Panel, PanelId, PanelUser, Status};

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct LogOutOtherDevices {
    password: Password,
}

impl LogOutOtherDevices {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "password",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.current_password", Rule::current_password()),
            ],
        ))
    }
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    mut request: Request,
) -> laravel::Result<Redirect> {
    if impersonation::is_impersonating(&panel, request.session()?) {
        let denial = panel.trans("auth.devices.impersonating", &[]);
        return Err(laravel::abort_with(StatusCode::FORBIDDEN, denial));
    }
    if confirmation::password_of(&panel, &user).is_none() {
        return Err(laravel::abort(404));
    }
    throttle_current_password(&panel, &user).await?;
    request.load_input().await?;
    let form: LogOutOtherDevices = request.validate().await?;
    auth.logout_other_devices(&form.password).await?;
    dispatch_security(OtherDevicesLoggedOut {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    })
    .await;
    Notification::new(panel.trans("auth.devices.logged_out", &[]))
        .status(Status::Success)
        .send()?;
    Ok(Redirect::back())
}
