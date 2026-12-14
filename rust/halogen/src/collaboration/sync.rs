//! The sync route of a collaborative field's document, and its channel.
//!
//! A browser sends each update of its document to `POST {record}/fields/{field}/collaboration`,
//! which merges it into the stored draft and relays it to the document's other browsers on its
//! private channel, `halogen-collaboration.{panel}.{resource}.{key}.{field}`. A browser that joins
//! fetches the draft from `GET {record}/fields/{field}/collaboration`, as does one that hears of an
//! update too big to relay. The carets never reach the server: they travel between the browsers as
//! client events on the channel, which only those who may join it hear.
//!
//! An image attached in the document uploads for the record, and any participant's save takes its
//! token. Once a save stores it, the server settles the draft: each image of the save's uploads
//! holds its stored path and the URL that shows it in place of the token, and every open editor
//! receives the change on the channel.

use std::collections::BTreeMap;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::broadcast;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use yrs::updates::decoder::Decode;
use yrs::{Any, Doc, Out, ReadTxn, Transact, Update, Xml, XmlFragment, XmlOut};

use super::drafts::{Document, PanelDrafts};
use crate::PanelId;
use crate::broadcast::{ChannelTenant, is_connected, key_text, panel_segment, segment};
use crate::form::{Field, FieldAccess, FieldStates};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{FormRecord, SavedRecord};
use crate::schema::{CollaborationAccepted, CollaborationSync, CollaborationUpdate, CollaborationUpdated, Operation};
use crate::tenancy::Segments;
use crate::{Panel, Resource};

/// The message that relays an update on the document's channel.
pub(crate) const UPDATED: &str = "halogen.collaboration";

/// The largest update that a broadcast relays, whose request to Reverb's HTTP API stays under its
/// 10,000-byte default with the base64 and the envelope (`roadmap/research/collaborative-text-transport-2026-12-08.md`).
/// A bigger one is relayed without its bytes, and each browser fetches it.
const MAX_RELAYED: usize = 6_000;

/// How many times an update is merged again into a draft that another update changed meanwhile.
const MERGE_ATTEMPTS: usize = 5;

/// The fragment of the Yjs document that the editor binds, as TipTap's `Collaboration` names it.
const FRAGMENT: &str = "default";

/// The context key of the attachments that a save stored, which the update's handler settles in
/// their drafts once the save is written.
const ATTACHED: &str = "halogen.collaboration.attached";

/// What `GET` answers: what the document's draft holds beyond the browser's state vector,
/// `?state_vector=` in base64, or all of it without one: `{ "update" }`, `null` before the document
/// has a draft.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, record, field))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Json<CollaborationSync>> {
    let (drafts, resource, key) = join(&panel, &user, &slug, &record, &field).await?;
    let document = Document {
        panel: &panel.path,
        resource: resource.identity().slug(),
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
pub(crate) async fn update<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, record, field))): Params<Segments<(String, String, String)>>,
    Json(body): Json<Map<String, Value>>,
) -> laravel::Result<Json<CollaborationAccepted>> {
    let (drafts, resource, key) = join(&panel, &user, &slug, &record, &field).await?;
    let sent: CollaborationUpdate = serde_json::from_value(Value::Object(body)).map_err(|_| invalid())?;
    let update = decode(&sent.update)?;
    yrs::encode_state_vector_from_update_v1(&update).map_err(|_| invalid())?;
    let document = Document {
        panel: &panel.path,
        resource: resource.identity().slug(),
        key: &key,
        field: &field,
    };
    let accepted = match sent.initial {
        true => drafts.create(&document, update.clone()).await?,
        false => merge(drafts, &document, &update).await?,
    };
    if accepted && is_connected(&panel) {
        relay(&panel.channel_path(), &document, &update, true).await;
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
    Err(changed_meanwhile(document))
}

fn changed_meanwhile(document: &Document<'_>) -> laravel::Error {
    laravel::Error::msg(format!(
        "the draft of `{}` of the record `{}` changed under {MERGE_ATTEMPTS} merges in a row",
        document.field, document.key
    ))
}

/// Tells the document's browsers of `update`, which the draft took, on its channel in the panel whose
/// [channel path](crate::panel::AnyPanel::channel_path) is `channel_path`: the others than the one that
/// sent it when `to_others`, as its own document already holds it. A relay that fails is reported,
/// and the browsers catch up as they next sync.
async fn relay(channel_path: &str, document: &Document<'_>, update: &[u8], to_others: bool) {
    let relayed = CollaborationUpdated {
        update: (update.len() <= MAX_RELAYED).then(|| STANDARD.encode(update)),
    };
    let tenant = crate::tenancy::current_segment();
    let channel = channel(
        channel_path,
        tenant.as_deref(),
        document.resource,
        document.key,
        document.field,
    );
    let pending = broadcast::private(channel).send_now(UPDATED, relayed);
    let sent = match to_others {
        true => pending.to_others().await,
        false => pending.await,
    };
    if let Err(error) = sent {
        laravel::report(error);
    }
}

/// The name of the document's channel under the tenant whose segment is `tenant`, without its `private-`
/// prefix.
pub(crate) fn channel(panel: &str, tenant: Option<&str>, resource: &str, key: &str, field: &str) -> String {
    format!(
        "halogen-collaboration.{}.{}.{key}.{field}",
        panel_segment(panel, tenant),
        segment(resource)
    )
}

/// Whether the user may subscribe to the channel of a document, which its record's primary key
/// names: when it is under the endpoint's tenant and they may join the document. A nested resource's
/// channel names its path under the parent record, as `meetups;12;agenda-items`, whose parent the
/// user must be able to view.
pub(crate) async fn channel_access<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(tenant): Params<ChannelTenant>,
    Params(Segments((resource, key, field))): Params<Segments<(String, String, String)>>,
) -> laravel::Result<bool> {
    if !tenant.is_current() {
        return Ok(false);
    }
    let path = resource.replace(';', "/");
    let Ok(found) = panel.resource_at(&user, &path).await else {
        return Ok(false);
    };
    let Some(record) = found.identity().route_key_of(&user, &key).await? else {
        return Ok(false);
    };
    let joined = join(&panel, &user, &path, &record, &field).await;
    Ok(joined.is_ok_and(|(_, _, joined)| joined == key))
}

