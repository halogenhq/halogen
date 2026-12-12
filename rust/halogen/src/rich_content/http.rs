//! The routes of a resource form's rich editor: the records that its mentions search, and the form
//! and the previews of each of its custom blocks.

use laravel::prelude::*;
use serde_json::{Map, Value};

use crate::Panel;
use crate::PanelId;
use crate::form::fields::rich_editor::Content;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::schema::{RichEditorBlockForm, RichEditorBlockPreview, SelectOption};
use crate::tenancy::Segments;

/// The rich content of the editor `field` of the resource `slug`'s form, which `user` sees and may
/// use: a `403` when the field is hidden from them or the resource's policy allows them neither to
/// `view_any` nor to `create` its records, and a `404` without such an editor.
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

/// The records that a rich editor's mentions offer: `GET {panel}/{resource}/fields/{field}/mentions?search=ann`
/// answers `[{ "value", "label" }]`, the records of the mentioned model's resource in the panel, in
/// its query scope, whose search columns contain the search. Its policy must allow the user to
/// `view_any` them, or it is a `403`, as it is without such a resource.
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

/// The form of a rich editor's custom block: `GET {panel}/{resource}/fields/{field}/blocks/{block}`
/// answers the block's modal, its label and its form. A block that the editor doesn't declare is a
/// `404`.
pub(crate) async fn block_form<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, field, block))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<Json<RichEditorBlockForm>> {
    let content = editor(&panel, &user, &slug, &field).await?;
    let block = content.block(&block).ok_or_else(|| laravel::abort(404))?;
    Ok(Json(RichEditorBlockForm {
        heading: block.label(),
        form: block.form().await?,
    }))
}

/// The preview of a rich editor's custom block: `POST {panel}/{resource}/fields/{field}/blocks/{block}`
/// with the form's values validates them with the form's rules, a `422` with the errors by field
/// when they fail, and answers the config that the content stores and the HTML that the editor
/// shows.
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

/// The preview of a custom block that the content already holds: `POST
/// {panel}/{resource}/fields/{field}/blocks/{block}/preview` with the block's stored config answers
/// the config as a save keeps it and the HTML that the editor shows. The config isn't checked
/// against the block's form, whose rules are for a block as the user inserts it, so a meetup card
/// keeps its preview once its meetup has started. A config that doesn't decode into the block is a
/// `422`, and a block that the editor doesn't declare is a `404`.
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
