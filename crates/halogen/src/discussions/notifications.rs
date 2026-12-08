//! What a message notifies: the users it mentions, and a reply its thread's participants, each only
//! while they may read the discussion, which the delivery checks again before it stores the
//! notification, and mails it too where the panel asks.

use std::sync::Arc;

use laravel::container::Registrar;
use laravel::notification::{self, Receives, ToChannel};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::context;
use super::store::UserDiscussions;
use crate::database_notifications::NotifiableKey;
use crate::http::PanelUser;
use crate::mail::DiscussionEmail;
use crate::resource::BoxFuture;
use crate::{Panel, schema};

/// The channel of the discussions' notifications. It stores each in the user's database
/// notifications, as [`Database`](crate::Database) does, once it has checked, as the queue
/// delivers it, that the user may still open the panel and read the discussion; a notification to
/// a user who has lost access since is dropped. Under the same check, a panel with
/// [`discussion_mail`](crate::Panel::discussion_mail) queues it by email too, as a
/// [`DiscussionEmail`] with the same link.
///
/// `#[halogen::discussion(user = User)]` makes `User` receive it.
#[derive(Debug, Clone, Copy)]
pub struct DiscussionChannel;

#[notification::channel(name = "halogen.discussion")]
impl DiscussionChannel {
    async fn send(user: NotifiableKey, delivery: DiscussionDelivery) -> laravel::Result<()> {
        let deliver = laravel::resolve::<dyn Deliver>().await.map_err(|_| {
            laravel::Error::msg("the panel has no discussions: add `.discussions::<DiscussionMessage>()` to the panel")
        })?;
        deliver.deliver(user, delivery).await
    }

    fn check(delivery: &DiscussionDelivery) -> laravel::Result<()> {
        crate::notification::check(&delivery.notification)
    }
}

/// A discussion's notification to one user, which the queue keeps until it is delivered: the
/// discussion as the table keys it, why the message notifies the user, and the notification itself,
/// whose Open action the delivery points at the page that the user reaches the record through, its
/// View page or else its edit page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscussionDelivery {
    /// The resource's slug, or the page's.
    pub context_type: String,
    /// The record's primary key, as text, or empty for a page.
    pub context_key: String,
    /// Why the message notifies the user.
    pub reason: DiscussionReason,
    /// The notification that the user's notifications store.
    pub notification: schema::Notification,
}

/// Why a message notifies a user, which [`Panel::discussion_mail`] mails for those it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiscussionReason {
    /// The message mentions them.
    Mention,
    /// The message replies in a thread they took part in.
    Reply,
}

/// The notification of a message, which the panel queues to each user that it notifies.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscussionNotification(pub DiscussionDelivery);

impl<N: Receives<DiscussionChannel>> notification::Notification<N> for DiscussionNotification {
    type Channels = DiscussionChannel;
}

impl<N> ToChannel<DiscussionChannel, N> for DiscussionNotification {
    fn message(&self, _user: &N) -> laravel::Result<impl Into<DiscussionDelivery>> {
        Ok(self.0.clone())
    }
}

/// What the channel delivers through: the panel, which knows its users.
trait Deliver: Send + Sync {
    fn deliver(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()>;
}

struct PanelDelivery<U> {
    panel: Panel<U>,
    store: Arc<dyn UserDiscussions<U>>,
}

impl<U: PanelUser> Deliver for PanelDelivery<U> {
    fn deliver(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()> {
        let (panel, store) = (self.panel.clone(), Arc::clone(&self.store));
        Box::pin(async move {
            let key = user.decode::<Value>()?;
            let Some(recipient) = store.users(std::slice::from_ref(&key)).await?.into_iter().next() else {
                return Ok(());
            };
            let Some(context) = reachable(&panel, &recipient, &delivery.context_type, &delivery.context_key).await?
            else {
                return Ok(());
            };
            // The author reaches the record through their page, and the recipient perhaps through another.
            let mut notification = delivery.notification;
            for action in &mut notification.actions {
                action.url = Some(context.link.clone());
            }
            let email = panel
                .discussions
                .as_ref()
                .and_then(|discussions| discussions.mail.as_ref())
                .filter(|mail| mail.reasons.contains(&delivery.reason))
                .map(|mail| ((mail.address)(&recipient), email(&notification, &context.link)));
            crate::database_notifications::store::store(user, notification).await?;
            if let Some((address, email)) = email {
                laravel::mail::to(address).queue(email).await?;
            }
            Ok(())
        })
    }
}

/// The email of `notification`, whose action links to `link`.
fn email(notification: &schema::Notification, link: &str) -> DiscussionEmail {
    DiscussionEmail {
        title: notification.title.clone(),
        excerpt: notification.body.clone(),
        action: notification
            .actions
            .first()
            .map(|action| action.label.clone())
            .unwrap_or_default(),
        url: link.to_owned(),
    }
}

/// Whether `user` may open the panel and read the discussion that the table keys as
/// `context_type` and `key`, which a mention and a reply ask.
pub(crate) async fn may_read<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    context_type: &str,
    key: &str,
) -> laravel::Result<bool> {
    Ok(reachable(panel, user, context_type, key).await?.is_some())
}

/// The discussion that the table keys as `context_type` and `key`, as `user` reaches it now, when
/// they may open the panel and read it, which a delivery asks.
async fn reachable<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    context_type: &str,
    key: &str,
) -> laravel::Result<Option<context::Context>> {
    if !panel.access.check(user).await?.allowed() {
        return Ok(None);
    }
    context::stored(panel, user, context_type, key).await
}

