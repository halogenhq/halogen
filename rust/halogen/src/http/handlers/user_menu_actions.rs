use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::action::AnyPanelAction;
use crate::action::run::RunInput;
use crate::http::precognition::{self, Precognition};
use crate::panel::AnyPanel;
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(action)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    run(&panel, find(&panel, &action)?, &user, input).await
}

pub(super) fn find<'a, U: PanelUser>(panel: &'a AnyPanel<U>, action: &str) -> laravel::Result<&'a AnyPanelAction<U>> {
    panel
        .user_menu_action(action)
        .filter(|_| !panel.navigation.shell.without_user_menu)
        .ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn run<U: PanelUser>(
    panel: &AnyPanel<U>,
    menu_action: &AnyPanelAction<U>,
    user: &U,
    input: Map<String, Value>,
) -> laravel::Result<Response> {
    let input = RunInput::sent(input, Precognition::current());
    let checks = input.is_check();
    let ran = menu_action.run_in(panel, user, input).await;
    if checks {
        return precognition::respond(ran);
    }
    match ran {
        Ok(result) => result.respond(panel, None),
        Err(error)
            if error.status().is_client_error()
                && ![
                    StatusCode::FORBIDDEN,
                    StatusCode::NOT_FOUND,
                    StatusCode::UNPROCESSABLE_ENTITY,
                    StatusCode::TOO_MANY_REQUESTS,
                    StatusCode::LOCKED,
                ]
                .contains(&error.status()) =>
        {
            match panel
                .notifications
                .errors
                .message(laravel::errors::public_message(&error))
            {
                Some(toast) => {
                    toast.send()?;
                    Ok(Redirect::back().into_response())
                }
                None => Err(error),
            }
        }
        Err(error) => Err(error),
    }
}
