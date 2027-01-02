//! Discussions: the people who may read a record or a page talk about it there, in a side sheet of
//! its page, with replies one level deep and mentions that notify only those who may read it.
//!
//! [`Panel::discussions`](crate::Panel::discussions) turns them on over the host's table, whose model
//! `#[derive(halogen::DiscussionStore)]` implements [`DiscussionStore`](crate::store::DiscussionStore) for, as
//! `halogen:install --discussions` writes it with its migration:
//!
//! ```ignore
//! #[model(table = "halogen_discussion_messages")]
//! #[derive(halogen::DiscussionStore)]
//! #[discussion(user = User)]
//! pub struct DiscussionMessage {
//!     pub id: Ulid,
//!     pub panel: String,
//!     pub context_type: String,
//!     pub context_key: String,
//!     pub parent_id: Option<Ulid>,
//!     pub user_id: Option<i64>,
//!     pub body: String,
//!     pub mentions: Json<Vec<serde_json::Value>>,
//!     pub answers_id: Option<Ulid>,
//!     pub answer_status: Option<String>,
//!     pub answer_read: Option<Json<serde_json::Value>>,
//!     pub edited_at: Option<Timestamp>,
//!     pub deleted_at: Option<Timestamp>,
//!     pub created_at: Timestamp,
//! }
//!
//! Panel::new(AdminPolicy::view_panel)
//!     .database_notifications::<DatabaseNotification>()
//!     .discussions::<DiscussionMessage>()
//! ```
//!
//! # Contexts
//!
//! `#[halogen::resource(.., discussions)]` gives each record a discussion on its View and edit
//! pages, keyed by the resource's slug and the record's primary key, and `#[halogen::page(..,
//! discussions)]` gives a page one, keyed by its slug and, in a panel with tenancy, by the current
//! tenant's key, so that each tenant has its own thread. The routes are `GET` and `POST
//! {panel}/{resource}/{key}/discussion`, `PATCH` and `DELETE` on `…/discussion/{message}`, and the
//! mention picker's `GET …/discussion/mentions`, and a page's at `{panel}/{page}/discussion`.
//!
//! # Access
//!
//! Reading a discussion takes what reading its context takes: the record in the user's query scope
//! and the policy's `view`, or its `update` for a user who reaches the record through its edit page
//! alone, or the page's access. Posting and replying take the policy's optional `discuss`, which
//! defaults to that read access. A message is its author's to edit or delete, and a
//! moderator's, whom the policy's optional `moderate_discussion` names, and nobody by default; a page's
//! moderators are those whom its `moderate_discussion` names. Every request asks again, so a user who
//! loses access to a record loses its discussion.
//!
//! # Mentions and notifications
//!
//! The mention picker offers only the users who may read the context, checked through the policy for
//! each candidate. A mention of anyone else, typed or forged, notifies nobody, and the author is told
//! whom it didn't notify. A message notifies those it mentions, and a reply its thread's
//! participants, under the same check, through the panel's database notifications, on the
//! [`DiscussionChannel`], which checks again as each queued notification is delivered and drops one
//! to a user who has lost access since, and whose [`SendDiscussionEmail`] checks once more as it
//! sends the email of a notification that the panel mails. A notification names the context by its
//! record's title and links each user to the page they reach it through: the record's View page, or
//! else its edit page. Each panel delivers the notifications of its own discussions, so that in an
//! application of several panels each checks its own access rule and links into itself.
//!
//! # Live
//!
//! In a panel that broadcasts, each post, edit and delete broadcasts a [`DiscussionChanged`], with the
//! message's ID alone, on the context's private channel, `halogen.{panel}.{resource}.{key}` or
//! `halogen.{panel}.{page}`, which the panel authorizes under the context's read access. Each page
//! that shows the discussion reloads its `discussion` prop as its user. While the socket isn't open,
//! an open sheet polls.
//!
//! `halogen:prune` deletes the messages of the records that no longer exist.

pub(crate) mod answers;
pub(crate) mod context;
pub(crate) mod markdown;
pub(crate) mod mentions;
pub(crate) mod mutes;
pub(crate) mod notifications;
mod prompt;
pub(crate) mod store;

use std::sync::Arc;

use laravel::broadcast::{self, Broadcast, Channel};
use laravel::mail::Address;
use serde::{Deserialize, Serialize};

pub use self::answers::AnswerDiscussion;
pub(crate) use self::context::{DiscussionKey, RecordDiscussion};
use self::mutes::UserDiscussionMutes;
pub use self::notifications::{
    DiscussionChannel, DiscussionDelivery, DiscussionNotification, DiscussionReason, SendDiscussionEmail,
};
use self::store::UserDiscussions;
pub use self::store::{ContextRef, NewAnswer, NewMessage, StoredAnswer, StoredMessage};
use crate::panel::{AnyPanel, RowsPlace};

