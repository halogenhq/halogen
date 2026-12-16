use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::form::fields::rich_editor::Content;
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::schema::{RichEditorBlockForm, RichEditorBlockPreview, SelectOption};
use crate::tenancy::Segments;
use crate::{Panel, PanelUser};

async fn editor<U: PanelUser>(panel: &AnyPanel<U>, user: &U, slug: &str, field: &str) -> laravel::Result<Content> {
    let resource = panel.resource_at(user, slug).await?;
    let (_, access) = resource.schema().form_for(user).await?;
    if access.is_hidden(field) {
        return Err(laravel::abort(403));
    }
    if !resource.authorization().can_view_any(Some(user)).await? && !resource.authorization().can_create(user).await? {
        return Err(laravel::abort(403));
    }
    resource
        .schema()
        .form_fields()
        .into_iter()
        .find(|candidate| candidate.name() == field)
        .and_then(|field| field.upload()?.content().cloned())
        .ok_or_else(|| laravel::abort(404))
}

pub(crate) async fn mentions<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field))): Params<Segments<(String, String)>>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let content = editor(&panel, &user, &slug, &field).await?;
    let search = content.mention_search().ok_or_else(|| laravel::abort(404))?;
    let related = panel.resource_of(search.model).ok_or_else(|| laravel::abort(403))?;
    if !related.authorization().can_view_any(Some(&user)).await? {
        return Err(laravel::abort(403));
    }
    let term = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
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
) -> laravel::Result<Json<RichEditorBlockForm>> {
    let content = editor(&panel, &user, &slug, &field).await?;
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
    Json(values): Json<Map<String, Value>>,
) -> laravel::Result<Json<RichEditorBlockPreview>> {
    let content = editor(&panel, &user, &slug, &field).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    Ok(Json(block.preview(values).await?))
}

// The config isn't checked against the block's form, whose rules are for a block as the user inserts it.
pub(crate) async fn stored_block_preview<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, block))): Params<Segments<(String, String, String)>>,
    Json(config): Json<Value>,
) -> laravel::Result<Json<RichEditorBlockPreview>> {
    let content = editor(&panel, &user, &slug, &field).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    Ok(Json(block.stored_preview(&config).await?))
}