/// The panel's drafts, the resource and the record's primary key, when `user` may join the document
/// of the collaborative field `field` of the record whose route key is `record`: the policy lets
/// them `update` the record, within their query scope, its form isn't locked, and the field is
/// theirs to write on the edit page as it first opens, on the record's saved values: not hidden from
/// them or read-only for them, and neither hidden nor disabled by a condition on the form's values.
/// A field that isn't a collaborative editor, or a panel without drafts, is a `404`, and a denial a
/// `403`. An upload of an attachment for the document asks the same.
pub(crate) async fn join<'a, U: PanelUser>(
    panel: &'a AnyPanel<U>,
    user: &U,
    slug: &str,
    record: &str,
    field: &str,
) -> laravel::Result<(&'a dyn PanelDrafts, Arc<dyn Resource<U>>, String)> {
    let drafts = panel
        .features
        .collaboration_drafts
        .as_ref()
        .ok_or_else(|| laravel::abort(404))?;
    let resource = panel.resource_at(user, slug).await?;
    let fields = resource.schema().form_fields();
    let editor = fields
        .iter()
        .copied()
        .find(|candidate| candidate.name() == field)
        .filter(|candidate| is_collaborative(candidate))
        .ok_or_else(|| laravel::abort(404))?;
    if !editor.is_writable_on(Operation::Edit) {
        return Err(laravel::abort(403));
    }
    let FormRecord {
        key,
        record: values,
        locked_form,
        ..
    } = resource.reads().edit_record(user, record).await?;
    if locked_form.is_some() {
        return Err(laravel::abort(403));
    }
    let (_, access) = resource.schema().form_for(user).await?;
    if !is_open(&fields, values.as_object().unwrap_or(&Map::new()), &access, field) {
        return Err(laravel::abort(403));
    }
    Ok((&*drafts.store, resource, key_text(&key)))
}

/// Whether `field` is a collaborative editor.
pub(crate) fn is_collaborative(field: &Field) -> bool {
    field
        .upload()
        .and_then(|upload| upload.content())
        .is_some_and(|content| content.is_collaborative())
}

/// Whether the edit page that opens on `values`, the record's values as it shows them, lets the user
/// of `access` write the field `name` of `fields`: the user's access doesn't hide it or make it
/// read-only, and its conditions, settled over the page's values as the browser settles them, neither
/// hide nor disable it. Conditions that never settle leave it closed.
fn is_open(fields: &[&Field], values: &Map<String, Value>, access: &FieldAccess, name: &str) -> bool {
    let shown: Vec<&Field> = fields
        .iter()
        .copied()
        .filter(|field| !field.is_hidden_on(Operation::Edit))
        .collect();
    let locked = |field: &Field| !field.is_writable_on(Operation::Edit) || access.is_locked(field.name());
    let Ok(states) = FieldStates::resolve(&shown, values, locked) else {
        return false;
    };
    let hidden = shown
        .iter()
        .find(|field| field.name() == name)
        .is_none_or(|field| field.state(values).hidden);
    !states.is_excluded(name) && !hidden
}

