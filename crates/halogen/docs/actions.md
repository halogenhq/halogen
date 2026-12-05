# Actions

- [Introduction](#introduction)
- [Record actions](#record-actions)
- [Listing a resource's actions](#listing-a-resources-actions)
  - [Groups](#groups)
  - [In a table's rows](#in-a-tables-rows)
- [How an action shows](#how-an-action-shows)
  - [Triggers](#triggers)
  - [On each record](#on-each-record)
  - [When the policy denies](#when-the-policy-denies)
  - [Key bindings](#key-bindings)
- [Modals and input](#modals-and-input)
  - [Shaping the modal](#shaping-the-modal)
  - [Opening on the record](#opening-on-the-record)
  - [Steps](#steps)
  - [Footer actions](#footer-actions)
  - [Linking to an action](#linking-to-an-action)
- [Results and notifications](#results-and-notifications)
  - [Leaving the page](#leaving-the-page)
  - [Downloads](#downloads)
- [Bulk actions](#bulk-actions)
  - [The selection bar](#the-selection-bar)
  - [Skipped and failed records](#skipped-and-failed-records)
  - [All or nothing](#all-or-nothing)
  - [Collection actions](#collection-actions)
  - [Actions that read the selection](#actions-that-read-the-selection)
- [Resource actions](#resource-actions)
- [Page actions](#page-actions)
- [User menu actions](#user-menu-actions)
- [URL actions](#url-actions)
- [Form actions](#form-actions)
  - [Where a form runs its actions](#where-a-form-runs-its-actions)
  - [Client actions](#client-actions)
- [Rate limits](#rate-limits)
- [Built-in actions](#built-in-actions)
  - [Copying a record](#copying-a-record)

## Introduction

An action is an operation that a user runs from the panel: publishing a post, approving a comment, pulling a partner's feed into the posts. Each action is a Rust type. `#[derive(halogen::Action)]` gives it its name on the wire, its type's name in kebab case, so `PublishSelected` is `publish-selected`, and a trait of the action's kind ties it to the resource or the page it belongs to. A resource lists its actions by type, as `actions.add::<Publish>()`, and a test runs one the same way, as `call_action::<PostResource, Publish>(..)`, so an action that isn't the resource's fails to compile rather than at run time.

Halogen has these kinds of actions:

| Kind | Declared as | Runs on | Shows in |
|---|---|---|---|
| [Record action](#record-actions) | `halogen::Action<R>` | One record | A table's rows, the edit and View pages' headers |
| [Bulk action](#bulk-actions) | `halogen::BulkAction<R>`, `halogen::BulkCollectionAction<R>` | The selected records, one by one or all at once | The table's toolbar and its selection bar |
| [Resource action](#resource-actions) | `halogen::action::ResourceAction<R>` | No record | The header of any of the resource's pages, the table's toolbar |
| [Page action](#page-actions) | `halogen::action::PageAction<P>` | No record | A schema page's header |
| [User menu action](#user-menu-actions) | `halogen::action::UserMenuAction<U>` | The logged-in user | The user menu |
| [Form action](#form-actions) | `halogen::action::FormAction<M>` | A form's unsaved state | Beside a field, or in a row of the form |
| [URL action](#url-actions) | a `halogen::action::UrlAction<M>` value | Nothing: it opens a page | A table's rows, the edit and View pages' headers |
| [Client action](#client-actions) | a `halogen::action::ClientAction<M>` value | A form's state, in the browser | Beside a field, or in a row of the form |

Every kind that runs on the server has a required `authorize` method, so no such action can be added without its authorization, and a `definition` built on an `ActionDefinition`, which sets how it shows and what its modal asks. URL and client actions write nothing on the server, so they have neither.

## Record actions

A record action runs on one record. The Forge's editors publish a post at once, or at the time that its modal sets:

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

The trait has one type and three functions:

- `type Input` is what the action's [modal](#modals-and-input) collects: a struct that derives `halogen::Input`, or `()` for an action that asks nothing.
- `definition` builds on the definition it is given, as a resource's `form` builds on its form, so that the record in its closures is typed: `visible(|post| !post.published)` reads a `Post`.
- `authorize` decides whether the user may run the action on a record, usually through a policy method. A record that it denies doesn't offer the action, unless the action [shows the denial](#when-the-policy-denies).
- `handle` runs the action, and returns the [result](#results-and-notifications) that the user sees. It writes through the model, as `post.update().published(true).await`, so that the model's hooks and events run.

A run finds the record within the resource's `query` scope, and a key outside it is a `404`. It checks that the record offers the action to the user: an action that `authorize` denies, or that the record hides with `visible` or disables with `disabled`, is a `403` with the denial's message, since the page never sends that request. It validates the modal's input, where an invalid value is its field's `422`, and runs `handle`. When the panel wraps its writes in transactions (see [Requests and writes](panel.md#requests-and-writes)), the run reads the record again inside one, locked until the transaction ends, and authorizes it again, so that the action runs on the record as a run that came first, such as a change of author, left it, and only for a user who may run it on that record. An error from `handle` rolls the transaction back, and a client error, such as `laravel::abort_with(409, "..")`, shows its message as a danger toast. A run that succeeds dispatches `halogen::events::ActionRan` with what it changed in the form's columns (see [Transactions and write events](resources.md#transactions-and-write-events)).

## Listing a resource's actions

A resource lists its actions by the place that shows them, each list in the order it shows them:

| Function | Place | Unless declared |
|---|---|---|
| `record_actions(actions: Actions<Self>)` | Each row of the list | Edit and Delete, in the row's menu |
| `toolbar_actions(actions: BulkActions<Self>)` | The table's toolbar and its selection bar | A bulk delete |
| `index_header_actions(actions: Actions<Self>)` | The list's header, beside New | The import and the export that the resource configures, unless the toolbar shows them |
| `create_header_actions(actions: Actions<Self>)` | The create page's header | Nothing |
| `edit_header_actions(actions: Actions<Self>)` | The edit page's header | View and Delete |
| `view_header_actions(actions: Actions<Self>)` | The View page's header | Edit |

Each function returns the list that it is given, with what it adds:

| Method | Adds |
|---|---|
| `add::<A>()` | A record action to an `Actions` list, or a bulk action to `BulkActions` |
| `add_with::<A>(\|definition\| ..)` | An action whose definition the closure changes, such as a [built-in action's](#built-in-actions) |
| `add_collection::<A>()` | A bulk [collection action](#collection-actions) |
| `add_resource_action::<A>()` | A [resource action](#resource-actions) |
| `add_url(action)` | A [URL action](#url-actions) |
| `add_export()`, `add_import()` | The list's [export and import](resources.md#exports-and-imports) |
| `group(group)` | An `ActionGroup` or `BulkActionGroup`, a menu of several (see [Groups](#groups)) |

A list that a resource declares replaces the default whole, so the edit page keeps Delete only when `edit_header_actions` adds it. The edit and View pages show their record actions as each is on the page's record, as a row does, and their resource actions beside them.

An action compiles in a list only when it is that list's resource's. The panel then checks each place as it boots, and fails with a report that names the place and the action:

- A record action shows only where there is a record: in a row, or in the edit or View page's header, never in the list's or the create page's header. A resource action never shows in a row.
- The export and the import show only in the list's header or the toolbar, and only with the `fn export` or `fn import` that configures them; one that the resource configures must show somewhere.
- A place may not hold two actions of one name, and no action may take a built-in action's name.
- A modal must be one that the user can submit, so its fields' conditions may not read each other in a cycle (see [Modals and input](#modals-and-input)).
- The [key bindings](#key-bindings) of one page may not clash, and each must be one that the browser can match.

The Forge's moderators approve a comment once they have read it whole in the modal, which the row cuts short, or approve the selected comments at once. The row shows Approve inline, as a row of joined buttons, and keeps Edit and Delete in its menu:

```rust
# use app::*;
use halogen::action::{
    ActionGroup, Actions, BulkActionGroup, BulkActions, DeleteAction, DeleteBulkAction, EditAction,
};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Color, Icon, Key, KeyBinding};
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

    /// The moderator approves a comment they read on its edit page too.
    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Approve>().add::<DeleteAction>()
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
            .key_bindings([KeyBinding::new(Key::A)])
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

The Forge's queue joins Mark as spam to Approve in the same row of buttons, and the moderator approves the focused comment with `A`.

### Groups

An `ActionGroup` gathers record actions, and a `BulkActionGroup` bulk actions, into one dropdown menu. A record actions' menu opens from an icon button named "Open actions", and a bulk actions' menu from a "Bulk actions" button. Both take the options of a [trigger](#triggers), such as `label`, `icon`, `color` and `button()`, which shape that button. An `ActionGroup` also takes these:

| Option | Does |
|---|---|
| `group(ActionGroup::new().label("Editorial").add::<Feature>())` | Adds a section to the menu, set apart from the actions around it by a divider, under its label when it has one. A section takes sections of its own. The built-in Delete is set apart from the actions before it as well. |
| `button_group()` | Shows the actions as one row of joined buttons rather than a menu, with an icon button outlined as a button, and each section as a menu at the row's end. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens beside its trigger, such as above it for a trigger at the foot of the page. It opens below the trigger, toward its end, unless set. |
| `dropdown_width(Width::Small)` | How wide the menu is, from the panel's widths. It is as wide as its longest label unless set. |
| `max_height(240)` | How tall the menu grows, in pixels, before it scrolls. It takes the room that the page leaves it unless set. |

`DropdownPlacement` is in `halogen::schema`. A group or a section that has no action the record offers isn't shown. An `ActionGroup` holds record and URL actions, with `add`, `add_with` and `add_url`; resource actions, the export and the import go in the list itself.

The Forge's post rows show Publish inline, and keep the editorial calls, Feature, Change author and Copy category to selected, in a section of the menu apart from Open original, Edit and Delete:

```rust
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};

use crate::admin::actions::{ChangeAuthor, CopyCategoryToSelected, Feature, Publish, open_original};
use crate::admin::resources::PostResource;

fn record_actions(actions: Actions<PostResource>) -> Actions<PostResource> {
    actions.add::<Publish>().group(
        ActionGroup::new()
            .group(
                ActionGroup::new()
                    .label("Editorial")
                    .add::<Feature>()
                    .add::<ChangeAuthor>()
                    .add::<CopyCategoryToSelected>(),
            )
            .add_url(open_original())
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

### In a table's rows

Every table lays its rows' actions out the same way, so that the lists of a panel look alike and each trigger stays where the user found it on the row before:

- **The row opens the record.** A click on the row goes where the table's [`record_url`](columns.md#rows-and-selection) says, so the built-in Edit and View go in the row's menu. Where no row opens anything, as in a table `without_record_url` or a relation manager's, they may show inline.
- **One action shows inline:** the first of the list that isn't a danger action, such as a delete, or a `button_group()` group, such as the comments queue's Approve and Mark as spam.
- **The others go in the menu at the row's end**, behind the "Open actions" icon button, which keeps a single group's label and sections. A delete or another danger action never shows as a link on the row, so that a stray click can't start one.
- **The slots are stable.** A slot that one row leaves empty, because its action hides on that record, keeps its room when another row of the page fills it, so the triggers line up down the table.

The keyboard moves along the rows, and an action's [key binding](#key-bindings) runs it on the row that has the focus (see [Rows and selection](columns.md#rows-and-selection)).

## How an action shows

### Triggers

An action shows as its trigger: a link in a table's row, in the [place](#in-a-tables-rows) that the row gives it, and a button in a page's header. Its definition shapes the trigger:

| Option | Does |
|---|---|
| `label("..")`, `icon(Icon::Send)` | The trigger's text and icon. The label defaults to the type's name as a sentence, "Publish selected" for `PublishSelected`. |
| `button()`, `link()`, `icon_button()`, `badge()` | Shows the trigger as a button, a link, its icon alone, or a badge, which reads as a status that the user can act on. An icon button's label still names it for assistive technology, and shows as its tooltip. |
| `color(Color::Success)` | The trigger's color, through the panel's color tokens in both themes. A button is filled with it, a link and an icon button take it as their text's, and a badge is tinted with it. A button without a color is outlined on the card. In a group's menu, `Color::Danger` reads as destructive, and any other color tints the item's text. |
| `outlined()` | Outlines a button in its color rather than filling it, for an action less pressing than the filled one beside it. |
| `size(ActionSize::Large)` | The trigger's size: `ExtraSmall`, `Small`, the default, which a table row's controls share, `Medium` or `Large`. |
| `icon_position(IconPosition::After)` | Puts the icon after the label rather than before it. |
| `labeled_from(Breakpoint::Md)` | Shows the label from the breakpoint up, and the icon alone below it, named by the label, as a phone has room for. |
| `count_badge(Badge::new(12))` | A count on the trigger's corner, in the subtle tint of the badge's `color` and with its `tooltip`: the [navigation's `Badge`](panel.md#navigation). |
| `tooltip("..")` | The text that shows when the pointer or the focus rests on the trigger, which a disabled trigger gives as its reason. |
| `visible(\|record\| ..)` | Hides the action on the records for which the closure is false. |
| `disabled(\|record\| ..)` | Shows the action disabled on the records for which the closure is true. A disabled trigger with a `tooltip` gives it as the reason, on hover, on focus and on a tap, and assistive technology reads it with the trigger. |
| `requires_confirmation()` | Asks the user to confirm before an action without fields runs. |
| `key_bindings([KeyBinding::new(Key::A)])` | Runs the action from the keyboard (see [Key bindings](#key-bindings)). |

`ActionSize`, `IconPosition` and `Breakpoint` are in `halogen::schema`. A record that hides or disables an action answers a request that runs it anyway with a `403`.

Marking a comment as spam takes one click on an icon, which tells a moderator what it does before they click:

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

The page receives these in each record's state beside the schema, where `label` stays the action's name, as a test's `assert_action_has_label` reads it. A bulk, resource, page, user menu or form action has no one record to read them from, so the panel fails to boot when one of them sets them. The Forge's editors pin a published post to the top of the home page, and take it down again, with one action:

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

A record whose `authorize` denies the user hides the action. Two options show it instead, with the reason that the user may not run it:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action disabled, with the denial's message as its reason, which shows on hover, on focus and on a tap, and which assistive technology reads with the trigger. |
| `authorization_notification()` | The action as usual, and the denial's message as a danger toast when the user clicks it or presses its key binding, without running it. |
| `authorization_message("..")` | The message of a denial that gives none of its own, such as a policy's `false`, or a denial with a status, such as a `404`, rather than words. |

A denial without a message, and without `authorization_message`, still hides the action, so that the user never meets a trigger that does nothing and says nothing. A request that runs a denied action anyway gets the run's `403`. A resource action and a [form action](#form-actions) take the same options for the user's denial. Feature above shows them at work: a writer sees it on their published posts, and learns from its toast that an editor features posts.

### Key bindings

`key_bindings` runs an action from the keyboard wherever its trigger shows: in a page's header, or on the table row that has the focus, as its trigger would, so an action with a modal opens it. A binding is a key alone, `KeyBinding::new(Key::A)`, or with the platform's primary modifier, `KeyBinding::primary(Key::P)`, which is ⌘ on Apple devices and Ctrl elsewhere; `.alt()` and `.shift()` add those keys, as Publish's `KeyBinding::new(Key::P).alt().shift()` does. An action may take several bindings, any of which runs it. `Key` and `KeyBinding` are in `halogen`; a `Key` is a letter, a digit, Enter, Backspace, Delete, `,`, `.` or `/`.

A binding reads as the schema and the boot's reports write it: the held keys in the order `mod`, `alt`, `shift`, then the key, joined by `+`, as `mod+shift+p` or `alt+shift+p`, and an action's several bindings apart by spaces, as `p mod+shift+p`. Shift with `/` is written `?`, the character that it types. `KeyBinding`'s `Display` writes this form, and its `FromStr` reads it.

The browser matches a letter or a digit by the key itself, so Publish's `alt+shift+p` runs on a Mac, where ⌥ turns P into another character, and on a keyboard of another alphabet. It matches `?` however the keyboard's layout types it. It matches `,`, `.` and `/` only by the character they type, which Alt and Shift change: ⌥, types `≤` on a Mac, and Shift with `,` types `<` on a US layout. The boot therefore refuses those keys with Alt, and `,` and `.` with Shift, with a message that names the browser library's issue ([vercel-labs/ui#1974](https://github.com/vercel-labs/ui/issues/1974)); the refusal goes once a release of the library matches them.

A character key without ⌘, Ctrl or Alt is a single-key shortcut, with Shift or without. It doesn't run while the focus is in a field, and each user can turn single-key shortcuts off in the sheet of shortcuts, for speech input or a stray press; the browser keeps that choice across logins. An action bound to both a single key and a combination keeps its combination. A binding with ⌘, Ctrl or Alt runs in a field too. `?` opens the sheet, which lists the panel's shortcuts, the page's, and those of the row that has the focus as it opens, marked so, and the keys that move along a table's rows. ⌘K or Ctrl+K opens the command palette, which offers the header's actions that have key bindings beside the records the user opened last, the list's Create, and the sidebar's pages.

The panel checks each page's bindings as it boots, and fails with a report that names the actions:

- Two actions of one page may not share a binding. The list's page holds its rows' actions and its header's; the create, edit and View pages and each schema page hold their own header's.
- No action may take the panel's own shortcuts: `mod+k`, which opens the command palette, `?`, which opens the sheet, and on the create and edit pages, `mod+s`, which saves the form.
- Enter needs ⌘, Ctrl or Alt, since Enter alone also presses the focused button.
- `,`, `.` and `/` take no Alt, and `,` and `.` no Shift, since the browser can't yet match them on every keyboard.
- A bulk action takes no binding, since it runs on a selection. A form action takes none either, which its definition rejects as the form is built.

## Modals and input

An action whose `Input` is `()` runs at once, or after a confirmation when its definition says `requires_confirmation()`. An action that collects input names a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each of the struct's fields a typed key, such as `PublishInput::published_at`, which the modal's [fields](fields.md) take in `schema((..))`, as a resource's form fields take a model's columns. The server validates the input by the fields' rules, as it validates a create form, decodes it into the struct and passes it to `handle`; a value that doesn't decode is its field's error. A run that fails leaves the modal open, with the fields' errors or the toast of the error, so that the user can try again.

A modal's fields work as a form's do, conditions included, within these limits, each of which fails the boot:

- A field can't be `unique`, since an input has no table to check it against.
- A relationship select chooses among the records that the resource's form offers on the column of the same name and title, so that both keep to the same scope and policy, and the resource's form must have such a select. A page or user menu action has no resource, so its modal holds no relationship select.
- Only a resource's create and edit forms send their state to the server, so a modal holds no [live field](fields.md#live-fields) with `after_state_updated`, and no [form action](#form-actions).

A file field uploads for a field of a resource's form, so a modal holds none either.

Each action's endpoint answers [Precognition](https://laravel.com/docs/precognition) requests. The server authorizes the request as it would the run, validates the input, or only the fields that the request names, and stops before `handle` with a `204` when the input is valid. The modal sends one before a wizard's next [step](#steps), and before a [footer action](#footer-actions) opens. A Precognition request runs nothing, so it doesn't count against the action's [rate limit](#rate-limits); Precognition requests are throttled to 60 a minute per user.

When the panel turns [`unsaved_changes_alerts()`](panel.md#requests-and-writes) on, closing a modal whose fields the user changed, by Cancel, Escape, the close button or a click outside it, asks first whether to discard the changes, and leaving the page asks as a form does.

### Shaping the modal

A modal speaks of the action and of what it runs on, so that the user knows what a click does before they make it. Its definition shapes it:

| Method | Sets | Unless set |
|---|---|---|
| `modal_heading` | The heading | The action's label, followed by the record's title for a record action, as Publish “Hello”, or by the selection for a bulk action, as Approve (3 comments) |
| `modal_description` | The text under the heading, such as what the action changes | In a confirmation, a modal with no fields, content or footer actions, "Are you sure you would like to do this?", the message that the confirmation's alert dialog points assistive technology at; in any other modal, none, so it says nothing that its heading and button don't |
| `modal_submit_action_label` | The label of the button that runs the action | The action's label, so that the button says what it does |
| `modal_icon` | The icon beside the heading | A warning sign for a confirmation |
| `modal_icon_color` | The icon's color, such as `Color::Success` for an approval | Gray |
| `modal_width` | How wide the modal is at most, as a `halogen::Width` | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields |
| `modal_alignment` | Where the icon, heading, description and buttons align, as a `halogen::schema::Alignment` | Centered in a modal of `Width::Small`; otherwise the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Keeps the heading, or the buttons, in view while the body scrolls | The dialog scrolls as a whole |
| `without_closing_by_clicking_away()` | Leaves the modal open on a click outside it, for a form that would be costly to fill again | A click outside closes it; Escape, the close button and Cancel always do |
| `slide_over()` | Opens the modal as a panel that slides over from the side of the page, which leaves room for a long form, and keeps its heading and buttons in view | A dialog |
| `slide_over_position` | The side that a slide-over enters from, `SlideOverPosition::Start` or `End`, which follow the page's writing direction | The end |

`modal_width` takes the sizes that the panel's [content width](panel.md#layout) takes, from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`. A meetup's organisers add guest speakers to its lineup in a slide-over, which a stray click beside it doesn't close, since a list of speakers is costly to type again:

```rust
# use app::*;
use halogen::form::{Form, Repeater, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::db::Json;

use crate::admin::actions::AddSpeakersInput;
use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, MeetupPolicy, Speaker, User};

#[derive(Action)]
pub struct AddSpeakers;

impl Action<MeetupResource> for AddSpeakers {
    type Input = AddSpeakersInput;

    fn definition(
        definition: ActionDefinition<Meetup, AddSpeakersInput>,
    ) -> ActionDefinition<Meetup, AddSpeakersInput> {
        definition
            .icon(Icon::UserPlus)
            .slide_over()
            .without_closing_by_clicking_away()
            .schema((Repeater::new(AddSpeakersInput::speakers)
                .schema(|speaker: Form<Speaker>| {
                    speaker.columns(2).components((
                        TextInput::new(Speaker::name).required().max_length(100),
                        TextInput::new(Speaker::topic).required(),
                        TextInput::new(Speaker::minutes).required().min_value(5).max_value(120),
                    ))
                })
                .item_label(Speaker::name)
                .add_action_label("Add speaker")
                .min_items(1),))
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: AddSpeakersInput) -> laravel::Result<ActionResult> {
        let mut speakers = meetup.speakers.0.clone();
        speakers.extend_from_slice(&input.speakers);
        meetup.update().speakers(Json(speakers)).await?;
        Ok(ActionResult::success("Speakers added."))
    }
}
# fn main() {}
```

The button that runs the action is filled with the action's color, solid red for a `Color::Danger` action. A confirmation puts the focus on that button, so that Enter runs what the user asked for, but on the heading for a danger action, so that Enter never deletes what the user hasn't read about yet. A modal with fields puts the focus on its heading, so that the user reads what the modal is for before the first field, unless a field sets `autofocus()`. A modal with nothing to fill, such as Approve's, which shows the comment, behaves as a confirmation, so a moderator approves the focused comment with `A`, then Enter. The built-in deletes word their own modals: "Delete “Hello”?", what goes, and a "Delete post" or "Delete 3 posts" button.

### Opening on the record

A record action's modal can show the record that it opens for. When the modal opens, the page asks for what it shows of the record as a partial reload of its `actionModal` prop, which the server authorizes as the run: a user who may not run the action on the record gets the run's `403`, which shows as a danger toast, and no modal. The page asks again each time the modal opens, since the record may have changed.

| Method | Shows |
|---|---|
| `fill(\|record, user: &User\| Input { .. })` | The input that the fields start from, in place of their defaults. A relationship select shows the label of the record that it starts on, and a field that the user may not see receives nothing. |
| `modal_heading_with(\|record\| ..)` | The heading, worded for the record, in place of `modal_heading`. |
| `modal_description_with(\|record\| ..)` | The text under the heading, worded for the record, in place of `modal_description`. |
| `content(Infolist::new().components((..)))` | The record's entries above the fields, read-only, as the View page shows its infolist (see [Entries](entries.md)). The modal shows them at once, so the infolist may have no lazy section, which panics as the definition is built. |

`fill`'s user is the resource's user type, which the panel checks as it boots. A bulk, resource, page or user menu action has no one record to show, so the panel fails to boot when one of them sets these. Handing a post to another writer opens on the post's current author, among the staff that the post form's author select offers:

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

`steps([..])` lays a long modal out as a wizard of `halogen::form::Step`s, in place of `schema((..))`, which the user goes through one step at a time. "Next" sends the step's fields to the action's endpoint as a Precognition request, and opens the next step once they are valid; the last step runs the action. The modal keeps its open step to itself, out of the page's address, and starts again at the first step each time it opens. Every kind of action that has a modal takes steps. A modal takes either `schema` or `steps`, and a definition that sets both panics as it is built.

The Forge's organisers plan a meetup from the View page of the venue that hosts it: first what the night is, then when it runs, which must end after it starts. The meetup takes the venue's capacity, and its edit page opens for the rest:

```rust
# use app::*;
use halogen::form::{DateTimePicker, Step, TextInput, ToggleButtons};
use halogen::{Action, ActionDefinition, ActionResult, HasColor, HasIcon, HasOptions, Icon, Input, ResourcePage};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::{MeetupResource, VenueResource};
use crate::models::{Meetup, MeetupKind, MeetupPolicy, User, Venue};

#[derive(Action)]
pub struct ScheduleMeetup;

#[derive(Input, Serialize, Deserialize)]
pub struct ScheduleMeetupInput {
    pub title: String,
    pub kind: MeetupKind,
    pub starts_at: Timestamp,
    pub ends_at: Option<Timestamp>,
}

impl Action<VenueResource> for ScheduleMeetup {
    type Input = ScheduleMeetupInput;

    fn definition(
        definition: ActionDefinition<Venue, ScheduleMeetupInput>,
    ) -> ActionDefinition<Venue, ScheduleMeetupInput> {
        definition
            .label("Schedule a meetup")
            .icon(Icon::CalendarPlus)
            .steps([
                Step::new("Event").schema((
                    TextInput::new(ScheduleMeetupInput::title).required().max_length(255),
                    ToggleButtons::new(ScheduleMeetupInput::kind)
                        .options(MeetupKind::options())
                        .colors(MeetupKind::colors())
                        .icons(MeetupKind::icons())
                        .default(MeetupKind::Talk)
                        .required()
                        .grouped(),
                )),
                Step::new("Time").schema((
                    DateTimePicker::new(ScheduleMeetupInput::starts_at).required(),
                    DateTimePicker::new(ScheduleMeetupInput::ends_at).after(ScheduleMeetupInput::starts_at),
                )),
            ])
            .modal_submit_action_label("Schedule")
    }

    async fn authorize(user: &User, _venue: &Venue) -> laravel::Result<Access> {
        Ok(MeetupPolicy::create(user))
    }

    async fn handle(venue: &mut Venue, _user: &User, input: ScheduleMeetupInput) -> laravel::Result<ActionResult> {
        let meetup = Meetup::create()
            .venue_id(venue.id)
            .title(input.title)
            .kind(input.kind)
            .starts_at(input.starts_at)
            .ends_at(input.ends_at)
            .capacity(Some(venue.capacity))
            .await?;
        Ok(ActionResult::success("Meetup scheduled.").redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?))
    }
}
# fn main() {}
```

The venue resource shows it with `view_header_actions`, as `actions.add::<ScheduleMeetup>().add::<EditAction>()`.

### Footer actions

`extra_footer_action::<A>()` offers another record action beside the modal's submit button, which runs in place of this one. It validates this modal's input first, as a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` reads of that input. When `A` runs, both modals close. When its modal closes without running, this one is as the user left it, with the focus back on `A`'s button. `A` runs at its parent's endpoint, as `publish.schedule-post`, under its own `authorize`, and may offer footer actions of its own; a modal that offers one action twice panics as it is built.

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

Publish's definition then adds `.extra_footer_action::<SchedulePost>()`. A footer action whose `FooterAction` input isn't its parent's input, or whose resource isn't its parent's, fails to compile.

### Linking to an action

A list page whose address names one of its record actions and a record, as `/admin/posts?action=publish&record=12` does, opens that action's modal on the record once the page has authorized it, as [Opening on the record](#opening-on-the-record) describes: a user who may not run the action on the record sees the refusal as a toast, and no modal. An action without a modal never runs from an address, so a link can't run anything on its own. The record's edit and View pages open the actions of their headers the same way. The page then drops the two from its address, so that the modal opens once.

The resource's `action_url::<A>(&key)` gives that address, typed by the action and the record's key, for a notification's link. The reviewer of a post finds "Review now" in their notification, which opens Publish on the post:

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

## Results and notifications

`handle` returns an `ActionResult`, which says what the user sees once the action has run:

| Result | Shows |
|---|---|
| `ActionResult::success("Published.")` | A success toast, of a title or of a whole `Notification`. |
| `ActionResult::danger("Nothing to send.")` | A danger toast, for a run that did nothing the user asked for, such as a refused delivery. |
| `ActionResult::notify(notification)` | The notification with its own status, such as a warning that tells what the run found. |
| `ActionResult::none()` | No toast of its own. A [schema page's](panel.md#schema-pages) `submit` then shows "Saved.". |
| `ActionResult::download(download)` | A file that the browser saves while the page stays (see [Downloads](#downloads)). |

A `Notification` has a title, a `body`, and a `status`: `Success`, `Warning`, `Danger` or `Info`, the default, which gives its color and icon, and which `icon` and `icon_color` replace. Its toast closes on its own after the panel's usual time or the `duration` that it sets, and `persistent()` keeps it until the user dismisses it, as Publish's "Published." with its "View post" link does in The Forge. `actions([NotificationAction::new("View post").url(url)])` adds links under the body, which open in the browser and never run on the server; a link whose URL isn't relative, or whose scheme isn't `http`, `https`, `mailto` or `tel`, keeps the notification from being sent. `send_to_database(&user).await` keeps the notification in a user's [database notifications](panel.md#database-notifications), as The Forge tells a contributor that an editor published their post, and its links can open an action on a record (see [Linking to an action](#linking-to-an-action)).

### Leaving the page

The user stays on the page that the action ran from, unless the result leads elsewhere:

| Method | Goes |
|---|---|
| `.redirect(url)` | To another page with an Inertia visit, as "Schedule a meetup" opens the meetup's edit page with `.redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?)` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). A redirect to the list that the run came from keeps the list's search, filters and page. |
| `.redirect_external(url)` | To another site's page with a full page load, through `inertia::location`, such as a payment provider's checkout. |
| `.open_in_new_tab()` | Opens the redirect's URL in a new tab, while the page stays and shows the run's toast. |

A full page load or a new tab goes only to a URL that is relative, or whose scheme is `http`, `https`, `mailto` or `tel`, as a notification's links do. Any other, such as a `javascript:` URL, which could run script in the panel, fails the run with a `500` and leaves the page as it was. A [form action](#form-actions) and a schema page's `submit` can only visit a page, so a full page load, a new tab or a download fails their run with a `500` too.

### Downloads

A record action whose definition says `downloads()` answers with a file, which `ActionResult::download` takes as a `laravel::http::Download`: bytes that the action already holds, through `Download::new`, or a file that it writes as it sends it, through `Download::stream` or `Download::try_stream`. The browser can't save a file from an Inertia visit, so the run takes two requests, as the [export](resources.md#exports-and-imports) does:

1. The trigger's request authorizes the action on the record and validates the modal's input, as any run does, then answers with a signed link to the file, which works once, within five minutes, for the user who ran the action.
2. The browser follows the link, which saves the file and leaves the page as it is, with the action's modal closed. The link reads the record again, then authorizes, [rate-limits](#rate-limits) and runs the action, and streams the file that `handle` returns. A download shows no toast.

A second visit to the link, another user's visit, or one through another resource's address is a `404`. Only the link's run counts against the rate limit and dispatches `ActionRan`. An action that answers with a file without `downloads()`, or that declares it but answers without one, fails its run with a `500`. Only a record action downloads: the panel fails to boot when a bulk action declares it, and any other kind's run that answers with a file fails with a `500`.

The Forge's admins download what the magazine owes a freelance writer from the staff list, as a statement whose rows stream as they are read:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::stream::{self, StreamExt};

use crate::admin::resources::StaffResource;
use crate::models::{Post, PostPolicy, User};

#[derive(Action)]
pub struct DownloadFeeStatement;

impl Action<StaffResource> for DownloadFeeStatement {
    type Input = ();

    fn definition(definition: ActionDefinition<User>) -> ActionDefinition<User> {
        definition
            .label("Download fee statement")
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(user: &User, _member: &User) -> laravel::Result<Access> {
        Ok(match PostPolicy::view_fee(user) {
            true => Access::allow(),
            false => Access::deny("Only admins see what the magazine pays."),
        })
    }

    async fn handle(member: &mut User, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let header = stream::iter([Ok("Title,Fee (VND)\n".to_owned())]);
        let rows = Post::query()
            .filter(Post::user_id.eq(member.id))
            .filter(Post::fee.is_not_null())
            .cursor()
            .map(|post| post.map(|post| format!("{},{}\n", post.title, post.fee.unwrap_or_default())));
        let statement = Download::try_stream(format!("{} fee statement.csv", member.name), header.chain(rows));
        Ok(ActionResult::download(statement))
    }
}
# fn main() {}
```

The Forge's own statement quotes each line with the `csv` crate, since a title may hold a comma.

## Bulk actions

A bulk action runs on the records that the user selected in the list, each on its own. It implements `BulkAction<R>`, as a record action implements `Action<R>`, but its `handle` returns `laravel::Result<()>` for one record, and takes the input by reference, since the panel validates it once for the whole run. The resource lists it in `toolbar_actions`, on its own or in a `BulkActionGroup`:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon, Skip};
use laravel::auth::Access;
use laravel::time::Timestamp;

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, Stage, User};

/// Publishes the selected posts at once. A post that is already published, or that the user may
/// not publish, is skipped, and so is one that its review hasn't made ready.
#[derive(Action)]
pub struct PublishSelected;

impl BulkAction<PostResource> for PublishSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
        definition
            .icon(Icon::Send)
            .requires_confirmation()
            .modal_description("Readers see the selected posts that are ready at once.")
            .deselect_records_after_completion()
            .rate_limit(10)
            .visible(|post| !post.published)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
        if post.stage != Stage::Ready {
            return Err(Skip("not ready".into()).into());
        }
        post.update().published(true).published_at(Timestamp::now()).await
    }
}
# fn main() {}
```

The panel authorizes each record. A record that `authorize` denies, that `visible` hides or that `disabled` disables is skipped rather than failing the run, and only a record that allows one of the table's bulk actions can be selected at all. The run loads the selected records 100 at a time, and runs each in its own transaction when the panel wraps its writes in them: the record is read again, locked and authorized again, then `handle` runs, and the record dispatches `halogen::events::BulkActionRan`. A record whose run fails leaves the others written. The toast then sums the run up: a success when it ran on every selected record, a warning when it skipped or failed on some, and a danger when it ran on none.

`deselect_records_after_completion()` clears the selection after the run. The selection stays unless the action says so, so that another bulk action can run on the same records. A selection larger than the table's [`max_selectable_records`](columns.md#rows-and-selection), 1,000 unless set, runs on none, with a toast that says how many the user may select. A Precognition request to a bulk action's endpoint validates its input once, whatever the selection.

### The selection bar

The table's toolbar shows above the table whenever it has an action. A bulk action in it stays disabled, with the reason that records must be selected first, until some are.

Once a row is selected, the bulk actions move from the toolbar into the selection bar. The bar floats over the table rather than taking a place in the page, so that selecting a row never moves the rows. It stays in view at the top of the table as the page scrolls, and sits at the bottom of the screen on a phone or a touch screen, where the thumb reaches it. It counts the selection, offers to select every record that the list matches when a page is selected whole and the table allows it, and clears the selection. It shows up to three bulk actions as buttons, or with more, the first two and a "More actions" menu of the rest, in the order of `toolbar_actions`, so the actions that a resource lists first are a click away. Each modal names the selection that it runs on, as "Approve (3 comments)", and the bulk delete's button says "Delete 3 comments".

The Forge's moderators work through the comments queue on a phone this way: they tick the comments of a spam wave, and Approve, Mark as spam and Delete wait at the bottom of the screen as they scroll.

### Skipped and failed records

An error from `handle` counts its record as failed, and rolls its writes back when the record runs in a transaction. Two errors give the reason, and the toast's body counts the records that each reason held back:

| Error | Counts the record as |
|---|---|
| `Err(Skip("not ready".into()).into())` | Skipped, as "3 skipped: not ready." |
| `Err(Fail("the mail server refused it".into()).into())` | Failed, as "1 failed: the mail server refused it." |

`halogen::Skip` and `halogen::Fail` hold the reason, which reads after a count. Any other error fails its record without a reason. The toast's title counts the run, as "Publish selected: done for 1, skipped 3.", and two titles replace it:

| Method | Titles the toast |
|---|---|
| `success_notification_title("..")` | When the run wrote every selected record |
| `failure_notification_title("..")` | When it skipped or failed on some |

The body still counts the reasons under either title. In The Forge, "Publish selected" on four posts, of which the author may publish two and one is still a draft, says "Publish selected: done for 1, skipped 3." over "1 skipped: not ready.".

### All or nothing

`atomic()` runs a bulk action on every selected record or on none. The records run in one transaction, each in a savepoint of it: a `Skip` rolls back its own record's writes alone, while a `Fail` or any other error rolls back the whole run and fails every record that it didn't skip. The run promises that, so it takes its transaction even on a panel whose other writes run without one (see [Requests and writes](panel.md#requests-and-writes)). Only a bulk action is atomic or has its toast's titles, so a record action that sets them panics as it is listed.

The Forge adds a touring speaker's dates to every selected meetup or to none, since a tour is announced whole, and a meetup whose lineup the speakers would take past eight fails the run:

```rust
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Fail};
use laravel::auth::Access;
use laravel::db::Json;

use crate::admin::actions::AddSpeakersInput;
use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, MeetupPolicy, User};

#[derive(Action)]
pub struct AddSpeakersToSelected;

impl BulkAction<MeetupResource> for AddSpeakersToSelected {
    type Input = AddSpeakersInput;

    fn definition(
        definition: ActionDefinition<Meetup, AddSpeakersInput>,
    ) -> ActionDefinition<Meetup, AddSpeakersInput> {
        definition
            .label("Add speakers")
            .atomic()
            .failure_notification_title("Not every meetup got the speakers")
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: &AddSpeakersInput) -> laravel::Result<()> {
        if meetup.speakers.0.len() + input.speakers.len() > 8 {
            return Err(Fail(format!("{}'s lineup is full", meetup.title)).into());
        }
        let mut speakers = meetup.speakers.0.clone();
        speakers.extend_from_slice(&input.speakers);
        meetup.update().speakers(Json(speakers)).await
    }
}
# fn main() {}
```

### Collection actions

A bulk collection action handles the selected records together, once, such as one email to every selected reader. It implements `BulkCollectionAction<R>`, and a resource lists it with `add_collection::<A>()`, in its toolbar or in a `BulkActionGroup`. Its `handle` receives every selected record that the user may run it on, and returns an `ActionResult`, whose toast and redirect stand in for the panel's count; without a toast of its own, the toast counts the records.

The panel authorizes each record as it does a bulk action's, under the same selection cap, then reads the allowed records again, locked and authorized again, and runs `handle` once, in one transaction when the panel wraps its writes in them. Each record dispatches `BulkActionRan` with what `handle` changed in it, and under that transaction an error from `handle` rolls every record back. A collection action runs once already, so one that is `atomic()` panics as it is listed. `halogen::testing` runs one on the records whose route keys it is given, as `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([reader.id], input)` (see [Testing](testing.md#actions)).

The Forge's community team writes to the selected readers in one email, whose readers are blind copies:

```rust
# use app::*;
use halogen::form::{TextInput, Textarea};
use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon, Input};
use laravel::auth::Access;
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, SubscriberPolicy, User};

#[derive(Action)]
pub struct EmailSelectedSubscribers;

#[derive(Input, Serialize, Deserialize)]
pub struct EmailSubscribersInput {
    pub subject: String,
    pub message: String,
}

impl BulkCollectionAction<SubscriberResource> for EmailSelectedSubscribers {
    type Input = EmailSubscribersInput;

    fn definition(
        definition: ActionDefinition<Subscriber, EmailSubscribersInput>,
    ) -> ActionDefinition<Subscriber, EmailSubscribersInput> {
        definition
            .label("Email the selected subscribers")
            .icon(Icon::Mail)
            .schema((
                TextInput::new(EmailSubscribersInput::subject).required().max_length(150),
                Textarea::new(EmailSubscribersInput::message).required(),
            ))
    }

    async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::update(user, subscriber))
    }

    async fn handle(
        subscribers: &mut [Subscriber],
        user: &User,
        input: &EmailSubscribersInput,
    ) -> laravel::Result<ActionResult> {
        let readers: Vec<&str> = subscribers.iter().map(|subscriber| subscriber.email.as_str()).collect();
        let message = Message::new().subject(input.subject.clone()).text(input.message.clone());
        mail::to(user).bcc(readers).queue(message).await?;
        Ok(ActionResult::success(format!("Emailed {} readers.", subscribers.len())))
    }
}
# fn main() {}
```

### Actions that read the selection

A record action can read the rows that the user selected, for work that runs from one record onto others, such as copying a post's category to the posts selected beside it. `access_selected_records(CopyCategoryInput::posts)` names a field of the input, a `Vec` of the model's route key, which receives the selected rows' keys whenever the action runs from a row; a key of another type fails to compile. The run keeps only the keys of records within the resource's `query` scope, and a list longer than the table's `max_selectable_records` is a `422`. A page's header has no selection, so the field is empty there, and a row's action that reads the selection stays disabled, with the reason that records must be selected first, until some are.

Selecting a record authorizes nothing on it, so `handle` checks the policy on each record that it writes. A table whose records no bulk action selects offers its checkboxes for such an action with [`selectable()`](columns.md#rows-and-selection). The Forge's editors file a series under another section by selecting its posts and copying the category from one of them:

```rust
# use app::*;
use halogen::action::{ActionGroup, Actions};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title).sortable().searchable(),))
            .selectable()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(ActionGroup::new().add::<CopyCategoryToSelected>())
    }
}

/// Files the selected posts under the category and subcategory of the post whose row runs it.
#[derive(Action)]
pub struct CopyCategoryToSelected;

#[derive(Input, Serialize, Deserialize)]
pub struct CopyCategoryInput {
    /// The selected posts, within the posts list's scope.
    pub posts: Vec<i64>,
}

impl Action<PostResource> for CopyCategoryToSelected {
    type Input = CopyCategoryInput;

    fn definition(definition: ActionDefinition<Post, CopyCategoryInput>) -> ActionDefinition<Post, CopyCategoryInput> {
        definition
            .label("Copy category to selected")
            .icon(Icon::FolderInput)
            .requires_confirmation()
            .modal_description("The selected posts take this post's category and subcategory.")
            .modal_submit_action_label("Copy category")
            .access_selected_records(CopyCategoryInput::posts)
            .visible(|post| post.category_id.is_some())
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::update(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: CopyCategoryInput) -> laravel::Result<ActionResult> {
        let selected = Post::query().filter(Post::id.is_in(input.posts)).get().await?;
        let (mut copied, mut skipped) = (0, 0);
        for mut other in selected.into_iter().filter(|other| other.id != post.id) {
            if !PostPolicy::update(user, &other).allowed() {
                skipped += 1;
                continue;
            }
            other
                .update()
                .category_id(post.category_id)
                .subcategory_id(post.subcategory_id)
                .await?;
            copied += 1;
        }
        Ok(ActionResult::success(match skipped {
            0 => format!("Copied the category to {copied} posts."),
            _ => format!("Copied the category to {copied} posts; you may not edit {skipped}."),
        }))
    }
}
# fn main() {}
```

`halogen::testing` passes the selection as the input's field, as `call_action::<PostResource, CopyCategoryToSelected>(&post.id, CopyCategoryInput { posts: vec![2, 3] })` does (see [Testing](testing.md#actions)).

## Resource actions

A resource action runs on no record, for the resource as a whole, such as pulling a partner's feed into the posts. It implements `ResourceAction<R>`, whose `authorize` and `handle` take the user alone, and whose `definition` is an `ActionDefinition<(), I>`, so its `visible` and `disabled` closures receive `&()`. A resource places it with `add_resource_action::<A>()` in the header of any of its pages, the list, create, edit and View pages alike, or in its table's toolbar, where it runs at once rather than waiting for a selection. It runs at `{resource}/actions/{name}`, under its own `authorize`: a user whom it denies doesn't see it, unless it shows the denial as [When the policy denies](#when-the-policy-denies) describes, and a request that runs it anyway gets a `403`. Its modal's relationship selects choose among the records that the resource's form offers, as a record action's do.

No record is locked for a resource action, so `handle` opens a transaction of its own when its writes need one, and the run dispatches no write event of its own: the models that it writes dispatch theirs. The Forge's editors pull the syndication partners' feed into the posts from the list's header, beside the import of the spreadsheet that a partner sends instead, and export what the list selects from the toolbar:

```rust
# use app::*;
use halogen::action::{Actions, BulkActions, DeleteBulkAction, ResourceAction};
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::client;
use serde::Deserialize;

use crate::admin::actions::PartnerFeedConfig;
use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            TextInput::new(Post::canonical_url).url(),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action
    }

    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::title).required_mapping(),
                ImportColumn::new(Post::canonical_url).required_mapping(),
            ])
            .resolve_record(Post::canonical_url)
    }

    /// The partners' articles come in from above the list, by their feed or by their spreadsheet.
    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<SyncPartnerFeed>().add_import()
    }

    /// The export sits with the selection's actions, as it exports what the list above it selects.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add_export().add::<DeleteBulkAction>()
    }
}

/// An article of the partners' feed.
#[derive(Deserialize)]
struct FeedArticle {
    title: String,
    url: String,
}

/// Files the partners' new articles as drafts of the editor's, by their original URL.
#[derive(Action)]
pub struct SyncPartnerFeed;

impl ResourceAction<PostResource> for SyncPartnerFeed {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Sync partner feed")
            .icon(Icon::Rss)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(PostPolicy::sync_partner_feed(user))
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let url = laravel::config().section::<PartnerFeedConfig>().url.clone();
        let articles: Vec<FeedArticle> = client::get(&url).ensure_successful().await?.json()?;
        let mut filed = 0;
        for article in articles {
            let found = Post::query()
                .filter(Post::canonical_url.eq(article.url.as_str()))
                .first()
                .await?;
            if found.is_none() {
                Post::create()
                    .user_id(user.id)
                    .title(article.title)
                    .canonical_url(Some(article.url))
                    .await?;
                filed += 1;
            }
        }
        Ok(ActionResult::success(format!("Filed {filed} new articles.")))
    }
}
# fn main() {}
```

The export downloads the records that the list's search, filters, tab and sort select, whether it shows in the header or the toolbar. `halogen::testing` runs a resource action with `call_resource_action::<PostResource, SyncPartnerFeed>(())`, and `assert_header_action_visible` finds it in the header of any of the resource's pages (see [Testing](testing.md#actions)).

## Page actions

A page action runs from the header of a [schema page](panel.md#schema-pages), on no record. It implements `PageAction<P>`, whose `authorize` and `handle` take the user alone, and whose `definition` is an `ActionDefinition<(), I>`; the page lists it in `header_actions`, which takes a `PageActions<Self>`. A user whom `authorize` denies doesn't see the action, and a request that runs it anyway gets a `403`. Its modal collects input as a record action's does, such as the repeater of colleagues that The Forge's "Invite staff" opens in a slide-over, but holds no relationship select, which needs a resource's form: the page panics as it lists one. The Forge's Settings page purges the website's cache after a correction, once the editor confirms:

```rust
# use app::*;
use halogen::action::PageAction;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::cache;
use laravel::time::ToSpan;

use crate::admin::pages::{PAGE_CACHE_GENERATION, SettingsPage};
use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Action)]
pub struct PurgeCache;

impl PageAction<SettingsPage> for PurgeCache {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Purge the website's cache")
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description("Every page renders afresh on its next visit, which slows the website for a while.")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match AdminPolicy::update_settings(user) {
            true => Access::allow(),
            false => Access::deny("Only editors change the settings."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        cache::increment_or_add(PAGE_CACHE_GENERATION, 1, 365.days()).await?;
        Ok(ActionResult::success("The website's cache was purged."))
    }
}
# fn main() {}
```

## User menu actions

A user menu action runs from the [user menu](panel.md#the-user-menu), for the logged-in user and on no record, at `{panel}/user-menu/actions/{name}`. It implements `UserMenuAction<User>` for the panel's user, as a page action implements `PageAction<P>`, and the panel adds it with `user_menu_items([MenuItem::action::<ClearMyDrafts>()])`. A user whom its `authorize` denies doesn't see it. An action without a modal or a confirmation runs as soon as it is picked; any other shows its modal first, which holds no relationship select, since the menu has no resource. The Forge's writers clear their drafts, once they confirm:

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

## URL actions

A `UrlAction` opens a page rather than running on the server, so it needs no action type, handler or endpoint of its own; its name is its label in kebab case. `url(|post| ..)` gives each record's URL, or `None` to hide the action on that record, `visible` hides it on others, and `open_url_in_new_tab()` opens the page in another tab. Only a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`, opens; any other hides the action, since a `javascript:` URL could run script in the panel. A URL action has no `authorize`, since it writes nothing, so it shows to every user who sees its place: link only to what they may see, and let the page that it opens refuse the others. It takes a trigger's options, and `add_url` lists it in a row or in the edit or View page's header, in a group or on its own.

A syndicated post links to where it first ran:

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

    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_url(open_original()).add::<EditAction>()
    }
}
# fn main() {}
```

A URL action can open another resource's create page with its form filled in, through that resource's `create_url_with` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). The Forge's post View page has "Add comment", which opens the comment form on the post, for a reader's comment that arrived by email: `UrlAction::new("Add comment").url(|post: &Post| CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id)).ok())`.

## Form actions

A form action runs in a form, on the state that the browser holds before the user saves. It implements `FormAction<M>` for the form's model, or for a schema page's data, and its `handle` changes the form through a `FormState<M>`, as a [live field's](fields.md#live-fields) `after_state_updated` does: the page shows the values that it sets as if the user had entered them, and the save validates and writes them with the rest of the form. The action itself writes nothing of the form.

A form shows a form action in one of these places:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside its hint, at the end of the label's row. |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, before or after the input, inside its box. |
| `Actions::new().add::<A>()` | In a row of its own among the form's components, for an action that no one field owns. |

An action on a field shows while its field does. A `halogen::form::Actions` row spans the grid's columns unless `column_span` says otherwise, and the layout that holds it hides it as it hides its fields. The Forge's venue form has "Locate on map" in a row under the address, which asks OpenStreetMap for the address's coordinates through `laravel::http::client` and pins them on the map field below. The Settings page has "Send a test email" beside the contact address, which sends from the address as the form holds it, before the editor saves it.

`definition` builds an `ActionDefinition<(), ()>`, whose `visible` and `disabled` closures receive `&()`. A form action has no modal of its own, only a confirmation, which `requires_confirmation`, `modal_heading` and `modal_description` shape as a record action's: its heading and button name the action, and its description asks whether to go on, unless they say otherwise. A definition with fields, a `fill`, footer actions or key bindings panics as the form is built. `type User` is the panel's user, which the panel checks as it boots, and `authorize` receives the record of the edit page, or `None` on a create page and on a schema page.

The Forge's admins rotate a departing writer's API token beside its field, once they confirm, and copy a new colleague's:

```rust
# use app::*;
use halogen::action::{ClientAction, FormAction};
use halogen::form::{Form, FormState, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{User, UserPolicy};

#[derive(Action)]
pub struct RegenerateApiToken;

impl FormAction<User> for RegenerateApiToken {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Regenerate")
            .icon(Icon::RefreshCw)
            .icon_button()
            .requires_confirmation()
            .modal_heading("Regenerate the API token")
            .modal_description("Apps that use the current token stop working once you save.")
    }

    async fn authorize(user: &User, _member: Option<&User>) -> laravel::Result<Access> {
        Ok(UserPolicy::manage_api_tokens(user))
    }

    async fn handle(state: &mut FormState<User>, _user: &User) -> laravel::Result<ActionResult> {
        state.set(User::api_token, Some(laravel::str::random(40)));
        Ok(ActionResult::none())
    }
}

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::api_token)
                .label("API token")
                .visible_to(UserPolicy::manage_api_tokens)
                .min_length(32)
                .max_length(255)
                .suffix_action::<RegenerateApiToken>()
                .suffix_client_action(ClientAction::copy("Copy", User::api_token).icon(Icon::Copy)),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

An action can set only a field that the user may change, so the token's field is writable for the admins who see it, and `min_length` keeps a token typed by hand as long as a generated one.

`handle` returns an `ActionResult`: its toast shows on the page, its `redirect` leaves the page as a link would, and `ActionResult::none()` shows nothing, since the changed fields show the run. A client error from `handle` shows its message as a danger toast, as `laravel::abort_with(422, "Enter the address and the city first.")` does when "Locate on map" has no address to look up, and so does the first message of a validation error, such as the test email's check of the address with `laravel::validation::Rules`. The form keeps what the user entered.

### Where a form runs its actions

A resource's create and edit pages run the actions of its form at `{panel}/{resource}/form-actions/{name}`, and a schema page that submits runs its form's at `{panel}/{page}/form-actions/{name}`. Any other form that holds one fails the boot: an action's modal, a relation manager's form, the dashboard's filters, or a schema page without `submit`, whose form is read-only. A repeater's or a builder's item panics as the form is built. A form that holds two form actions of one name fails the boot too.

The page receives what each action is for the user in its `formActions` prop. An action that `authorize` denies is hidden, unless `authorization_tooltip()` or `authorization_notification()` shows it with the denial's message (see [When the policy denies](#when-the-policy-denies)). A run sends the form's state, and is authorized as the page's save is: the policy's `create`, its `update` of the record within the resource's query scope, or the schema page's policy. It is then authorized as the page shows the action, so an action that the page doesn't show is a `404`, and one that is hidden, disabled or denied a `403`. `handle` reads only the fields that the page shows the user, and its values reach only the fields that the user may change.

One action runs at a time, and never during a save: its trigger spins while it runs. A field that the user edits while the action runs keeps what they typed, as it does for a live field's answer.

### Client actions

A `ClientAction<M>` runs in the browser alone, without a request: a typed change to the form's state, never script. It needs no `authorize`, since nothing that it does reaches the server until the user saves, which validates its values as any others.

| Action | Does |
|---|---|
| `ClientAction::set(label, column, from, using)` | Sets a text field from another, as `derive_from` does, with `Derive::Slug`, `Derive::Copy` or `Derive::Lowercase`, as if the user typed it. It shows disabled where the user can't change the field, and not at all on the View page. |
| `ClientAction::copy(label, column)` | Copies the field's value to the clipboard, and says so in a toast. |

A field shows one with `hint_client_action`, and a `TextInput` with `prefix_client_action` and `suffix_client_action`; a row takes one with `Actions::add_client`. Its name is its label in kebab case, and `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()` shape its trigger. A Forge category's slug follows its name until the editor edits it, and "Generate from name" derives it again after a rename: `TextInput::new(Category::slug).derive_from(Category::name, Derive::Slug).hint_client_action(ClientAction::set("Generate from name", Category::slug, Category::name, Derive::Slug))`.

## Rate limits

`rate_limit(5)` lets each user run an action five times a minute, counted by the framework's rate limiter in the default cache store. `rate_limit_with(Limit::per_day(3))` takes any `laravel::rate_limit::Limit`, whose attempts come back one by one over its period. A run over the limit doesn't run: it is a `429`, with a toast that says when to try again. `rate_limited_notification(|wait| ..)` words that toast from the `laravel::time::ExactDuration` until the next attempt, and follows `rate_limit` or `rate_limit_with`, which `rate_limit(0)` and a toast without a limit panic for as the definition is built.

Each kind counts its runs this way:

- A record action and a form action count each user's runs on each record, so Change author's `rate_limit(5)` lets an editor hand five posts a minute over, and hand each of them over five times.
- A bulk action counts each user's runs of it, whichever records are selected.
- A resource, page or user menu action counts each user's runs of it.
- A download counts the run of its link, which runs the action, and a Precognition request counts nothing.

The Forge's editors send five test emails an hour from the Settings page's form action beside the contact address, so that a mail provider never takes the magazine for a spammer:

```rust
# use app::*;
# use halogen::action::FormAction;
# use halogen::form::FormState;
# use halogen::{Action, ActionResult};
# use laravel::auth::Access;
# use crate::admin::pages::Settings;
# use crate::models::User;
use halogen::{ActionDefinition, Notification, Status};
use laravel::rate_limit::Limit;
# #[derive(Action)]
# pub struct SendTestEmail;
# impl FormAction<Settings> for SendTestEmail {
#     type User = User;
#     async fn authorize(_user: &User, _settings: Option<&Settings>) -> laravel::Result<Access> { Ok(Access::allow()) }
#     async fn handle(_state: &mut FormState<Settings>, _user: &User) -> laravel::Result<ActionResult> { Ok(ActionResult::none()) }

fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
    definition
        .label("Send a test email")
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

## Built-in actions

Halogen's own actions are types like any other, so `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` changes one, and `halogen::testing` runs them as it runs yours (see [Testing](testing.md#actions)). No action of yours may take a built-in action's name.

| Action | Where | Does |
|---|---|---|
| `EditAction` | Rows, the View page's header, relation managers | Opens the record's edit page, for a user whom the policy's `update` allows, or a relation manager's edit modal. |
| `ViewAction` | Rows, the edit page's header | Opens the record's View page, for a user whom the policy's `view` allows, or with `in_modal()` shows it in a modal over the list. Only `ViewAction` opens in a modal, so another action that sets `in_modal()` panics as it is listed. |
| `DeleteAction` | Rows, the edit page's header, relation managers | Deletes the record, after the policy's `delete` allows it and the user confirms in a modal that names the record, then goes to the list. A delete from a row comes back to the list with its search, filters and page. |
| `ReplicateAction` | Rows, the edit and View pages' headers | Creates a copy of the record through the resource's form, after the policy's `create` allows it and the user confirms (see [Copying a record](#copying-a-record)). |
| `DeleteBulkAction` | The toolbar | Deletes each selected record that the policy's `delete` allows, after the user confirms how many go, and clears the selection. |
| `SaveSectionAction` | A form section's `footer_actions`, on the edit page | Saves the section's fields alone, through the page's own save, and leaves the other fields' changes unsaved in the form (see [Layouts](fields.md#layouts)). |
| The export, `add_export()` | The list's header or the toolbar | Downloads the records that the list's search, filters, tab and sort select, as the resource's `fn export` configures it. |
| The import, `add_import()` | The list's header or the toolbar | Opens the dialog of the resource's `fn import`, which writes records from a CSV file. |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal of the manager's form. |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager | Links existing records to the owner, and unlinks them, leaving the records themselves. |
| `AssociateAction`, `DissociateAction` | A relation manager with a `foreign_key` | Sets existing records' foreign key to the owner, and clears it. |

The first six are in `halogen::action`, and the relation managers' in `halogen::relation_manager` (see [Relation managers](resources.md#relation-managers)). The export and the import run at the list's own endpoints, under the checks that [Exports and imports](resources.md#exports-and-imports) describes.

### Copying a record

`ReplicateAction` starts the copy from the record's values of the form's fields, as its edit page shows them, so a password field, whose input starts blank, and a has-many repeater's records, which stay the record's own, aren't copied. Its definition shapes the copy:

| Method | Does |
|---|---|
| `excluded_attributes((Meetup::slides,))` | Leaves the columns' values out, so that the form's defaults fill them. |
| `mutate_record_data_using(\|data, record\| ..)` | Changes the values through a `FormData` of the model, as `data.set(Meetup::starts_at, ..)`, reading the record that it copies. |

The copy is then created as the create page creates a record: under the policy's `create`, the form's validation, the resource's hooks and its own transaction, and it dispatches `RecordCreated` rather than `ActionRan`. An invalid copy, such as one whose unique slug the record holds, is a `422` that writes nothing, so a resource with a unique column changes it in `mutate_record_data_using`. The run then shows the create's toast and opens the copy's edit page, or else the page of it that the user may open. Only `ReplicateAction` makes a copy, so another action whose definition sets either method panics as it is listed.

The Forge's organisers plan next month's meetup from this one:

```rust
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction};
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::admin::resources::MeetupResource;
use crate::models::Meetup;

fn record_actions(actions: Actions<MeetupResource>) -> Actions<MeetupResource> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add_with::<ReplicateAction>(|definition| {
                definition
                    .label("Duplicate as next month's meetup")
                    .excluded_attributes((Meetup::slides,))
                    .mutate_record_data_using(|data, meetup: &Meetup| {
                        let next_month = |at: Timestamp| at.plus(1.month());
                        data.set(Meetup::starts_at, next_month(meetup.starts_at));
                        data.set(Meetup::ends_at, meetup.ends_at.map(next_month));
                    })
            })
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```
