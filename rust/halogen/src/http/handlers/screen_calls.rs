// A screen of a conversation's call, which nobody saved, read again as the viewer each time from what the model wrote.
// Another user's conversation, or a call that isn't a screen, is a `404`.

use laravel::inertia::{self, Page, Props};
use laravel::prelude::*;
use laravel::session::Session;

use crate::ai::tools::Toolbox;
use crate::ai::{Grant, Scope};
use crate::assistant::conversation::Assisted;
use crate::auth::impersonation;
use crate::resource::key_segment;
use crate::schema::{PageComponent, Screen, ScreenPartData, ScreenSource};
use crate::screens::{Resolved, UNAVAILABLE, resolve, resolve_part, show, view};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((conversation, call))): Params<Segments<(String, String)>>,
) -> laravel::Result<Page> {
    let screen = called(&panel, &user, &session, &conversation, &call).await?;
    let grant = Grant::new(Scope::ALL);
    let toolbox = Toolbox {
        panel: &panel,
        user: &user,
        grant: &grant,
        actions: &[],
    };
    let (parts, faults) = resolve(&toolbox, &screen).await?;
    let url = format!(
        "{}/assistant/conversations/{}/calls/{}/screen",
        panel.base_path(),
        key_segment(&conversation),
        key_segment(&call)
    );
    let unavailable = panel.trans(UNAVAILABLE, &[]);
    let mut view = view(&screen, &parts, &faults, &unavailable, |index| format!("{url}/{index}"));
    view.url = Some(url);
    let source = ScreenSource {
        conversation_id: conversation,
        tool_call_id: call,
    };
    Ok(inertia::render(
        PageComponent::ScreensShow,
        Props::new().with("view", view).with("source", source),
    ))
}

pub(crate) async fn part<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((conversation, call, part))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<ScreenPartData>> {
    // A route's parameters are text, so the part's index is read here.
    let part: usize = part.parse().map_err(|_| laravel::abort(404))?;
    let screen = called(&panel, &user, &session, &conversation, &call).await?;
    let grant = Grant::new(Scope::ALL);
    let toolbox = Toolbox {
        panel: &panel,
        user: &user,
        grant: &grant,
        actions: &[],
    };
    let query = request.uri().query().unwrap_or_default();
    match resolve_part(&toolbox, &screen, part, query).await? {
        Some(Resolved::Data { data, .. }) => Ok(Json(data)),
        _ => Err(laravel::abort(404)),
    }
}

// The screen that the call `call` of the user's conversation `conversation` showed, as the model wrote it.
pub(crate) async fn called<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    session: &Session,
    conversation: &str,
    call: &str,
) -> laravel::Result<Screen> {
    let assisted = Assisted::of(panel.erased(), user.clone(), impersonation::is_impersonating(session)).await?;
    let record = assisted.call(conversation, call).await?;
    if record.tool_name != show::NAME {
        return Err(laravel::abort(404));
    }
    serde_json::from_value(serde_json::Value::Object(record.input)).map_err(|_| laravel::abort(404))
}