/// An attachment of a collaborative document that a save stored: its path, and the URL that shows
/// it, the file's public URL or, on a private disk, a signed URL that expires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Attachment {
    pub(crate) path: String,
    pub(crate) url: Option<String>,
}

/// Hands the attachments that a save stored, by field and then by token, to
/// [`settle_attachments`], which the update's handler runs once the save is written.
pub(crate) fn attached(documents: BTreeMap<String, BTreeMap<String, Attachment>>) {
    if !documents.is_empty() {
        laravel::context::add_hidden(ATTACHED, documents);
    }
}

/// Settles the attachments that the save of `saved`, a record of `resource`, stored in its
/// collaborative fields' drafts: each image that holds one of their tokens holds its path and its
/// URL instead, and the change reaches every open editor of the document, the saver's too, so that
/// the next save sends the stored path rather than a spent token. A draft that can't be settled is
/// reported, as the save stands, and its editors keep the tokens until the next save takes them.
pub(crate) async fn settle_attachments<U>(panel: &AnyPanel<U>, resource: &dyn Resource<U>, saved: &SavedRecord) {
    let Some(documents) = laravel::context::get_hidden::<BTreeMap<String, BTreeMap<String, Attachment>>>(ATTACHED)
    else {
        return;
    };
    laravel::context::forget_hidden(ATTACHED);
    let Some(drafts) = &panel.features.collaboration_drafts else {
        return;
    };
    let key = key_text(&saved.model_key);
    for (field, attachments) in &documents {
        let document = Document {
            panel: &panel.path,
            resource: resource.identity().slug(),
            key: &key,
            field,
        };
        match settle(&*drafts.store, &document, attachments).await {
            Ok(Some(update)) if is_connected(panel) => relay(&panel.channel_path(), &document, &update, false).await,
            Ok(_) => {}
            Err(error) => laravel::report(error),
        }
    }
}

/// Puts `attachments` in the document's draft, again over a draft that another update changed since
/// it was read, and returns the update that did it: none when the draft is gone or holds none of
/// their tokens.
async fn settle(
    drafts: &dyn PanelDrafts,
    document: &Document<'_>,
    attachments: &BTreeMap<String, Attachment>,
) -> laravel::Result<Option<Vec<u8>>> {
    for _ in 0..MERGE_ATTEMPTS {
        let Some(draft) = drafts.find(document).await? else {
            return Ok(None);
        };
        let Some(update) = settled_images(&draft.state, attachments)? else {
            return Ok(None);
        };
        let merged = yrs::merge_updates_v1([draft.state.as_slice(), update.as_slice()])
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        if drafts.replace(document, draft.version, merged).await? {
            return Ok(Some(update));
        }
    }
    Err(changed_meanwhile(document))
}

/// The update that makes each image of the document `state` whose `id` is the token of one of
/// `attachments` hold the attachment's path in its `id`, and its URL in its `src`, or no `src`
/// without one: none when no image holds one of the tokens.
fn settled_images(state: &[u8], attachments: &BTreeMap<String, Attachment>) -> laravel::Result<Option<Vec<u8>>> {
    let doc = Doc::new();
    let fragment = doc.get_or_insert_xml_fragment(FRAGMENT);
    let mut txn = doc.transact_mut();
    let update = Update::decode_v1(state).map_err(|error| laravel::Error::msg(error.to_string()))?;
    txn.apply_update(update)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let before = txn.state_vector();
    let images: Vec<_> = fragment
        .successors(&txn)
        .filter_map(|node| match node {
            XmlOut::Element(image) if image.tag().as_ref() == "image" => {
                let token = match image.get_attribute(&txn, "id")? {
                    Out::Any(Any::String(token)) => token,
                    _ => return None,
                };
                Some((image, attachments.get(token.as_ref())?))
            }
            _ => None,
        })
        .collect();
    if images.is_empty() {
        return Ok(None);
    }
    for (image, attachment) in images {
        image.insert_attribute(&mut txn, "id", attachment.path.clone());
        match &attachment.url {
            Some(url) => {
                image.insert_attribute(&mut txn, "src", url.clone());
            }
            None => image.remove_attribute(&mut txn, &"src"),
        }
    }
    Ok(Some(txn.encode_state_as_update_v1(&before)))
}

fn decode(text: &str) -> laravel::Result<Vec<u8>> {
    STANDARD.decode(text).map_err(|_| invalid())
}

fn invalid() -> laravel::Error {
    laravel::abort(422)
}

#[cfg(test)]
mod tests {
    use yrs::{GetString, StateVector, Text, XmlElementPrelim, XmlTextPrelim};

    use super::*;

