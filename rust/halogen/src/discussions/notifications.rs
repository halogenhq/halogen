// The delivery checks again that each user may read the discussion, and the email's job checks it once more.

use std::sync::Arc;

use laravel::notification::{self, Receives, ToChannel};
use laravel::queue::{Queueable, job};
use laravel::str::Str;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::answers::{self, AskedQuestion};
use super::context::{self, Context};
use super::mutes;
use super::store::UserDiscussions;
use crate::database_notifications::NotifiableKey;
use crate::i18n;
use crate::mail::{DiscussionEmail, Reader};
use crate::panel::{AnyPanel, Panels};
use crate::resource::BoxFuture;
use crate::schema;
use crate::workplace::Workplace;
use crate::{Notification, NotificationAction, PanelUser};

/// The channel of the discussions' notifications. It stores each in the user's database
/// notifications, as [`Database`](crate::Database) does, once it has checked, as the queue
/// delivers it, that the user may still open the panel and read the discussion; a notification to
/// a user who has lost access since is dropped. A panel with
/// [`discussion_mail`](crate::Panel::discussion_mail) then queues a [`SendDiscussionEmail`] for it.
///
/// `#[derive(halogen::DiscussionStore)]` makes `User` receive it.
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
/// that delivers it, the discussion as the table keys it, why the message notifies the user, who wrote it,
/// and the notification itself. The delivery words the notification's title and its Open action in the
/// user's language, and points the action at the page that the user reaches the record through, its View
/// page or else its edit page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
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
    /// The name of the message's author.
    pub author: String,
    /// The notification that the user's notifications store.
    pub notification: schema::Notification,
}

/// Why a message notifies a user, which [`Panel::discussion_mail`](crate::Panel::discussion_mail) mails for those it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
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
#[non_exhaustive]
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

pub(super) trait Deliver: Send + Sync {
    fn deliver(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()>;

    fn mail(&self, user: NotifiableKey, delivery: DiscussionDelivery) -> BoxFuture<'static, ()>;

    fn answer(&self, user: NotifiableKey, question: AskedQuestion) -> BoxFuture<'static, ()>;

    fn fail_answer(&self, question: AskedQuestion) -> BoxFuture<'static, ()>;
}

#[derive(Clone)]
pub(crate) struct PanelDiscussions {
    name: String,
    deliver: Arc<dyn Deliver>,
}

impl PanelDiscussions {
    pub(crate) fn of<U: PanelUser>(panel: &Arc<AnyPanel<U>>) -> Option<Self> {
        let discussions = panel.features.discussions.as_ref()?;
        Some(Self {
            name: panel.name(),
            deliver: Arc::new(PanelDelivery {
                panel: Arc::clone(panel),
                store: Arc::clone(&discussions.store),
            }),
        })
    }

    pub(crate) fn is(&self, name: &str) -> bool {
        self.name == name
    }
}

pub(super) async fn deliverer(name: &str) -> laravel::Result<Arc<dyn Deliver>> {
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
            let Some(Reached { notification, .. }) = reached(&panel, store.as_ref(), &user, &delivery).await? else {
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
            let Some(reached) = reached(&panel, store.as_ref(), &user, &delivery).await? else {
                return Ok(());
            };
            if mutes::is_muted(&panel, &reached.recipient, None).await? {
                return Ok(());
            }
            let reader = Reader::new(reached.locale, Arc::clone(&panel.localization.translator));
            laravel::mail::to(address(&reached.recipient))
                .locale(&reader.locale)
                .send(email(&reader, &reached.notification, reached.profile))
                .await?;
            Ok(())
        })
    }

    fn answer(&self, user: NotifiableKey, question: AskedQuestion) -> BoxFuture<'static, ()> {
        let panel = Arc::clone(&self.panel);
        Box::pin(async move { answers::answer(&panel, &user, &question).await })
    }

    fn fail_answer(&self, question: AskedQuestion) -> BoxFuture<'static, ()> {
        let panel = Arc::clone(&self.panel);
        Box::pin(async move { answers::fail(&panel, &question).await })
    }
}

fn mailed<U>(panel: &AnyPanel<U>, reason: DiscussionReason) -> Option<&super::DiscussionMail<U>> {
    panel
        .features
        .discussions
        .as_ref()
        .and_then(|discussions| discussions.mail.as_ref())
        .filter(|mail| mail.reasons.contains(&reason))
}

struct Reached<U> {
    recipient: U,
    locale: String,
    notification: schema::Notification,
    /// The profile's URL, where the user turns the emails off.
    profile: Option<String>,
}

