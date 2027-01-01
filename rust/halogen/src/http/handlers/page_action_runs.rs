use laravel::prelude::*;
use serde_json::{Map, Value};

use super::action_runs::{DOWNLOAD_LIFETIME_MINUTES, PendingDownload};
use crate::action::QueuedRun;
use crate::action::files::{RanAt, keep_files};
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
    keep_files(false);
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
        let result = super::bulk_action_runs::queued_result(queued)?;
        return result.back_to(page_url).respond(&*panel, None);
    }
    if !checks
        && let Ok(result) = &mut ran
        && let Some(input) = result.take_pending_download()
    {
        let pending = PendingDownload {
            path: format!("{}/actions", page.slug()),
            action,
            input,
            ..PendingDownload::default()
        };
        let params = crate::tenancy::with_tenant([("token", pending.keep(&user).await?)]);
        let lifetime = DOWNLOAD_LIFETIME_MINUTES.minutes();
        let link = laravel::url::temporary_signed_route(downloads::show::<P, I>, lifetime, params)?;
        return Ok(laravel::inertia::location(link)?.into_response());
    }
    let ran = match ran {
        Ok(result) => {
            let ran_at = (RanAt::page(page.slug()), &*action);
            result.back_to(page_url).with_file(&panel, &user, ran_at).await
        }
        Err(error) => Err(error),
    };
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
        Err(error) => refuse(error),
    }
}

// What a download's link answers with `ran`.
pub(super) fn respond_file<U: PanelUser>(
    panel: &AnyPanel<U>,
    ran: laravel::Result<ActionResult>,
) -> laravel::Result<Response> {
    match ran {
        Ok(result) => result.respond_file(panel),
        Err(error) => refuse(error),
    }
}

// A client error that names what stands in the way shows as a toast, and any other as its page.
fn refuse(error: laravel::Error) -> laravel::Result<Response> {
    let status = error.status();
    if !status.is_client_error()
        || [
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
            StatusCode::UNPROCESSABLE_ENTITY,
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::LOCKED,
        ]
        .contains(&status)
    {
        return Err(error);
    }
    Notification::new(laravel::errors::public_message(&error))
        .status(Status::Danger)
        .send()?;
    Ok(Redirect::back().into_response())
}

pub(crate) mod downloads {
    use super::*;
    use crate::action::start_download;

    pub(crate) async fn show<P: PanelPage, I: PanelId>(
        panel: Inject<Panel<P::User, I>>,
        Authenticated(user): Authenticated<P::User>,
        Params(Segments(token)): Params<Segments<String>>,
    ) -> laravel::Result<Response> {
        let (page, actions) = panel.find_page_actions::<P>()?;
        page.authorize(&user).await?.authorize()?;
        let pending = PendingDownload::claim(&user, &format!("{}/actions", page.slug()), &token).await?;
        let transactions = panel.writes.database_transactions;
        start_download();
        let input = RunInput::new(pending.input);
        let ran = actions
            .run(&user, page.slug(), &pending.action, input, transactions)
            .await;
        respond_file(&*panel, ran)
    }
}
