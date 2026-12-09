# Discussions

- [Introduction](#introduction)
- [Turning discussions on](#turning-discussions-on)
- [Who reads and who writes](#who-reads-and-who-writes)
- [Messages](#messages)
- [Mentions and notifications](#mentions-and-notifications)
- [Email](#email)
- [Several panels and tenants](#several-panels-and-tenants)
- [Live discussions](#live-discussions)
- [Retention](#retention)
- [Testing](#testing)
- [Reference](#reference)

## Introduction

A discussion is a thread of messages about one record or one page, held by the people who may read it. The page's header has a Discussion button, with the count of the messages the user hasn't seen, and the button opens the discussion in a sheet beside the page, so the form or the record stays in view while people talk about it. Messages are Markdown, a reply joins its thread one level deep, and an `@` mention notifies the person it names, but only when that person may read what the discussion is about.

At The Forge, a post's writer and the editor who reviews it talk the post over in its review thread. Bao Le, a contributor, asks Minh Nguyen whether he may cut the benchmarks; Minh answers and mentions Linh Tran, the editor-in-chief, who gets the bell's notification and an email. The editors plan each newsletter issue in a thread of its own.

The messages live in a table of your application, whose model Halogen implements the queries for, so the `halogen` crate itself needs no database driver. A message notifies through the panel's [database notifications](panel.md#database-notifications), and by email too where the panel asks for it. Each notification and each email checks, as it goes out, that its reader may still read the discussion, in the panel and under the tenant where the message was posted. In a panel that [broadcasts](panel.md#broadcasting), the open sheets of everyone else show a new message as it is posted.

## Turning discussions on

`laravel halogen:install --discussions` writes the discussions' model to `src/models/discussion_message.rs`, exports it from `crate::models`, and writes the migration of its table, `halogen_discussion_messages`. The model is marked `#[halogen::discussion(user = User)]`. The macro implements `halogen::DiscussionStore` for it, the typed queries of one record's or one page's messages, and implements `Receives<DiscussionChannel>` for `User`, so that a message's notifications reach its users. The table holds one row for each message:

- a ULID key, which orders the messages by the time they were posted;
- the author's key, of the user model's key type. It is nullable, and set to null when the user is deleted, so that the discussion outlives the account and shows the message as a former user's;
- the panel's path, and the discussion's context: the resource's slug and the record's key, or the page's slug and, in a panel with tenants, the key of the tenant it is held under, as text;
- the key of the message it replies to, if it is a reply;
- the body, as Markdown;
- the keys of the users it mentions, as JSON;
- when it was last edited, and when it was deleted, if it was;
- when it was posted.

Its indexes serve a discussion's pages, on the panel, the context and the key, and a thread's replies, on the parent. The macro names a missing column, or an author's key that isn't nullable, as it compiles.

`Panel::discussions::<DiscussionMessage>()` turns discussions on. It comes after `database_notifications`, through which a message notifies its users, and the boot check names a panel that calls it without them:

```rust,standalone_crate
# use app::*;
use halogen::Panel;

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .broadcasting()
}
# fn main() {}
```

A resource asks for its records' discussions with `discussions` in its `#[halogen::resource]` attribute, and a schema page asks for its own with `discussions` in `#[halogen::page]`. A record's discussion shows on its View and edit pages, and a page's on the page. The discussion's routes hang under the record at `discussion`, which no record page can take as its slug, and under the page at `{panel}/{page}/discussion`. The Forge's newsletter issues have one each, where the editors plan the next issue:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Issue, IssuePolicy};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject, discussions)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((TextInput::new(Issue::subject).required().max_length(255),))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

## Who reads and who writes

Reading a discussion takes what reading its context takes. For a record, that is the record in the user's [query scope](resources.md) and the policy's `view`, or its `update` for a user who reaches the record through its edit page alone, as The Forge's contributors reach their own posts. For a page, it is the page's own access. A record outside the user's query scope answers `404`, so a contributor who asks for another writer's thread learns nothing of it, not even that it exists. In a panel with [tenants](panel.md#tenancy), the discussion is under the request's tenant, which the user belongs to, and a record of another tenant answers `404` as well.

Posting and replying take the policy's optional `discuss`, which defaults to the read access. A message is its author's to edit or delete, and a moderator's, whom the policy's optional `moderate_discussion` names: nobody, by default. A page's moderators are those whom its `moderate_discussion` names. Every request asks again, so a user who loses access to a record loses its discussion at once.

The Forge's board members and moderators read every post, and so read its review thread, but they write no more in it than in the post. The post's writer and the editors discuss it:

```rust,standalone_crate
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Post, User};

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    /// Talks a post over in its review thread: its writer and the editors.
    pub fn discuss(user: &User, post: &Post) -> Access {
        if user.role.can_edit() || (user.role.is_writer() && post.user_id == user.id) {
            Access::allow()
        } else {
            Access::deny("The post's writer and the editors discuss it.")
        }
    }
}
# fn main() {}
```

A user who may read but not post sees the thread with a line saying so in place of the composer, and the route answers `403` to a post.

## Messages

A message is Markdown of up to 10,000 characters, with GitHub's strikethrough, tables and task lists. The server renders it to HTML, where raw HTML shows as the text it is, so a `<script>` in a message reads as `<script>`. It then sanitizes the HTML with the rich editor's allow-list, which drops a link or an image whose URL has a scheme that the panel doesn't allow, such as `javascript:`. The renderer draws that HTML and nothing else.

The sheet shows the newest 50 messages, and loads older ones as the user asks. A reply joins its thread one level deep: replying to a reply adds to the thread of the message that started it, and the thread shows its replies' count. A message whose parent was deleted can't be replied to, and the composer says why. Its author edits a message in place, which marks it edited, and deleting it leaves a line in its place, so the replies under it keep their thread. Each user posts and edits at most 30 messages a minute.

The Discussion button counts the others' messages that the user hasn't seen in this browser, from the newest message they saw. The server counts them only when the discussion's newest message is one the user hasn't seen, so opening a page costs nothing more when nothing is new.

## Mentions and notifications

Typing `@` in the composer opens the mention picker, which offers the users who may read the context, by name, eight at a time, the author aside. Each candidate passes the same check through the policy as a reader does, and in a panel with tenants belongs to the discussion's tenant, so the picker of a contributor's post never offers another writer, who can't read it, nor a writer of The Anvil in a thread of The Forge. A message mentions at most 20 users.

A message notifies the users it mentions, and a reply notifies its thread's participants too, each under that check. A mention of anyone else, typed by hand or forged in the request, notifies nobody, and the author is told whom it didn't notify, in a line under the composer: "Chi Vo wasn't notified, because they can't see this." An edit notifies only the mentions it added.

A notification is titled with the author and the context, such as "Minh Nguyen mentioned you in WebAssembly components in practice", and quotes the start of the message. Its Open action, in the bell's drawer, leads each reader to the page they reach the discussion on: the record's View page when the policy's `view` lets them open it, or else its edit page, and a page's own discussion to the page. When Minh mentions Bao, Bao's notification opens his post's edit page, since contributors open no View page, and Linh's opens the View page.

Notifications are queued on the `DiscussionChannel`. A queued notification is a `DiscussionDelivery`, which holds the panel, the context and the tenant of its message, so a worker that delivers it outside the request that posted the message reads the discussion as that request did. As each one is delivered, the channel checks the user's access again, and points the Open action at the page the user reaches then. A notification to a user who lost access between the message and the delivery, such as an editor who left the desk, is dropped.

## Email

`Panel::discussion_mail` sends the discussions' notifications by email too, for the reasons it names: `DiscussionReason::Mention` for the users a message mentions, and `DiscussionReason::Reply` for a thread's participants that a reply notifies. The Forge mails a mention, so that the editors whom a contributor asks in a review thread hear of it away from the desk, and keeps a reply to the bell:

```rust,standalone_crate
# use app::*;
use halogen::{DiscussionReason, Panel};

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .discussion_mail([DiscussionReason::Mention])
}
# fn main() {}
```

It comes after `discussions`, and the boot check names a panel that calls it without them. The user type gives each user's address, as the panel's other emails take it, through `From<&User> for Address`:

```rust,standalone_crate
# use app::*;
use laravel::mail::Address;

pub struct Staff {
    pub name: String,
    pub email: String,
}

impl From<&Staff> for Address {
    fn from(staff: &Staff) -> Self {
        Address::new(&staff.email).with_name(&staff.name)
    }
}
# fn main() {}
```

An email waits on the queue like the notification it repeats, and is checked the same way when it goes out. Once the `DiscussionChannel` has stored a notification in the user's database notifications, it queues a `halogen::discussions::SendDiscussionEmail` for it, a job of its own that holds the user's key and the delivery, never a rendered email. As a worker runs the job, it loads the user again, checks again that they may open the panel and read the discussion, under the tenant of the message, and only then renders the email and sends it through the application's mailer. A user who loses access while the email waits, such as a reviewer who leaves the desk between the bell and the mail, gets no email, so the title and the start of the message never reach someone who may not read them. When the mailer fails, the job tries again, check included, up to three attempts, ten seconds and then a minute apart, as the notification's own delivery does.

The email is a `halogen::mail::DiscussionEmail`, whose subject is the notification's title, whose text quotes the start of the message, and whose button is the notification's Open link, to the page that this user reaches the discussion on when the email goes out. Its view is `halogen::mail.discussion-notification`, on laravel-rust's mail layout, and the application's mailer sends it as `config/mail` configures it. The job runs on the application's default queue connection, as the notification's delivery does.

## Several panels and tenants

Each panel holds its own discussions. A discussion's context names its panel's path, so when two [panels](panel.md#several-panels) show one record, such as a post that its writer opens in the contributors' portal at `/write` and its editor in the staff's panel at `/admin`, each panel has its own thread of it, under its own access rule, and turns discussions on with its own `discussions::<S>()`, which may name the same model.

Each panel delivers its own discussions' notifications. A notification remembers the panel that its message was posted in, and that panel checks, as the notification and its email go out, that the reader may still open it and read the discussion there, and points the Open action at the page they reach the discussion on in that panel. A contributor whom an editor mentions in the portal is led back to the portal, and a member of the staff whom the portal keeps out is never notified from it.

In a panel with [tenants](panel.md#tenancy), a record belongs to one tenant, so its discussion is its tenant's alone. A page has no record, so a page's discussion is keyed under the tenant it is held in as well: the editors of The Forge and those of The Anvil each have a thread of their own on the same page, and neither reads the other's.

A notification also remembers the tenant that its message was posted under, as `DiscussionDelivery::tenant`. As the notification and its email go out, the panel checks that the reader still belongs to that tenant, among the user's `tenants()` and through `can_access_tenant`, and reads the discussion under it, as a request under that tenant would: the queue's worker runs outside any request, and a tenant-owned record is found under its own tenant alone. The Open action then leads under the tenant, as `/admin/forge/posts/42` or `/admin/forge/board`. A writer whom an editor takes off The Forge between a mention and its delivery gets neither the notification nor the email, as their requests under The Forge would get a `404`.

## Live discussions

In a panel that broadcasts, each post, edit and delete broadcasts a `DiscussionChanged` on the context's private channel, `halogen.{panel}.{resource}.{key}` or `halogen.{panel}.{page}`, which the panel authorizes under the context's read access. In a panel with tenants, `{panel}` is followed by the tenant's segment, as `halogen.admin.forge.board`, and the tenant's own endpoint authorizes it, as [Broadcasting](panel.md#broadcasting) describes. The event carries the message's ID alone, never its text. Each open sheet loads the change as its own user, so the policy decides what each reader sees. It reads again every message it shows, back to the oldest that the user loaded, so an edit or a deletion of an older message shows as well as one of the newest. A new message from someone else is announced to screen readers. In a panel that doesn't broadcast, an open sheet polls instead.

## Retention

`halogen:prune` deletes the messages of the records that were deleted. A record's discussion otherwise lasts as long as the record.

## Testing

`halogen::testing` posts and reads discussions as a browser does, and the testing prelude brings in its assertions:

- `app.halogen().discussion::<R>(key)` reads the first page of a record's discussion, as a `DiscussionThread`, and `page_discussion::<P>()` the first page of the page `P`'s;
- `post_message::<R>(key, MessageInput::new(body))` posts a message in a record's discussion, and `post_page_message::<P>(message)` in a page's, which answer `201` with a `DiscussionPosted`, its `message` and its `unnotified` keys. `MessageInput` replies with `reply_to(id)`, and mentions with `mention(&user)` or `mention_key(key)`;
- `mention_candidates::<R>(key, search)` reads the mention picker's candidates.

These requests go to the panel `halogen::Admin`, `app.halogen().panel::<Write>()` sends them to another panel, and `app.halogen().tenant(&forge)` under a tenant. A test runs each request as a user with `acting_as`, past their multi-factor challenge in a panel that asks for one. Under `laravel::notification::fake()`, `DiscussionNotificationAssertions` reads the notifications that a message queued:

- `assert_discussion_notified(&user)` passes when a discussion notification was queued to the user, and `assert_discussion_notified_where(&user, |notification| ..)` when one was that the closure accepts, as a `halogen::schema::Notification` with its title, body and actions, as the message queued it;
- `assert_not_notified(&user)` passes when none was;
- `deliver_discussion_notification(&user)` delivers the first one queued to the user through the `DiscussionChannel`, as the queue's worker would: in the panel that its message was posted in and under the tenant that it was posted under, whatever context the test runs in. A test can change the user's access or their tenants first and see the delivery dropped, or read the delivered notification from the user's database notifications, with the Open action that leads to their page under the tenant.

In a panel that mails the notification, the delivery dispatches its `SendDiscussionEmail`. Tests run dispatched jobs at once on laravel-rust's `sync` connection, so under `laravel::mail::fake()` the email is sent by the time the delivery returns, and `DiscussionMailAssertions` reads it: `assert_discussion_mailed(&user)` passes when a discussion's email was sent to the user's address, and `assert_discussion_not_mailed(&user)` when none was. The mail fake's own `assert_sent_where::<DiscussionEmail>(..)` reads the email's subject and its link. To change the user's access while the email waits, a test holds the job with `laravel::queue::fake().only::<SendDiscussionEmail>()`, delivers the notification, takes the job from the fake's `pushed::<SendDiscussionEmail>()`, drops the fake, changes the access, and runs the job with `dispatch_sync()`. Under `laravel::broadcast::fake()`, `DiscussionBroadcastAssertions::assert_discussion_broadcast::<R, User>(key)` passes when a message broadcast its ID on the record's channel.

The Forge tests that a mention of someone who can't read the post notifies nobody and tells the author, and that the editor it does notify is mailed once the queue delivers, under The Forge:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, Publication, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, notification};

#[laravel::test]
async fn a_mention_notifies_and_mails_only_those_who_may_read_the_post(app: Application) -> laravel::Result<()> {
    let forge = Publication::factory().create().await?;
    let writer = User::factory().has(User::publications, &forge).contributor().create().await?;
    let reviewer = User::factory().has(User::publications, &forge).editor().create().await?;
    let colleague = User::factory().has(User::publications, &forge).contributor().create().await?;
    let post = create!(Post::factory() { user: &writer, reviewer_id: Some(reviewer.id) })
        .recycle(&forge)
        .await?;
    let (notifications, mails) = (notification::fake(), mail::fake());

    app.halogen()
        .tenant(&forge)
        .post_message::<PostResource>(
            post.id,
            MessageInput::new("@Reviewer, can I cut the intro?").mention(&reviewer).mention(&colleague),
        )
        .acting_as(&writer)
        .with_multi_factor_challenge_passed(&writer)
        .await
        .assert_created()
        .assert_json_path("unnotified", [colleague.id]);
    notifications
        .assert_discussion_notified(&reviewer)
        .assert_not_notified(&colleague);

    notifications.deliver_discussion_notification(&reviewer).await?;
    mails
        .assert_discussion_mailed(&reviewer)
        .assert_discussion_not_mailed(&colleague);
    Ok(())
}
```

## Reference

| Item | What it does |
|---|---|
| `laravel halogen:install --discussions` | Writes the model and the migration of `halogen_discussion_messages` |
| `#[halogen::discussion(user = User)]` | Implements `DiscussionStore` for the model, and `Receives<DiscussionChannel>` for the user |
| `Panel::discussions::<S>()` | Turns discussions on over the model `S`, after `database_notifications`, in this panel |
| `Panel::discussion_mail(reasons)` | Mails the notifications of the `DiscussionReason`s it names too, after `discussions` |
| `#[halogen::resource(.., discussions)]` | Gives each record a discussion on its View and edit pages |
| `#[halogen::page(.., discussions)]` | Gives a schema page a discussion, one for each tenant in a panel with tenants |
| The policy's `discuss` | Who posts and replies; the read access by default |
| The policy's `moderate_discussion` | Who edits and deletes the others' messages; nobody by default |
| `GET`, `POST {panel}/{resource}/{key}/discussion` | A page of a record's discussion, and a new message |
| `GET`, `POST {panel}/{page}/discussion` | A page of a page's discussion, and a new message |
| `GET {panel}/{resource}/{key}/discussion/mentions?search=` | The mention picker's candidates |
| `PATCH`, `DELETE {panel}/{resource}/{key}/discussion/{message}` | Edits or deletes a message |
| `DiscussionChanged` | Broadcast with the message's ID on the context's private channel |
| `DiscussionDelivery` | A queued notification: its panel, context, tenant, reason and notification, which its delivery reads the discussion under |
| `halogen::discussions::SendDiscussionEmail` | The queued job that checks the user's access again, under the message's tenant, and sends a notification's email |
| `halogen::mail::DiscussionEmail` | A notification's email, on the view `halogen::mail.discussion-notification` |
| `deliver_discussion_notification(&user)` | In tests, delivers a queued notification as the worker would, in its panel and under its tenant |
| `halogen:prune` | Deletes the messages of records that were deleted |
