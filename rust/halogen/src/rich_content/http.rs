use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::form::fields::rich_editor::Content;
use crate::form::options::operation_of;
use crate::form::{Field, field_of_page};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::asked_text;
use crate::schema::{RichEditorBlockForm, RichEditorBlockPreview, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

/// The record that the editor's form edits, as every request of a field names it.
#[laravel::query]
pub(crate) struct Edited {
    record: Option<String>,
}

async fn editor<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
    field: &str,
    edited: &Edited,
) -> laravel::Result<Content> {
    let resource = panel.resource_at(user, slug).await?;
    let access = resource.schema().field_access(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    if !resource.authorization().can_view_any(Some(user)).await? && !resource.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    let operation = operation_of(edited.record.as_deref());
    let content = |candidate: &Field| candidate.upload().and_then(|upload| upload.content().cloned());
    let fields = resource.schema().form_fields().into_iter();
    field_of_page(
        fields.filter(|candidate| content(candidate).is_some()),
        field,
        operation,
    )
    .and_then(content)
    .ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn mentions<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    Query(edited): Query<Edited>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let content = editor(&panel, &user, &slug, &field, &edited).await?;
    let search = content.mention_search().ok_or_else(|| laravel::abort(404))?;
    let related = panel.resource_of(search.model).ok_or_else(|| laravel::abort(403))?;
    panel.authorize_offered(&user, &**related).await?;
    let term = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| asked_text(&value))
        .filter(|value| !value.is_empty());
    let mut options = search.options.clone();
    options.set_search(term.as_deref());
    Ok(Json(
        related.reads().record_options(&user, &options).await?.into_items(),
    ))
}

pub(crate) async fn block_form<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, block))): Params<Segments<(String, String, String)>>,
    Query(edited): Query<Edited>,
) -> laravel::Result<Json<RichEditorBlockForm>> {
    let content = editor(&panel, &user, &slug, &field, &edited).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    let form = block.form().await?;
    Ok(Json(RichEditorBlockForm {
        heading: block.label(),
        icon_nodes: icon_nodes::of(&form),
        form,
    }))
}

pub(crate) async fn block_preview<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, block))): Params<Segments<(String, String, String)>>,
    Query(edited): Query<Edited>,
    Json(values): Json<Map<String, Value>>,
) -> laravel::Result<Json<RichEditorBlockPreview>> {
    let content = editor(&panel, &user, &slug, &field, &edited).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    Ok(Json(block.preview(values).await?))
}

// The config isn't checked against the block's form, whose rules are for a block as the user inserts it.
pub(crate) async fn stored_block_preview<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, block))): Params<Segments<(String, String, String)>>,
    Query(edited): Query<Edited>,
    Json(config): Json<Value>,
) -> laravel::Result<Json<RichEditorBlockPreview>> {
    let content = editor(&panel, &user, &slug, &field, &edited).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    Ok(Json(block.stored_preview(&config).await?))
}
