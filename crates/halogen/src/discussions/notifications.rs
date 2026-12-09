//! What a message notifies: the users it mentions, and a reply its thread's participants, each only
//! while they may read the discussion, which the delivery checks again before it stores the
//! notification, and the email's job checks again before it sends the email where the panel asks
//! for one.

use std::sync::Arc;

use laravel::notification::{self, Receives, ToChannel};
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::context;
use super::store::UserDiscussions;
use crate::database_notifications::NotifiableKey;
use crate::http::PanelUser;
use crate::mail::DiscussionEmail;
use crate::origin::Origin;
use crate::panel::{AnyPanel, Panels};
use crate::resource::BoxFuture;
use crate::schema;

/// The channel of the discussions' notifications. It stores each in the user's database
/// notifications, as [`Database`](crate::Database) does, once it has checked, as the queue
/// delivers it, that the user may still open the panel and read the discussion; a notification to
/// a user who has lost access since is dropped. A panel with
/// [`discussion_mail`](crate::Panel::discussion_mail) then queues a [`SendDiscussionEmail`] for it.
///
/// `#[halogen::discussion(user = User)]` makes `User` receive it.
#[derive(Debug, Clone, Copy)]
pub struct DiscussionChannel;

#[notification::channel(name = "halogen.discussion")]
impl DiscussionChannel {
    async fn send(user: NotifiableKey, delivery: DiscussionDelivery) -> laravel::Result<()> {
        deliverer(&delivery.panel).await?.deliver(user, delivery).await
    }

    fn check(delivery: &DiscussionDelivery) -> laravel::Result<()> {
        crate::notification::check(&delivery.notification)
    }
}

/// A discussion's notification to one user, which the queue keeps until it is delivered: the panel
/// that delivers it, the discussion as the table keys it, why the message notifies the user, and the
/// notification itself, whose Open action the delivery points at the page that the user reaches the
/// record through, its View page or else its edit page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiscussionDelivery {
    /// The panel that the message was posted in, which delivers it, by its user type and its ID type.
    pub panel: String,
    /// The resource's slug, or the page's.
    pub context_type: String,
    /// The record's primary key, as text, or for a page the key of its tenant, empty without one.
    pub context_key: String,
    /// The key of the tenant that the message was posted under, as text, in a panel with tenants:
    /// the delivery reaches a user who still belongs to that tenant alone, and links under it.
    pub tenant: Option<String>,
    /// Why the message notifies the user.
    pub reason: DiscussionReason,
    /// The notification that the user's notifications store.
    pub notification: schema::Notification,
}

/// Why a message notifies a user, which [`Panel::discussion_mail`](crate::Panel::discussion_mail) mails for those it names.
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

/// The job that mails a discussion's notification to one user, which the [`DiscussionChannel`] of a
/// panel with [`discussion_mail`](crate::Panel::discussion_mail) queues once it has stored the
/// notification. As the queue runs it, it loads the user again and checks again that they may open
/// the panel and read the discussion, and only then sends the [`DiscussionEmail`], whose link leads
/// to the page they reach the discussion through then. An email to a user who has lost access since
/// is dropped, so the email, like the notification, never shows a discussion its user may no longer
/// read.
#[derive(Debug, Clone, Queueable)]
pub struct SendDiscussionEmail {
    /// The user, as the panel's users' table keys them.
    pub user: NotifiableKey,
    /// The notification that the email repeats.
    pub delivery: DiscussionDelivery,
}

#[job(name = "halogen.discussion-email", tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl SendDiscussionEmail {
    async fn handle(self) -> laravel::Result<()> {
        deliverer(&self.delivery.panel)
            .await?
            .mail(self.user, self.delivery)
            .await
    }
}

