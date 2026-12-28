use std::cell::RefCell;
use std::fmt::Display;

use laravel::auth::Authenticatable;
use laravel::broadcast::{BroadcastFake, Broadcasted};
use laravel::mail::{Address, MailFake};
use laravel::notification::{Channel, NotificationFake, NotifiedBy, Receives};
use laravel::queue::QueueFake;
use laravel::testing::{MakesHttpRequests, TestRequest};
use serde::Serialize;
use serde_json::{Value, json};

use super::TestPanel;
use crate::broadcast::{key_text, segment};
use crate::discussions::{AnswerDiscussion, DiscussionChanged, DiscussionDelivery, DiscussionNotification};
use crate::mail::DiscussionEmail;
use crate::{DiscussionChannel, NotifiableKey, PanelPage, Resource, schema};

/// A message that [`TestPanel::post_message`] posts, as the discussion's composer sends it:
/// `MessageInput::new("Can we cut the intro?").mention(&reviewer)`.
#[derive(Debug, Clone, Default)]
pub struct MessageInput {
    body: String,
    parent_id: Option<String>,
    mentions: Vec<Value>,
    asks_assistant: bool,
}

impl MessageInput {
    /// A message whose body is the Markdown `body`.
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            ..Self::default()
        }
    }

    /// Replies to the message whose ID is `id`.
    pub fn reply_to(mut self, id: impl Into<String>) -> Self {
        self.parent_id = Some(id.into());
        self
    }

    /// Mentions `user`, as the picker does, by their key.
    pub fn mention<N: Authenticatable>(mut self, user: &N) -> Self {
        self.mentions
            .push(serde_json::to_value(user.auth_id()).expect("the user's key serializes to JSON"));
        self
    }

    /// Mentions the user whose key is `key`, as a forged request might, whether or not they exist.
    pub fn mention_key(mut self, key: impl Serialize) -> Self {
        self.mentions
            .push(serde_json::to_value(key).expect("the key serializes to JSON"));
        self
    }

    /// Has the assistant answer the message, as the picker's Assistant does. The tests' `sync` queue runs the
    /// job that answers during the request, with the provider of
    /// [`fake_assistant`](super::FakesAssistant::fake_assistant).
    pub fn asks_assistant(mut self) -> Self {
        self.asks_assistant = true;
        self
    }

    fn body(&self) -> Value {
        let mut body = json!({ "body": self.body, "parentId": self.parent_id, "mentions": self.mentions });
        if self.asks_assistant {
            body["asksAssistant"] = json!(true);
        }
        body
    }
}

impl<'a, U, T> TestPanel<'a, U, T> {
    /// Reads the newest page of the discussion of the record of `R` whose route key is `key`, as its
    /// sheet does, which answers a [`DiscussionThread`](schema::DiscussionThread) as JSON.
    #[track_caller]
    pub fn discussion<R: Resource<U> + Default>(&self, key: impl Display) -> TestRequest {
        self.app()
            .get(self.record_url::<R>(key, "/discussion"))
            .header("accept", "application/json")
    }

    /// Posts `message` in the discussion of the record of `R` whose route key is `key`, which answers
    /// a [`DiscussionPosted`](schema::DiscussionPosted) as JSON, with the mentions that notified
    /// nobody in its `unnotified`.
    #[track_caller]
    pub fn post_message<R: Resource<U> + Default>(&self, key: impl Display, message: MessageInput) -> TestRequest {
        self.app()
            .post(self.record_url::<R>(key, "/discussion"))
            .header("accept", "application/json")
            .json(message.body())
    }

    /// Has the assistant try again in the discussion of the record of `R` whose route key is `key`, where its
    /// answer whose ID is `answer` failed, which answers a [`DiscussionPosted`](schema::DiscussionPosted).
    #[track_caller]
    pub fn ask_again<R: Resource<U> + Default>(&self, key: impl Display, answer: &str) -> TestRequest {
        self.app()
            .post(self.record_url::<R>(key, &format!("/discussion/{answer}/answer")))
            .header("accept", "application/json")
    }

