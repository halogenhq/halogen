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
  - [Toasts](#toasts)
  - [Notification actions](#notification-actions)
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
  - [On a custom page](#on-a-custom-page)
- [User menu actions](#user-menu-actions)
- [URL actions](#url-actions)
- [Form actions](#form-actions)
  - [Where a form runs its actions](#where-a-form-runs-its-actions)
  - [Client actions](#client-actions)
- [Rate limits](#rate-limits)
- [Built-in actions](#built-in-actions)
  - [Copying a record](#copying-a-record)

## Introduction

An action is an operation that a user runs from the panel beyond creating, editing and deleting a record: publishing a post, approving a comment, pulling a partner's feed into the posts. Halogen declares each action as a Rust type. `#[derive(halogen::Action)]` names the action on the wire after its type, in kebab case, so `PublishSelected` is `publish-selected`, and a trait of the action's kind ties it to the resource or page that owns it.

Since an action is a type, every reference to it is typed as well. A resource lists it as `actions.add::<Publish>()`, a test runs it as `call_action::<PostResource, Publish>(..)`, and a toast's button runs it as `run::<PostResource, Publish>(..)`. Listing or calling an action that another resource or page owns is a compile error rather than a failure at run time.

| Kind | Declared as | Runs on | Shows in |
|---|---|---|---|
| [Record action](#record-actions) | `halogen::Action<R>` | One record | The table's rows, and the headers of the edit and View pages |
| [Bulk action](#bulk-actions) | `halogen::BulkAction<R>`, `halogen::BulkCollectionAction<R>` | The selected records, each on its own or all in one call | The table's toolbar and its selection bar |
| [Resource action](#resource-actions) | `halogen::action::ResourceAction<R>` | No record | The header of any of the resource's pages, and the table's toolbar |
| [Page action](#page-actions) | `halogen::action::PageAction<P>` | No record | The header of a schema or custom page |
| [User menu action](#user-menu-actions) | `halogen::action::UserMenuAction<U>` | The user who is logged in | The panel's user menu |
| [Form action](#form-actions) | `halogen::action::FormAction<M>` | The form's unsaved state | Beside a field, or in a row of its own in the form |
| [URL action](#url-actions) | a `halogen::action::UrlAction<M>` value | Nothing: it opens a page | The table's rows, and the headers of the edit and View pages |
| [Client action](#client-actions) | a `halogen::action::ClientAction<M>` value | The form's state, in the browser | Beside a field, or in a row of its own in the form |

Every kind that runs on the server has two required parts. Its `authorize` method decides who may run it, so no such action exists without its authorization. Its `definition` builds on an `ActionDefinition` to set how the action shows and what its modal asks for. URL and client actions write nothing on the server, so they have neither part.

`laravel make:halogen-action Publish --resource PostResource` writes a record action with its test. With `--bulk` added, it writes a bulk action, and with `--page Settings` in place of `--resource`, an action for the header of a schema page or a custom page (see [Generators](installation.md#actions)).

## Record actions

A record action runs on a single record. The Forge's editors publish a post straight away, or at the time they set in its modal:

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

`Action<R>` is made of one associated type and three functions:

- `type Input` is what the action's [modal](#modals-and-input) collects: a struct that derives `halogen::Input`, or `()` for an action that asks for nothing.
- `definition` takes a definition and returns it changed, as a resource's `form` builds on its form. Its closures receive the typed record, so `visible(|post| !post.published)` reads a `Post`.
- `authorize` decides whether the user may run the action on a record, usually through a policy method. A record it denies doesn't offer the action, unless the action [shows the denial](#when-the-policy-denies).
- `handle` does the work and returns the [result](#results-and-notifications) that the user sees. It writes through the model, as in `post.update().published(true).await`, so the model's hooks and events run.

Each run takes these steps, in this order:

1. It finds the record within the resource's `query` scope. A key outside that scope is a `404`.
2. It checks that the record offers the action to this user. When `authorize` denies it, `visible` hides it or `disabled` disables it, the run is a `403` with the denial's message. The page never sends such a request, so only a crafted one gets this far.
3. It validates the modal's input, and an invalid value is a `422` on its field.
4. It runs `handle`.

When the panel runs its writes in transactions (see [Requests and writes](panel.md#requests-and-writes)), the run reads the record again inside one, locks it until the transaction ends and authorizes it once more. The action therefore runs on the record as any run before it left it, after a change of author for instance, and only for a user who may still run it there. An error from `handle` rolls the transaction back, and a client error, such as `laravel::abort_with(409, "..")`, reaches the user as a danger toast with its message. A successful run dispatches `halogen::events::ActionRan` with the changes it made to the form's columns (see [Transactions and write events](resources.md#transactions-and-write-events)).

## Listing a resource's actions

A resource lists its actions by the place that shows them, with one function for each place. A list shows its actions in the order it adds them:

| Function | Place | Default |
|---|---|---|
| `record_actions(actions: Actions<Self>)` | Each of the list's rows | Edit and Delete, in the row's menu |
| `toolbar_actions(actions: BulkActions<Self>)` | The table's toolbar and its selection bar | The bulk delete |
| `index_header_actions(actions: Actions<Self>)` | The list's header, beside New | The import and the export that the resource configures, unless the toolbar shows them |
| `create_header_actions(actions: Actions<Self>)` | The create page's header | None |
| `edit_header_actions(actions: Actions<Self>)` | The edit page's header | View, then Delete |
| `view_header_actions(actions: Actions<Self>)` | The View page's header | Edit alone |

Each function starts from an empty list and returns it with what it adds:

| Method | Adds |
|---|---|
| `add::<A>()` | A record action to an `Actions` list, a bulk action to a `BulkActions` list |
| `add_with::<A>(\|definition\| ..)` | An action, with a closure that adjusts its definition, as for a [built-in action](#built-in-actions) |
| `add_collection::<A>()` | A [collection action](#collection-actions) of the selection |
| `add_resource_action::<A>()` | A [resource action](#resource-actions), which runs on no record |
| `add_url(action)` | A [URL action](#url-actions), which opens a page |
| `add_export()`, `add_import()` | The [export and import](resources.md#exports-and-imports) of the list |
| `group(group)` | An `ActionGroup` or a `BulkActionGroup`, which shows several actions as one menu (see [Groups](#groups)) |

A list that the resource declares replaces the default as a whole, so the edit page keeps its Delete only when `edit_header_actions` adds `DeleteAction`. On the edit and View pages, each record action shows as it would in the row of the page's record, with the resource actions beside them.

The compiler accepts an action in a list only when the action belongs to the list's resource. At boot, the panel checks each place as well, and fails with a report that names the place and the action when:

- a record action sits where there is no record, such as the list's or the create page's header, or a resource action sits in a row;
- the export or the import is listed anywhere but the list's header or the toolbar, or without the `fn export` or `fn import` that configures it, or the resource configures one that no place shows;
- one place holds two actions of the same name, or an action takes the name of a built-in action;
- a modal can never be submitted, because the conditions of its fields read each other in a cycle (see [Modals and input](#modals-and-input));
- the [key bindings](#key-bindings) of one page clash, or one of them is a binding that the browser can't match.

The Forge's moderators read a comment in full in the modal before they approve it, since the row cuts it short, or approve a whole selection at once. The row shows Approve inline, as a row of joined buttons, and keeps Edit and Delete in its menu:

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

In The Forge itself, Mark as spam joins Approve in the comments queue's row of buttons, and a moderator approves the comment that has the focus by pressing `A`.

### Groups

An `ActionGroup` gathers record actions into one dropdown menu, and a `BulkActionGroup` does the same for bulk actions. A group of record actions opens from an icon button named "Open actions", and a group of bulk actions from a "Bulk actions" button. Both take the [trigger](#triggers) options that shape that button, such as `label`, `icon`, `color` and `button()`. An `ActionGroup` takes these options too:

| Option | Does |
|---|---|
| `group(ActionGroup::new().label("Editorial").add::<Feature>())` | Adds a section to the menu, which a divider sets apart and its label heads when it has one. Sections nest. The built-in Delete is always set apart from the actions above it. |
| `button_group()` | Shows the actions as one row of joined buttons rather than a menu. An icon button takes a button's outline, and each section becomes a menu at the end of the row. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens relative to its trigger, such as above a trigger at the foot of the page. By default it opens below the trigger, aligned with its end. |
| `dropdown_width(Width::Small)` | How wide the menu is, from the panel's widths. By default it fits its longest label. |
| `max_height(240)` | How tall the menu grows, in pixels, before it scrolls. By default it takes the room that the page leaves it. |

`DropdownPlacement` is in `halogen::schema`. A group or a section in which the record offers no action doesn't show at all. An `ActionGroup` holds record actions and URL actions, through `add`, `add_with` and `add_url`; resource actions, the export and the import go in the list itself.

The Forge's post rows show Publish inline. Their menu keeps the editorial calls, Feature, Change author and Copy category to selected, in a section of their own, apart from Open original, Edit and Delete:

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

Every table lays out its rows' actions by the same rules, so all of a panel's lists look alike and each trigger sits where the user found it on the row above:

- **The row itself opens the record.** A click on the row goes where the table's [`record_url`](columns.md#rows-and-selection) points, so the built-in Edit and View go in the row's menu. In a table whose rows open nothing, such as one `without_record_url` or a relation manager's, they may show inline.
- **One action shows inline:** the first of the list that isn't a danger action, such as a delete, or a `button_group()` group, such as the comments queue's Approve and Mark as spam.
- **Every other action goes in the menu at the end of the row,** behind the "Open actions" icon button. When the list is a single group, the menu keeps that group's label and sections. A delete, like any other danger action, never shows as a link on the row, so a stray click can't start one.
- **The slots line up.** When an action shows on one row of the page and hides on another, the row that hides it keeps its slot empty, so the triggers stay aligned down the table.

The keyboard moves from row to row, and an action's [key binding](#key-bindings) runs it on the row that has the focus (see [Rows and selection](columns.md#rows-and-selection)).

## How an action shows

### Triggers

The user meets an action as its trigger: a link in a table's row, in the [slot](#in-a-tables-rows) that the row gives it, or a button in a page's header. The definition shapes the trigger:

| Option | Does |
|---|---|
| `label("..")`, `icon(Icon::Send)` | The trigger's text and its icon. The label defaults to the type's name as a sentence: "Publish selected" for `PublishSelected`. |
| `button()`, `link()`, `icon_button()`, `badge()` | Shows the trigger as a button, a link, its icon alone, or a badge, which reads as a status that the user can act on. An icon button keeps its label as its accessible name, and shows it as a tooltip. |
| `color(Color::Success)` | The trigger's color, from the panel's color tokens in both themes. It fills a button, colors the text of a link or an icon button, and tints a badge. A button without a color is outlined. In a group's menu, `Color::Danger` marks the item as destructive, and any other color tints its text. |
| `outlined()` | Outlines a button in its color rather than filling it, for an action less pressing than a filled one beside it. |
| `size(ActionSize::Large)` | The trigger's size: `ExtraSmall`, `Small`, the default, which a table row's controls share, `Medium` or `Large`. |
| `icon_position(IconPosition::After)` | Places the icon after the label. |
| `labeled_from(Breakpoint::Md)` | Shows the label from the breakpoint up, and below it the icon alone, named by the label, which suits a phone's width. |
| `count_badge(Badge::new(12))` | A count on the trigger's corner, in the subtle tint of the badge's `color`, with the badge's `tooltip`. The badge is the [navigation's `Badge`](panel.md#navigation). |
| `tooltip("..")` | Text that shows while the pointer rests on the trigger or the trigger has the focus. On a disabled trigger, it says why. |
| `visible(\|record\| ..)` | Hides the action on each record for which the closure returns false. |
| `disabled(\|record\| ..)` | Shows the action disabled on each record for which the closure returns true. |
| `requires_confirmation()` | Has the user confirm before an action without fields runs. |
| `key_bindings([KeyBinding::new(Key::A)])` | Lets the keyboard run the action (see [Key bindings](#key-bindings)). |

`halogen::schema` holds `ActionSize`, `IconPosition` and `Breakpoint`.

A disabled trigger with a `tooltip` stays in the tab order and runs nothing. The tooltip, its reason, opens in a small popover on hover, on a tap, or on Enter or Space, and assistive technology reads it as the trigger's description. A request that runs an action anyway, on a record that hides or disables it, gets a `403`.

A moderator marks a comment as spam with one click on an icon, whose tooltip says what it does before the click:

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

A record action can take its trigger's words, icon and color from the record, so that one action reads as two opposite ones:

| Method | Gives, for each record |
|---|---|
| `label_with(\|record\| ..)` | The label, in place of `label`. The modal's heading follows it, unless the modal sets a heading of its own. |
| `icon_with(\|record\| ..)` | The icon in place of `icon`. |
| `color_with(\|record\| ..)` | The color in place of `color`. |
| `badge_with(\|record\| ..)` | The count badge in place of `count_badge`, or `None` for none. |

The page receives these values in each record's state, beside the schema. The schema keeps `label` as the action's fixed name, which is what a test's `assert_action_has_label` reads. Bulk, resource, page, user menu and form actions have no single record to read from, so the panel fails to boot when one of them sets these.

With a single action, The Forge's editors pin a published post to the top of the home page and take it down again:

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

By default, an action hides on every record whose `authorize` denies the user. Two options show it instead, with the reason the user can't run it, and a third supplies that reason:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action disabled, with the denial's message as its reason, as any [disabled trigger](#triggers) shows one. |
| `authorization_notification()` | The action as usual. A click on it, or its key binding, shows the denial's message as a danger toast and runs nothing. |
| `authorization_message("..")` | The message for a denial that carries none of its own, such as a policy's `false`, or one that carries a status such as `404` rather than words. |

A denial with no message, and no `authorization_message` to fall back on, still hides the action, so the user never meets a trigger that does nothing and says nothing. A request that runs a denied action anyway gets a `403`. Resource actions and [form actions](#form-actions) take the same three options. Feature, above, uses them: a writer sees it on their published posts, and its toast tells them that an editor features posts.

### Key bindings

With `key_bindings`, the keyboard runs an action wherever its trigger shows: in a page's header, or on the table row that has the focus. A key does what a click on the trigger does, so it opens the modal of an action that has one.

A binding is a key alone, `KeyBinding::new(Key::A)`, or a key with the platform's primary modifier, `KeyBinding::primary(Key::P)`, which is ⌘ on Apple devices and Ctrl on others. `.alt()` and `.shift()` add those modifiers, as in Publish's `KeyBinding::new(Key::P).alt().shift()`. An action can have several bindings, and each of them runs it. `Key` and `KeyBinding` are in `halogen`. A `Key` is a letter, a digit, Enter, Backspace, Delete, `,`, `.` or `/`.

The schema and the boot's reports spell a binding one way: the modifiers in the order `mod`, `alt`, `shift`, then the key, joined with `+`, as in `mod+shift+p` or `alt+shift+p`. Spaces separate an action's bindings, as in `p mod+shift+p`. Shift with `/` is spelled `?`, the character it types. `KeyBinding` writes this form through `Display` and reads it through `FromStr`.

The browser matches each kind of key in its own way:

- A letter or a digit matches by its physical key. Publish's `alt+shift+p` therefore works on a Mac, where ⌥ turns P into another character, and on keyboards for other alphabets.
- `?` matches whichever keys the keyboard layout types it with.
- `,`, `.` and `/` match only by the character they type, which Alt and Shift change: ⌥, types `≤` on a Mac, and Shift with `,` types `<` on a US layout. The panel's boot refuses these keys with Alt, and `,` or `.` with Shift, with a message that links the browser library's issue, [vercel-labs/ui#1974](https://github.com/vercel-labs/ui/issues/1974). The refusal lifts once a release of the library matches them.

A character key without ⌘, Ctrl or Alt, with or without Shift, is a single-key shortcut, which doesn't run while the focus is in a field. Each user can turn single-key shortcuts off in the shortcut sheet, for speech input or against stray presses, and the browser keeps that choice across logins. An action bound both to a single key and to a combination keeps the combination while single keys are off. A binding with ⌘, Ctrl or Alt runs inside a field as well.

The panel keeps two shortcuts for itself:

- `?` opens the sheet of keyboard shortcuts. It lists the panel's shortcuts, the page's, those of the row that had the focus when the sheet opened, marked as such, and the keys that move between a table's rows.
- ⌘K or Ctrl+K opens the command palette. It offers the records the user opened most recently, Create on a list where the user may create, the page's header actions that have key bindings, and the sidebar's pages.

At boot, the panel checks every page's bindings, and fails with a report naming the actions when:

- two actions of one page share a binding. The list page holds the actions of its rows and those of its header; the create, edit and View pages, each schema page and each custom page hold those of their header;
- an action takes one of the panel's shortcuts: `mod+k` for the command palette, `?` for the shortcut sheet, and on the create and edit pages `mod+s`, which saves the form;
- Enter has a binding without ⌘, Ctrl or Alt, since Enter alone also presses the button that has the focus;
- a binding puts Alt on `,`, `.` or `/`, or Shift on `,` or `.`, which the browser can't yet match on every keyboard;
- a bulk action has a binding, since it runs on a selection rather than on a record. A form action can't take one either: its definition rejects bindings while the form is built.

## Modals and input

An action whose `Input` is `()` runs as soon as the user clicks its trigger, or after a confirmation when its definition calls `requires_confirmation()`. An action that collects input names a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each of the struct's fields a typed key, such as `PublishInput::published_at`, and the modal's [fields](fields.md) take those keys in `schema((..))`, as a resource's form fields take a model's columns.

The server validates the input by the fields' rules, as it validates a create form, decodes it into the struct and passes it to `handle`. A value that doesn't decode becomes its field's error. When a run fails, the modal stays open with the fields' errors or the error's toast, so the user can correct the input and try again.

A modal's fields behave as a form's do, conditions included, within these limits, each of which fails the boot:

- A field can't be `unique`, since an input has no table to check against.
- A relationship select offers the records that the resource's form offers in its select of the same column and title, so both share one scope and one policy, and the resource's form must have that select. Page and user menu actions have no resource, so their modals hold no relationship select.
- A modal holds no [live field](fields.md#live-fields) with `after_state_updated`, and no [form action](#form-actions), since only a resource's create and edit forms send their state to the server.
- A file upload belongs to a field of a resource's form, so a modal holds no file field.

Every action's endpoint answers [Precognition](https://laravel.com/docs/precognition) requests. The server authorizes such a request as it would the run, validates the whole input or only the fields that the request names, and stops before `handle`, answering `204` when the input is valid. The modal sends one before it moves to a wizard's next [step](#steps), and before it opens a [footer action](#footer-actions). A Precognition request runs nothing, so it doesn't count against the action's [rate limit](#rate-limits); Precognition requests have a throttle of their own, 60 a minute for each user.

When the panel enables [`unsaved_changes_alerts()`](panel.md#requests-and-writes), closing a modal whose fields the user changed, by Cancel, Escape, the close button or a click outside, first asks whether to discard the changes. Leaving the page asks as well, as it does from a form.

### Shaping the modal

Before the user commits, a modal tells them what the action does and what it runs on. The definition shapes it:

| Method | Sets | Default |
|---|---|---|
| `modal_heading` | The heading | The action's label, then the record's title for a record action, as in Publish “Hello”, or the selection for a bulk action, as in Approve (3 comments) |
| `modal_description` | The text under the heading, such as what the action changes | "Are you sure you would like to do this?" in a confirmation, a modal with no fields, content or footer actions, where it is the message that the alert dialog points assistive technology at. Any other modal has none, so it says nothing beyond its heading and its button. |
| `modal_submit_action_label` | The label of the button that runs the action | The action's label, so that the button says what it does |
| `modal_icon` | The icon next to the heading | A warning sign, in a confirmation |
| `modal_icon_color` | The color of that icon, such as `Color::Success` for an approval | Gray |
| `modal_width` | How wide the modal grows at most, as a `halogen::Width` | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields |
| `modal_alignment` | How the icon, heading, description and buttons align, as a `halogen::schema::Alignment` | Centered in a modal of `Width::Small`; otherwise the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Holds the heading, or the buttons, in view while the body scrolls | The whole dialog scrolls together |
| `without_closing_by_clicking_away()` | Keeps the modal open when the user clicks outside it, for a form that would be costly to fill in again | A click outside closes it. Escape, the close button and Cancel always do. |
| `slide_over()` | Opens the modal as a panel that slides in from the side of the page, with room for a long form, and its heading and buttons always in view | A dialog |
| `slide_over_position` | The side that a slide-over enters from, `SlideOverPosition::Start` or `End`, which follow the page's writing direction | The end |

`modal_width` takes the sizes that the panel's [content width](panel.md#layout) takes, from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`. In a window narrower than the panel's `sm` breakpoint, a modal other than a slide-over opens as a drawer from the bottom of the screen, as wide as the window.

The organisers of a meetup add guest speakers to its lineup in a slide-over, which a stray click beside it leaves open, since a list of speakers is costly to type again:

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

The button that runs the action is filled with the action's color, so a `Color::Danger` action's button is solid red. Where the focus starts depends on the modal:

- A confirmation focuses its button, so Enter runs what the user asked for. A danger action's confirmation focuses the heading instead, so that Enter never deletes something the user hasn't read about yet.
- A modal with fields focuses its heading, unless a field sets `autofocus()`, so the user reads what the modal is for before reaching the first field.
- A modal with nothing to fill in, such as Approve's, which shows the comment, behaves as a confirmation: a moderator approves the focused comment with `A`, then Enter.

The built-in deletes word their own modals: "Delete “Hello”?", what the delete removes, and a "Delete post" or "Delete 3 posts" button.

### Opening on the record

A record action's modal can show the record it opens for. As the modal opens, the page loads what the modal shows of the record, through a partial reload of its `actionModal` prop. The server authorizes that request as it would the run, so a user who may not run the action on the record gets the run's `403`, which shows as a danger toast in place of the modal. The page loads it each time the modal opens, since the record may have changed in the meantime.

| Method | Shows |
|---|---|
| `fill(\|record, user: &User\| Input { .. })` | The input that the fields start from, in place of their defaults. A relationship select shows the label of the record it starts on, and a field that the user may not see receives nothing. |
| `modal_heading_with(\|record\| ..)` | The heading in place of `modal_heading`, worded for the record. |
| `modal_description_with(\|record\| ..)` | The text under the heading in place of `modal_description`, worded for the record. |
| `content(Infolist::new().components((..)))` | The record's entries, read-only, above the fields, as the View page shows its infolist (see [Entries](entries.md)). The modal shows them as it opens, so the infolist can't have a lazy section, and one panics while the definition is built. |

`fill`'s user is the resource's user type, which the panel checks at boot. Bulk, resource, page and user menu actions have no single record to show, so the panel fails to boot when one of them sets these.

Handing a post over to another writer opens on its current author, among the staff that the author select of the post form offers:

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

`steps([..])` lays a long modal out as a wizard of `halogen::form::Step`s, which the user goes through one step at a time. It takes the place of `schema((..))`: a modal has one or the other, and a definition that sets both panics while it is built. "Next" sends the step's fields to the action's endpoint as a Precognition request and moves on once they are valid, and the last step runs the action. The modal keeps its current step to itself, out of the page's URL, and starts at the first step each time it opens. Every kind of action that has a modal can use steps.

The Forge's organisers plan a meetup from the View page of the venue that hosts it: first what the evening is, then when it runs, and it must end after it starts. The meetup takes the venue's capacity, and its edit page opens for the rest:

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

The venue resource lists it in `view_header_actions`, as `actions.add::<ScheduleMeetup>().add::<EditAction>()`.

### Footer actions

`extra_footer_action::<A>()` offers another record action beside the modal's submit button, for the user to run in place of this one. A click on it first validates this modal's input with a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` takes from that input.

- Running `A` closes both modals.
- When `A`'s modal closes without running, this modal is as the user left it, and the focus is back on `A`'s button.
- `A` runs under its own `authorize`, at its parent's endpoint, as `publish.schedule-post`.
- `A` may offer footer actions of its own, but a modal that offers the same action twice panics while it is built.

Publish's modal offers "Schedule instead", which plans the post into the editorial calendar, at the time that Publish's modal holds, without publishing it yet:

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

Publish offers it through `.extra_footer_action::<SchedulePost>()` in its definition. A footer action fails to compile when its `FooterAction` input type isn't its parent's input, or its resource isn't its parent's resource.

### Linking to an action

A list page whose URL names one of its record actions and a record, as `/admin/posts?action=publish&record=12` does, opens that action's modal on the record once the page has authorized it, as [Opening on the record](#opening-on-the-record) describes. A user who may not run the action on the record sees the refusal as a toast, and no modal. An action without a modal never runs from a URL, so a link can't run anything by itself. A record's edit and View pages open their header actions in the same way. The page then removes both parameters from its URL, so the modal opens only once.

The resource's `action_url::<A>(&key)` builds that URL, typed by the action and the record's key, for a notification's link, for instance. A post's reviewer finds "Review now" in their notification, which opens Publish on the post:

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

What the user sees after a run is up to the `ActionResult` that `handle` returns:

| Result | Shows |
|---|---|
| `ActionResult::success("Published.")` | A success toast, from a title or from a whole `Notification`. |
| `ActionResult::danger("Nothing to send.")` | A danger toast, for a run that did none of what the user asked, such as a refused delivery. |
| `ActionResult::notify(notification)` | The notification, in whatever status it has, such as a warning about what the run found. |
| `ActionResult::none()` | No toast. A [schema page's](panel.md#schema-pages) `submit` shows "Saved." in its place. |
| `ActionResult::download(download)` | A file that the browser saves while the page stays (see [Downloads](#downloads)). |

A `Notification` has a title, a body and a `status`. The status is `Success`, `Warning`, `Danger` or `Info`, the default, and gives the notification its icon and the icon's color, which `icon` and `icon_color` override. Its body takes one of two forms, and the later call wins:

- `body("..")` shows text as it is written, such as a post's title.
- `markdown_body("..")` renders Markdown, with GitHub's tables and strikethrough, into HTML on the server, as in `"The link in it confirms **mai@example.com**."`. The HTML keeps only the elements and the link schemes that a [rich editor's](fields.md#files-and-rich-content) content keeps, so a body built from what users wrote can't run script in the panel.

`color(Color::Info)` tints the notification's background in a color of the panel's, which it has none of otherwise, so a toast that matters stands out from the stack. A toast closes by itself after the panel's usual time, or after the `duration` it sets, and `persistent()` keeps it until the user dismisses it, as The Forge's "Published." toast from Publish does, with its "View post" link.

`send_to_database(&user).await` stores a notification among a user's [database notifications](panel.md#database-notifications), as The Forge does to tell a contributor that an editor published their post. The drawer shows it as a toast shows it, with its Markdown body and its actions.

### Toasts

A result's toast is one of the toasts of its response. `Notification::send()` shows a notification as a toast on the page that the response leads to, from anywhere in the request: a resource's hook, a listener, a schema page's `submit`. Every toast that a request sends shows, in the order it was sent, so a hook's toast stands beside the save's own. The Forge's subscribers' `after_create` hook mails a pending reader the link that confirms their address, and tells the community team so beside the create's "Created.":

```rust
# use app::*;
use halogen::{Color, Notification, Status};

use crate::models::Subscriber;

fn tell_the_team(subscriber: &Subscriber) -> laravel::Result<()> {
    Notification::new("Confirmation email sent")
        .markdown_body(&format!("The link in it confirms **{}**.", subscriber.email))
        .status(Status::Info)
        .color(Color::Info)
        .send()
}
# fn main() {}
```

`send` shows a toast only in a request whose response leads to a page. Elsewhere, such as in a queued import's job, which runs the resource's hooks row by row, no page would show it, and `send` does nothing. A notification whose actions fail the check of their URLs fails to send.

The application's own React components show toasts in the panel's stack with `toast` from `@halogenhq/react`, which takes the notification's shape, as in `toast({ status: 'success', title: 'Rescheduled' })` (see [React components](plugins.md#react-components)).

### Notification actions

`actions([..])` puts actions under a notification's body, each a `NotificationAction` with its label:

| Method | Does |
|---|---|
| `url(url)` | Opens a link, such as "View post". A URL that is neither relative nor of the `http`, `https`, `mailto` or `tel` scheme stops the notification from being sent. |
| `open_url_in_new_tab()` | Opens the link in another tab, and keeps the panel's page open. |
| `run::<CommentResource, Approve>(&comment.id)?` | Runs a record action on a record, as the record's own trigger does, without a modal. |
| `close()` | Closes the toast once the user picks the action. A link closes it anyway. |
| `mark_as_read()`, `mark_as_unread()` | Marks a database notification read or unread once the user picks the action. |

`run::<R, A>(&key)` posts to the record action's own endpoint, `{panel}/{resource}/{key}/actions/{name}`, so the run takes every step of a [record action's run](#record-actions): the resource's scope, `authorize`, `visible` and `disabled`, the action's [rate limit](#rate-limits), and its toast and redirect as the answer. A user whom the action refuses on the record gets the refusal's toast, and the record stays as it was. Since a notification has no modal, `A` collects no input, as its `type Input = ()` declares, and the compiler holds `A` to an action of `R`, which a run names beside the action as a test's `call_action::<R, A>` does. `A` is one of the actions that `R` lists, or its endpoint answers `404`. Its URL comes from the panel of `R`'s users, so `run` fails when that panel isn't registered.

A moderator who adds a reader's emailed comment could approve it from the toast that tells them, and close the toast with the run:

```rust
# use app::*;
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::Approve;
use crate::admin::resources::CommentResource;
use crate::models::Comment;

fn offer_approval(comment: &Comment) -> laravel::Result<()> {
    Notification::new("Comment added")
        .body(comment.author_name.clone())
        .status(Status::Success)
        .actions([NotificationAction::new("Approve").run::<CommentResource, Approve>(&comment.id)?.close()])
        .send()
}
# fn main() {}
```

The links of a database notification can also open an action's modal on a record (see [Linking to an action](#linking-to-an-action)).

### Leaving the page

After a run, the user stays on the page that the action ran from, unless the result sends them elsewhere:

| Method | Goes |
|---|---|
| `.redirect(url)` | To another page, through an Inertia visit, as "Schedule a meetup" opens the meetup's edit page with `.redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?)` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). A redirect to the list that the run came from keeps the list's search, filters and page. |
| `.redirect_external(url)` | To another site, through a full page load with `inertia::location`, such as a payment provider's checkout. |
| `.open_in_new_tab()` | Opens the redirect's URL in another tab, while the current page stays and shows the run's toast. |

A full page load or another tab only goes to a URL that is relative or of the `http`, `https`, `mailto` or `tel` scheme, as a notification's links do. Any other URL, such as a `javascript:` URL that could run script in the panel, fails the run with a `500` and leaves the page as it was. A [form action](#form-actions) and a schema page's `submit` can only visit a page, so a full page load, another tab or a download fails their run with a `500` as well.

### Downloads

A record action whose definition calls `downloads()` answers with a file. `ActionResult::download` takes it as a `laravel::http::Download`: bytes that the action already holds, through `Download::new`, or a file that it writes while it sends it, through `Download::stream` or `Download::try_stream`. A browser can't save a file from an Inertia visit, so the run takes two requests, as the [export](resources.md#exports-and-imports) does:

1. The trigger's request authorizes the action on the record and validates the modal's input, as any run does, then answers with a signed link to the file. The link works once, within five minutes, and only for the user who ran the action.
2. The browser follows the link, which saves the file and leaves the page as it was, with the modal closed. The link's request reads the record again, authorizes the action, applies its [rate limit](#rate-limits), runs it, and streams the file that `handle` returns. A download shows no toast.

A second visit to the link, a visit by another user, or a visit through another resource's URL is a `404`. Only the link's run counts against the rate limit and dispatches `ActionRan`. An action that answers with a file without declaring `downloads()`, or that declares it and answers without a file, fails its run with a `500`. Only record actions download: the panel fails to boot when a bulk action declares `downloads()`, and a run of any other kind of action that answers with a file fails with a `500`.

From the staff list, The Forge's admins download what the magazine owes a freelance writer, as a statement whose rows stream while they are read:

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

The statement that The Forge ships quotes each line with the `csv` crate, since a title may contain a comma.

## Bulk actions

A bulk action runs on the records that the user selected in the list, one record at a time. It implements `BulkAction<R>` as a record action implements `Action<R>`, but its `handle` differs in two ways: it returns `laravel::Result<()>` for its one record, and it takes the input by reference, since the panel validates the input once for the whole run. The resource lists it in `toolbar_actions`, alone or in a `BulkActionGroup`:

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

The panel authorizes each selected record separately. A record that `authorize` denies, that `visible` hides or that `disabled` disables is skipped rather than failing the run, and a row can be selected at all only when it allows at least one of the table's bulk actions.

The run loads the selected records 100 at a time. When the panel runs its writes in transactions, each record runs in its own: the record is read again, locked and authorized again, then `handle` runs and the record dispatches `halogen::events::BulkActionRan`. A record whose run fails leaves the others written. The toast then sums the run up: a success when the action ran on every selected record, a warning when it skipped or failed some, and a danger when it ran on none.

By default, the selection stays after a run, so another bulk action can run on the same records; `deselect_records_after_completion()` clears it. A selection larger than the table's [`max_selectable_records`](columns.md#rows-and-selection), 1,000 by default, runs on nothing, and a toast gives the maximum. A Precognition request to a bulk action's endpoint validates the input once, whatever the selection.

### The selection bar

A table that has a toolbar action shows its toolbar above the table. A bulk action in the toolbar stays disabled, with the reason "Select records first.", until the user selects a row.

From the first selected row, the bulk actions move from the toolbar to the selection bar:

- The bar floats over the table instead of taking room in the page, so the rows never shift when the user selects one.
- It stays in view at the top of the table while the page scrolls. On a phone or a touch screen, it sits at the bottom of the screen, within reach of the thumb.
- It counts the selection and clears it. When a whole page is selected and the table allows it, it offers to select every record that the list matches.
- It shows up to three bulk actions as buttons. With more, it shows the first two and puts the rest in a "More actions" menu, in the order of `toolbar_actions`, so the actions that a resource lists first are one click away.

The modal of each bulk action names the selection it runs on, as in "Approve (3 comments)", and the bulk delete's button reads "Delete 3 comments".

This is how The Forge's moderators work through the comments queue on a phone: they tick the comments of a spam wave, and Approve, Mark as spam and Delete wait at the bottom of the screen while they scroll.

### Skipped and failed records

An error from `handle` counts its record as failed, and rolls the record's writes back when it runs in a transaction. Two error types carry a reason, and the toast's body counts the records that each reason held back:

| Error | Counts the record as |
|---|---|
| `Err(Skip("not ready".into()).into())` | Skipped: the body reads "3 skipped: not ready." |
| `Err(Fail("the mail server refused it".into()).into())` | Failed: the body reads "1 failed: the mail server refused it." |

The reason is what `halogen::Skip` or `halogen::Fail` holds, and the toast prints it after the count. Any other error fails its record with no reason given. The toast's title counts the run, as in "Publish selected: done for 1, skipped 3.", and two options put a title of yours in its place:

| Method | Titles the toast |
|---|---|
| `success_notification_title("..")` | When the run wrote every record selected |
| `failure_notification_title("..")` | When the run skipped or failed some records |

Under either title, the body still counts the reasons. In The Forge, "Publish selected" on four posts, of which the author may publish two and one of those is still a draft, shows "Publish selected: done for 1, skipped 3." over "1 skipped: not ready.".

### All or nothing

`atomic()` runs a bulk action on every selected record or on none. All the records run in one transaction, each in a savepoint of it. A `Skip` rolls back its own record's writes only, while a `Fail` or any other error rolls back the whole run and fails every record it didn't skip. Since the action promises this, it takes its transaction even on a panel whose other writes run without one (see [Requests and writes](panel.md#requests-and-writes)). Only bulk actions can be atomic or title their toast, so a record action that sets `atomic()` or a notification title panics while it is listed.

The Forge adds a touring speaker's dates to every selected meetup or to none, since a tour is announced as a whole. A meetup whose lineup the speakers would take past eight fails the run:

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

A bulk collection action handles the selected records together, in one call, such as one email to every selected reader. It implements `BulkCollectionAction<R>`, and a resource lists it with `add_collection::<A>()`, in its toolbar or in a `BulkActionGroup`. Its `handle` receives every selected record that the user may run it on, and returns an `ActionResult`. The result's toast and redirect take the place of the panel's count; when the result shows no toast of its own, the toast counts the records.

The panel authorizes each record as it does for a bulk action, under the same selection limit. It then reads the allowed records again, locks them and authorizes them again, and calls `handle` once, inside one transaction when the panel runs its writes in them. Each record dispatches `BulkActionRan` with what `handle` changed in it, and under that transaction an error from `handle` rolls every record back. A collection action already runs once for the whole selection, so one that sets `atomic()` panics while it is listed. `halogen::testing` runs one on the records whose route keys it receives, as in `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([reader.id], input)` (see [Testing](testing.md#actions)).

The Forge's community team writes to the selected readers at once, in a single email that has them as blind copies:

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

A record action can read the rows that the user selected as well, for work that goes from one record to others, such as copying a post's category to the posts selected beside it. `access_selected_records(CopyCategoryInput::posts)` names a field of the input, a `Vec` of the model's route key type, which receives the selected rows' keys whenever the action runs from a row. A field of any other type fails to compile.

The run keeps only the keys of records within the resource's `query` scope, and a list longer than the table's `max_selectable_records` is a `422`. A page's header has no selection, so there the field is empty. In a row, an action that reads the selection stays disabled, with the reason "Select records first.", until the user selects some.

Selecting a record authorizes nothing on it, so `handle` must check the policy on each record it writes. For such an action, [`selectable()`](columns.md#rows-and-selection) gives checkboxes to a table whose records no bulk action can select. The Forge's editors move a series to another section by selecting its posts and copying the category from one of them:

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

In a test, `halogen::testing` passes the selection in the input's field: `call_action::<PostResource, CopyCategoryToSelected>(&post.id, CopyCategoryInput { posts: vec![2, 3] })` (see [Testing](testing.md#actions)).

## Resource actions

A resource action runs on no record. It acts for the resource as a whole, such as pulling a partner's feed into the posts, and implements `ResourceAction<R>`. Its `authorize` and `handle` take the user alone, and its `definition` is an `ActionDefinition<(), I>`, so its `visible` and `disabled` closures receive `&()`.

A resource places it with `add_resource_action::<A>()` in the header of any of its pages, list, create, edit and View alike, or in its table's toolbar, where it runs straight away rather than waiting for a selection. It runs at `{resource}/actions/{name}`, under its own `authorize`. A user it denies doesn't see it, unless it shows the denial as [When the policy denies](#when-the-policy-denies) describes, and a request that runs it anyway gets a `403`. The relationship selects of its modal offer the records that the resource's form offers, as a record action's do.

A resource action locks no record, so its `handle` opens a transaction of its own when its writes need one. The run dispatches no write event itself; the models it writes dispatch theirs. The Forge's editors pull the syndication partners' feed into the posts from the list's header, beside the import of the spreadsheet that some partners send instead, and export what the list selects from the toolbar:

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

In the header or in the toolbar alike, the export downloads the records that the list's search, filters, tab and sort select. `halogen::testing` runs a resource action with `call_resource_action::<PostResource, SyncPartnerFeed>(())`, and `assert_header_action_visible` finds it in the header of any of the resource's pages (see [Testing](testing.md#actions)).

## Page actions

A page action runs on no record, from the header of one of the panel's pages: a [schema page](panel.md#schema-pages), which Halogen draws from its form, or a [custom page](plugins.md#custom-pages), whose content a component of an asset module renders. It implements `PageAction<P>` for its page `P`, of either kind. Its `authorize` and `handle` take the user alone, and its `definition` is an `ActionDefinition<(), I>`, so its `visible` and `disabled` closures receive `&()`. The page lists it in `fn header_actions(actions: PageActions<Self>) -> PageActions<Self>`, as `actions.add::<PurgeCache>()`, where an action of another page doesn't compile.

A page action's modal collects input as a record action's does, such as the repeater of colleagues that The Forge's "Invite staff" opens in a slide-over. It can't hold a relationship select, which needs a resource's form, and the page panics while it lists an action whose modal has one.

The page receives its header's actions as the user may see them. An action that `visible` hides is left out, and so is one that `authorize` denies, unless it [shows the denial](#when-the-policy-denies); one that `disabled` disables shows disabled. An action runs at `POST {panel}/{slug}/actions/{name}`, under the page's own authorization first, then under the action's `authorize`, `visible` and `disabled`. A name that the page doesn't list is a `404`, and an action that is denied, hidden or disabled is a `403`, since the page never sends such a request. Its modal, its Precognition requests, its [rate limit](#rate-limits) and its result work as for any other action.

Once the editor confirms, The Forge's Settings page purges the website's cache after a correction:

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

A schema page's authorization is the policy method of its `#[halogen::page(policy = ..)]`. Settings' actions therefore run only for users who may open Settings, and among them only for those whom each action's `authorize` allows.

### On a custom page

A custom page's header belongs to the panel, not to the page's component. `CustomPage::header_actions` lists the page's actions, none by default, with the same `PageActions<Self>` and the same `PageAction<P>` types as a schema page, so an action moves from one kind of page to the other by changing the page type it names. The page's props carry the actions as `headerActions`, as the user may see them. The panel's renderer draws them in its layout's header, beside the page's title, with its own action components, whatever renders the content: a component written for the renderer and a [custom element](plugins.md#custom-elements) get the same header, and an element adds nothing to it.

The page's `authorize` stands where a schema page's policy does: for a user it refuses, a run is a `403` with the denial's message, before the action's own `authorize` is asked. The boot checks a custom page's actions as it checks a schema page's: their labels, and their [key bindings](#key-bindings) against one another and against the panel's own.

`laravel make:halogen-action ShareCalendar --page Calendar --input` writes a page action of the custom page `CalendarPage`, whose `authorize` calls `CalendarPage::authorize(user)`, with its test, which runs it through `call_page_action::<CalendarPage, ShareCalendar>(..)` (see [Testing](testing.md#custom-pages)). For a schema page, the generated `authorize` checks the page's policy method instead.

## User menu actions

A user menu action runs on no record, for the logged-in user, from the [user menu](panel.md#the-user-menu), at `{panel}/user-menu/actions/{name}`. It implements `UserMenuAction<User>` for the panel's user type, much as a page action implements `PageAction<P>`, and the panel adds it with `user_menu_items([MenuItem::action::<ClearMyDrafts>()])`. It doesn't show for a user whom `authorize` denies.

An action with neither a modal nor a confirmation runs as soon as the user picks it; any other shows its modal first. The menu belongs to no resource, so that modal holds no relationship select. The Forge's writers clear their drafts once they confirm:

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

A `UrlAction` opens a page rather than running on the server, so it needs no type, handler or endpoint of its own. Its name is its label in kebab case.

- `url(|post| ..)` gives each record's URL, or `None`, which hides the action on that record. `visible` hides it on other records too.
- `open_url_in_new_tab()` opens the page in another tab and leaves the panel's tab where it is.
- Only a relative URL, or one of the `http`, `https`, `mailto` or `tel` scheme, opens. Any other hides the action, since a `javascript:` URL could run script in the panel.
- It takes the [trigger](#triggers) options, and `add_url` lists it in a row or in the header of the edit or View page, alone or in a group.

Since it writes nothing, a URL action has no `authorize`: every user who sees its place sees the action. Link only to what those users may see, and let the page it opens refuse everyone else.

A syndicated post links to the place where it first ran:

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

A URL action can also open another resource's create page with its form filled in, through that resource's `create_url_with` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). The View page of a Forge post has "Add comment", which opens the comment form on the post, for a reader's comment that arrived by email: `UrlAction::new("Add comment").url(|post: &Post| CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id)).ok())`.

## Form actions

A form action runs inside a form, on the state that the browser holds before the user saves. It implements `FormAction<M>` for the form's model, or for a schema page's data. Its `handle` changes the form through a `FormState<M>`, as a [live field's](fields.md#live-fields) `after_state_updated` does: the page shows the values it sets as if the user had typed them, and saving validates and writes them with the rest of the form. The action writes nothing itself.

A form action shows in one of these places of its form:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside the field's hint, at the end of its label's row. |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, inside the input's box, before or after the value. |
| `Actions::new().add::<A>()` | In its own row among the form's components, for an action that no single field owns. |

An action on a field shows while its field shows. A `halogen::form::Actions` row spans the grid's columns unless `column_span` says otherwise, and a layout that hides its fields hides the row with them. Under the address, The Forge's venue form has "Locate on map" in a row: it asks OpenStreetMap for the address's coordinates through `laravel::http::client` and pins them on the map field below. Beside the contact address, the Settings page has "Send a test email", which sends to the address as the form holds it, before the editor saves it.

`definition` builds an `ActionDefinition<(), ()>`, whose `visible` and `disabled` closures receive `&()`. A form action has no modal of its own, only a confirmation, which `requires_confirmation`, `modal_heading` and `modal_description` shape as they do for a record action: by default, its heading and its button name the action, and its description asks whether to go on. A definition with fields, a `fill`, footer actions or key bindings panics while the form is built. `type User` is the panel's user type, which the panel checks at boot. `authorize` receives the edit page's record, or `None` on a create page and on a schema page.

Beside the API token's field, The Forge's admins rotate a departing writer's token once they confirm, and copy a colleague's token to hand it over:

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

`handle` returns an `ActionResult`. Its toast shows on the page, its `redirect` leaves the page as a link would, and `ActionResult::none()` shows nothing, since the changed fields speak for themselves. A client error from `handle` shows its message as a danger toast, as `laravel::abort_with(422, "Enter the address and the city first.")` does when "Locate on map" has no address to look up. A validation error shows its first message in the same way, such as the test email's check of the address with `laravel::validation::Rules`. Either way, the form keeps what the user entered.

### Where a form runs its actions

A resource's create and edit pages run their form's actions at `{panel}/{resource}/form-actions/{name}`, and a schema page with a `submit` runs its form's at `{panel}/{page}/form-actions/{name}`. A form action can't sit in any other form:

- one in an action's modal, a relation manager's form, the dashboard's filters, or a schema page without `submit`, whose form is read-only, fails the boot;
- one in a repeater's or a builder's item panics while the form is built;
- a form that holds two form actions of one name fails the boot.

The page learns what each action is for the user from its `formActions` prop. An action that `authorize` denies is hidden there, unless `authorization_tooltip()` or `authorization_notification()` shows it with the denial's message (see [When the policy denies](#when-the-policy-denies)).

A run sends the form's state, and is authorized as the page's save is: by the policy's `create`, by its `update` of the record within the resource's query scope, or by the schema page's policy. It is then checked against how the page shows the action: an action that the page doesn't show is a `404`, and one that is hidden, disabled or denied is a `403`. `handle` reads only the fields that the page shows the user, and its values reach only the fields that the user may change.

One action runs at a time, and never during a save; its trigger shows a spinner while it runs. A field that the user edits while the action runs keeps what they typed, as it does when a live field answers.

### Client actions

A `ClientAction<M>` runs wholly in the browser, without a request: a typed change to the form's state, never script. It needs no `authorize`, since nothing it does reaches the server until the user saves, and the save validates its values like any others.

| Action | Does |
|---|---|
| `ClientAction::set(label, column, from, using)` | Sets a text field from another, as `derive_from` does, with `Derive::Slug`, `Derive::Copy` or `Derive::Lowercase`, as if the user typed it. It shows disabled where the user can't change the field, and doesn't show on the View page. |
| `ClientAction::copy(label, column)` | Copies the field's value to the clipboard and confirms it with a toast. |

A field shows a client action with `hint_client_action`, a `TextInput` with `prefix_client_action` and `suffix_client_action` as well, and a row of actions with `Actions::add_client`. The action's name is its label in kebab case, and its trigger takes `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()`. A Forge category's slug follows its name until the editor edits the slug, and after a rename "Generate from name" derives it again: `TextInput::new(Category::slug).derive_from(Category::name, Derive::Slug).hint_client_action(ClientAction::set("Generate from name", Category::slug, Category::name, Derive::Slug))`.

## Rate limits

`rate_limit(5)` lets each user run an action five times a minute, as the framework's rate limiter counts in the default cache store. `rate_limit_with(Limit::per_day(3))` takes any `laravel::rate_limit::Limit`, whose attempts come back one at a time over its period. A run beyond the limit doesn't run: it is a `429`, with a toast that says when to try again.

`rate_limited_notification(|wait| ..)` words that toast from the `laravel::time::ExactDuration` until the next attempt. It must follow `rate_limit` or `rate_limit_with`: a definition that sets it without a limit panics while it is built, and so does `rate_limit(0)`.

How the runs are counted depends on the kind of action:

- A record action and a form action count each user's runs per record: Change author's `rate_limit(5)` lets an editor hand over five different posts a minute, or one post five times. A toast's [run](#notification-actions) counts with the runs from the record's own trigger.
- A bulk action counts each user's runs of it, whatever the selected records.
- A resource action, a page action and a user menu action count each user's runs of the action.
- A download counts the run of its link, since the link is what runs the action, and a Precognition request counts nothing.

From the form action beside the Settings page's contact address, The Forge's editors can send five test emails an hour, so that no mail provider takes the magazine for a spammer:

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

Halogen's own actions are types, as yours are. `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` adjusts one, and `halogen::testing` runs them as it runs yours (see [Testing](testing.md#actions)). No action of yours may take a built-in action's name.

| Action | Where | Does |
|---|---|---|
| `EditAction` | Rows, the View page's header, relation managers | Opens the record's edit page for a user whom the policy's `update` allows, or a relation manager's edit modal. |
| `ViewAction` | Rows, the edit page's header | Opens the record's View page for a user whom the policy's `view` allows, or, with `in_modal()`, shows the record in a modal over the list. Only `ViewAction` opens in a modal, so any other action that sets `in_modal()` panics while it is listed. |
| `DeleteAction` | Rows, the edit page's header, relation managers | Deletes the record, once the policy's `delete` allows it and the user confirms in a modal naming the record, then goes to the list. From a row, it returns to the list with its search, filters and page. |
| `ReplicateAction` | Rows, the edit and View pages' headers | Copies the record through the resource's form, once the policy's `create` allows it and the user confirms (see [Copying a record](#copying-a-record)). |
| `DeleteBulkAction` | The toolbar | Deletes each selected record that the policy's `delete` allows, once the user confirms how many will go, and clears the selection. |
| `SaveSectionAction` | A form section's `footer_actions`, on the edit page | Saves the section's fields alone, through the page's own save, and leaves the changes to other fields unsaved in the form (see [Layouts](fields.md#layouts)). |
| The export, `add_export()` | The list's header or the toolbar | Downloads the records that the list's search, filters, tab and sort select, as the resource's `fn export` configures it. |
| The import, `add_import()` | The list's header or the toolbar | Opens the dialog that the resource's `fn import` configures, which writes records from a CSV file. |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal that holds the manager's form. |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager | Links existing records to the owner, and unlinks them, while the records themselves stay. |
| `AssociateAction`, `DissociateAction` | A relation manager with a `foreign_key` | Sets the foreign key of existing records to the owner, and clears it again. |

The first six are in `halogen::action`, and the relation managers' actions are in `halogen::relation_manager` (see [Relation managers](resources.md#relation-managers)). The export and the import run at the list's own endpoints, under the checks that [Exports and imports](resources.md#exports-and-imports) describes.

### Copying a record

`ReplicateAction` starts the copy from the record's values for the form's fields, as the edit page shows them. It copies neither a password field, whose input starts blank, nor a has-many repeater's records, which stay with the original. Two methods of its definition shape the copy:

| Method | Does |
|---|---|
| `excluded_attributes((Meetup::slides,))` | Leaves those columns out of the copy, for the form's defaults to fill. |
| `mutate_record_data_using(\|data, record\| ..)` | Changes the values through a `FormData` of the model, as in `data.set(Meetup::starts_at, ..)`, with the original record to read from. |

The copy is then created as the create page creates a record: under the policy's `create`, the form's validation, the resource's hooks and a transaction of its own, and it dispatches `RecordCreated` rather than `ActionRan`. An invalid copy, such as one that repeats a unique slug, is a `422` that writes nothing, so a resource with a unique column changes that column in `mutate_record_data_using`. A successful run shows the create's toast and opens the copy's edit page, or whichever of its pages the user may open. Only `ReplicateAction` makes copies, so any other action whose definition sets either method panics while it is listed.

The Forge's organisers plan next month's meetup by duplicating this month's:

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
