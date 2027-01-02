// The assistant's routes. Each reads the user's conversations in the request's place through `Assisted`, which
// answers `404` for another user's, under impersonation, and where the assistant isn't the user's.

use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use crate::accounts::impersonation;
use crate::assistant::conversation::Assisted;
use crate::schema::{Conversation, ConversationMessages, ConversationPage, ToolCallRecord};
use crate::tenancy::Segments;
use crate::{Panel, PanelId, PanelUser};

#[laravel::query]
pub(crate) struct PageQuery {
    #[validate(max_length(26))]
    cursor: Option<String>,
}

async fn assisted<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: U,
    session: &Session,
) -> laravel::Result<Assisted<U>> {
    Assisted::of(panel.erased(), user, impersonation::is_impersonating(panel, session)).await
}

// A stream's request accepts `text/event-stream`, for which the framework answers invalid input with a redirect back, and
// its errors go back as JSON whatever the request accepts.
fn invalid_as_json(error: laravel::Error) -> laravel::Result<Response> {
    let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
        return Err(error);
    };
    let body = json!({ "message": invalid.to_string(), "errors": invalid });
    Ok((StatusCode::UNPROCESSABLE_ENTITY, Json(body)).into_response())
}

pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Query(query): Query<PageQuery>,
) -> laravel::Result<Json<ConversationPage>> {
    let assisted = assisted(&panel, user, &session).await?;
    Ok(Json(assisted.page(query.cursor.as_deref()).await?))
}

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    assisted(&panel, user, &session)
        .await?
        .send(None, body)
        .await
        .or_else(invalid_as_json)
}

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Json<ConversationMessages>> {
    let assisted = assisted(&panel, user, &session).await?;
    Ok(Json(assisted.show(&id).await?))
}

pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Json<Conversation>> {
    let assisted = assisted(&panel, user, &session).await?;
    Ok(Json(assisted.rename(&id, body).await?))
}

pub(crate) async fn destroy<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<StatusCode> {
    assisted(&panel, user, &session).await?.delete(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn message<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    assisted(&panel, user, &session)
        .await?
        .send(Some(&id), body)
        .await
        .or_else(invalid_as_json)
}

pub(crate) async fn approvals<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Response> {
    assisted(&panel, user, &session)
        .await?
        .approve(&id, body)
        .await
        .or_else(invalid_as_json)
}

pub(crate) async fn run<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<Response> {
    assisted(&panel, user, &session).await?.follow(&id).await
}

pub(crate) async fn stop<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments(id)): Params<Segments<String>>,
) -> laravel::Result<StatusCode> {
    assisted(&panel, user, &session).await?.stop(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn call<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
    Params(Segments((id, call))): Params<Segments<(String, String)>>,
) -> laravel::Result<Json<ToolCallRecord>> {
    let assisted = assisted(&panel, user, &session).await?;
    Ok(Json(assisted.call(&id, &call).await?))
}