// Checked again as it is delivered: the user may have lost the panel, the tenant or the discussion since.
async fn reached<U: PanelUser>(
    panel: &AnyPanel<U>,
    store: &dyn UserDiscussions<U>,
    key: &NotifiableKey,
    delivery: &DiscussionDelivery,
) -> laravel::Result<Option<Reached<U>>> {
    let key = key.decode::<Value>()?;
    let Some(recipient) = store.users(std::slice::from_ref(&key)).await?.into_iter().next() else {
        return Ok(None);
    };
    let locale = reading_locale(panel, &recipient);
    let reach = reachable(
        panel,
        &recipient,
        &delivery.context_type,
        &delivery.context_key,
        delivery.tenant.as_deref(),
    );
    let Some((context, segment)) = i18n::within_locale(&locale, reach).await? else {
        return Ok(None);
    };
    // The queue may run the delivery outside the request's tenant, whose segment the membership gave.
    let url = |path: &str| {
        segment
            .as_deref()
            .and_then(|segment| panel.tenant_url(segment, path))
            .unwrap_or_else(|| panel.url(path))
    };
    let link = url(&context.path);
    let profile = panel
        .profile_slug()
        .filter(|_| panel.switches_discussion_mail())
        .map(|slug| url(&format!("/{slug}")));
    // The author reaches the record through their page, and the recipient perhaps through another.
    let mut notification = delivery.notification.clone();
    i18n::in_locale(&locale, || {
        notification.title = title(panel, delivery.reason, &delivery.author, &context.title);
        for action in &mut notification.actions {
            action.label = panel.trans("discussions.notifications.open", &[]);
            action.url = Some(link.clone());
        }
    });
    Ok(Some(Reached {
        recipient,
        locale,
        notification,
        profile,
    }))
}

// The reader's preferred locale, or else the panel's: the author's, which the queue carries, is never theirs.
fn reading_locale<U>(panel: &AnyPanel<U>, reader: &U) -> String {
    let localization = &panel.localization;
    let own = panel.features.discussions.as_ref().and_then(|discussions| {
        (discussions.preferred_locale)(reader).or_else(|| {
            let address = (discussions.mail.as_ref()?.address)(reader);
            address.locale().map(str::to_owned)
        })
    });
    localization.preferred_locale(reader, own).unwrap_or_else(|| {
        let locale = localization.translator.negotiate(&localization.locale);
        locale.unwrap_or(i18n::FALLBACK).to_owned()
    })
}

pub(crate) fn title<U>(panel: &AnyPanel<U>, reason: DiscussionReason, author: &str, title: &str) -> String {
    let key = match reason {
        DiscussionReason::Mention => "discussions.notifications.mentioned",
        DiscussionReason::Reply => "discussions.notifications.replied",
    };
    panel.trans(key, &[("name", &author), ("title", &title)])
}

/// Queues to `users` the notification of the message `body` of `author`, by their name.
pub(crate) async fn notify<U: PanelUser>(
    panel: &AnyPanel<U>,
    author: String,
    context: &Context,
    users: Vec<U>,
    reason: DiscussionReason,
    body: &str,
) -> laravel::Result<()> {
    let Some(discussions) = panel.features.discussions.as_ref().filter(|_| !users.is_empty()) else {
        return Ok(());
    };
    let notification = Notification::new(title(panel, reason, &author, &context.title))
        .body(excerpt(body))
        .icon(schema::Icon::MessageCircle)
        .actions([
            NotificationAction::new(panel.trans("discussions.notifications.open", &[])).url(context.link(panel)),
        ]);
    let delivery = DiscussionDelivery {
        panel: panel.name(),
        context_type: context.context_type.clone(),
        context_key: context.key.clone(),
        tenant: context.tenant.clone(),
        reason,
        author,
        notification: notification.into(),
    };
    (discussions.notify)(users, delivery).await
}

const EXCERPT: usize = 140;

fn excerpt(body: &str) -> String {
    body.squish().limit_with(EXCERPT, "…")
}

fn email(reader: &Reader, notification: &schema::Notification, profile: Option<String>) -> DiscussionEmail {
    let action = notification.actions.first();
    DiscussionEmail {
        title: notification.title.clone(),
        excerpt: notification.body.clone(),
        action: action.map(|action| action.label.clone()).unwrap_or_default(),
        url: action.and_then(|action| action.url.clone()).unwrap_or_default(),
        reason: reader.text("mail.discussion.reason", &[]),
        turn_off: reader.text("mail.discussion.turn_off", &[]),
        profile,
        link_hint: reader.text("mail.link", &[]),
    }
}

