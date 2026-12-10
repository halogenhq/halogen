use std::fmt::Display;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::broadcast::{BroadcastFake, Broadcasted};
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::json;

use super::TestPanel;
use crate::broadcast::{RecordsChanged, key_text, segment};
use crate::collaboration::sync::UPDATED;
use crate::{ModelColumn, ModelResource, Resource};

impl<'a, U, T> TestPanel<'a, U, T> {
    /// Fetches the draft of the collaborative `field` of the record of `R` whose route key is `key`,
    /// as a browser that joins its document does, which answers a
    /// [`CollaborationSync`](crate::schema::CollaborationSync) as JSON: the draft's whole state, or
    /// `null` before the document has a draft.
    #[track_caller]
    pub fn collaboration_draft<R>(&self, key: impl Display, field: impl ModelColumn<R::Model>) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.app()
            .get(self.record_url::<R>(key, &document_path(field.name())))
            .header("accept", "application/json")
    }

    /// Starts the draft of the collaborative `field` of the record of `R` whose route key is `key`
    /// with `update`, a Yjs update in its first encoding, as the first browser to open the form does
    /// from the field's saved value. It answers whether the draft took it, which it doesn't when
    /// another browser started the draft first.
    #[track_caller]
    pub fn start_draft<R>(&self, key: impl Display, field: impl ModelColumn<R::Model>, update: &[u8]) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.send_update::<R>(key, field.name(), update, true)
    }

    /// Sends `update`, a Yjs update in its first encoding, to the draft of the collaborative `field`
    /// of the record of `R` whose route key is `key`, as a browser does with its user's edits. It
    /// answers whether the draft took it, which it doesn't when the document has no draft.
    #[track_caller]
    pub fn sync_draft<R>(&self, key: impl Display, field: impl ModelColumn<R::Model>, update: &[u8]) -> TestRequest
    where
        R: Resource<U> + ModelResource + Default,
    {
        self.send_update::<R>(key, field.name(), update, false)
    }

    #[track_caller]
    fn send_update<R: Resource<U> + Default>(
        &self,
        key: impl Display,
        field: &str,
        update: &[u8],
        initial: bool,
    ) -> TestRequest {
        self.app()
            .post(self.record_url::<R>(key, &document_path(field)))
            .header("accept", "application/json")
            .json(json!({ "update": STANDARD.encode(update), "initial": initial }))
    }
}

fn document_path(field: &str) -> String {
    format!("/fields/{field}/collaboration")
}

/// Assertions on what a collaborative field's document broadcast, as the framework's broadcast
/// fake recorded it, in a panel that broadcasts through Reverb:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::broadcast;
///
/// let broadcasts = broadcast::fake();
/// app.halogen().sync_draft::<PostResource>(post.id, Post::content, &update).acting_as(&minh).await;
/// broadcasts.assert_draft_synced::<PostResource, User>(post.id, Post::content);
/// ```
pub trait CollaborationAssertions {
    /// Assert that an update of the collaborative field `field` of the record of `R` whose primary
    /// key is `key` reached its draft and changed no record: the panel relayed it to the document's
    /// other browsers on its channel, `private-halogen-collaboration.{panel}.{resource}.{key}.{field}`,
    /// which it does only once the draft took it, and broadcast no write of the record.
    ///
    /// # Panics
    ///
    /// Panics when no update was relayed, or when the record was written, listing the broadcasts.
    fn assert_draft_synced<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default;

    /// Assert that no update of the collaborative field `field` of the record of `R` whose primary key
    /// is `key` reached its draft, as when the user may not join its document.
    ///
    /// # Panics
    ///
    /// Panics when one was relayed, listing them.
    fn assert_draft_not_synced<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default;

    /// Assert that a save of the record of `R` whose primary key is `key` settled the images attached
    /// in the document of its collaborative field `field`: the record was written, and the draft's
    /// change, which puts their stored paths in place of their tokens, was relayed on the document's
    /// channel to every open editor.
    ///
    /// # Panics
    ///
    /// Panics when the record wasn't written or no change of the draft was relayed, listing the
    /// broadcasts.
    fn assert_attachments_settled<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default;
}

impl CollaborationAssertions for BroadcastFake {
    #[track_caller]
    fn assert_draft_synced<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default,
    {
        let (slug, key, field) = (R::default().identity().slug().to_owned(), key_of(key), field.name());
        let relayed = relayed(self, &slug, &key, field);
        assert!(
            !relayed.is_empty(),
            "expected an update of `{field}` of the `{slug}` record {key} relayed on its document's channel; recorded: {:#?}",
            channels(&self.broadcast_named(UPDATED)),
        );
        let written = written(self, &slug, &key);
        assert!(
            written.is_empty(),
            "expected the update of `{field}` to change no record, but the `{slug}` record {key} was written: {:#?}",
            written.iter().map(|broadcast| &broadcast.payload).collect::<Vec<_>>(),
        );
        self
    }

    #[track_caller]
    fn assert_draft_not_synced<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default,
    {
        let (slug, key, field) = (R::default().identity().slug().to_owned(), key_of(key), field.name());
        let relayed = relayed(self, &slug, &key, field);
        assert!(
            relayed.is_empty(),
            "expected no update of `{field}` of the `{slug}` record {key}; relayed: {:#?}",
            channels(&relayed),
        );
        self
    }

    #[track_caller]
    fn assert_attachments_settled<R, U>(&self, key: impl Serialize, field: impl ModelColumn<R::Model>) -> &Self
    where
        R: Resource<U> + ModelResource + Default,
    {
        let (slug, key, field) = (R::default().identity().slug().to_owned(), key_of(key), field.name());
        assert!(
            !written(self, &slug, &key).is_empty(),
            "expected a save of the `{slug}` record {key}, which settles the attachments of `{field}`; recorded: {:#?}",
            channels(&self.broadcasted::<RecordsChanged>()),
        );
        assert!(
            !relayed(self, &slug, &key, field).is_empty(),
            "expected the draft of `{field}` of the `{slug}` record {key} settled on its document's channel; recorded: {:#?}",
            channels(&self.broadcast_named(UPDATED)),
        );
        self
    }
}

/// The broadcasts of the writes of the `slug` record `key`.
fn written(fake: &BroadcastFake, slug: &str, key: &str) -> Vec<Broadcasted> {
    fake.broadcasted::<RecordsChanged>()
        .into_iter()
        .filter(|broadcast| broadcast.payload["resource"] == slug && key_text(&broadcast.payload["key"]) == key)
        .collect()
}

/// The record's key as its channels write it.
fn key_of(key: impl Serialize) -> String {
    key_text(&serde_json::to_value(key).expect("the key serializes to JSON"))
}

/// The updates relayed on the channel of the document of `field` of the record, in any panel.
fn relayed(fake: &BroadcastFake, slug: &str, key: &str, field: &str) -> Vec<Broadcasted> {
    let suffix = format!(".{}.{key}.{field}", segment(slug));
    fake.broadcast_named(UPDATED)
        .into_iter()
        .filter(|broadcast| {
            broadcast
                .channels
                .iter()
                .any(|channel| channel.starts_with("private-halogen-collaboration.") && channel.ends_with(&suffix))
        })
        .collect()
}

fn channels(broadcasts: &[Broadcasted]) -> Vec<&Vec<String>> {
    broadcasts.iter().map(|broadcast| &broadcast.channels).collect()
}
