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

Actions are the operations a user runs from the panel beyond creating, editing and deleting a record: publishing a post, approving a comment, pulling a partner's feed into the posts. In Halogen each action is a Rust type. `#[derive(halogen::Action)]` names it on the wire after the type, in kebab case, so `PublishSelected` is `publish-selected`. A trait for the action's kind then binds it to the resource or page that owns it.

Because an action is a type, everything that refers to it is typed too. A resource lists it as `actions.add::<Publish>()`, and a test runs it as `call_action::<PostResource, Publish>(..)`. Listing or calling an action that belongs to another resource or page is a compile error, not a failure at run time.

| Kind | Declared as | Runs on | Shows in |
|---|---|---|---|
| [Record action](#record-actions) | `halogen::Action<R>` | One record | A table's rows, the edit and View pages' headers |
| [Bulk action](#bulk-actions) | `halogen::BulkAction<R>`, `halogen::BulkCollectionAction<R>` | The selected records, one at a time or all together | The table's toolbar and its selection bar |
| [Resource action](#resource-actions) | `halogen::action::ResourceAction<R>` | No record | The header of any of the resource's pages, the table's toolbar |
| [Page action](#page-actions) | `halogen::action::PageAction<P>` | No record | The header of a schema page or a custom page |
| [User menu action](#user-menu-actions) | `halogen::action::UserMenuAction<U>` | The logged-in user | The user menu |
| [Form action](#form-actions) | `halogen::action::FormAction<M>` | A form's unsaved state | Beside a field, or in a row of the form |
| [URL action](#url-actions) | a `halogen::action::UrlAction<M>` value | Nothing: it opens a page | A table's rows, the edit and View pages' headers |
| [Client action](#client-actions) | a `halogen::action::ClientAction<M>` value | A form's state, in the browser | Beside a field, or in a row of the form |

Every kind that runs on the server has two required parts: an `authorize` method, so no such action exists without its authorization, and a `definition` that builds on an `ActionDefinition` to set how the action shows and what its modal asks. URL and client actions write nothing on the server, so they have neither.

`laravel make:halogen-action Publish --resource PostResource` writes a record action and its test, `--bulk` a bulk action, and `--page Settings` a page action of a schema or custom page (see [Generators](installation.md#actions)).

## Record actions

A record action runs on one record. The Forge's editors publish a post straight away, or at the time its modal sets:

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

`Action<R>` has one associated type and three functions:

- `type Input` is the data the action's [modal](#modals-and-input) collects: a struct that derives `halogen::Input`, or `()` when the action asks for nothing.
- `definition` receives a definition and returns it with changes, the way a resource's `form` builds on its form. The record in its closures is typed, so `visible(|post| !post.published)` reads a `Post`.
- `authorize` decides whether the user may run the action on a record, usually by calling a policy method. On a record it denies, the action isn't offered, unless the action [shows the denial](#when-the-policy-denies).
- `handle` does the work and returns the [result](#results-and-notifications) the user sees. It writes through the model, as `post.update().published(true).await`, so the model's hooks and events run.

A run goes through these steps in order:

1. It looks the record up within the resource's `query` scope. A key outside that scope is a `404`.
2. It checks that the record offers the action to this user. If `authorize` denies it, or the definition's `visible` hides it or `disabled` disables it, the run is a `403` with the denial's message: the page never sends that request, so only a crafted one gets there.
3. It validates the modal's input. An invalid value is a `422` on its field.
4. It calls `handle`.

When the panel wraps its writes in transactions (see [Requests and writes](panel.md#requests-and-writes)), the run reads the record again inside one, locks it until the transaction ends, and authorizes it again. The action therefore runs on the record as any earlier run left it, after a change of author for example, and only for a user who may still run it there. An error from `handle` rolls the transaction back. A client error, such as `laravel::abort_with(409, "..")`, shows its message to the user as a danger toast. A successful run dispatches `halogen::events::ActionRan` with what it changed in the form's columns (see [Transactions and write events](resources.md#transactions-and-write-events)).

## Listing a resource's actions

A resource lists its actions by the place that shows them, one function per place. Each list shows its actions in the order they are added:

| Function | Place | Default |
|---|---|---|
| `record_actions(actions: Actions<Self>)` | Each row of the list | Edit and Delete, in the row's menu |
| `toolbar_actions(actions: BulkActions<Self>)` | The table's toolbar and its selection bar | A bulk delete |
| `index_header_actions(actions: Actions<Self>)` | The list's header, beside New | The import and export the resource configures, unless the toolbar shows them |
| `create_header_actions(actions: Actions<Self>)` | The create page's header | Nothing |
| `edit_header_actions(actions: Actions<Self>)` | The edit page's header | View and Delete |
| `view_header_actions(actions: Actions<Self>)` | The View page's header | Edit |

Each function receives an empty list and returns it with what it adds:

| Method | Adds |
|---|---|
| `add::<A>()` | A record action to an `Actions` list, or a bulk action to a `BulkActions` list |
| `add_with::<A>(\|definition\| ..)` | An action whose definition the closure adjusts, such as a [built-in action](#built-in-actions) |
| `add_collection::<A>()` | A bulk [collection action](#collection-actions) |
| `add_resource_action::<A>()` | A [resource action](#resource-actions) |
| `add_url(action)` | A [URL action](#url-actions) |
| `add_export()`, `add_import()` | The list's [export and import](resources.md#exports-and-imports) |
| `group(group)` | An `ActionGroup` or `BulkActionGroup`, which shows several actions as one menu (see [Groups](#groups)) |

A list the resource declares replaces the default entirely: the edit page keeps its Delete only if `edit_header_actions` adds `DeleteAction`. On the edit and View pages, each record action shows as it would on the page's record in a row, with the resource actions beside them.

The compiler accepts an action in a list only when it belongs to that list's resource. When the panel boots, it checks each place as well, and fails with a report that names the place and the action when:

- a record action is listed where there is no record, such as the list's or the create page's header, or a resource action is listed in a row;
- the export or the import is listed anywhere but the list's header or the toolbar, or without the `fn export` or `fn import` that configures it, or a resource configures one that no place shows;
- one place holds two actions of the same name, or an action takes a built-in action's name;
- a modal can never be submitted, because its fields' conditions read each other in a cycle (see [Modals and input](#modals-and-input));
- the [key bindings](#key-bindings) of one page clash, or one of them is a binding the browser can't match.

The Forge's moderators approve a comment after reading it in full in the modal, since the row cuts it short, or approve a whole selection at once. The row shows Approve inline as a row of joined buttons, and keeps Edit and Delete in its menu:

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

In The Forge itself, the comments queue joins Mark as spam to Approve in the same row of buttons, and a moderator approves the focused comment by pressing `A`.

### Groups

An `ActionGroup` gathers record actions into one dropdown menu, and a `BulkActionGroup` does the same for bulk actions. A group of record actions opens from an icon button named "Open actions", and a group of bulk actions from a "Bulk actions" button. Both groups take the [trigger](#triggers) options that shape that button, such as `label`, `icon`, `color` and `button()`. An `ActionGroup` takes these options as well:

| Option | Does |
|---|---|
| `group(ActionGroup::new().label("Editorial").add::<Feature>())` | Adds a section to the menu, set apart by a divider and headed by its label when it has one. Sections nest. The built-in Delete is always set apart from the actions before it. |
| `button_group()` | Shows the actions as one row of joined buttons instead of a menu. An icon button gets a button's outline, and each section becomes a menu at the end of the row. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens relative to its trigger, such as above a trigger at the foot of the page. By default it opens below the trigger, aligned to its end. |
| `dropdown_width(Width::Small)` | The menu's width, from the panel's widths. By default it fits its longest label. |
| `max_height(240)` | The menu's height in pixels before it scrolls. By default it takes the room the page leaves it. |

`DropdownPlacement` is in `halogen::schema`. A group or section in which the record offers no action isn't shown at all. An `ActionGroup` holds record and URL actions, through `add`, `add_with` and `add_url`; resource actions, the export and the import go in the list itself.

The Forge's post rows show Publish inline. The menu keeps the editorial calls, Feature, Change author and Copy category to selected, in a section of their own, apart from Open original, Edit and Delete:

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

Every table lays out its row actions by the same rules, so all the lists of a panel look alike and each trigger sits where the user found it on the row above:

- **The row itself opens the record.** A click on the row goes where the table's [`record_url`](columns.md#rows-and-selection) points, so the built-in Edit and View go in the row's menu. In a table where rows open nothing, such as one `without_record_url` or a relation manager's, they may show inline.
- **One action shows inline:** the first in the list that isn't a danger action such as a delete, or a `button_group()` group, such as the comments queue's Approve and Mark as spam.
- **Every other action goes in the menu at the end of the row,** behind the "Open actions" icon button. When the list is a single group, the menu keeps that group's label and sections. A delete, or any other danger action, never shows as a link on the row, so a stray click can't start one.
- **The slots line up.** When an action hides on one row but shows on another row of the page, the row that hides it keeps the empty slot, so the triggers stay aligned down the table.

The keyboard moves between rows, and an action's [key binding](#key-bindings) runs it on the row that has the focus (see [Rows and selection](columns.md#rows-and-selection)).

## How an action shows

### Triggers

An action shows as its trigger: a link in a table's row, in the [slot](#in-a-tables-rows) the row gives it, or a button in a page's header. The definition shapes the trigger:

| Option | Does |
|---|---|
| `label("..")`, `icon(Icon::Send)` | The trigger's text and icon. By default the label is the type's name as a sentence: "Publish selected" for `PublishSelected`. |
| `button()`, `link()`, `icon_button()`, `badge()` | Shows the trigger as a button, a link, its icon alone, or a badge, which reads as a status the user can act on. An icon button still carries its label as its accessible name, and shows it as a tooltip. |
| `color(Color::Success)` | The trigger's color, from the panel's color tokens in both themes. A button is filled with it, a link or icon button uses it for its text, and a badge is tinted with it. A button without a color is outlined. In a group's menu, `Color::Danger` marks the item as destructive and any other color tints its text. |
| `outlined()` | Outlines a button in its color instead of filling it, for an action less pressing than a filled one beside it. |
| `size(ActionSize::Large)` | The trigger's size: `ExtraSmall`, `Small` (the default, which a table row's controls share), `Medium` or `Large`. |
| `icon_position(IconPosition::After)` | Puts the icon after the label. |
| `labeled_from(Breakpoint::Md)` | Shows the label from the breakpoint up and the icon alone below it, with the label as its name, which suits a phone's width. |
| `count_badge(Badge::new(12))` | A count on the trigger's corner, in the subtle tint of the badge's `color` and with its `tooltip`. It is the [navigation's `Badge`](panel.md#navigation). |
| `tooltip("..")` | Text that shows while the pointer rests on the trigger or the focus is on it. On a disabled trigger, it explains why. |
| `visible(\|record\| ..)` | Hides the action on the records for which the closure returns false. |
| `disabled(\|record\| ..)` | Shows the action disabled on the records for which the closure returns true. |
| `requires_confirmation()` | Asks the user to confirm before an action without fields runs. |
| `key_bindings([KeyBinding::new(Key::A)])` | Runs the action from the keyboard (see [Key bindings](#key-bindings)). |

`ActionSize`, `IconPosition` and `Breakpoint` are in `halogen::schema`.

A disabled trigger with a `tooltip` stays in the tab order and runs nothing. The tooltip, its reason, opens in a small popover on hover, on a tap, or on Enter or Space, and assistive technology reads it with the trigger as its description. A request that runs an action anyway on a record that hides or disables it gets a `403`.

Marking a comment as spam takes one click on an icon, whose tooltip tells the moderator what it does before they click:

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

A record action can word, draw and color its trigger from the record, so one action can read as two opposite ones:

| Method | Gives, for each record |
|---|---|
| `label_with(\|record\| ..)` | The label, in place of `label`. The modal's heading follows it unless the modal sets its own. |
| `icon_with(\|record\| ..)` | The icon, in place of `icon`. |
| `color_with(\|record\| ..)` | The color, in place of `color`. |
| `badge_with(\|record\| ..)` | The count badge, in place of `count_badge`, or `None` for no badge. |

The page receives these values in each record's state, next to the schema. In the schema, `label` stays the action's fixed name, which is what a test's `assert_action_has_label` reads. Bulk, resource, page, user menu and form actions have no single record to read from, so the panel fails to boot when one of them sets these.

The Forge's editors pin a published post to the top of the home page, and take it down again, with a single action:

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

By default, an action is hidden on every record whose `authorize` denies the user. Two options show it instead, together with the reason the user can't run it, and a third supplies that reason:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action disabled, with the denial's message as its reason, as any [disabled trigger](#triggers) gives it. |
| `authorization_notification()` | The action as usual. Clicking it or pressing its key binding shows the denial's message as a danger toast and runs nothing. |
| `authorization_message("..")` | The message for a denial that carries none of its own, such as a policy's `false`, or one that carries a status such as `404` instead of words. |

A denial that has no message, and no `authorization_message` to fall back on, still hides the action: the user never meets a trigger that does nothing and says nothing. A request that runs a denied action anyway gets a `403`. Resource actions and [form actions](#form-actions) take the same three options. Feature, above, uses them: a writer sees it on their published posts, and its toast tells them that an editor features posts.

### Key bindings

`key_bindings` lets the keyboard run an action wherever its trigger shows: in a page's header, or on the table row that has the focus. The key does what a click on the trigger does, so an action with a modal opens it.

A binding is a key alone, `KeyBinding::new(Key::A)`, or a key with the platform's primary modifier, `KeyBinding::primary(Key::P)`: ⌘ on Apple devices and Ctrl elsewhere. `.alt()` and `.shift()` add those modifiers, as Publish's `KeyBinding::new(Key::P).alt().shift()` does. An action can take several bindings, and any of them runs it. `Key` and `KeyBinding` are in `halogen`. A `Key` is a letter, a digit, Enter, Backspace, Delete, `,`, `.` or `/`.

The schema and the boot's reports write a binding in one form: the modifiers in the order `mod`, `alt`, `shift`, then the key, joined by `+`, as in `mod+shift+p` or `alt+shift+p`. An action's bindings are separated by spaces, as in `p mod+shift+p`. Shift with `/` is written `?`, the character it types. `KeyBinding` implements `Display`, which writes this form, and `FromStr`, which reads it.

The browser matches each kind of key differently:

- A letter or a digit matches by the physical key. Publish's `alt+shift+p` therefore works on a Mac, where ⌥ turns P into another character, and on keyboards for other alphabets.
- `?` matches however the keyboard layout types it.
- `,`, `.` and `/` match only by the character they type, and Alt and Shift change that character: ⌥, types `≤` on a Mac, and Shift with `,` types `<` on a US layout. The panel's boot refuses these keys with Alt, and `,` or `.` with Shift, with a message that links the browser library's issue, [vercel-labs/ui#1974](https://github.com/vercel-labs/ui/issues/1974). The refusal lifts once a release of the library matches them.

A character key without ⌘, Ctrl or Alt, with or without Shift, is a single-key shortcut. It doesn't run while the focus is in a field. Each user can turn single-key shortcuts off in the shortcut sheet, for speech input or against stray presses, and the browser remembers that choice across logins. An action bound to both a single key and a combination keeps the combination when single keys are off. A binding with ⌘, Ctrl or Alt runs inside a field too.

The panel has two shortcuts of its own:

- `?` opens the sheet of keyboard shortcuts. It lists the panel's shortcuts, the page's, the shortcuts of the row that had the focus when it opened, marked as such, and the keys that move between a table's rows.
- ⌘K or Ctrl+K opens the command palette. It offers the records the user opened most recently, Create on a list the user may create in, the page's header actions that have key bindings, and the sidebar's pages.

When the panel boots, it checks every page's bindings, and fails with a report naming the actions when:

- two actions of one page share a binding. The list page holds both its rows' actions and its header's; the create, edit and View pages, each schema page and each custom page hold their header's;
- an action takes one of the panel's shortcuts: `mod+k` for the command palette, `?` for the shortcut sheet, and on the create and edit pages, `mod+s`, which saves the form;
- Enter is bound without ⌘, Ctrl or Alt, since Enter alone also presses the focused button;
- `,`, `.` or `/` is bound with Alt, or `,` or `.` with Shift, which the browser can't yet match on every keyboard;
- a bulk action has a binding, since it runs on a selection rather than a record. A form action can't take one either; its definition rejects bindings as the form is built.

## Modals and input

An action whose `Input` is `()` runs as soon as its trigger is clicked, or after a confirmation when the definition calls `requires_confirmation()`. An action that collects input names a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each field of the struct a typed key, such as `PublishInput::published_at`, and the modal's [fields](fields.md) take those keys in `schema((..))`, just as a resource's form fields take a model's columns.

The server validates the input with the fields' rules, as it validates a create form, decodes it into the struct and passes it to `handle`. A value that doesn't decode is reported as its field's error. When a run fails, the modal stays open with the fields' errors or the error's toast, so the user can correct the input and try again.

A modal's fields behave as a form's do, conditions included, with these limits, each of which fails the boot:

- No field can be `unique`, since an input has no table to check against.
- A relationship select offers the records that the resource's form offers in the select of the same column and title, so both share one scope and policy. The resource's form must therefore have such a select. Page and user menu actions have no resource, so their modals hold no relationship select.
- Only a resource's create and edit forms send their state to the server, so a modal holds no [live field](fields.md#live-fields) with `after_state_updated`, and no [form action](#form-actions).
- File uploads belong to a field of a resource's form, so a modal holds no file field either.

Every action's endpoint answers [Precognition](https://laravel.com/docs/precognition) requests. The server authorizes such a request as it would the run, validates the whole input or only the fields the request names, and stops before `handle`, answering `204` when the input is valid. The modal sends one before moving to a wizard's next [step](#steps), and before opening a [footer action](#footer-actions). A Precognition request runs nothing, so it doesn't count against the action's [rate limit](#rate-limits); Precognition requests have their own throttle of 60 a minute per user.

When the panel enables [`unsaved_changes_alerts()`](panel.md#requests-and-writes), closing a modal whose fields the user changed, by Cancel, Escape, the close button or a click outside, first asks whether to discard the changes. Leaving the page asks too, as it does from a form.

### Shaping the modal

A modal tells the user what the action does and what it runs on before they commit. The definition shapes it:

| Method | Sets | Default |
|---|---|---|
| `modal_heading` | The heading | The action's label, followed by the record's title for a record action, as in Publish “Hello”, or by the selection for a bulk action, as in Approve (3 comments) |
| `modal_description` | The text under the heading, such as what the action changes | In a confirmation, which has no fields, content or footer actions, "Are you sure you would like to do this?", the message the alert dialog points assistive technology at. Any other modal has none, so it says nothing its heading and button don't. |
| `modal_submit_action_label` | The label of the button that runs the action | The action's label, so the button says what it does |
| `modal_icon` | The icon beside the heading | A warning sign in a confirmation |
| `modal_icon_color` | The icon's color, such as `Color::Success` for an approval | Gray |
| `modal_width` | The modal's maximum width, as a `halogen::Width` | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields |
| `modal_alignment` | The alignment of the icon, heading, description and buttons, as a `halogen::schema::Alignment` | Centered in a modal of `Width::Small`; otherwise the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Keeps the heading, or the buttons, in view while the body scrolls | The whole dialog scrolls |
| `without_closing_by_clicking_away()` | Keeps the modal open on a click outside it, for a form that would be costly to fill in again | A click outside closes it. Escape, the close button and Cancel always do. |
| `slide_over()` | Opens the modal as a panel that slides in from the side of the page, with room for a long form and its heading and buttons always in view | A dialog |
| `slide_over_position` | The side a slide-over enters from, `SlideOverPosition::Start` or `End`, which follow the page's writing direction | The end |

`modal_width` takes the sizes the panel's [content width](panel.md#layout) takes, from `Width::Small` to `Width::SevenExtraLarge`, or `Width::Full`. On a window narrower than the panel's `sm` breakpoint, a modal that isn't a slide-over opens as a drawer from the bottom of the screen, as wide as the window.

A meetup's organisers add guest speakers to its lineup in a slide-over. A stray click beside it doesn't close it, since a list of speakers is costly to type again:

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

The button that runs the action is filled with the action's color, solid red for a `Color::Danger` action. Where the focus starts depends on the modal:

- A confirmation focuses its button, so Enter runs what the user asked for, except for a danger action, whose confirmation focuses the heading so that Enter never deletes something the user hasn't read about yet.
- A modal with fields focuses its heading, so the user reads what the modal is for before the first field, unless a field sets `autofocus()`.
- A modal with nothing to fill in, such as Approve's, which shows the comment, behaves as a confirmation. A moderator approves the focused comment with `A`, then Enter.

The built-in deletes word their own modals: "Delete “Hello”?", what will be deleted, and a "Delete post" or "Delete 3 posts" button.

### Opening on the record

A record action's modal can show the record it opens for. As the modal opens, the page loads what the modal shows of the record with a partial reload of its `actionModal` prop. The server authorizes that request as it would the run: a user who may not run the action on the record gets the run's `403`, which shows as a danger toast instead of the modal. The page loads it again each time the modal opens, since the record may have changed in between.

| Method | Shows |
|---|---|
| `fill(\|record, user: &User\| Input { .. })` | The input the fields start from, in place of their defaults. A relationship select shows the label of the record it starts on, and a field the user may not see receives nothing. |
| `modal_heading_with(\|record\| ..)` | The heading, worded for the record, in place of `modal_heading`. |
| `modal_description_with(\|record\| ..)` | The text under the heading, worded for the record, in place of `modal_description`. |
| `content(Infolist::new().components((..)))` | The record's entries above the fields, read-only, as the View page shows its infolist (see [Entries](entries.md)). The modal shows them as it opens, so the infolist can't have a lazy section; one panics as the definition is built. |

`fill`'s user is the resource's user type, which the panel checks when it boots. Bulk, resource, page and user menu actions have no single record to show, so the panel fails to boot when one of them sets these.

Handing a post to another writer opens on the post's current author, among the staff that the post form's author select offers:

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

`steps([..])` lays a long modal out as a wizard of `halogen::form::Step`s, which the user goes through one step at a time. It takes the place of `schema((..))`: a modal has either, and a definition that sets both panics as it is built. "Next" sends the step's fields to the action's endpoint as a Precognition request and moves on once they are valid; the last step runs the action. The modal keeps its current step to itself, out of the page's URL, and starts at the first step each time it opens. Every kind of action that has a modal can use steps.

The Forge's organisers plan a meetup from the View page of the venue that hosts it: first what the evening is, then when it runs, which must end after it starts. The meetup takes the venue's capacity, and its edit page opens for the rest:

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

The venue resource lists it with `view_header_actions`, as `actions.add::<ScheduleMeetup>().add::<EditAction>()`.

### Footer actions

`extra_footer_action::<A>()` offers another record action beside the modal's submit button, which the user runs instead of this one. Clicking it first validates this modal's input with a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` takes from that input.

- When `A` runs, both modals close.
- When `A`'s modal closes without running, this modal is as the user left it, with the focus back on `A`'s button.
- `A` runs at its parent's endpoint, as `publish.schedule-post`, under its own `authorize`.
- `A` may offer footer actions of its own, but a modal that offers the same action twice panics as it is built.

Publish's modal offers "Schedule instead", which plans the post into the editorial calendar at the time held in Publish's modal, without publishing it yet:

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

Publish's definition then calls `.extra_footer_action::<SchedulePost>()`. A footer action whose `FooterAction` input type isn't its parent's input, or whose resource isn't its parent's resource, fails to compile.

### Linking to an action

A list page whose URL names one of its record actions and a record, as `/admin/posts?action=publish&record=12` does, opens that action's modal on the record once the page has authorized it, as described in [Opening on the record](#opening-on-the-record). A user who may not run the action on the record sees the refusal as a toast and no modal. An action without a modal never runs from a URL, so a link can't run anything by itself. A record's edit and View pages open their header actions the same way. The page then removes both parameters from its URL, so the modal opens only once.

The resource's `action_url::<A>(&key)` builds that URL, typed by the action and the record's key, for use in a notification's link. A post's reviewer finds "Review now" in their notification, which opens Publish on the post:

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

`handle` returns an `ActionResult`, which decides what the user sees once the action has run:

| Result | Shows |
|---|---|
| `ActionResult::success("Published.")` | A success toast, from a title or a whole `Notification`. |
| `ActionResult::danger("Nothing to send.")` | A danger toast, for a run that did nothing the user asked for, such as a refused delivery. |
| `ActionResult::notify(notification)` | The notification with its own status, such as a warning about what the run found. |
| `ActionResult::none()` | No toast. A [schema page's](panel.md#schema-pages) `submit` shows "Saved." instead. |
| `ActionResult::download(download)` | A file the browser saves while the page stays (see [Downloads](#downloads)). |

A `Notification` has a title, a `body` and a `status`. The status is `Success`, `Warning`, `Danger` or `Info`, the default, and gives the notification its color and icon, which `icon` and `icon_color` override. A toast closes by itself after the panel's usual time, or after the `duration` it sets; `persistent()` keeps it until the user dismisses it, as Publish's "Published." toast with its "View post" link does in The Forge.

`actions([NotificationAction::new("View post").url(url)])` adds links under the body. They open in the browser and never run anything on the server. A link whose URL is neither relative nor uses the `http`, `https`, `mailto` or `tel` scheme stops the notification from being sent. `send_to_database(&user).await` stores a notification in a user's [database notifications](panel.md#database-notifications), as The Forge does to tell a contributor that an editor published their post; its links can open an action on a record (see [Linking to an action](#linking-to-an-action)).

### Leaving the page

After a run, the user stays on the page the action ran from, unless the result sends them elsewhere:

| Method | Goes |
|---|---|
| `.redirect(url)` | To another page with an Inertia visit, as "Schedule a meetup" opens the meetup's edit page with `.redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?)` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). A redirect to the list the run came from keeps the list's search, filters and page. |
| `.redirect_external(url)` | To another site with a full page load, through `inertia::location`, such as a payment provider's checkout. |
| `.open_in_new_tab()` | Opens the redirect's URL in a new tab, while the current page stays and shows the run's toast. |

A full page load or a new tab only goes to a URL that is relative or uses the `http`, `https`, `mailto` or `tel` scheme, as a notification's links do. Any other URL, such as a `javascript:` URL that could run script in the panel, fails the run with a `500` and leaves the page as it was. A [form action](#form-actions) and a schema page's `submit` can only visit a page, so a full page load, a new tab or a download fails their run with a `500` too.

### Downloads

A record action whose definition calls `downloads()` answers with a file. `ActionResult::download` takes it as a `laravel::http::Download`: bytes the action already holds, through `Download::new`, or a file it writes while sending, through `Download::stream` or `Download::try_stream`. A browser can't save a file from an Inertia visit, so the run takes two requests, as the [export](resources.md#exports-and-imports) does:

1. The trigger's request authorizes the action on the record and validates the modal's input, like any run, then answers with a signed link to the file. The link works once, within five minutes, and only for the user who ran the action.
2. The browser follows the link, which saves the file and leaves the page as it was, with the modal closed. The link's request reads the record again, authorizes the action, applies its [rate limit](#rate-limits), runs it and streams the file `handle` returns. A download shows no toast.

A second visit to the link, a visit by another user, or a visit through another resource's URL is a `404`. Only the link's run counts against the rate limit and dispatches `ActionRan`. An action that answers with a file without declaring `downloads()`, or that declares it and answers without a file, fails its run with a `500`. Only record actions download: the panel fails to boot when a bulk action declares `downloads()`, and any other kind of action whose run answers with a file fails with a `500`.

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

The Forge's real statement quotes each line with the `csv` crate, since a title may contain a comma.

## Bulk actions

A bulk action runs on the records the user selected in the list, one record at a time. It implements `BulkAction<R>` the way a record action implements `Action<R>`, with two differences in `handle`: it returns `laravel::Result<()>` for its one record, and it takes the input by reference, since the panel validates the input once for the whole run. The resource lists it in `toolbar_actions`, by itself or in a `BulkActionGroup`:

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

The panel authorizes every selected record on its own. A record that `authorize` denies, that `visible` hides or that `disabled` disables is skipped instead of failing the run, and a row can only be selected at all when it allows at least one of the table's bulk actions.

The run loads the selected records 100 at a time. When the panel wraps its writes in transactions, each record runs in its own: the record is read again, locked and authorized again, then `handle` runs and the record dispatches `halogen::events::BulkActionRan`. A record whose run fails leaves the others written. The toast then sums the run up: a success when the action ran on every selected record, a warning when it skipped or failed some, and a danger when it ran on none.

By default the selection stays after a run, so another bulk action can run on the same records; `deselect_records_after_completion()` clears it. A selection larger than the table's [`max_selectable_records`](columns.md#rows-and-selection), 1,000 by default, runs on nothing, with a toast giving the maximum. A Precognition request to a bulk action's endpoint validates the input once, whatever the selection.

### The selection bar

Whenever a table has a toolbar action, its toolbar shows above the table. A bulk action in the toolbar stays disabled, with the reason "Select records first.", until the user selects a row.

Once a row is selected, the bulk actions move from the toolbar to the selection bar:

- The bar floats over the table rather than taking room in the page, so selecting a row never shifts the rows.
- It stays in view at the top of the table as the page scrolls. On a phone or a touch screen, it sits at the bottom of the screen, within reach of the thumb.
- It counts the selection and clears it. When a whole page is selected and the table allows it, it offers to select every record the list matches.
- It shows up to three bulk actions as buttons. With more, it shows the first two and puts the rest in a "More actions" menu, in the order of `toolbar_actions`, so the actions a resource lists first are one click away.

Each bulk action's modal names the selection it runs on, as in "Approve (3 comments)", and the bulk delete's button says "Delete 3 comments".

The Forge's moderators work through the comments queue on a phone this way: they tick the comments of a spam wave, and Approve, Mark as spam and Delete wait at the bottom of the screen while they scroll.

### Skipped and failed records

An error from `handle` counts its record as failed, and rolls back the record's writes when it runs in a transaction. Two error types carry a reason, and the toast's body counts the records each reason held back:

| Error | Counts the record as |
|---|---|
| `Err(Skip("not ready".into()).into())` | Skipped, as in "3 skipped: not ready." |
| `Err(Fail("the mail server refused it".into()).into())` | Failed, as in "1 failed: the mail server refused it." |

`halogen::Skip` and `halogen::Fail` hold the reason, which the toast prints after the count. Any other error fails its record without a reason. The toast's title counts the run, as in "Publish selected: done for 1, skipped 3.", and two options replace that title:

| Method | Titles the toast |
|---|---|
| `success_notification_title("..")` | When the run wrote every selected record |
| `failure_notification_title("..")` | When it skipped or failed some |

The body still counts the reasons under either title. In The Forge, running "Publish selected" on four posts, of which the author may publish two and one of those is still a draft, shows "Publish selected: done for 1, skipped 3." over "1 skipped: not ready.".

### All or nothing

`atomic()` runs a bulk action on every selected record or on none. All the records run in one transaction, each in a savepoint of it. A `Skip` rolls back only its own record's writes, while a `Fail` or any other error rolls back the whole run and fails every record it didn't skip. Because the action promises this, it takes its transaction even on a panel whose other writes run without one (see [Requests and writes](panel.md#requests-and-writes)). Only bulk actions can be atomic or title their toast, so a record action that sets `atomic()` or a notification title panics as it is listed.

The Forge adds a touring speaker's dates to every selected meetup or to none, since a tour is announced as a whole. A meetup whose lineup the speakers would push past eight fails the run:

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

A bulk collection action handles the selected records together, in a single call, such as one email to every selected reader. It implements `BulkCollectionAction<R>`, and a resource lists it with `add_collection::<A>()`, in its toolbar or in a `BulkActionGroup`. Its `handle` receives every selected record the user may run it on and returns an `ActionResult`. The result's toast and redirect replace the panel's count; when it shows no toast of its own, the toast counts the records.

The panel authorizes each record as it does for a bulk action, under the same selection limit. It then reads the allowed records again, locks them and authorizes them again, and calls `handle` once, inside one transaction when the panel wraps its writes in them. Each record dispatches `BulkActionRan` with what `handle` changed in it, and under that transaction an error from `handle` rolls every record back. A collection action already runs once for the whole selection, so one that sets `atomic()` panics as it is listed. `halogen::testing` runs one on the records whose route keys it receives, as in `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([reader.id], input)` (see [Testing](testing.md#actions)).

The Forge's community team writes to the selected readers in a single email, with the readers as blind copies:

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

A record action can also read the rows the user selected, for work that goes from one record to others, such as copying a post's category to the posts selected beside it. `access_selected_records(CopyCategoryInput::posts)` names a field of the input, a `Vec` of the model's route key type, which receives the selected rows' keys whenever the action runs from a row. A field of any other type fails to compile.

The run keeps only the keys of records within the resource's `query` scope, and a list longer than the table's `max_selectable_records` is a `422`. A page's header has no selection, so the field is empty there. In a row, an action that reads the selection stays disabled, with the reason "Select records first.", until the user selects some.

Selecting a record authorizes nothing on it, so `handle` must check the policy on each record it writes. A table whose records no bulk action can select still offers checkboxes for such an action with [`selectable()`](columns.md#rows-and-selection). The Forge's editors move a series to another section by selecting its posts and copying the category from one of them:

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

`halogen::testing` passes the selection in the input's field, as in `call_action::<PostResource, CopyCategoryToSelected>(&post.id, CopyCategoryInput { posts: vec![2, 3] })` (see [Testing](testing.md#actions)).

## Resource actions

A resource action runs on no record: it acts for the resource as a whole, such as pulling a partner's feed into the posts. It implements `ResourceAction<R>`. Its `authorize` and `handle` take only the user, and its `definition` is an `ActionDefinition<(), I>`, so its `visible` and `disabled` closures receive `&()`.

A resource places it with `add_resource_action::<A>()` in the header of any of its pages, the list, create, edit and View pages alike, or in its table's toolbar, where it runs straight away instead of waiting for a selection. It runs at `{resource}/actions/{name}`, under its own `authorize`. A user it denies doesn't see it, unless it shows the denial as described in [When the policy denies](#when-the-policy-denies), and a request that runs it anyway gets a `403`. Its modal's relationship selects offer the records that the resource's form offers, as a record action's do.

No record is locked for a resource action, so `handle` opens its own transaction when its writes need one. The run dispatches no write event itself; the models it writes dispatch theirs. The Forge's editors pull the syndication partners' feed into the posts from the list's header, beside the import of the spreadsheet some partners send instead, and export what the list selects from the toolbar:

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

Whether it shows in the header or the toolbar, the export downloads the records the list's search, filters, tab and sort select. `halogen::testing` runs a resource action with `call_resource_action::<PostResource, SyncPartnerFeed>(())`, and `assert_header_action_visible` finds it in the header of any of the resource's pages (see [Testing](testing.md#actions)).

## Page actions

A page action runs from the header of a page of the panel, on no record: a [schema page](panel.md#schema-pages), which Halogen draws from its form, or a [custom page](plugins.md#custom-pages), whose content a component of an asset module renders. It implements `PageAction<P>` for its page `P`, either kind. Its `authorize` and `handle` take only the user, and its `definition` is an `ActionDefinition<(), I>`, so its `visible` and `disabled` closures receive `&()`. The page lists it in `fn header_actions(actions: PageActions<Self>) -> PageActions<Self>`, as `actions.add::<PurgeCache>()`; an action of another page doesn't compile there.

A page action's modal collects input as a record action's does, such as the repeater of colleagues that The Forge's "Invite staff" opens in a slide-over. It can't hold a relationship select, which needs a resource's form, and the page panics as it lists an action whose modal has one.

The page receives its header's actions as the user may see them: an action that `visible` hides isn't there, nor is one that `authorize` denies unless it [shows the denial](#when-the-policy-denies), and one that `disabled` disables shows disabled. An action runs at `POST {panel}/{slug}/actions/{name}`, first under the page's own authorization, then under the action's `authorize`, `visible` and `disabled`. A name the page doesn't list is a `404`, and an action that is denied, hidden or disabled is a `403`, since the page never sends that request. Its modal, its Precognition requests, its [rate limit](#rate-limits) and its result work as for any other action.

The Forge's Settings page purges the website's cache after a correction, once the editor confirms:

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

A schema page's authorization is the policy method of its `#[halogen::page(policy = ..)]`, so Settings' actions run only for users who may open Settings, and then only for those whom each action's `authorize` allows.

### On a custom page

A custom page's header is the panel's, not its component's. `CustomPage::header_actions` lists its actions, none by default, with the same `PageActions<Self>` and the same `PageAction<P>` types as a schema page, so an action moves between the two kinds of page by changing the type it names. The page's props carry them as `headerActions`, as the user may see them, and the panel's renderer draws them in its layout's header with its own action components, beside the page's title, whatever renders the content: a component written for the renderer and a [custom element](plugins.md#custom-pages) get the same header, to which an element adds nothing.

The page's `authorize` stands where a schema page's policy does: a run is a `403` with its denial's message for a user it refuses, before the action's own `authorize` is asked. The boot checks a custom page's actions as it checks a schema page's: their labels, and their [key bindings](#key-bindings) against each other and the panel's own.

`laravel make:halogen-action ShareCalendar --page Calendar --input` writes a page action of the custom page `CalendarPage`, whose `authorize` calls `CalendarPage::authorize(user)`, and its test, which runs it with `call_page_action::<CalendarPage, ShareCalendar>(..)` (see [Testing](testing.md#custom-pages)). For a schema page, the generated `authorize` checks the page's policy method instead.

## User menu actions

A user menu action runs from the [user menu](panel.md#the-user-menu), for the logged-in user and on no record, at `{panel}/user-menu/actions/{name}`. It implements `UserMenuAction<User>` for the panel's user type, much as a page action implements `PageAction<P>`, and the panel adds it with `user_menu_items([MenuItem::action::<ClearMyDrafts>()])`. A user whom `authorize` denies doesn't see it.

An action with neither a modal nor a confirmation runs as soon as the user picks it; any other shows its modal first. The menu has no resource, so that modal holds no relationship select. The Forge's writers clear their drafts, once they confirm:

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

A `UrlAction` opens a page instead of running on the server, so it needs no type, handler or endpoint of its own. Its name is its label in kebab case.

- `url(|post| ..)` gives each record's URL, or `None` to hide the action on that record. `visible` hides it on others too.
- `open_url_in_new_tab()` opens the page in another tab.
- Only a relative URL, or one with the `http`, `https`, `mailto` or `tel` scheme, opens. Any other hides the action, since a `javascript:` URL could run script in the panel.
- It takes the [trigger](#triggers) options, and `add_url` lists it in a row or in the edit or View page's header, in a group or by itself.

A URL action has no `authorize`, since it writes nothing, so every user who sees its place sees it. Link only to what those users may see, and let the page it opens refuse anyone else.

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

A URL action can also open another resource's create page with its form filled in, through that resource's `create_url_with` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). The Forge's post View page has "Add comment", which opens the comment form on the post, for a reader's comment that arrived by email: `UrlAction::new("Add comment").url(|post: &Post| CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id)).ok())`.

## Form actions

A form action runs inside a form, on the state the browser holds before the user saves. It implements `FormAction<M>` for the form's model, or for a schema page's data. Its `handle` changes the form through a `FormState<M>`, as a [live field's](fields.md#live-fields) `after_state_updated` does: the page shows the values it sets as if the user had typed them, and saving validates and writes them with the rest of the form. The action itself writes nothing.

A form shows a form action in one of these places:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside its hint, at the end of the label's row. |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, before or after the value, inside the input's box. |
| `Actions::new().add::<A>()` | In a row of its own among the form's components, for an action that belongs to no single field. |

An action on a field shows while its field shows. A `halogen::form::Actions` row spans the grid's columns unless `column_span` says otherwise, and a layout that hides its fields hides the row with them. The Forge's venue form has "Locate on map" in a row under the address: it asks OpenStreetMap for the address's coordinates through `laravel::http::client` and pins them on the map field below. The Settings page has "Send a test email" beside the contact address, which sends to the address as the form holds it, before the editor saves it.

`definition` builds an `ActionDefinition<(), ()>`, whose `visible` and `disabled` closures receive `&()`. A form action has no modal of its own, only a confirmation, which `requires_confirmation`, `modal_heading` and `modal_description` shape as they do for a record action: by default its heading and button name the action and its description asks whether to go on. A definition with fields, a `fill`, footer actions or key bindings panics as the form is built. `type User` is the panel's user type, which the panel checks when it boots. `authorize` receives the edit page's record, or `None` on a create page and on a schema page.

The Forge's admins rotate a departing writer's API token beside its field, once they confirm, and copy a colleague's token to hand it over:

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

An action can only set a field the user may change, so the token's field is writable for the admins who see it, and `min_length` keeps a token typed by hand as long as a generated one.

`handle` returns an `ActionResult`. Its toast shows on the page, its `redirect` leaves the page as a link would, and `ActionResult::none()` shows nothing, since the changed fields speak for themselves. A client error from `handle` shows its message as a danger toast, as `laravel::abort_with(422, "Enter the address and the city first.")` does when "Locate on map" has no address to look up. A validation error shows its first message the same way, such as the test email's check of the address with `laravel::validation::Rules`. Either way, the form keeps what the user entered.

### Where a form runs its actions

A resource's create and edit pages run the actions of its form at `{panel}/{resource}/form-actions/{name}`, and a schema page with a `submit` runs its form's at `{panel}/{page}/form-actions/{name}`. No other form can hold a form action:

- the boot fails for one in an action's modal, a relation manager's form, the dashboard's filters, or a schema page without `submit`, whose form is read-only;
- a repeater's or a builder's item panics as the form is built;
- the boot fails for a form that holds two form actions of the same name.

The page receives what each action is for the user in its `formActions` prop. An action that `authorize` denies is hidden, unless `authorization_tooltip()` or `authorization_notification()` shows it with the denial's message (see [When the policy denies](#when-the-policy-denies)).

A run sends the form's state and is authorized the way the page's save is: by the policy's `create`, by its `update` of the record within the resource's query scope, or by the schema page's policy. It is then checked against how the page shows the action: an action the page doesn't show is a `404`, and one that is hidden, disabled or denied is a `403`. `handle` reads only the fields the page shows the user, and its values reach only the fields the user may change.

Only one action runs at a time, and never during a save; its trigger shows a spinner while it runs. A field the user edits while the action runs keeps what they typed, as it does when a live field answers.

### Client actions

A `ClientAction<M>` runs entirely in the browser, without a request: a typed change to the form's state, never script. It needs no `authorize`, since nothing it does reaches the server until the user saves, and saving validates its values like any others.

| Action | Does |
|---|---|
| `ClientAction::set(label, column, from, using)` | Sets a text field from another, as `derive_from` does, with `Derive::Slug`, `Derive::Copy` or `Derive::Lowercase`, as if the user typed it. It shows disabled where the user can't change the field, and not at all on the View page. |
| `ClientAction::copy(label, column)` | Copies the field's value to the clipboard and confirms it in a toast. |

A field shows one with `hint_client_action`, a `TextInput` also with `prefix_client_action` and `suffix_client_action`, and a row of actions with `Actions::add_client`. Its name is its label in kebab case, and `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()` shape its trigger. A Forge category's slug follows its name until the editor edits the slug, and "Generate from name" derives it again after a rename: `TextInput::new(Category::slug).derive_from(Category::name, Derive::Slug).hint_client_action(ClientAction::set("Generate from name", Category::slug, Category::name, Derive::Slug))`.

## Rate limits

`rate_limit(5)` lets each user run an action five times a minute, counted by the framework's rate limiter in the default cache store. `rate_limit_with(Limit::per_day(3))` takes any `laravel::rate_limit::Limit`, whose attempts come back one at a time over its period. A run over the limit doesn't run: it is a `429`, with a toast that says when to try again.

`rate_limited_notification(|wait| ..)` words that toast from the `laravel::time::ExactDuration` until the next attempt. It must follow `rate_limit` or `rate_limit_with`: a definition that sets it without a limit panics as it is built, and so does `rate_limit(0)`.

What counts as one run depends on the kind:

- A record action and a form action count each user's runs on each record. Change author's `rate_limit(5)` lets an editor hand over five different posts a minute, or the same post five times.
- A bulk action counts each user's runs of it, whatever records are selected.
- A resource, page or user menu action counts each user's runs of it.
- A download counts the run of its link, which is what runs the action. A Precognition request counts nothing.

The Forge's editors can send five test emails an hour from the form action beside the Settings page's contact address, so that no mail provider takes the magazine for a spammer:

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

Halogen's own actions are types like yours. `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` adjusts one, and `halogen::testing` runs them the way it runs yours (see [Testing](testing.md#actions)). No action of yours may take a built-in action's name.

| Action | Where | Does |
|---|---|---|
| `EditAction` | Rows, the View page's header, relation managers | Opens the record's edit page for a user the policy's `update` allows, or a relation manager's edit modal. |
| `ViewAction` | Rows, the edit page's header | Opens the record's View page for a user the policy's `view` allows, or, with `in_modal()`, shows the record in a modal over the list. Only `ViewAction` opens in a modal, so any other action that sets `in_modal()` panics as it is listed. |
| `DeleteAction` | Rows, the edit page's header, relation managers | Deletes the record once the policy's `delete` allows it and the user confirms in a modal that names the record, then goes to the list. A delete from a row returns to the list with its search, filters and page. |
| `ReplicateAction` | Rows, the edit and View pages' headers | Creates a copy of the record through the resource's form, once the policy's `create` allows it and the user confirms (see [Copying a record](#copying-a-record)). |
| `DeleteBulkAction` | The toolbar | Deletes each selected record the policy's `delete` allows, after the user confirms how many will go, and clears the selection. |
| `SaveSectionAction` | A form section's `footer_actions`, on the edit page | Saves only the section's fields, through the page's own save, and leaves changes to other fields unsaved in the form (see [Layouts](fields.md#layouts)). |
| The export, `add_export()` | The list's header or the toolbar | Downloads the records the list's search, filters, tab and sort select, as the resource's `fn export` configures it. |
| The import, `add_import()` | The list's header or the toolbar | Opens the dialog of the resource's `fn import`, which writes records from a CSV file. |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal of the manager's form. |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager | Links existing records to the owner, and unlinks them, leaving the records themselves in place. |
| `AssociateAction`, `DissociateAction` | A relation manager with a `foreign_key` | Sets existing records' foreign key to the owner, and clears it. |

The first six are in `halogen::action`, and the relation managers' actions in `halogen::relation_manager` (see [Relation managers](resources.md#relation-managers)). The export and the import run at the list's own endpoints, under the checks described in [Exports and imports](resources.md#exports-and-imports).

### Copying a record

`ReplicateAction` starts the copy from the record's values for the form's fields, as its edit page shows them. A password field, whose input starts blank, and a has-many repeater's records, which stay with the original, aren't copied. Two methods of its definition shape the copy:

| Method | Does |
|---|---|
| `excluded_attributes((Meetup::slides,))` | Leaves those columns out, so the form's defaults fill them. |
| `mutate_record_data_using(\|data, record\| ..)` | Changes the values through a `FormData` of the model, as `data.set(Meetup::starts_at, ..)`, with the original record to read from. |

The copy is then created the way the create page creates a record: under the policy's `create`, the form's validation, the resource's hooks and its own transaction, dispatching `RecordCreated` rather than `ActionRan`. An invalid copy, such as one that repeats a unique slug, is a `422` that writes nothing, so a resource with a unique column changes it in `mutate_record_data_using`. A successful run shows the create's toast and opens the copy's edit page, or the page of it the user may open. Only `ReplicateAction` makes copies, so any other action whose definition sets either method panics as it is listed.

The Forge's organisers plan next month's meetup from this month's:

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