pub(crate) struct Discussions<U> {
    pub(crate) store: Arc<dyn UserDiscussions<U>>,
    pub(crate) notify: Arc<dyn Fn(Vec<U>, DiscussionDelivery) -> crate::resource::BoxFuture<'static, ()> + Send + Sync>,
    pub(crate) preferred_locale: fn(&U) -> Option<String>,
    pub(crate) mail: Option<DiscussionMail<U>>,
    pub(crate) mutes: Option<Arc<dyn UserDiscussionMutes<U>>>,
}

impl<U> Clone for Discussions<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            notify: Arc::clone(&self.notify),
            preferred_locale: self.preferred_locale,
            mail: self.mail.clone(),
            mutes: self.mutes.clone(),
        }
    }
}

pub(crate) struct DiscussionMail<U> {
    pub(crate) reasons: Vec<DiscussionReason>,
    pub(crate) address: Arc<dyn Fn(&U) -> Address + Send + Sync>,
}

impl<U> Clone for DiscussionMail<U> {
    fn clone(&self) -> Self {
        Self {
            reasons: self.reasons.clone(),
            address: Arc::clone(&self.address),
        }
    }
}

/// A message of a discussion was posted, edited or deleted. It carries IDs alone, since everyone on
/// the context's channel receives it, and each page that shows the discussion reloads it under its
/// user's access.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, laravel::event::Event)]
#[event(broadcast)]
pub struct DiscussionChanged {
    #[serde(skip)]
    pub(crate) channel: String,
    /// The message's ID.
    pub message: String,
}

impl Broadcast for DiscussionChanged {
    fn broadcast_on(&self) -> laravel::Result<Vec<Channel>> {
        Ok(vec![Channel::private(self.channel.clone())?])
    }
}

pub(crate) async fn announce<U>(panel: &AnyPanel<U>, channel: Option<&str>, message: &str) {
    if let Some(changed) = DiscussionChanged::on(panel, channel, message)
        && let Err(error) = broadcast::event(changed).to_others().await
    {
        laravel::report(error);
    }
}

// From a job, whose change reaches the user who asked too.
async fn announce_to_all<U>(panel: &AnyPanel<U>, channel: Option<&str>, message: &str) {
    if let Some(changed) = DiscussionChanged::on(panel, channel, message)
        && let Err(error) = broadcast::event(changed).await
    {
        laravel::report(error);
    }
}

impl DiscussionChanged {
    fn on<U>(panel: &AnyPanel<U>, channel: Option<&str>, message: &str) -> Option<Self> {
        let channel = channel.filter(|_| panel.http.broadcasting)?;
        Some(Self {
            channel: channel.to_owned(),
            message: message.to_owned(),
        })
    }
}

#[derive(Clone)]
pub(crate) struct PruneDiscussions {
    place: RowsPlace,
    store: Arc<dyn store::KeepDiscussions>,
    resources: Vec<(String, Arc<dyn ExistingKeys>)>,
}

trait ExistingKeys: Send + Sync {
    fn existing<'a>(&'a self, keys: &'a [String]) -> crate::resource::BoxFuture<'a, Vec<String>>;
}

impl<U: 'static> ExistingKeys for Arc<dyn crate::Resource<U>> {
    fn existing<'a>(&'a self, keys: &'a [String]) -> crate::resource::BoxFuture<'a, Vec<String>> {
        self.reads().existing_keys(keys)
    }
}

const PRUNE_CHUNK: usize = 500;

impl PruneDiscussions {
    pub(crate) fn of<U: 'static>(panel: &AnyPanel<U>) -> Option<Self> {
        let discussions = panel.features.discussions.as_ref()?;
        let store: Arc<dyn store::KeepDiscussions> = discussions.store.clone();
        let resources = panel
            .resources
            .iter()
            .filter(|resource| resource.discussions().is_some())
            .map(|resource| {
                let keys: Arc<dyn ExistingKeys> = Arc::new(Arc::clone(resource));
                (resource.identity().slug().to_owned(), keys)
            })
            .collect();
        Some(Self {
            place: panel.rows_place(),
            store,
            resources,
        })
    }

    pub(crate) async fn prune(&self) -> laravel::Result<u64> {
        let mut deleted = 0;
        for (slug, resource) in &self.resources {
            let keys = self.store.keys(self.place.key(), slug).await?;
            for chunk in keys.chunks(PRUNE_CHUNK) {
                let existing = resource.existing(chunk).await?;
                let gone: Vec<String> = chunk.iter().filter(|key| !existing.contains(key)).cloned().collect();
                if !gone.is_empty() {
                    deleted += self.store.forget(self.place.key(), slug, &gone).await?;
                }
            }
        }
        Ok(deleted)
    }
}
