//! Discussions: the people who may read a record or a page talk about it there, in a side sheet of
//! its page, with replies one level deep and mentions that notify only those who may read it.
//!
//! [`Panel::discussions`](crate::Panel::discussions) turns them on over the host's table, whose model
//! `#[halogen::discussion(user = User)]` implements [`DiscussionStore`] for, as
//! `halogen:install --discussions` writes it, so that `halogen` keeps no database driver:
//!
//! ```ignore
//! #[model(table = "halogen_discussion_messages")]
//! #[halogen::discussion(user = User)]
//! pub struct DiscussionMessage {
//!     pub id: Ulid,
//!     pub panel: String,
//!     pub context_type: String,
//!     pub context_key: String,
//!     pub parent_id: Option<Ulid>,
//!     pub user_id: Option<i64>,
//!     pub body: String,
//!     pub mentions: Json<Vec<serde_json::Value>>,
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
//! discussions)]` gives a page one, keyed by its slug. The routes are `GET` and `POST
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
//! else its edit page.
//!
//! # Live
//!
//! In a panel that broadcasts, each post, edit and delete broadcasts a [`DiscussionChanged`], with the
//! message's ID alone, on the context's private channel, `halogen.{panel}.{resource}.{key}` or
//! `halogen.{panel}.{page}`, which the panel authorizes under the context's read access. Each page
//! that shows the discussion reloads its `discussion` prop as its user. Elsewhere, an open sheet
//! polls.
//!
//! `halogen:prune` deletes the messages of the records that no longer exist.

pub(crate) mod context;
pub(crate) mod markdown;
pub(crate) mod mentions;
pub(crate) mod notifications;
pub(crate) mod store;

use std::sync::Arc;

use laravel::broadcast::{self, Broadcast, Channel};
use laravel::container::Registrar;
use laravel::mail::Address;
use laravel::notification::Receives;
use serde::{Deserialize, Serialize};

pub use self::context::{DiscussionKey, RecordDiscussion};
pub use self::notifications::{
    DiscussionChannel, DiscussionDelivery, DiscussionNotification, DiscussionReason, SendDiscussionEmail,
};
use self::store::UserDiscussions;
pub use self::store::{ContextRef, DiscussionStore, NewMessage, StoredMessage};
use crate::Panel;
use crate::http::PanelUser;

/// The panel's discussions: their store, how a message notifies its users, which the panel's user
/// type knows how to receive, and which of its notifications go by email too.
pub(crate) struct Discussions<U> {
    pub(crate) store: Arc<dyn UserDiscussions<U>>,
    pub(crate) notify: Arc<dyn Fn(Vec<U>, DiscussionDelivery) -> crate::resource::BoxFuture<'static, ()> + Send + Sync>,
    pub(crate) mail: Option<DiscussionMail<U>>,
}

impl<U> Clone for Discussions<U> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            notify: Arc::clone(&self.notify),
            mail: self.mail.clone(),
        }
    }
}

/// The discussions' notifications that go by email too: those of the `reasons`, to each user's
/// `address`.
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

impl<U: PanelUser + Receives<DiscussionChannel>> Panel<U> {
    /// Keeps the discussions of the resources and pages that ask for one, `#[halogen::resource(..,
    /// discussions)]` and `#[halogen::page(.., discussions)]`, in the table of the model `S`, which
    /// `#[halogen::discussion]` declares and `halogen:install --discussions` writes:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .database_notifications::<DatabaseNotification>()
    ///     .discussions::<DiscussionMessage>()
    /// ```
    ///
    /// A message notifies the users it mentions, and a reply its thread's participants, through the
    /// panel's [`database_notifications`](Self::database_notifications), which come first.
    pub fn discussions<S: DiscussionStore<U>>(mut self) -> Self {
        if self.database_notifications.is_none() {
            self.checks.problem(
                "discussions notify through the panel's database notifications: call `database_notifications::<S>()` \
                 first"
                    .to_owned(),
            );
        }
        self.discussions = Some(Discussions {
            store: store::of::<S, U>(),
            notify: Arc::new(|users: Vec<U>, delivery| {
                Box::pin(async move {
                    laravel::notification::to::<U>(&users)
                        .queue(DiscussionNotification(delivery))
                        .await
                })
            }),
            mail: self.discussions.take().and_then(|discussions| discussions.mail),
        });
        self
    }

