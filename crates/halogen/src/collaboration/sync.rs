//! The sync route of a collaborative field's document, and its channel.
//!
//! A browser sends each update of its document to `POST {record}/fields/{field}/collaboration`,
//! which merges it into the stored draft and relays it to the document's other browsers on its
//! private channel, `halogen-collaboration.{panel}.{resource}.{key}.{field}`. A browser that joins
//! fetches the draft from `GET {record}/fields/{field}/collaboration`, as does one that hears of an
//! update too big to relay. The carets never reach the server: they travel between the browsers as
//! client events on the channel, which only those who may join it hear.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::broadcast;
use laravel::prelude::*;
use serde_json::{Map, Value};

use super::drafts::{Document, PanelDrafts};
use crate::broadcast::{is_connected, key_text, panel_segment, segment};
use crate::http::PanelUser;
use crate::resource::FormRecord;
use crate::schema::{CollaborationAccepted, CollaborationSync, CollaborationUpdate, CollaborationUpdated, Operation};
use crate::{Panel, Resource};

/// The message that relays an update on the document's channel.
pub(crate) const UPDATED: &str = "halogen.collaboration";

/// The largest update that a broadcast relays, whose request to Reverb's HTTP API stays under its
/// 10,000-byte default with the base64 and the envelope (`docs/research/collaborative-text-transport-2026-12-08.md`).
/// A bigger one is relayed without its bytes, and each browser fetches it.
const MAX_RELAYED: usize = 6_000;

/// How many times an update is merged again into a draft that another update changed meanwhile.
const MERGE_ATTEMPTS: usize = 5;

/// What the document's draft holds beyond the browser's state vector, `?state_vector=` in base64, or
/// all of it without one: `{ "update" }`, `null` before the document has a draft.
pub(crate) async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, record, field)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Json<CollaborationSync>> {
    let (drafts, resource, key) = join(&panel, &user, &slug, &record, &field).await?;
    let document = Document {
        panel: &panel.path,
        resource: resource.slug(),
        key: &key,
        field: &field,
    };
    let Some(draft) = drafts.find(&document).await? else {
        return Ok(Json(CollaborationSync { update: None }));
    };
    let state_vector = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(name, _)| name == "state_vector")
        .map(|(_, value)| decode(&value))
        .transpose()?;
    let update = match state_vector {
        Some(state_vector) => yrs::diff_updates_v1(&draft.state, &state_vector).map_err(|_| invalid())?,
        None => draft.state,
    };
    Ok(Json(CollaborationSync {
        update: Some(STANDARD.encode(update)),
    }))
}

/// Merges `{ "update", "initial" }` into the document's draft, and relays it to the others: an initial
/// update starts the draft, unless another browser started it first. Answers whether the draft took
/// the update; one that it didn't take tells the browser to sync again. An update that isn't one of
/// Yjs's is a `422`.
pub(crate) async fn update<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, record, field)): Params<(String, String, String)>,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Json<CollaborationAccepted>> {
    let (drafts, resource, key) = join(&panel, &user, &slug, &record, &field).await?;
    let sent: CollaborationUpdate = serde_json::from_value(Value::Object(body)).map_err(|_| invalid())?;
    let update = decode(&sent.update)?;
    yrs::encode_state_vector_from_update_v1(&update).map_err(|_| invalid())?;
    let document = Document {
        panel: &panel.path,
        resource: resource.slug(),
        key: &key,
        field: &field,
    };
    let accepted = match sent.initial {
        true => drafts.create(&document, update.clone()).await?,
        false => merge(drafts, &document, &update).await?,
    };
    if accepted && is_connected(&panel) {
        relay(&document, &update).await;
    }
    Ok(Json(CollaborationAccepted { accepted }))
}

/// Merges `update` into the document's draft, again over a draft that another update changed since
/// it was read. Whether the draft took it: not when it is gone, as a prune leaves it.
async fn merge(drafts: &dyn PanelDrafts, document: &Document<'_>, update: &[u8]) -> laravel::Result<bool> {
    for _ in 0..MERGE_ATTEMPTS {
        let Some(draft) = drafts.find(document).await? else {
            return Ok(false);
        };
        let merged = yrs::merge_updates_v1([draft.state.as_slice(), update]).map_err(|_| invalid())?;
        if drafts.replace(document, draft.version, merged).await? {
            return Ok(true);
        }
    }
    Err(laravel::Error::msg(format!(
        "the draft of `{}` of the record `{}` changed under {MERGE_ATTEMPTS} merges in a row",
        document.field, document.key
    )))
}

/// Tells the document's other browsers of `update`, which the draft took. A relay that fails is
/// reported, and the browsers catch up as they next sync.
async fn relay(document: &Document<'_>, update: &[u8]) {
    let relayed = CollaborationUpdated {
        update: (update.len() <= MAX_RELAYED).then(|| STANDARD.encode(update)),
    };
    let channel = channel(document.panel, document.resource, document.key, document.field);
    if let Err(error) = broadcast::private(channel).send_now(UPDATED, relayed).to_others().await {
        laravel::report(error);
    }
}