    /// Reads the newest page of the discussion of the page `P`, as its sheet does, which answers a
    /// [`DiscussionThread`](schema::DiscussionThread) as JSON.
    #[track_caller]
    pub fn page_discussion<P: PanelPage<User = U>>(&self) -> TestRequest {
        self.app()
            .get(format!("{}/discussion", self.page_url::<P>()))
            .header("accept", "application/json")
    }

    /// Posts `message` in the discussion of the page `P`, which answers a
    /// [`DiscussionPosted`](schema::DiscussionPosted) as JSON.
    #[track_caller]
    pub fn post_page_message<P: PanelPage<User = U>>(&self, message: MessageInput) -> TestRequest {
        self.app()
            .post(format!("{}/discussion", self.page_url::<P>()))
            .header("accept", "application/json")
            .json(message.body())
    }

    /// Asks the mention picker of the discussion of the record of `R` whose route key is `key` for the
    /// users whose names contain `search`, which answers the
    /// [`DiscussionUser`](schema::DiscussionUser)s that may read the record.
    #[track_caller]
    pub fn mention_candidates<R: Resource<U> + Default>(&self, key: impl Display, search: &str) -> TestRequest {
        let search = form_urlencoded::byte_serialize(search.as_bytes()).collect::<String>();
        self.app()
            .get(self.record_url::<R>(key, &format!("/discussion/mentions?search={search}")))
            .header("accept", "application/json")
    }
}

/// Assertions on the notifications of the discussions' messages that laravel-rust's notification
/// fake recorded, which the panel queues to each user that a message mentions and to a reply's
/// thread:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::notification;
///
/// let notifications = notification::fake();
/// app.halogen()
///     .post_message::<PostResource>(post.id, MessageInput::new("Can we cut the intro?").mention(&minh))
///     .acting_as(&bao)
///     .await
///     .assert_status(201);
/// notifications.assert_discussion_notified(&minh).assert_not_notified(&an);
/// ```
///
/// The fake records a notification as the message queues it. [`deliver_discussion_notification`]
/// then delivers one that was queued to a user as the queue's worker does, after whatever the test
/// changed meanwhile, such as the user's access to the record.
///
/// [`deliver_discussion_notification`]: AssertsDiscussionNotifications::deliver_discussion_notification
pub trait AssertsDiscussionNotifications: super::sealed::Sealed {
    /// Assert that a message of a discussion notified `user`.
    ///
    /// # Panics
    ///
    /// Panics when none did, listing the notifications that the fake recorded.
    fn assert_discussion_notified(&self, user: &impl NotifiedBy<DiscussionNotification>) -> &Self;

    /// Assert that a message of a discussion notified `user` with a notification that `matches`, as
    /// their notifications would store it.
    ///
    /// # Panics
    ///
    /// Panics when none did, listing the notifications that the fake recorded.
    fn assert_discussion_notified_where(
        &self,
        user: &impl NotifiedBy<DiscussionNotification>,
        matches: impl Fn(&schema::Notification) -> bool,
    ) -> &Self;

    /// Assert that no message of a discussion notified `user`.
    ///
    /// # Panics
    ///
    /// Panics when one did, listing the notifications that the fake recorded.
    fn assert_not_notified(&self, user: &impl NotifiedBy<DiscussionNotification>) -> &Self;

    /// Delivers the first discussion notification that was queued to `user`, as the queue's worker
    /// does, which checks again that they may open the panel and read the discussion: it stores the
    /// notification in their database notifications, or drops it when they have lost access since.
    /// In a panel that mails the notification, it then dispatches its
    /// [`SendDiscussionEmail`](crate::discussions::SendDiscussionEmail), which a test runs at once
    /// unless it fakes the queue.
    ///
    /// # Panics
    ///
    /// Panics when none was queued to `user`.
    ///
    /// # Errors
    ///
    /// Fails when the delivery does, as when the panel has no discussions.
    fn deliver_discussion_notification<N>(&self, user: &N) -> impl Future<Output = laravel::Result<()>>
    where
        N: NotifiedBy<DiscussionNotification> + Receives<DiscussionChannel>;
}

impl AssertsDiscussionNotifications for NotificationFake {
    #[track_caller]
    fn assert_discussion_notified(&self, user: &impl NotifiedBy<DiscussionNotification>) -> &Self {
        self.assert_sent_to::<DiscussionNotification>(user)
    }

