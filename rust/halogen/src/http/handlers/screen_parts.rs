use laravel::prelude::*;
use laravel::session::Session;

use super::screens::admitted;
use crate::ai::tools::Toolbox;
use crate::ai::{Grant, Scope};
use crate::schema::ScreenPartData;
use crate::screens::{Resolved, place, resolve_part};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

// A part's data, read again as the viewer each time. A part with a fault, which the page shows as a notice, has none.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((id, part))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<ScreenPartData>> {
    // A route's parameters are text, so the part's index is read here.
    let part: usize = part.parse().map_err(|_| laravel::abort(404))?;
    let store = admitted(&panel, &user, &session).await?;
    let stored = store
        .screen(&user, &place(&panel), &id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let grant = Grant::new(Scope::ALL);
    let toolbox = Toolbox {
        panel: &panel,
        user: &user,
        grant: &grant,
        actions: &[],
    };
    let query = request.uri().query().unwrap_or_default();
    match resolve_part(&toolbox, &stored.screen, part, query).await? {
        Some(Resolved::Data { data, .. }) => Ok(Json(data)),
        _ => Err(laravel::abort(404)),
    }
}