    /// Mails the users whom a message notifies for one of `reasons` too, once each notification is
    /// delivered, with the same link to the page they reach the discussion through. The email goes
    /// out from its own queued job, [`SendDiscussionEmail`], which checks again, as it sends, that the
    /// user may still read the discussion:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .database_notifications::<DatabaseNotification>()
    ///     .discussions::<DiscussionMessage>()
    ///     .discussion_mail([DiscussionReason::Mention])
    /// ```
    ///
    /// The email is a [`DiscussionEmail`](crate::mail::DiscussionEmail), sent to the address that the
    /// user type gives, through the application's mailer, as `config/mail` configures it.
    pub fn discussion_mail(mut self, reasons: impl IntoIterator<Item = DiscussionReason>) -> Self
    where
        for<'a> &'a U: Into<Address>,
    {
        let Some(discussions) = &mut self.discussions else {
            self.checks
                .problem("the discussions' mail sends their notifications: call `discussions::<S>()` first".to_owned());
            return self;
        };
        discussions.mail = Some(DiscussionMail {
            reasons: reasons.into_iter().collect(),
            address: Arc::new(|user: &U| user.into()),
        });
        self
    }
}

/// Registers what delivers the panel's discussion notifications, which checks each recipient's
/// access again as it delivers.
pub(crate) fn register<U: PanelUser>(app: &mut Registrar, panel: &Panel<U>) {
    if let Some(discussions) = &panel.discussions {
        notifications::register(app, panel, Arc::clone(&discussions.store));
    }
}

/// A message of a discussion was posted, edited or deleted. It carries IDs alone, since everyone on
/// the context's channel receives it, and each page that shows the discussion reloads it under its
/// user's access.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, laravel::event::Event)]
#[event(broadcast)]
pub struct DiscussionChanged {
    /// The name of the context's channel, without its `private-` prefix.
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

/// Tells the other browsers on the context's channel that `message` changed, in a panel that
/// broadcasts, unless the context has no channel. A broadcast that fails is reported, and the write,
/// which committed, stands.
pub(crate) async fn announce<U>(panel: &Panel<U>, channel: Option<&str>, message: &str) {
    let Some(channel) = channel.filter(|_| panel.broadcasting) else {
        return;
    };
    let changed = DiscussionChanged {
        channel: channel.to_owned(),
        message: message.to_owned(),
    };
    if let Err(error) = broadcast::event(changed).to_others().await {
        laravel::report(error);
    }
}

/// What `halogen:prune` deletes of the panel's discussions: the messages of the records that no
/// longer exist, which each resource with discussions finds among the contexts that have messages.
#[derive(Clone)]
pub(crate) struct PruneDiscussions {
    panel: String,
    store: Arc<dyn store::KeepDiscussions>,
    resources: Vec<(String, Arc<dyn ExistingKeys>)>,
}

/// A resource's [`Resource::existing_keys`](crate::Resource::existing_keys), for any panel's user.
trait ExistingKeys: Send + Sync {
    fn existing<'a>(&'a self, keys: &'a [String]) -> crate::resource::BoxFuture<'a, Vec<String>>;
}

impl<U: 'static> ExistingKeys for Arc<dyn crate::Resource<U>> {
    fn existing<'a>(&'a self, keys: &'a [String]) -> crate::resource::BoxFuture<'a, Vec<String>> {
        self.existing_keys(keys)
    }
}

/// How many records' keys one query of `halogen:prune` checks.
const PRUNE_CHUNK: usize = 500;

impl PruneDiscussions {
    /// The panel's discussions, when it has them.
    pub(crate) fn of<U: 'static>(panel: &Panel<U>) -> Option<Self> {
        let discussions = panel.discussions.as_ref()?;
        let store: Arc<dyn store::KeepDiscussions> = discussions.store.clone();
        let resources = panel
            .resources
            .iter()
            .filter(|resource| resource.has_discussions())
            .map(|resource| {
                let keys: Arc<dyn ExistingKeys> = Arc::new(Arc::clone(resource));
                (resource.slug().to_owned(), keys)
            })
            .collect();
        Some(Self {
            panel: panel.path.to_string(),
            store,
            resources,
        })
    }

    /// Deletes the messages of the records that no longer exist, and returns how many it deleted.
    pub(crate) async fn prune(&self) -> laravel::Result<u64> {
        let mut deleted = 0;
        for (slug, resource) in &self.resources {
            let keys = self.store.keys(&self.panel, slug).await?;
            for chunk in keys.chunks(PRUNE_CHUNK) {
                let existing = resource.existing(chunk).await?;
                let gone: Vec<String> = chunk.iter().filter(|key| !existing.contains(key)).cloned().collect();
                if !gone.is_empty() {
                    deleted += self.store.forget(&self.panel, slug, &gone).await?;
                }
            }
        }
        Ok(deleted)
    }
}
