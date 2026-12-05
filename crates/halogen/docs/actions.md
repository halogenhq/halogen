# Actions

- [Introduction](#introduction)
- [Record actions](#record-actions)
- [Modals and input](#modals-and-input)
  - [Opening on the record](#opening-on-the-record)
  - [Steps](#steps)
  - [Footer actions](#footer-actions)
  - [Shaping the modal](#shaping-the-modal)
- [How an action shows](#how-an-action-shows)
  - [Triggers](#triggers)
  - [On each record](#on-each-record)
  - [When the policy denies](#when-the-policy-denies)
  - [Rate limits](#rate-limits)
- [Results and notifications](#results-and-notifications)
- [Listing a resource's actions](#listing-a-resources-actions)
  - [Groups](#groups)
  - [Linking to an action](#linking-to-an-action)
- [URL actions](#url-actions)
- [Bulk actions](#bulk-actions)
- [Page actions](#page-actions)
  - [User menu actions](#user-menu-actions)
- [Built-in actions](#built-in-actions)

## Introduction

An action is an operation that a user runs from the panel, such as publishing a post. It is a type, not a string: `#[derive(halogen::Action)]` names it on the wire by its type's name in kebab case, `publish-selected` for `PublishSelected`, and implementing `Action<PostResource>` makes it an action of the posts resource, whose records it receives typed. Lists and tests name it by its type, as `actions.add::<Publish>()` and `call_action::<PostResource, Publish>(..)`, so an action that isn't one of the resource's fails to compile.

An action is one of five kinds:

- A record action runs on one record, from its row.
- A [bulk action](#bulk-actions) runs on the records selected in the list.
- A [page action](#page-actions) runs on no record, from a schema page's header.
- A [user menu action](#user-menu-actions) runs on no record, from the user menu.
- A [URL action](#url-actions) only opens a page.

All but URL actions implement `authorize`, a required method, so none can be added without its authorization.

A run of a record action finds the record in the resource's `query` scope, checks that the record offers the action to the user, validates the modal's input, and runs `handle`, inside a transaction when the panel wraps its writes in one (see [Requests and writes](panel.md#requests-and-writes)). It then dispatches `halogen::events::ActionRan` with the changes that the run made to the form's columns (see [Transactions and write events](resources.md#transactions-and-write-events)).

## Record actions

The Forge's editors publish a post, at once or at the time the modal sets:

```rust
# use app::*;
use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, Input, Notification};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

#[derive(Action)]
pub struct Publish;

#[derive(Input, Serialize, Deserialize)]
pub struct PublishInput {
    /// When readers see the post: now, unless set.
    pub published_at: Option<Timestamp>,
}

impl Action<PostResource> for Publish {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        definition
            .icon(Icon::Send)
            .color(Color::Success)
            .requires_confirmation()
            .schema((DateTimePicker::new(PublishInput::published_at)
                .label("Publish at")
                .helper_text("Leave it empty to publish now."),))
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        post.update()
            .stage(Stage::Ready)
            .published(true)
            .published_at(input.published_at.unwrap_or_else(Timestamp::now))
            .await?;
        Ok(ActionResult::success(Notification::new("Published.").body(post.title.clone())))
    }
}
# fn main() {}
```

`definition` builds on the definition it is given, as a resource's `form` builds on its form, so that its closures' records are typed. `authorize` decides whether the user may run the action on a record, usually through a policy method: a record it denies doesn't offer the action, and a request that runs it anyway gets a `403` with the denial's message. `handle` writes the record through the model, as `post.update().published(true).await`, so that the model's hooks and events run, and returns the [result](#results-and-notifications) that the user sees. An error from `handle` rolls the write back, and a client error, such as `laravel::abort_with(409, "..")`, shows its message as a danger toast.

## Modals and input

An action with `type Input = ()` runs without a modal, or after a confirmation when its definition says `requires_confirmation()`. An action that collects input names a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each of the struct's fields a typed key, such as `PublishInput::published_at`, which the modal's [fields](fields.md) take in `schema((..))`, as a resource's form fields take a model's columns. The server validates the input with the fields' rules, as it validates a create form, decodes it into the struct and passes it to `handle`; a value that doesn't decode is its field's error.

A modal's fields work as a form's do, conditions included, within these limits:

- A field can't be `unique`, since an input has no table to check it against; the panel fails to boot.
- A relationship select chooses among the records that the resource's form offers on the column of the same name and title, so that both keep to the same scope and policy. The panel fails to boot when the form has no such select.
- A file field uploads for a column of a resource's form, so a modal holds none.

Each action's endpoint answers [Precognition](https://laravel.com/docs/precognition) requests: the server authorizes the request as it would the run, validates the input, or only the fields that the request names, and stops before `handle` with a `204` when the input is valid. The modal sends one before a wizard's next [step](#steps) and before a [footer action](#footer-actions) opens. A Precognition request runs nothing, so it doesn't count against the action's [rate limit](#rate-limits); Precognition requests are throttled to 60 a minute per user.

When the panel turns [`unsaved_changes_alerts()`](panel.md#requests-and-writes) on, closing a modal whose fields the user changed, by Cancel, Escape, the close button or a click outside it, asks first whether to discard the changes, and leaving the page asks as a form does.

### Opening on the record

A record action's modal can show the record it opens for. The page asks for what the modal shows of the record when the modal opens, as a partial reload of the page's `actionModal` prop, which the server authorizes as the run: a user who may not run the action on the record gets the run's `403`, which shows as a danger toast, and no modal.

| Method | Shows |
|---|---|
| `fill(\|record, user: &User\| Input { .. })` | The input that the fields start from, in place of their defaults. A relationship select shows the label of the record it starts on. A field that the user may not see receives nothing. |
| `modal_heading_with(\|record\| ..)` | The heading, worded for the record, in place of `modal_heading`. |
| `modal_description_with(\|record\| ..)` | The text under the heading, worded for the record, in place of `modal_description`. |
| `content(Infolist::new().components((..)))` | The record's entries above the fields, read-only, as the View page shows its infolist (see [Entries](entries.md)). The panel fails to boot when it has a lazy section, which the modal shows at once. |

`fill`'s user is the resource's user type, which the panel checks as it boots. A bulk, page or user menu action has no one record to show, so the panel fails to boot when one of them sets these. Handing a post to another writer opens on the post's current author, among the staff that the post form's author select offers:

```rust
# use app::*;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

#[derive(Action)]
pub struct ChangeAuthor;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeAuthorInput {
    pub user_id: i64,
}

impl Action<PostResource> for ChangeAuthor {
    type Input = ChangeAuthorInput;

    fn definition(definition: ActionDefinition<Post, ChangeAuthorInput>) -> ActionDefinition<Post, ChangeAuthorInput> {
        definition
            .icon(Icon::UserPen)
            .schema((Select::relationship(ChangeAuthorInput::user_id, User::name)
                .label("New author")
                .required(),))
            .fill(|post, _: &User| ChangeAuthorInput { user_id: post.user_id })
            .modal_heading("Hand the post over")
            .modal_description("The new author can edit, publish and delete it.")
            .modal_submit_action_label("Change author")
            .modal_icon(Icon::UserPen)
            .modal_width(Width::Medium)
            .rate_limit(5)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::change_author(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: ChangeAuthorInput) -> laravel::Result<ActionResult> {
        post.update().user_id(input.user_id).await?;
        Ok(ActionResult::success("Author changed."))
    }
}
# fn main() {}
```

### Steps

`steps([Step::new("Event").schema((..)), Step::new("Time").schema((..))])` lays a long modal out as a wizard of `halogen::form::Step`s, in place of `schema((..))`, which the user goes through one step at a time. "Next" sends the step's fields to the action's endpoint as a Precognition request and opens the next step once they are valid, and the last step runs the action. The modal keeps its open step to itself, out of the page's URL, and starts again at the first step each time it opens. Each kind of action, bulk and page actions included, takes steps.

### Footer actions

`extra_footer_action::<A>()` offers another record action beside the modal's submit button, which runs instead of this one. It validates this modal's input first, as a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` reads of that input. When `A` runs, both modals close; when its modal closes, this one is as the user left it, with the focus back on `A`'s button. `A` runs at its parent's endpoint, as `publish.schedule-post`, under its own `authorize`, and may offer footer actions of its own.

Publish's modal offers "Schedule instead", which plans the post into the editorial calendar at the time that Publish's modal holds, without publishing it yet:

```rust
# use app::*;
use halogen::action::FooterAction;
use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::actions::PublishInput;
use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

#[derive(Action)]
pub struct SchedulePost;

#[derive(Input, Serialize, Deserialize)]
pub struct SchedulePostInput {
    pub publish_on: Option<Timestamp>,
}

impl Action<PostResource> for SchedulePost {
    type Input = SchedulePostInput;

    fn definition(definition: ActionDefinition<Post, SchedulePostInput>) -> ActionDefinition<Post, SchedulePostInput> {
        definition
            .label("Schedule instead")
            .icon(Icon::CalendarClock)
            .schema((DateTimePicker::new(SchedulePostInput::publish_on)
                .label("Publish on")
                .required(),))
            .modal_submit_action_label("Schedule")
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: SchedulePostInput) -> laravel::Result<ActionResult> {
        post.update()
            .stage(Stage::Ready)
            .published_at(input.publish_on)
            .await?;
        Ok(ActionResult::success("Scheduled."))
    }
}

impl FooterAction<PublishInput> for SchedulePost {
    type Resource = PostResource;

    fn fill(_post: &Post, _user: &User, publish: PublishInput) -> SchedulePostInput {
        SchedulePostInput { publish_on: publish.published_at }
    }
}
# fn main() {}
```

Publish's definition then adds `.extra_footer_action::<SchedulePost>()`. An action whose input isn't the parent's `FooterAction` input, or of another resource, fails to compile.

### Shaping the modal

| Method | Sets | Unless set |
|---|---|---|
| `modal_heading` | The modal's heading | The action's label |
| `modal_description` | The text under the heading | A confirmation asks whether to go on |
| `modal_submit_action_label` | The label of the button that runs the action | "Confirm" for a confirmation, "Submit" for a modal with fields |
| `modal_icon` | The icon beside the heading | A warning sign for a confirmation |
| `modal_icon_color` | The icon's color, such as `Color::Success` for an approval | Gray |
| `modal_width` | How wide the modal is at most | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields |
| `modal_alignment` | Where the icon, heading, description and buttons align, as a `halogen::schema::Alignment` | Centered in a modal of `Width::Small`; otherwise the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Keeps the heading and the buttons in view while the body scrolls between them | A dialog scrolls as a whole |
| `without_closing_by_clicking_away()` | Leaves the modal open on a click outside it, for a form that would be costly to fill again | A click outside closes it; Escape, the close button and Cancel always do |
| `slide_over()` | Opens the modal as a panel that slides over from the side of the page, which leaves room for a long form, such as The Forge's `Repeater` of speakers | A dialog |
| `slide_over_position` | The side a slide-over enters from, `SlideOverPosition::Start` or `End`, which follow the page's writing direction | The end |

`modal_width` takes a `halogen::Width`, the same sizes that the panel's [content width](panel.md#layout) takes, from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`. A slide-over keeps its heading and buttons in view.

## How an action shows

### Triggers

An action shows as its trigger: in a table's rows, a link unless it says otherwise, and in a page's header, a button.

| Option | Does |
|---|---|
| `label`, `icon` | The trigger's text and icon. The label defaults to the type's name in sentence case, "Publish selected" for `PublishSelected`. |
| `button()`, `link()`, `icon_button()`, `badge()` | Shows the trigger as a button, a link, its icon alone, which its label still names for assistive technology and shows as its tooltip, or a badge, as a status that the user can act on. |
| `color(Color::Success)` | The trigger's color, through the panel's color tokens in both themes. A button is filled with it, a link and an icon button take it as their text's, and a badge is tinted with it. A button without a color is outlined on the card. In a group's menu, `Color::Danger` reads as destructive and any other color tints the item's text. |
| `outlined()` | Outlines a button in its color rather than filling it, for an action less pressing than the filled one beside it. |
| `size(ActionSize::Large)` | The trigger's size, `ExtraSmall`, `Small`, the default, which a table row's controls share, `Medium` or `Large`. |
| `icon_position(IconPosition::After)` | Puts the icon after the label rather than before it. |
| `labeled_from(Breakpoint::Md)` | Shows the label from the breakpoint up, and the icon alone below it, named by the label, as a phone has room for. |
| `count_badge(Badge::new(12))` | A count on the trigger's corner, in the subtle tint of the badge's `color` and with its `tooltip`: the [navigation's `Badge`](panel.md#navigation). |
| `tooltip("..")` | The text that shows when the pointer or the focus rests on the trigger. |
| `visible(\|record\| ..)` | Hides the action on the records for which the closure is false. |
| `disabled(\|record\| ..)` | Shows it disabled on the records for which the closure is true. |
| `requires_confirmation()` | Asks before running an action without input. |

`ActionSize`, `IconPosition` and `Breakpoint` are in `halogen::schema`. A record that hides or disables an action rejects a request that runs it anyway with a `403`, since the page never sends that request. Marking a comment as spam takes one click, and a viewer sees why they can't:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[derive(Action)]
pub struct MarkAsSpam;

impl Action<CommentResource> for MarkAsSpam {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .label("Mark as spam")
            .icon(Icon::ShieldX)
            .color(Color::Warning)
            .icon_button()
            .tooltip("Hide from the website as spam")
            .authorization_tooltip()
            .visible(|comment| comment.status != CommentStatus::Spam)
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        comment.update().status(CommentStatus::Spam).await?;
        Ok(ActionResult::success("Comment marked as spam."))
    }
}
# fn main() {}
```

### On each record

A record action can word, draw and color its trigger by the record, so that one action does what reads as two:

| Method | Gives, on each record |
|---|---|
| `label_with(\|record\| ..)` | The label, in place of `label`. The modal's heading follows it unless the modal sets its own. |
| `icon_with(\|record\| ..)` | The icon, in place of `icon`. |
| `color_with(\|record\| ..)` | The color, in place of `color`. |
| `badge_with(\|record\| ..)` | The count badge, in place of `count_badge`, or `None` for none. |

The page receives them in each record's state beside the schema, which keeps `label` as the action's name elsewhere, such as in a test. A bulk, page or user menu action has no one record to read them from, so the panel fails to boot when one of them sets these. The Forge's editors pin a published post to the top of the home page, and take it down again, with one action:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

#[derive(Action)]
pub struct Feature;

impl Action<PostResource> for Feature {
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label("Feature")
            .label_with(|post| if post.featured { "Unfeature" } else { "Feature" })
            .icon_with(|post| if post.featured { Icon::PinOff } else { Icon::Pin })
            .color_with(|post| if post.featured { Color::Gray } else { Color::Primary })
            .authorization_notification()
            .authorization_message("An editor features posts on the home page.")
            .visible(|post| post.published || post.featured)
    }

    async fn authorize(user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::feature(user).into())
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let featured = !post.featured;
        post.update().featured(featured).await?;
        Ok(ActionResult::success(match featured {
            true => "Featured on the home page.",
            false => "Taken off the home page.",
        }))
    }
}
# fn main() {}
```

### When the policy denies

A record whose `authorize` denies the user hides the action. Two options show it instead, with why the user may not run it:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action disabled, with the denial's message as its tooltip. |
| `authorization_notification()` | The action as usual, and the denial's message as a danger toast when the user clicks it, without running it. |
| `authorization_message("..")` | The message of a denial that gives none of its own, such as a policy's `false` or a denial as not found. |

A denial without a message of its own, and without `authorization_message`, still hides the action, so that the user never sees a trigger that does nothing. A request that runs a denied action anyway gets the run's `403`. In The Forge, writers see Feature on their published posts, and learn from its toast that an editor features posts.

### Rate limits

`rate_limit(5)` lets each user run the action five times a minute, on each record for a record action, counted by the framework's rate limiter in the default cache store. `rate_limit_with(Limit::per_day(3))` takes any `laravel::rate_limit::Limit`, whose attempts come back one by one over its period. Above it, the action doesn't run, and the answer is a `429` with a toast that says when to try again; `rate_limited_notification(|wait| ..)` words that toast, from the `laravel::time::ExactDuration` until the next attempt. The Forge's editors send five test emails an hour, so that a mail provider never takes the magazine for a spammer:

```rust
# use app::*;
# use halogen::action::PageAction;
# use halogen::form::TextInput;
# use halogen::{Action, ActionResult, Input};
# use laravel::auth::Access;
# use serde::{Deserialize, Serialize};
# use crate::admin::pages::SettingsPage;
# use crate::models::User;
use halogen::{ActionDefinition, Notification, Status};
use laravel::rate_limit::Limit;
# #[derive(Input, Serialize, Deserialize)]
# pub struct SendTestEmailInput { pub to: String }
# #[derive(Action)]
# pub struct SendTestEmail;
# impl PageAction<SettingsPage> for SendTestEmail {
#     type Input = SendTestEmailInput;
#     async fn authorize(_user: &User) -> laravel::Result<Access> { Ok(Access::allow()) }
#     async fn handle(_user: &User, _input: SendTestEmailInput) -> laravel::Result<ActionResult> { Ok(ActionResult::none()) }

fn definition(definition: ActionDefinition<(), SendTestEmailInput>) -> ActionDefinition<(), SendTestEmailInput> {
    definition
        .schema((TextInput::new(SendTestEmailInput::to).label("To").email().required(),))
        .rate_limit_with(Limit::per_hour(5))
        .rate_limited_notification(|wait| {
            Notification::new("Five test emails an hour")
                .body(format!("Send the next one in {} minutes.", wait.as_millis().div_ceil(60_000)))
                .status(Status::Warning)
        })
}
# }
# fn main() {}
```

A bulk action's limit counts each run of it by a user, and a page or user menu action's each run by a user.

## Results and notifications

`handle` returns an `ActionResult`, which says what the user sees after the run:

| Result | Shows |
|---|---|
| `ActionResult::success("Published.")` | A success toast, of a title or of a whole `Notification`. |
| `ActionResult::danger("Nothing to send.")` | A danger toast, for a run that did nothing the user asked for. |
| `ActionResult::notify(notification)` | The notification with its own status, such as a warning or an info toast that tells what the run found. |
| `ActionResult::none()` | No toast of its own; a [schema page's](panel.md#schema-pages) `submit` then shows "Saved.". |

`.redirect(url)` sends the user to another page after any of them, as `ActionResult::success("Duplicated.").redirect(PostResource::url(ResourcePage::Edit(&copy.id))?)` opens a copy's edit page (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). Without it, the user stays on the page the action ran from.

A `Notification` has a title and a `body`, and a `status`, `Success`, `Warning`, `Danger` or `Info`, the default, which gives its color and icon; `icon` and `icon_color` replace them. Its toast closes on its own after the panel's usual time or the `duration` it sets, and `persistent()` keeps it until the user dismisses it. `actions([NotificationAction::new("View post").url(url)])` adds links under the body, which open in the browser and never run on the server; a link whose URL isn't relative or `http`, `https`, `mailto` or `tel` keeps the notification from being sent. `send_to_database(&user).await` keeps the notification in a user's [database notifications](panel.md#database-notifications), as The Forge tells a contributor that an editor published their post, and its links can open an action on a record (see [Linking to an action](#linking-to-an-action)).

## Listing a resource's actions

A resource lists its record actions in `record_actions`, in the order the rows show them, and groups some with `ActionGroup`. It lists its bulk actions in `toolbar_actions`, which `BulkActionGroup` groups. `add_with` changes a definition as it adds the action, such as a built-in action's. Without `record_actions`, each row offers Edit and Delete in a group, and without `toolbar_actions`, the list offers a bulk delete.

An action compiles in a resource's list only when it is that resource's. Two actions of one name, or a modal that can't be submitted, such as one whose fields' conditions read each other in a cycle, fail the boot. The moderation queue approves a comment once the moderator has read it whole in the modal, which the list's row cuts short, or approves the selected ones at once:

```rust
# use app::*;
use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction, EditAction,
};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Color, Icon};
use laravel::auth::Access;

use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((TextInput::new(Comment::author_name).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((TextColumn::new(Comment::body).searchable().line_clamp(2),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .group(ActionGroup::new().button_group().add::<Approve>())
            .group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(BulkActionGroup::new().add::<ApproveSelected>().add::<DeleteBulkAction>())
    }
}

/// Shows a comment on the website.
#[derive(Action)]
pub struct Approve;

impl Action<CommentResource> for Approve {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .icon(Icon::Check)
            .color(Color::Success)
            .icon_button()
            .tooltip("Show on the website")
            .modal_heading_with(|comment| format!("Approve {}'s comment?", comment.author_name))
            .content(Infolist::new().components((TextEntry::new(Comment::body).hidden_label(),)))
            .modal_submit_action_label("Approve")
            .modal_icon(Icon::Check)
            .modal_icon_color(Color::Success)
            .visible(|comment| comment.status != CommentStatus::Approved)
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        comment.update().status(CommentStatus::Approved).await?;
        Ok(ActionResult::success("Comment approved."))
    }
}

/// Shows the selected comments on the website.
#[derive(Action)]
pub struct ApproveSelected;

impl BulkAction<CommentResource> for ApproveSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment>) -> ActionDefinition<Comment> {
        definition
            .label("Approve")
            .icon(Icon::Check)
            .visible(|comment| comment.status != CommentStatus::Approved)
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: &()) -> laravel::Result<()> {
        comment.update().status(CommentStatus::Approved).await
    }
}
# fn main() {}
```

### Groups

An `ActionGroup` shows its actions in a dropdown menu, whose trigger is an icon button named "Open actions", or for bulk actions a "Bulk actions" button. The group takes a trigger's options, `label`, `icon`, `color`, `button()` and the others of [Triggers](#triggers), and these of its own:

| Option | Does |
|---|---|
| `group(ActionGroup::new().label("Editorial").add::<Feature>())` | A section of the menu, set apart from the actions around it by a divider, under its label when it has one. A section takes sections of its own. The built-in Delete is set apart from the actions before it as well. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens beside its trigger, such as above it for a trigger at the foot of the page. It opens below the trigger, up to its end, by default. |
| `dropdown_width(Width::Small)` | How wide the menu is, from the panel's widths; by default, as wide as its longest label. |
| `max_height(240)` | How tall the menu grows, in pixels, before it scrolls; by default, as tall as the page leaves it room. |
| `button_group()` | Shows the actions as one row of joined buttons rather than in a menu, with an icon button outlined as a button, and each section as a menu at the row's end. |

`DropdownPlacement` is in `halogen::schema`. A group or a section with no action that the record offers isn't shown. The Forge's post rows keep the editorial calls, Feature and Change author, apart from Open original, Edit and Delete:

```rust
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

use crate::admin::actions::{ChangeAuthor, Feature, Publish};
use crate::admin::resources::PostResource;

fn record_actions(actions: Actions<PostResource>) -> Actions<PostResource> {
    actions.add::<Publish>().group(
        ActionGroup::new()
            .group(ActionGroup::new().label("Editorial").add::<Feature>().add::<ChangeAuthor>())
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

### Linking to an action

A list page whose address names one of its record actions and a record, as `/admin/posts?action=publish&record=12` does, opens that action's modal on the record once the page has authorized it, as the modal's [record content](#opening-on-the-record) is authorized: a user who may not run the action on the record sees the refusal as a toast, and no modal. An action without a modal never runs from an address, so a link can't run anything on its own. The record's edit and View pages open the actions of their headers the same way. The page's address then drops the two, so that the modal opens once.

The resource's `action_url::<A>(&key)` gives that address, typed by the action and the record's key, for a notification's link. The Forge's reviewer of a post finds "Review now" in their notification, which opens Publish on the post:

```rust
# use app::*;
use halogen::{Notification, NotificationAction};

use crate::admin::actions::Publish;
use crate::admin::resources::PostResource;
use crate::models::{Post, User};

async fn notify(reviewer: &User, post: &Post) -> laravel::Result<()> {
    let review = NotificationAction::new("Review now")
        .url(PostResource::action_url::<Publish>(&post.id)?)
        .mark_as_read();
    Notification::new("You review a post")
        .body(post.title.clone())
        .actions([review])
        .send_to_database(reviewer)
        .await
}
# fn main() {}
```

## URL actions

A `UrlAction` opens a page rather than running on the server, so it needs no action type, handler or endpoint of its own. `url(|post| ..)` gives each record's URL, or `None` to hide the action on that record, `visible` hides it on others, and `open_url_in_new_tab()` opens the page in another tab. Only a relative URL or an `http`, `https`, `mailto` or `tel` one opens; any other hides the action, since a `javascript:` URL could run script in the panel. A URL action has no `authorize`, since it writes nothing, so link only to what the user may see. It takes a trigger's options, and `add_url` lists it, in a group or on its own. A syndicated post links to where it first ran:

```rust
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::Icon;

use crate::models::{Post, PostPolicy};

/// Opens where a syndicated post first ran, on the posts that have such an address.
fn open_original() -> UrlAction<Post> {
    UrlAction::new("Open original")
        .icon(Icon::ExternalLink)
        .url(|post: &Post| post.canonical_url.clone())
        .open_url_in_new_tab()
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_url(open_original())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
}
# fn main() {}
```

## Bulk actions

A bulk action runs on the selected records, each on its own. It is declared as a record action is, implementing `BulkAction<R>`, whose `handle` takes one record and the input, which the panel validates once and passes by reference:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;
use laravel::time::Timestamp;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes the selected drafts at once. A post that is already published, or that the user may
/// not publish, is skipped.
#[derive(Action)]
pub struct PublishSelected;

impl BulkAction<PostResource> for PublishSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
            .icon(Icon::Send)
            .requires_confirmation()
            .modal_description("Readers see the selected drafts at once.")
            .deselect_records_after_completion()
            .rate_limit(10)
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        post.update()
            .stage(Stage::Ready)
            .published(true)
            .published_at(Timestamp::now())
            .await
    }
}
# fn main() {}
```

The panel authorizes each record: one that `authorize` denies, or that `visible` hides or `disabled` disables, is skipped rather than failing the run, and only a record that allows one of the table's bulk actions can be selected. Each record runs in its own transaction, when the panel wraps its writes in them, and dispatches `BulkActionRan`; an error from `handle` rolls that record back and counts it as failed. The toast sums up the run: a success when it ran on every record, a warning when it skipped or failed on some, and a danger when it ran on none.

`deselect_records_after_completion()` clears the selection after the run; by default it stays, so that another bulk action can run on the same records. A selection larger than the table's [`max_selectable_records`](columns.md#rows-and-selection), 1,000 unless set, runs on none. A Precognition request to a bulk action's endpoint validates its input once, whatever the selection.

## Page actions

A page action runs from the header of a [schema page](panel.md#schema-pages), on no record. It implements `PageAction<P>`, whose `authorize` takes only the user and hides the action from a user it denies, and the page lists it in `header_actions`. Its `definition` is an `ActionDefinition<(), I>`, and its modal holds no relationship select, which needs a resource's form. The Forge's Settings page checks the publication's mail settings:

```rust
# use app::*;
use halogen::action::PageAction;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::admin::pages::SettingsPage;
use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct SendTestEmailInput {
    pub to: String,
}

#[derive(Action)]
pub struct SendTestEmail;

impl PageAction<SettingsPage> for SendTestEmail {
    type Input = SendTestEmailInput;

    fn definition(definition: ActionDefinition<(), SendTestEmailInput>) -> ActionDefinition<(), SendTestEmailInput> {
        definition
            .label("Send a test email")
            .icon(Icon::MailCheck)
            .modal_submit_action_label("Send")
            .schema((TextInput::new(SendTestEmailInput::to).label("To").email().required(),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match AdminPolicy::update_settings(user) {
            true => Access::allow(),
            false => Access::deny("Only editors change the settings."),
        })
    }

    async fn handle(_user: &User, input: SendTestEmailInput) -> laravel::Result<ActionResult> {
        let message = Message::new()
            .subject("A test email from The Forge")
            .text("The publication's mail settings work.");
        mail::to(&input.to).send(message).await?;
        Ok(ActionResult::success(format!("Test email sent to {}.", input.to)))
    }
}
# fn main() {}
```

### User menu actions

A user menu action runs from the [user menu](panel.md#navigation), for the logged-in user and on no record, at `{panel}/user-menu/actions/{name}`. It implements `UserMenuAction<User>`, as a page action implements `PageAction<P>`, and the panel adds it with `user_menu_items([MenuItem::action::<ClearMyDrafts>()])`. A user whom its `authorize` denies doesn't see it, and its confirmation or modal shows before it runs. The Forge's writers clear their drafts, after they confirm:

```rust
# use app::*;
use halogen::action::UserMenuAction;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;

use crate::models::{Post, PostPolicy, User};

#[derive(Action)]
pub struct ClearMyDrafts;

impl UserMenuAction<User> for ClearMyDrafts {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Clear my drafts")
            .icon(Icon::Trash)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description("Your unpublished posts are deleted. Your published posts stay.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.role.is_writer() {
            true => Access::allow(),
            false => Access::deny("Only writers keep drafts here."),
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id) & Post::published.eq(false))
            .get()
            .await?;
        let count = drafts.len();
        for draft in drafts {
            PostPolicy::delete(user, &draft).authorize()?;
            draft.delete().await?;
        }
        Ok(ActionResult::success(format!("Deleted {count} drafts.")))
    }
}
# fn main() {}
```

## Built-in actions

| Action | Where | Does |
|---|---|---|
| `EditAction` | Rows, the View page's header, relation managers | Opens the record's edit page, or a relation manager's edit modal. |
| `ViewAction` | Rows | Opens the record's View page, or with `in_modal()` shows it in a modal over the list. |
| `DeleteAction` | Rows, the edit page's header, relation managers | Deletes the record, after the policy's `delete` allows it and the user confirms. |
| `DeleteBulkAction` | The toolbar | Deletes each selected record that the policy's `delete` allows. |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal of the manager's form. |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager | Links existing records to the owner, and unlinks them, leaving the records themselves. |
| `AssociateAction`, `DissociateAction` | A relation manager with a `foreign_key` | Sets existing records' foreign key to the owner, and clears it. |

The first four are in `halogen::action`, and the relation managers' in `halogen::relation_manager` (see [Relation managers](resources.md#relation-managers)). They are types like any other action, so `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` changes one, and `halogen::testing` runs them as it runs yours (see [Testing](testing.md#actions)). A delete goes back to the list page, with the search, filters and page it came from.
