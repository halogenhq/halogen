use laravel::auth::Auth;
use laravel::inertia;
use laravel::prelude::*;
use laravel::session::Session;

use crate::accounts::{HasAccountDeletion, confirmation, forget_user};
use crate::events::{AccountDeleted, SecurityEvent};
use crate::macro_support::dispatch;
use crate::model_database::transaction_on;
use crate::resource::engine::deletes::in_use;
use crate::{Notification, Panel, PanelId, Status};

// The confirm page returns to the profile with it, which opens the dialog again.
const RESUME: &str = "delete_account";

pub(crate) fn routes<U: HasAccountDeletion, I: PanelId>(route: &mut Router, path: &str) {
    route.delete(path, destroy::<U, I>);
}

pub(crate) async fn destroy<U: HasAccountDeletion, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    auth: Auth<U>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    request: Request,
) -> laravel::Result<Response> {
    let deletion = panel
        .auth
        .account_deletion
        .as_ref()
        .ok_or_else(|| laravel::abort(404))?;
    if let Some(denial) = deletion.denial(&panel, &user, &session).await? {
        return Err(laravel::abort_with(StatusCode::FORBIDDEN, denial));
    }
    if !confirmation::is_noted_recent() {
        return Err(confirmation::refuse_and_resume(&panel, RESUME));
    }
    let event = AccountDeleted {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id())?,
        ip: request.ip().to_string(),
    };
    let deleted = event.clone();
    let delete = Box::pin(async move {
        let id = deleted.actor.clone();
        dispatch(deleted).await?;
        forget_user::<U>(id).await?;
        in_use(user.delete_account().await).await
    });
    transaction_on(&laravel::db::default_connection()?, delete).await?;
    event.log();
    // No other device's remember cookie finds the user any more, and logout would write their row.
    match panel.auth.guard {
        Some(_) => session.invalidate()?,
        None => auth.logout_current_device().await?,
    }
    Notification::new(panel.trans("auth.account_deletion.deleted", &[]))
        .status(Status::Success)
        .send()?;
    inertia::clear_history()?;
    panel.redirect_to_own_page(panel.login_url(), StatusCode::FOUND)
}