/// The name of the document's channel, without its `private-` prefix.
pub(crate) fn channel(panel: &str, resource: &str, key: &str, field: &str) -> String {
    format!(
        "halogen-collaboration.{}.{}.{key}.{field}",
        panel_segment(panel),
        segment(resource)
    )
}

/// Whether the user may subscribe to the channel of a document, which its record's primary key
/// names: when they may join the document.
pub(crate) async fn channel_access<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((resource, key, field)): Params<(String, String, String)>,
) -> laravel::Result<bool> {
    let Some(found) = panel
        .resources
        .iter()
        .find(|candidate| segment(candidate.slug()) == resource)
    else {
        return Ok(false);
    };
    let Some(record) = found.route_key_of(&user, &key).await? else {
        return Ok(false);
    };
    let joined = join(&panel, &user, found.slug(), &record, &field).await;
    Ok(joined.is_ok_and(|(_, _, joined)| joined == key))
}

/// The panel's drafts, the resource and the record's primary key, when `user` may join the document
/// of the collaborative field `field` of the record whose route key is `record`: the policy lets
/// them `update` the record, within their query scope, its form isn't locked, and the field is
/// theirs to write on the edit page. A field that isn't a collaborative editor, or a panel without
/// drafts, is a `404`, and a denial a `403`.
async fn join<'a, U: PanelUser>(
    panel: &'a Panel<U>,
    user: &U,
    slug: &str,
    record: &str,
    field: &str,
) -> laravel::Result<(&'a dyn PanelDrafts, &'a dyn Resource<U>, String)> {
    let drafts = panel.collaboration_drafts.as_ref().ok_or_else(|| laravel::abort(404))?;
    let resource = &**panel.find(slug)?;
    let editor = resource
        .form_fields()
        .into_iter()
        .find(|candidate| candidate.name() == field)
        .filter(|candidate| {
            candidate
                .upload()
                .and_then(|upload| upload.content())
                .is_some_and(|content| content.is_collaborative())
        })
        .ok_or_else(|| laravel::abort(404))?;
    if !editor.is_writable_on(Operation::Edit) {
        return Err(laravel::abort(403));
    }
    let FormRecord { key, locked_form, .. } = resource.edit_record(user, record).await?;
    if locked_form.is_some() {
        return Err(laravel::abort(403));
    }
    let (_, access) = resource.form_for(user).await?;
    if access.is_locked(field) {
        return Err(laravel::abort(403));
    }
    Ok((&*drafts.store, resource, key_text(&key)))
}

fn decode(text: &str) -> laravel::Result<Vec<u8>> {
    STANDARD.decode(text).map_err(|_| invalid())
}

fn invalid() -> laravel::Error {
    laravel::abort(422)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_documents_channel_names_the_panel_the_resource_the_record_and_the_field() {
        assert_eq!(
            channel("/admin", "posts", "42", "content"),
            "halogen-collaboration.admin.posts.42.content"
        );
        assert_eq!(
            channel("/", "website/pages", "7", "body"),
            "halogen-collaboration.root.website;pages.7.body"
        );
    }

    #[test]
    fn an_update_merges_into_the_draft_and_a_browser_fetches_what_it_lacks() {
        use yrs::updates::decoder::Decode;
        use yrs::{Doc, GetString, ReadTxn, StateVector, Text, Transact, Update};

        let doc = Doc::new();
        let text = doc.get_or_insert_text("default");
        text.insert(&mut doc.transact_mut(), 0, "Begin small.");
        let first = doc.transact().encode_state_as_update_v1(&StateVector::default());
        let before = doc.transact().state_vector();
        text.insert(&mut doc.transact_mut(), 12, " Measure first.");
        let second = doc.transact().encode_state_as_update_v1(&before);

        let draft = yrs::merge_updates_v1([first.as_slice(), second.as_slice()]).unwrap();
        let behind = yrs::encode_state_vector_from_update_v1(&first).unwrap();
        let missing = yrs::diff_updates_v1(&draft, &behind).unwrap();

        let other = Doc::new();
        let shown = other.get_or_insert_text("default");
        let mut txn = other.transact_mut();
        txn.apply_update(Update::decode_v1(&first).unwrap()).unwrap();
        txn.apply_update(Update::decode_v1(&missing).unwrap()).unwrap();
        assert_eq!(shown.get_string(&txn), "Begin small. Measure first.");
    }

    #[test]
    fn bytes_that_arent_an_update_are_refused() {
        assert!(yrs::encode_state_vector_from_update_v1(b"not an update").is_err());
        assert!(decode("not base64!").is_err());
    }
}