    #[test]
    fn a_documents_channel_names_the_panel_the_resource_the_record_and_the_field() {
        assert_eq!(
            channel("/admin", None, "posts", "42", "content"),
            "halogen-collaboration.admin.posts.42.content"
        );
        assert_eq!(
            channel("/", None, "website/pages", "7", "body"),
            "halogen-collaboration.root.website;pages.7.body"
        );
        assert_eq!(
            channel("/admin", Some("forge"), "posts", "42", "content"),
            "halogen-collaboration.admin.forge.posts.42.content"
        );
    }

    #[test]
    fn an_update_merges_into_the_draft_and_a_browser_fetches_what_it_lacks() {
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

    /// A document as the editor writes it: a paragraph, then the images whose `id`s are `ids`, the
    /// last one in a grid's column, each shown from a preview.
    fn article(ids: &[&str]) -> Vec<u8> {
        let doc = Doc::new();
        let fragment = doc.get_or_insert_xml_fragment(FRAGMENT);
        let mut txn = doc.transact_mut();
        let paragraph = fragment.push_back(&mut txn, XmlElementPrelim::empty("paragraph"));
        paragraph.push_back(&mut txn, XmlTextPrelim::new("Begin small."));
        for (index, id) in ids.iter().enumerate() {
            let parent = match index + 1 == ids.len() && ids.len() > 1 {
                true => fragment
                    .push_back(&mut txn, XmlElementPrelim::empty("grid"))
                    .push_back(&mut txn, XmlElementPrelim::empty("gridColumn")),
                false => fragment.push_back(&mut txn, XmlElementPrelim::empty("paragraph")),
            };
            let image = parent.push_back(&mut txn, XmlElementPrelim::empty("image"));
            image.insert_attribute(&mut txn, "id", *id);
            image.insert_attribute(&mut txn, "src", "blob:preview");
            image.insert_attribute(&mut txn, "alt", "A diagram");
        }
        txn.encode_state_as_update_v1(&StateVector::default())
    }

    /// The `id`, `src` and `alt` of each image of the document `state`.
    fn images(state: &[u8]) -> Vec<[Option<String>; 3]> {
        let doc = Doc::new();
        let fragment = doc.get_or_insert_xml_fragment(FRAGMENT);
        let mut txn = doc.transact_mut();
        txn.apply_update(Update::decode_v1(state).unwrap()).unwrap();
        let attribute = |image: &yrs::XmlElementRef, name: &str| match image.get_attribute(&txn, name) {
            Some(Out::Any(Any::String(value))) => Some(value.to_string()),
            _ => None,
        };
        fragment
            .successors(&txn)
            .filter_map(|node| match node {
                XmlOut::Element(image) if image.tag().as_ref() == "image" => Some(image),
                _ => None,
            })
            .map(|image| {
                [
                    attribute(&image, "id"),
                    attribute(&image, "src"),
                    attribute(&image, "alt"),
                ]
            })
            .collect()
    }

    #[test]
    fn a_save_settles_the_attachments_it_stored_in_the_draft() {
        let state = article(&["token-a", "attachments/kept.png", "token-b"]);
        let attachments = BTreeMap::from([
            (
                "token-a".to_owned(),
                Attachment {
                    path: "posts/a.png".into(),
                    url: Some("https://cdn.test/posts/a.png".into()),
                },
            ),
            (
                "token-b".to_owned(),
                Attachment {
                    path: "posts/b.png".into(),
                    url: None,
                },
            ),
        ]);

        let update = settled_images(&state, &attachments)
            .unwrap()
            .expect("the draft holds the tokens");
        let draft = yrs::merge_updates_v1([state.as_slice(), update.as_slice()]).unwrap();

        let some = |text: &str| Some(text.to_owned());
        assert_eq!(
            images(&draft),
            [
                [
                    some("posts/a.png"),
                    some("https://cdn.test/posts/a.png"),
                    some("A diagram")
                ],
                [some("attachments/kept.png"), some("blob:preview"), some("A diagram")],
                [some("posts/b.png"), None, some("A diagram")],
            ]
        );
        assert_eq!(
            settled_images(&draft, &attachments).unwrap(),
            None,
            "a settled draft holds no token"
        );
    }

    #[test]
    fn a_draft_without_the_saves_tokens_is_left_as_it_is() {
        let state = article(&["attachments/kept.png"]);
        let attachments = BTreeMap::from([(
            "token-a".to_owned(),
            Attachment {
                path: "posts/a.png".into(),
                url: None,
            },
        )]);
        assert_eq!(settled_images(&state, &attachments).unwrap(), None);
        assert!(settled_images(b"not an update", &attachments).is_err());
    }
}