/// Makes the panel the one that the channel delivers through.
pub(crate) fn register<U: PanelUser>(app: &mut Registrar, panel: &Panel<U>, store: Arc<dyn UserDiscussions<U>>) {
    app.instance_as::<dyn Deliver>(Arc::new(PanelDelivery {
        panel: panel.clone(),
        store,
    }));
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Notification, NotificationAction};

    fn delivery(url: &str) -> DiscussionDelivery {
        DiscussionDelivery {
            context_type: "posts".into(),
            context_key: "1".into(),
            reason: DiscussionReason::Mention,
            notification: Notification::new("Ann mentioned you")
                .actions([NotificationAction::new("Open").url(url)])
                .into(),
        }
    }

    #[test]
    fn a_delivery_round_trips_through_the_queue() {
        let delivery = delivery("/admin/posts/1");
        let json = serde_json::to_value(&delivery).unwrap();
        assert_eq!(json["contextType"], json!(null));
        assert_eq!(json["context_type"], json!("posts"));
        assert_eq!(serde_json::from_value::<DiscussionDelivery>(json).unwrap(), delivery);
    }

    #[test]
    fn the_channel_checks_the_action_urls() {
        assert!(<DiscussionChannel as notification::Channel>::check(&delivery("/admin/posts/1")).is_ok());
        assert!(<DiscussionChannel as notification::Channel>::check(&delivery("javascript:x")).is_err());
    }

    #[derive(Debug, Clone, PartialEq, Serialize)]
    struct Member(i64);

    impl laravel::auth::Authenticatable for Member {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            self.0
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    /// A table whose only users are members 1 and 2, and which holds no message.
    struct Members;

    impl crate::discussions::DiscussionStore<Member> for Members {
        async fn post(_: crate::discussions::NewMessage) -> laravel::Result<String> {
            unreachable!("a delivery writes no message")
        }

        async fn page(
            _: crate::discussions::ContextRef<'_>,
            _: Option<&str>,
            _: u64,
        ) -> laravel::Result<Vec<crate::discussions::StoredMessage<Member>>> {
            Ok(Vec::new())
        }

        async fn find(
            _: crate::discussions::ContextRef<'_>,
            _: &str,
        ) -> laravel::Result<Option<crate::discussions::StoredMessage<Member>>> {
            Ok(None)
        }

        async fn edit(_: &str, _: String, _: Vec<Value>) -> laravel::Result<()> {
            unreachable!("a delivery edits no message")
        }

        async fn delete(_: &str) -> laravel::Result<()> {
            unreachable!("a delivery deletes no message")
        }

        async fn latest(_: crate::discussions::ContextRef<'_>) -> laravel::Result<Option<String>> {
            Ok(None)
        }

        async fn unread(_: crate::discussions::ContextRef<'_>, _: &Member, _: Option<&str>) -> laravel::Result<u64> {
            Ok(0)
        }

        async fn participants(_: crate::discussions::ContextRef<'_>, _: &str) -> laravel::Result<Vec<Member>> {
            Ok(Vec::new())
        }

        async fn users(keys: &[Value]) -> laravel::Result<Vec<Member>> {
            Ok(keys
                .iter()
                .filter_map(Value::as_i64)
                .filter(|key| [1, 2].contains(key))
                .map(Member)
                .collect())
        }

        async fn search_users(_: &str, _: u64) -> laravel::Result<Vec<Member>> {
            Ok(vec![Member(1), Member(2)])
        }

        async fn keys(_: &str, _: &str) -> laravel::Result<Vec<String>> {
            Ok(Vec::new())
        }

        async fn forget(_: &str, _: &str, _: &[String]) -> laravel::Result<u64> {
            Ok(0)
        }

        async fn has_table() -> laravel::Result<bool> {
            Ok(true)
        }
    }

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    /// Member 1 may open the panel, and member 2 no longer may.
    fn is_staff(member: &Member) -> bool {
        member.0 == 1
    }

    /// Delivers to `key` through a panel that has no context of the type `posts`, without the
    /// notifications' store, which a delivery that the recheck didn't drop would fail to resolve.
    fn deliver(key: i64) -> laravel::Result<()> {
        let panel = Panel::new(is_staff);
        let store = crate::discussions::store::of::<Members, Member>();
        let delivery = PanelDelivery { panel, store };
        block_on(delivery.deliver(NotifiableKey::new(key), super::tests::delivery("/admin/posts/1")))
    }

    #[test]
    fn a_delivery_to_a_user_who_lost_the_panel_is_dropped() {
        assert!(deliver(2).is_ok());
    }

    #[test]
    fn a_delivery_to_a_user_who_may_no_longer_read_the_context_is_dropped() {
        assert!(deliver(1).is_ok());
    }

    #[test]
    fn a_delivery_to_a_deleted_user_is_dropped() {
        assert!(deliver(99).is_ok());
    }

    #[test]
    fn nobody_reads_a_context_that_the_panel_lacks_nor_a_user_who_lost_the_panel() {
        let panel = Panel::new(is_staff);
        assert!(!block_on(may_read(&panel, &Member(2), "posts", "1")).unwrap());
        assert!(!block_on(may_read(&panel, &Member(1), "posts", "1")).unwrap());
    }
}