/// What the channel and the email's job deliver through: the panel, which knows its users.
trait Deliver: Send + Sync {
    fn deliver(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()>;

    fn mail(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()>;
}

/// What delivers the notifications of one panel's discussions, which the application keeps for each
/// panel that has them, so that in an application of several panels each delivers its own.
#[derive(Clone)]
pub(crate) struct PanelDiscussions {
    /// The panel, as a delivery names it.
    name: String,
    deliver: Arc<dyn Deliver>,
}

impl PanelDiscussions {
    /// What delivers `panel`'s discussions' notifications, when it has discussions.
    pub(crate) fn of<U: PanelUser>(panel: &Arc<AnyPanel<U>>) -> Option<Self> {
        let discussions = panel.discussions.as_ref()?;
        Some(Self {
            name: name(panel),
            deliver: Arc::new(PanelDelivery {
                panel: Arc::clone(panel),
                store: Arc::clone(&discussions.store),
            }),
        })
    }

    /// Whether it delivers the notifications of the panel that a delivery names `name`.
    pub(crate) fn is(&self, name: &str) -> bool {
        self.name == name
    }
}

/// The name of `panel` that its deliveries carry: its user type's and its ID type's paths, since
/// panels of two user types may share an ID.
pub(crate) fn name<U>(panel: &AnyPanel<U>) -> String {
    format!("{}@{}", panel.id.name, std::any::type_name::<U>())
}

/// What delivers the notifications of the panel named `name`.
async fn deliverer(name: &str) -> laravel::Result<Arc<dyn Deliver>> {
    laravel::resolve::<Panels>()
        .await?
        .discussions(name)
        .map(|discussions| discussions.deliver)
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "the panel `{name}` has no discussions: add `.discussions::<DiscussionMessage>()` to the panel"
            ))
        })
}

struct PanelDelivery<U> {
    panel: Arc<AnyPanel<U>>,
    store: Arc<dyn UserDiscussions<U>>,
}

impl<U: PanelUser> Deliver for PanelDelivery<U> {
    fn deliver(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()> {
        let (panel, store) = (self.panel.clone(), Arc::clone(&self.store));
        Box::pin(async move {
            let Some((_, notification)) = reached(&panel, store.as_ref(), &user, &delivery).await? else {
                return Ok(());
            };
            crate::database_notifications::store::store(user.clone(), notification).await?;
            if mailed(&panel, delivery.reason).is_some() {
                SendDiscussionEmail { user, delivery }.dispatch().await?;
            }
            Ok(())
        })
    }

    fn mail(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()> {
        let (panel, store) = (self.panel.clone(), Arc::clone(&self.store));
        Box::pin(async move {
            let Some(address) = mailed(&panel, delivery.reason).map(|mail| Arc::clone(&mail.address)) else {
                return Ok(());
            };
            let Some((recipient, notification)) = reached(&panel, store.as_ref(), &user, &delivery).await? else {
                return Ok(());
            };
            laravel::mail::to(address(&recipient))
                .send(email(&notification))
                .await?;
            Ok(())
        })
    }
}

/// How the panel mails the notifications of `reason`, when it does.
fn mailed<U>(panel: &AnyPanel<U>, reason: DiscussionReason) -> Option<&super::DiscussionMail<U>> {
    panel
        .discussions
        .as_ref()
        .and_then(|discussions| discussions.mail.as_ref())
        .filter(|mail| mail.reasons.contains(&reason))
}

/// The user of `key`, and the notification of `delivery` as they receive it now, with its actions
/// leading to the page they reach the discussion through, under the delivery's tenant, when the user
/// still exists, may open the panel, still belongs to the tenant and may read the discussion.
async fn reached<U: PanelUser>(
    panel: &AnyPanel<U>,
    store: &dyn UserDiscussions<U>,
    key: &NotifiableKey,
    delivery: &DiscussionDelivery,
) -> laravel::Result<Option<(U, schema::Notification)>> {
    let key = key.decode::<Value>()?;
    let Some(recipient) = store.users(std::slice::from_ref(&key)).await?.into_iter().next() else {
        return Ok(None);
    };
    let reach = reachable(
        panel,
        &recipient,
        &delivery.context_type,
        &delivery.context_key,
        delivery.tenant.as_deref(),
    )
    .await?;
    let Some((context, segment)) = reach else {
        return Ok(None);
    };
    // The queue may run the delivery outside the request's tenant, whose segment the membership gave.
    let link = segment
        .and_then(|segment| panel.tenant_url(&segment, &context.path))
        .unwrap_or_else(|| context.link(panel));
    // The author reaches the record through their page, and the recipient perhaps through another.
    let mut notification = delivery.notification.clone();
    for action in &mut notification.actions {
        action.url = Some(link.clone());
    }
    Ok(Some((recipient, notification)))
}

/// The email of `notification`, whose first action leads to the discussion.
fn email(notification: &schema::Notification) -> DiscussionEmail {
    let action = notification.actions.first();
    DiscussionEmail {
        title: notification.title.clone(),
        excerpt: notification.body.clone(),
        action: action.map(|action| action.label.clone()).unwrap_or_default(),
        url: action.and_then(|action| action.url.clone()).unwrap_or_default(),
    }
}

/// Whether `user` may open the panel, belongs to the discussion's tenant and may read `context`,
/// which a mention and a reply ask.
pub(crate) async fn may_read<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context: &context::Context,
) -> laravel::Result<bool> {
    let reach = reachable(
        panel,
        user,
        &context.context_type,
        &context.key,
        context.tenant.as_deref(),
    )
    .await?;
    Ok(reach.is_some())
}

/// The discussion that the table keys as `context_type` and `key` under the tenant whose key is
/// `tenant`, as `user` reaches it now, and the tenant's segment, when they may open the panel, belong
/// to the tenant in a panel with tenants, and may read the discussion. A panel with tenants reaches
/// nobody with a discussion under no tenant.
async fn reachable<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context_type: &str,
    key: &str,
    tenant: Option<&str>,
) -> laravel::Result<Option<(context::Context, Option<String>)>> {
    if !panel.access.check(user).await?.allowed() {
        return Ok(None);
    }
    let tenant = match panel.tenancy.members() {
        Some(members) => {
            let Some(tenant) = tenant else {
                return Ok(None);
            };
            let Some(tenant) = members.membership(user, tenant, panel.tenancy.attribute()).await? else {
                return Ok(None);
            };
            Some(tenant)
        }
        None => None,
    };
    let segment = tenant.as_ref().map(|tenant| tenant.current.segment.clone());
    // The queue may run the delivery outside the request's tenant, whose records its resources then
    // wouldn't reach: the discussion is read under the tenant that the user belongs to.
    let stored = context::stored(panel, user, context_type, key);
    let context = match tenant {
        Some(tenant) => Origin::of(panel, Some(tenant)).scope(stored).await?,
        None => stored.await?,
    };
    Ok(context.map(|context| (context, segment)))
}