    #[track_caller]
    fn assert_discussion_notified_where(
        &self,
        user: &impl NotifiedBy<DiscussionNotification>,
        matches: impl Fn(&schema::Notification) -> bool,
    ) -> &Self {
        self.assert_sent_to_where::<DiscussionNotification>(user, |sent| {
            sent.message::<DiscussionChannel>()
                .is_some_and(|delivery| matches(&delivery.notification))
        })
    }

    #[track_caller]
    fn assert_not_notified(&self, user: &impl NotifiedBy<DiscussionNotification>) -> &Self {
        self.assert_not_sent_to::<DiscussionNotification>(user)
    }

    async fn deliver_discussion_notification<N>(&self, user: &N) -> laravel::Result<()>
    where
        N: NotifiedBy<DiscussionNotification> + Receives<DiscussionChannel>,
    {
        let queued: RefCell<Option<DiscussionDelivery>> = RefCell::default();
        self.assert_sent_to_where::<DiscussionNotification>(user, |sent| {
            *queued.borrow_mut() = sent.message::<DiscussionChannel>().cloned();
            queued.borrow().is_some()
        });
        let (Some(delivery), Some(route)) = (queued.into_inner(), user.route()) else {
            return Err(laravel::Error::msg(
                "the user has no key that the discussions' channel reaches",
            ));
        };
        <DiscussionChannel as Channel>::send(route, delivery).await
    }
}

/// Assertions on the [`AnswerDiscussion`] that a question to the assistant queues in a record's
/// discussion, which laravel-rust's queue fake recorded:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::queue;
///
/// let queue = queue::fake();
/// app.halogen()
///     .post_message::<PostResource>(post.id, MessageInput::new("@Assistant what is still open?").asks_assistant())
///     .acting_as(&minh)
///     .await
///     .assert_status(201);
/// queue.assert_assistant_asked::<PostResource, _>(post.id, &minh);
/// ```
pub trait AssertsDiscussionAnswers: super::sealed::Sealed {
    /// Assert that `user` asked the assistant in the discussion of the record of `R` whose primary key is
    /// `key`.
    ///
    /// # Panics
    ///
    /// Panics when they didn't, listing the questions that the fake recorded.
    fn assert_assistant_asked<R: Resource<U> + Default, U: Authenticatable>(
        &self,
        key: impl Display,
        user: &U,
    ) -> &Self;

    /// Assert that nobody asked the assistant in a discussion.
    ///
    /// # Panics
    ///
    /// Panics when somebody did.
    fn assert_assistant_not_asked(&self) -> &Self;
}

impl AssertsDiscussionAnswers for QueueFake {
    #[track_caller]
    fn assert_assistant_asked<R: Resource<U> + Default, U: Authenticatable>(
        &self,
        key: impl Display,
        user: &U,
    ) -> &Self {
        let resource = R::default();
        let (slug, key, asker) = (
            resource.identity().slug(),
            key.to_string(),
            NotifiableKey::new(user.auth_id()),
        );
        let asked = self.pushed::<AnswerDiscussion>();
        assert!(
            asked
                .iter()
                .any(|pushed| pushed.record() == (slug, key.as_str()) && pushed.user == asker),
            "expected a question to the assistant on the `{slug}` record {key} by the user {asker:?}; recorded: {:#?}",
            asked
                .iter()
                .map(|pushed| (pushed.record(), &pushed.user))
                .collect::<Vec<_>>(),
        );
        self
    }

    #[track_caller]
    fn assert_assistant_not_asked(&self) -> &Self {
        self.assert_not_pushed::<AnswerDiscussion>();
        self
    }
}

/// Assertions on the [`DiscussionChanged`] that a panel that
/// [broadcasts](crate::Panel::broadcasting) sends on a record's channel as a message is posted,
/// edited or deleted, which reloads the discussion in the other browsers on the record's pages:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::broadcast;
///
/// let broadcasts = broadcast::fake();
/// app.halogen().post_message::<PostResource>(post.id, MessageInput::new("Ready?")).acting_as(&bao).await;
/// broadcasts.assert_discussion_broadcast::<PostResource, User>(post.id);
/// ```
pub trait AssertsDiscussionBroadcasts: super::sealed::Sealed {
    /// Assert that a message of the discussion of the record of `R` whose primary key is `key`
    /// changed, on the record's channel, `private-halogen.{panel}.{resource}.{key}`, with the
    /// message's ID alone.
    ///
    /// # Panics
    ///
    /// Panics when none did, listing the discussions' broadcasts that the fake recorded.
    fn assert_discussion_broadcast<R: Resource<U> + Default, U>(&self, key: impl Serialize) -> &Self;
}

