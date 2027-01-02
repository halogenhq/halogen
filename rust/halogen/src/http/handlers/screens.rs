// A screen is read again as each viewer opens it, through the reads of the assistant's tools, so a shared one never shows
// what the viewer may not read. Only its owner changes it. Tenants keep theirs apart.

use laravel::inertia::{self, Page, Props};
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::{InvalidInput, Rule, Rules, Sometimes};

use crate::accounts::impersonation;
use crate::ai::Grant;
use crate::ai::Scope;
use crate::ai::tools::Toolbox;
use crate::form::Wording;
use crate::http::handlers::screen_calls::called;
use crate::panel::AnyPanel;
use crate::schema::{PageComponent, SavedScreen, Status};
use crate::screens::{NewScreen, ScreenChanges, Screens, StoredScreen, UNAVAILABLE, base_url, place, resolve, view};
use crate::tenancy::Segments;
use crate::{Notification, Panel, PanelId, PanelUser};

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StoreScreen {
    copy: Option<String>,
    source: Option<Source>,
    title: Option<String>,
}

impl StoreScreen {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules
            .field("copy", [words.rule("validation.max.string", Rule::max_length(26))])
            .field(
                "title",
                [
                    words.rule("validation.required", Rule::filled()),
                    words.rule("validation.max.string", Rule::max_length(120)),
                ],
            ))
    }
}

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub(crate) struct Source {
    #[validate(required, max_length(26))]
    conversation_id: String,
    #[validate(required, max_length(255))]
    tool_call_id: String,
}

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct UpdateScreen {
    title: Sometimes<String>,
    shared: Sometimes<bool>,
    pinned: Sometimes<bool>,
    source: Option<Source>,
}

impl UpdateScreen {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "title",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.max.string", Rule::max_length(120)),
            ],
        ))
    }
}

pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Page> {
    let store = admitted(&panel, &user, &session).await?;
    let base = base_url(&panel);
    let screens: Vec<SavedScreen> = store
        .screens(&user, &place(&panel))
        .await?
        .into_iter()
        .map(|screen| saved(&panel, &base, screen))
        .collect::<laravel::Result<_>>()?;
    Ok(inertia::render(
        PageComponent::ScreensIndex,
        Props::new().with("screens", screens),
    ))
}

// A call's screen, which the user's conversation showed, or a copy of a screen that they may open, is theirs alone,
// private and unpinned, with its queries, which resolve for each viewer as the original's do. A call that isn't the
// user's, or a screen that they may not open, is a `404`.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Valid(input): Valid<StoreScreen>,
) -> laravel::Result<Redirect> {
    let store = admitted(&panel, &user, &session).await?;
    let (title, screen) = match (input.copy, input.source) {
        (Some(copy), None) => {
            let original = store
                .screen(&user, &place(&panel), &copy)
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            (original.title, original.screen)
        }
        (None, Some(source)) => {
            let screen = called(&panel, &user, &session, &source.conversation_id, &source.tool_call_id).await?;
            (screen.title.clone(), screen)
        }
        _ => {
            return Err(InvalidInput::new()
                .with("source", "Save a call's screen, or copy a saved one, not both.")
                .into());
        }
    };
    let screen = NewScreen {
        title: input.title.map_or(title, |title| title.trim().to_owned()),
        screen,
        shared: false,
        pinned: false,
    };
    let id = store.create(&user, &place(&panel), screen).await?;
    notify(&panel, "screens.saved")?;
    Ok(Redirect::to(format!("{}/screens/{id}", base_url(&panel))))
}

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Page> {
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
    let (parts, faults) = resolve(&toolbox, &stored.screen).await?;
    let base = base_url(&panel);
    let url = format!("{base}/screens/{id}");
    let mut view = view(
        &stored.screen,
        &parts,
        &faults,
        &panel.trans(UNAVAILABLE, &[]),
        |index| format!("{url}/{index}"),
    );
    view.title.clone_from(&stored.title);
    view.url = Some(url);
    let saved = saved(&panel, &base, stored)?;
    Ok(inertia::render(
        PageComponent::ScreensShow,
        Props::new().with("view", view).with("saved", saved),
    ))
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
    Valid(input): Valid<UpdateScreen>,
) -> laravel::Result<Redirect> {
    let (store, stored) = owned(&panel, &user, &session, &id).await?;
    let shared = input.shared.present().copied();
    // A write that leaves the screen shared takes the ability: a share, and a new title, screen or pin of a screen that
    // the team sees, which its owner shared before losing it. A withdrawal, and a change of a private screen, don't.
    if shared.unwrap_or(stored.shared) && !assistant(&panel)?.can_share_screens(&user).await? {
        return Err(laravel::abort(403));
    }
    let screen = match &input.source {
        Some(source) => Some(called(&panel, &user, &session, &source.conversation_id, &source.tool_call_id).await?),
        None => None,
    };
    let replaced = screen.is_some();
    let changes = ScreenChanges {
        title: input.title.present().map(|title| title.trim().to_owned()),
        screen,
        shared,
        pinned: input.pinned.present().copied(),
    };
    store.update(&user, &place(&panel), &id, changes).await?;
    notify(&panel, if replaced { "screens.replaced" } else { "screens.saved" })?;
    Ok(Redirect::to(format!("{}/screens/{id}", base_url(&panel))))
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Redirect> {
    let (store, _) = owned(&panel, &user, &session, &id).await?;
    store.delete(&user, &place(&panel), &id).await?;
    notify(&panel, "screens.deleted")?;
    Ok(Redirect::to(format!("{}/screens", base_url(&panel))))
}

// The panel's screens, with the screen `id` when the user owns it: another user's that they may open is a `403`, and one
// that they may not a `404`.
async fn owned<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    session: &Session,
    id: &str,
) -> laravel::Result<(Screens<U>, StoredScreen<U>)> {
    let store = admitted(panel, user, session).await?;
    match store.screen(user, &place(panel), id).await? {
        Some(screen) if screen.is_own => Ok((store, screen)),
        Some(_) => Err(laravel::abort(403)),
        None => Err(laravel::abort(404)),
    }
}

fn assistant<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<&crate::assistant::Assistant<U>> {
    panel.ai.assistant.as_ref().ok_or_else(|| laravel::abort(404))
}

// The panel's screens, for a user who may open its assistant, and never while an admin acts as them, as the assistant
// isn't.
pub(crate) async fn admitted<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    session: &Session,
) -> laravel::Result<Screens<U>> {
    let store = panel.ai.screens.clone().ok_or_else(|| laravel::abort(404))?;
    if impersonation::is_impersonating(panel, session) || !assistant(panel)?.admits(user).await? {
        return Err(laravel::abort(404));
    }
    Ok(store)
}

fn saved<U: PanelUser>(panel: &AnyPanel<U>, base: &str, screen: StoredScreen<U>) -> laravel::Result<SavedScreen> {
    let owner = screen
        .owner
        .as_ref()
        .map(|owner| crate::discussions::mentions::shown(panel, owner))
        .transpose()?;
    Ok(SavedScreen {
        url: format!("{base}/screens/{}", screen.id),
        id: screen.id,
        title: screen.title,
        updated_at: screen.updated_at.to_string(),
        description: screen.screen.description,
        is_own: screen.is_own,
        owner,
        pinned: screen.pinned,
        shared: screen.shared,
    })
}

fn notify<U: PanelUser>(panel: &AnyPanel<U>, key: &str) -> laravel::Result<()> {
    Notification::new(panel.trans(key, &[])).status(Status::Success).send()
}
