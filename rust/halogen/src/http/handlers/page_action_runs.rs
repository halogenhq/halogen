use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::action::QueuedRun;
use crate::action::run::RunInput;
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
    request: Request,
) -> laravel::Result<Response> {
    let input: Map<String, Value> = request.json()?;
    let (page, actions) = panel.find_page_actions::<P>()?;
    page.authorize(&user).await?.authorize()?;
    let transactions = panel.writes.database_transactions;
    let input = RunInput::sent(input, Precognition::current());
    let checks = input.is_check();
    let mut ran = actions.run(&user, page.slug(), &action, input, transactions).await;
    // The run goes back to the page that it came from, or to its own page for a request that names none.
    let page_url = request
        .header("referer")
        .is_none()
        .then(|| panel.url(format!("/{}", page.slug()).trim_end_matches('/')));
    if !checks
        && let Ok(result) = &mut ran
        && let Some(pending) = result.take_pending_queue()
    {
        let run =
            QueuedRun::page(&user, (page.slug(), &action, &pending.label), pending.input).options(pending.options);
        let queued = crate::action::queued::dispatch(&user, run).await;
        let result = super::bulk_action_runs::queued_result(&panel, &pending.label, queued)?;
        return result.back_to(page_url).respond(&*panel, None);
    }
    respond(&*panel, ran.map(|result| result.back_to(page_url)))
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