impl AssertsDiscussionBroadcasts for BroadcastFake {
    #[track_caller]
    fn assert_discussion_broadcast<R: Resource<U> + Default, U>(&self, key: impl Serialize) -> &Self {
        let key = serde_json::to_value(key).expect("the key serializes to JSON");
        let suffix = format!(".{}.{}", segment(R::default().identity().slug()), key_text(&key));
        let is_record = |broadcast: &Broadcasted| {
            broadcast
                .channels
                .iter()
                .any(|channel| channel.starts_with("private-halogen.") && channel.ends_with(&suffix))
                && broadcast
                    .payload
                    .as_object()
                    .is_some_and(|payload| payload.len() == 1 && payload.get("message").is_some_and(Value::is_string))
        };
        let recorded = self.broadcasted::<DiscussionChanged>();
        assert!(
            recorded.iter().any(is_record),
            "expected a `DiscussionChanged` on the channel of the `{}` record {}; recorded: {:#?}",
            R::default().identity().slug(),
            key_text(&key),
            recorded
                .iter()
                .map(|broadcast| (&broadcast.channels, &broadcast.payload))
                .collect::<Vec<_>>(),
        );
        self
    }
}

/// Assertions on the emails of the discussions' notifications that laravel-rust's mail fake
/// recorded, which a panel with [`discussion_mail`](crate::Panel::discussion_mail) sends from the
/// [`SendDiscussionEmail`](crate::discussions::SendDiscussionEmail) that each delivered notification
/// dispatches, and which a test runs at once unless it fakes the queue:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::{mail, notification};
///
/// let (notifications, mails) = (notification::fake(), mail::fake());
/// app.halogen()
///     .post_message::<PostResource>(post.id, MessageInput::new("Can we cut the intro?").mention(&minh))
///     .acting_as(&bao)
///     .await;
/// notifications.deliver_discussion_notification(&minh).await?;
/// mails.assert_discussion_mailed(&minh);
/// ```
pub trait AssertsDiscussionMail: super::sealed::Sealed {
    /// Assert that a discussion's notification was mailed to `user`'s address, as the user
    /// type gives it.
    ///
    /// # Panics
    ///
    /// Panics when none was, listing the addresses of those that were.
    fn assert_discussion_mailed<N>(&self, user: &N) -> &Self
    where
        for<'a> &'a N: Into<Address>;

    /// Assert that no discussion's notification was mailed to `user`'s address.
    ///
    /// # Panics
    ///
    /// Panics when one was.
    fn assert_discussion_not_mailed<N>(&self, user: &N) -> &Self
    where
        for<'a> &'a N: Into<Address>;
}

impl AssertsDiscussionMail for MailFake {
    #[track_caller]
    fn assert_discussion_mailed<N>(&self, user: &N) -> &Self
    where
        for<'a> &'a N: Into<Address>,
    {
        let address: Address = user.into();
        let sent = self.sent::<DiscussionEmail>();
        assert!(
            sent.iter().any(|email| email.has_to(address.email())),
            "expected a discussion's notification mailed to {}; mailed to: {:?}",
            address.email(),
            sent.iter()
                .flat_map(|email| email.to())
                .map(Address::email)
                .collect::<Vec<_>>(),
        );
        self
    }

    #[track_caller]
    fn assert_discussion_not_mailed<N>(&self, user: &N) -> &Self
    where
        for<'a> &'a N: Into<Address>,
    {
        let address: Address = user.into();
        assert!(
            !self
                .sent::<DiscussionEmail>()
                .iter()
                .any(|email| email.has_to(address.email())),
            "expected no discussion's notification mailed to {}",
            address.email(),
        );
        self
    }
}