#[cfg(test)]
mod tests {
    use crate::Panel;
    use serde_json::json;

    use super::*;
    use crate::{Notification, NotificationAction};

    fn delivery(url: &str) -> DiscussionDelivery {
        DiscussionDelivery {
            panel: "admin@app::User".into(),
            context_type: "posts".into(),
            context_key: "1".into(),
            tenant: None,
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
        let delivery = PanelDelivery {
            panel: panel.erased(),
            store,
        };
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

    impl Receives<DiscussionChannel> for Member {
        fn route(&self) -> Option<NotifiableKey> {
            Some(NotifiableKey::new(self.0))
        }
    }

    impl From<&Member> for laravel::mail::Address {
        fn from(member: &Member) -> Self {
            Self::new(format!("member{}@example.com", member.0))
        }
    }

    /// Runs the email's job for `key` through a panel that mails mentions and has no context of the
    /// type `posts`, without a mailer, which an email that the recheck didn't drop would fail to
    /// resolve.
    fn mail(key: i64) -> laravel::Result<()> {
        let panel = Panel::new(is_staff)
            .discussions::<Members>()
            .discussion_mail([DiscussionReason::Mention]);
        let store = crate::discussions::store::of::<Members, Member>();
        let delivery = PanelDelivery {
            panel: panel.erased(),
            store,
        };
        block_on(delivery.mail(NotifiableKey::new(key), super::tests::delivery("/admin/posts/1")))
    }

    #[test]
    fn an_email_to_a_user_who_lost_the_panel_after_the_notification_is_dropped() {
        assert!(mail(2).is_ok());
    }

    #[test]
    fn an_email_to_a_user_who_may_no_longer_read_the_context_is_dropped() {
        assert!(mail(1).is_ok());
    }

    #[test]
    fn an_email_to_a_deleted_user_is_dropped() {
        assert!(mail(99).is_ok());
    }

    #[test]
    fn the_email_leads_to_the_page_the_user_reaches_the_discussion_through() {
        let mut notification = delivery("/admin/posts/1").notification;
        notification.actions[0].url = Some("/admin/posts/1/edit".into());
        let email = email(&notification);
        assert_eq!(
            (email.title.as_str(), email.action.as_str(), email.url.as_str()),
            ("Ann mentioned you", "Open", "/admin/posts/1/edit")
        );
    }

    #[test]
    fn nobody_reads_a_context_that_the_panel_lacks_nor_a_user_who_lost_the_panel() {
        let panel = Panel::new(is_staff);
        assert!(
            block_on(reachable(&panel, &Member(2), "posts", "1", None))
                .unwrap()
                .is_none()
        );
        assert!(
            block_on(reachable(&panel, &Member(1), "posts", "1", None))
                .unwrap()
                .is_none()
        );
    }
}