pub(crate) async fn may_read<U: PanelUser>(panel: &AnyPanel<U>, user: &U, context: &Context) -> laravel::Result<bool> {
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

async fn reachable<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    context_type: &str,
    key: &str,
    tenant: Option<&str>,
) -> laravel::Result<Option<(Context, Option<String>)>> {
    if !panel.access.rule.check(user).await?.allowed() {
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
        Some(tenant) => Workplace::of(panel, Some(tenant)).scope(stored).await?,
        None => stored.await?,
    };
    Ok(context.map(|context| (context, segment)))
}

#[cfg(test)]
mod tests {
    use crate::Panel;
    use serde_json::json;

    use super::*;
    use crate::ready::ready;

    fn delivery(url: &str) -> DiscussionDelivery {
        DiscussionDelivery {
            panel: "admin@app::User".into(),
            context_type: "posts".into(),
            context_key: "1".into(),
            tenant: None,
            reason: DiscussionReason::Mention,
            author: "Ann".into(),
            notification: Notification::new("Ann mentioned you")
                .actions([NotificationAction::new("Open").url(url)])
                .into(),
        }
    }

    #[test]
    fn an_excerpt_is_one_line_cut_at_its_length() {
        assert_eq!(excerpt("Cut the\n\nintro?"), "Cut the intro?");
        let long = "word ".repeat(60);
        let cut = excerpt(&long);
        assert!(cut.ends_with('…'));
        assert!(cut.chars().count() <= EXCERPT + 1);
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

    #[laravel::model::model(table = "halogen_discussion_messages")]
    struct Members {
        id: i64,
    }

    impl crate::store::DiscussionStore<Member> for Members {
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

        async fn forget_message(_: &str) -> laravel::Result<()> {
            unreachable!("a delivery deletes no message")
        }

        async fn start_answer(_: crate::discussions::NewAnswer) -> laravel::Result<String> {
            unreachable!("a delivery asks nothing")
        }

        async fn complete_answer(_: &str, _: String, _: schema::DiscussionAnswerRead) -> laravel::Result<bool> {
            unreachable!("a delivery answers nothing")
        }

        async fn fail_answer(_: &str) -> laravel::Result<bool> {
            unreachable!("a delivery answers nothing")
        }

        async fn is_answering(_: crate::discussions::ContextRef<'_>) -> laravel::Result<bool> {
            Ok(false)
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

    fn is_staff(member: &Member) -> bool {
        member.0 == 1
    }

    // Without the notifications' store, which a delivery that the recheck didn't drop would fail to resolve.
    fn deliver(key: i64) -> laravel::Result<()> {
        let panel = Panel::new(is_staff);
        let store = crate::discussions::store::of::<Members, Member>();
        let delivery = PanelDelivery {
            panel: panel.erased(),
            store,
        };
        ready(delivery.deliver(NotifiableKey::new(key), super::tests::delivery("/admin/posts/1")))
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

    // Without a mailer, which an email that the recheck didn't drop would fail to resolve.
    fn mail(key: i64) -> laravel::Result<()> {
        let panel = Panel::new(is_staff)
            .discussions::<Members>()
            .discussion_mail([DiscussionReason::Mention]);
        let store = crate::discussions::store::of::<Members, Member>();
        let delivery = PanelDelivery {
            panel: panel.erased(),
            store,
        };
        ready(delivery.mail(NotifiableKey::new(key), super::tests::delivery("/admin/posts/1")))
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

    #[laravel::test(app = crate::i18n::tests::localized)]
    fn the_email_leads_to_the_page_the_user_reaches_the_discussion_through(_app: laravel::Application) {
        let mut notification = delivery("/admin/posts/1").notification;
        notification.actions[0].url = Some("/admin/posts/1/edit".into());
        let email = email(&Reader::new("en".to_owned(), Arc::default()), &notification, None);
        assert_eq!(
            (email.title.as_str(), email.action.as_str(), email.url.as_str()),
            ("Ann mentioned you", "Open", "/admin/posts/1/edit")
        );
    }

    #[test]
    fn a_reader_without_a_preference_reads_the_panels_language() {
        let panel = Panel::new(is_staff).locale("vi");
        assert_eq!(reading_locale(&panel, &Member(1)), "vi");
        let chosen = panel.preferred_locale_with(|member: &Member| (member.0 == 1).then(|| "en-GB".to_owned()));
        assert_eq!(reading_locale(&chosen, &Member(1)), "en");
        assert_eq!(reading_locale(&chosen, &Member(2)), "vi");
    }

    #[test]
    fn nobody_reads_a_context_that_the_panel_lacks_nor_a_user_who_lost_the_panel() {
        let panel = Panel::new(is_staff);
        assert!(
            ready(reachable(&panel, &Member(2), "posts", "1", None))
                .unwrap()
                .is_none()
        );
        assert!(
            ready(reachable(&panel, &Member(1), "posts", "1", None))
                .unwrap()
                .is_none()
        );
    }
}
