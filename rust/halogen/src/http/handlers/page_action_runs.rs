use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::http::precognition::{self, Precognition};
use crate::page::PanelPage;
use crate::panel::AnyPanel;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{ActionResult, Notification, Panel};
use crate::{PanelId, PanelUser};

pub(crate) async fn store<P: PanelPage, I: PanelId>(
    panel: Inject<Panel<P::User, I>>,
    Authenticated(user): Authenticated<P::User>,
    Params(Segments(action)): Params<Segments<String>>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    let (page, actions) = panel.find_page_actions::<P>()?;
    page.authorize(&user).await?.authorize()?;
    let ran = crate::page::transaction(
        panel.writes.database_transactions,
        Box::pin(actions.run(&user, page.slug(), &action, input)),
    )
    .await;
    respond(&*panel, ran)
}

pub(super) fn respond<U: PanelUser>(
    panel: &AnyPanel<U>,
    ran: laravel::Result<ActionResult>,
) -> laravel::Result<Response> {
    if Precognition::current().is_some() {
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
            Notification::new(laravel::errors::public_message(&error))
                .status(Status::Danger)
                .send()?;
            Ok(Redirect::back().into_response())
        }
        Err(error) => Err(error),
    }
}
