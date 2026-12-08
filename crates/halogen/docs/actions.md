# Actions

- [Introduction](#introduction)
- [Record actions](#record-actions)
  - [The record as the user saw it](#the-record-as-the-user-saw-it)
  - [Showing the outcome at once](#showing-the-outcome-at-once)
- [Listing a resource's actions](#listing-a-resources-actions)
  - [Groups](#groups)
  - [In a table's rows](#in-a-tables-rows)
  - [Elsewhere on the resource's pages](#elsewhere-on-the-resources-pages)
  - [In a relation manager](#in-a-relation-manager)
- [How an action shows](#how-an-action-shows)
  - [Triggers](#triggers)
  - [On each record](#on-each-record)
  - [When the policy denies](#when-the-policy-denies)
  - [Requiring a password confirmation](#requiring-a-password-confirmation)
  - [Key bindings](#key-bindings)
- [Modals and input](#modals-and-input)
  - [Shaping the modal](#shaping-the-modal)
  - [Opening on the record](#opening-on-the-record)
  - [File fields](#file-fields)
  - [Steps](#steps)
  - [Footer actions](#footer-actions)
  - [Linking to an action](#linking-to-an-action)
- [Results and notifications](#results-and-notifications)
  - [Toasts](#toasts)
  - [Notification actions](#notification-actions)
  - [Leaving the page](#leaving-the-page)
  - [Downloads](#downloads)
  - [Partial work and data](#partial-work-and-data)
- [Bulk actions](#bulk-actions)
  - [The selection bar](#the-selection-bar)
  - [The selection](#the-selection)
  - [Each record's outcome](#each-records-outcome)
  - [All or nothing](#all-or-nothing)
  - [Collection actions](#collection-actions)
  - [Actions that read the selection](#actions-that-read-the-selection)
- [Queued actions](#queued-actions)
- [Undoing a run](#undoing-a-run)
  - [Undoing with another action](#undoing-with-another-action)
- [Resource actions](#resource-actions)
- [Page actions](#page-actions)
  - [Menus in a page's header](#menus-in-a-pages-header)
  - [On a custom page](#on-a-custom-page)
- [Several panels](#several-panels)
  - [One action in each panel's resources](#one-action-in-each-panels-resources)
  - [A resource or a page that several panels share](#a-resource-or-a-page-that-several-panels-share)
  - [The panel in the action's code](#the-panel-in-the-actions-code)
- [User menu actions](#user-menu-actions)
- [URL actions](#url-actions)
- [Form actions](#form-actions)
  - [Where a form runs its actions](#where-a-form-runs-its-actions)
  - [Client actions](#client-actions)
- [Rate limits](#rate-limits)
- [Built-in actions](#built-in-actions)
  - [Replacing a built-in action's write](#replacing-a-built-in-actions-write)
  - [Acting as another user](#acting-as-another-user)
  - [Soft deletes](#soft-deletes)
  - [The export and the import](#the-export-and-the-import)
  - [Copying a record](#copying-a-record)

## Introduction

A panel's users do more than create, edit and delete records. They publish a post, approve a comment, or pull a partner's feed into the magazine. That work belongs to the application rather than to the panel, and Halogen calls each such operation an action. Every action is a Rust type. `#[derive(halogen::Action)]` gives the type its name on the wire, in kebab case, so `PublishSelected` travels as `publish-selected`, and the trait of the action's kind ties it to the resource or the page that owns it.

No code names an action by a string. A resource lists one with `actions.add::<Publish>()`, a test runs it with `call_action::<PostResource, Publish>(..)`, and a notification's button runs it with `run::<CommentResource, Approve>(..)`. Naming an action where it doesn't belong, in another resource's list or another page's header, is a compile error. An action is written once, whichever panels show it: each [panel](#several-panels) of the application lists it where and as it chooses, and one that doesn't list it doesn't run it.

| Kind | Declared as | Runs on | Shows in |
|---|---|---|---|
| [Record action](#record-actions) | `halogen::Action<R>` | One record | The table's rows and cells, the headers of the edit and View pages, beside the View page's entries, a relation manager's rows, a table widget's rows, and under a toast |
| [Bulk action](#bulk-actions) | `halogen::BulkAction<R>`, `halogen::BulkCollectionAction<R>` | The selected records, each on its own or all in one call | The list's selection bar, and a relation manager's, while records are selected |
| [Resource action](#resource-actions) | `halogen::action::ResourceAction<R>` | No record | The header of any of the resource's pages, the table's toolbar, and the empty list |
| [Page action](#page-actions) | `halogen::action::PageAction<P>` | No record | The header of a schema page, a custom page or a dashboard |
| [User menu action](#user-menu-actions) | `halogen::action::UserMenuAction<U>` | The user who is logged in | The panel's user menu |
| [Form action](#form-actions) | `halogen::action::FormAction<M>` | The form's unsaved state | Beside a field, in a row of its own in the form, or among a section's or a callout's actions |
| [URL action](#url-actions) | a `halogen::action::UrlAction<M>` value | Nothing: it opens a page | The table's rows, the headers of the edit and View pages, and beside the View page's entries |
| [Client action](#client-actions) | a `halogen::action::ClientAction<M>` value | The form's state, in the browser | Beside a field, in a form's rows of actions, and on each item of a repeater |

Every kind that runs on the server has two functions that it can't leave out. `authorize` decides who may run it, so no action exists without its authorization, and `definition` shapes an `ActionDefinition`: the trigger that the user sees, what the modal collects, and how the run behaves, down to whether the user must first [confirm it's them](#requiring-a-password-confirmation). URL actions and client actions write nothing on the server, so they have neither.

`laravel make:halogen-action Publish --resource PostResource` writes a record action and its test. `--bulk` writes a bulk action instead, `--page Settings` in place of `--resource` writes a header action of a schema page or a custom page, and `--input` gives the action an input for its modal to collect (see [Generators](installation.md#actions)).

## Record actions

A record action works on one record. The Forge's editors publish a post with one, either at once or at a time that they enter in its modal:

```rust,standalone_crate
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
            .requires_version()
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

`Action<R>` asks for one associated type and three functions:

- `type Input` is what the action's [modal](#modals-and-input) collects: a struct that derives `halogen::Input`, or `()` for an action that asks for nothing.
- `definition` receives a definition and returns it with its options set, as a resource's `form` builds on its form. Its closures read the typed record: in `visible(|post| !post.published)`, `post` is a `Post`.
- `authorize` decides whether the user may run the action on a record, usually through a policy method. A record that it denies shows no trigger for the action, unless the action [shows the denial](#when-the-policy-denies).
- `handle` does the work and returns the [result](#results-and-notifications) that the user sees. Its writes go through the model, as `post.update().published(true).await` does, so the model's hooks and events run.

An action may serve several resources of one model. The Forge's `Approve` implements `Action<R>` for every `R: ModelResource<Model = Comment, User = User>`, so the comments queue and the Comments page of a post run the same type, and so may the resources of several panels (see [Several panels](#several-panels)).

A run posts to `{panel}/{resource}/{key}/actions/{name}`, where `{resource}` is the resource's whole slug, its [cluster's](resources.md#a-resource-in-a-cluster) path included. A name that none of the resource's places lists, in the panel that serves the request, answers `404`. The run takes these steps, in order:

1. It finds the record within the resource's `query` scope, and answers `404` for a key outside it.
2. It checks that the record offers the action to this user. When `authorize` denies the record, `visible` hides the action on it or `disabled` disables it there, the run answers `403` with the denial's message. The page offers an action only on the records that offer it, so this step refuses a hand-made request, or one from a page that loaded before the user's rights changed.
3. For an action that [requires a password confirmation](#requiring-a-password-confirmation), it checks that the user confirmed it's them recently, and otherwise sends them to confirm it first. It then counts the run against the action's [rate limit](#rate-limits).
4. It validates the modal's input, and answers `422` on each field whose value is invalid.
5. It decodes the input and passes it to `handle`.

On a panel that wraps its writes in transactions (see [Requests and writes](panel.md#requests-and-writes)), the run reads the record again inside its transaction, locks it until the transaction ends, and authorizes it a second time. The action works on the record as every earlier run left it, and only for a user who may still run it there. When `handle` returns an error, the transaction rolls back, and a client error such as `laravel::abort_with(409, "..")` reaches the user as a danger toast with its message. A run that succeeds dispatches `halogen::events::ActionRan`, which carries the changes that it made to the form's columns (see [Transactions and write events](resources.md#transactions-and-write-events)). A resource over a [record store](resources.md#a-resource-over-a-store) has no transaction, so its actions run as they are, on the record that the store finds.

### The record as the user saw it

The lock gives a run the record as the database holds it, which is what most actions need. An action that approves what the user read, such as an editor's Publish, needs the record as the user saw it, and `requires_version()` asks for that. Wherever the page offers such an action, in a list's row, in the header of the edit or View page, beside an entry of the View page or in a relation manager's row, the action's state carries the record's version, and the run sends it back. The version is the token that keeps one save from overwriting another (see [Stale saves](resources.md#stale-saves)).

Once the locked record is authorized inside the run's transaction, a version other than the one that the page showed stops the run before `handle`. Nothing is written, and a danger toast says so in the words of the resource's model label: "The post changed since you opened it." A run that sends no version, such as a script's, goes unchecked, as a save without its version does. A resource that turns the check off with `without_version_check` has no token, so its actions all run unchecked.

The Forge's `Publish` requires the version. When a writer saves a change after the editor opened the post, the editor's publish stops, and the editor reads the change before publishing. A [bulk action](#each-records-outcome) that requires versions checks each selected row the same way.

### Showing the outcome at once

A moderator who works down the comments queue shouldn't wait for the server after each comment. `optimistic(|record| ..)` shows a run's outcome in the record's row as soon as the user starts it. The row takes the values of the `RowPatch` that the closure returns, before the request goes out. The trigger doesn't spin, and a modal, such as Approve's, closes as the run starts. `RowPatch::new().set(Comment::status, CommentStatus::Approved)` names each value by its typed column, so the compiler checks that the value fits the column, and the row receives it as the record's JSON holds it. The patch should say what `handle` writes, so that the row doesn't change again once the server answers:

```rust,standalone_crate
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, RowPatch};
use laravel::auth::Access;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[derive(Action)]
pub struct Approve;

impl Action<CommentResource> for Approve {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment, ()>) -> ActionDefinition<Comment, ()> {
        definition
            .icon(Icon::Check)
            .color(Color::Success)
            .modal_heading_with(|comment| format!("Approve {}'s comment?", comment.author_name))
            .content(Infolist::new().components((TextEntry::new(Comment::body).hidden_label(),)))
            .modal_submit_action_label("Approve")
            .visible(|comment| comment.status != CommentStatus::Approved)
            .optimistic(|_comment| RowPatch::new().set(Comment::status, CommentStatus::Approved))
    }

    async fn authorize(user: &User, comment: &Comment) -> laravel::Result<Access> {
        Ok(CommentPolicy::moderate(user, comment))
    }

    async fn handle(comment: &mut Comment, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        comment.update().status(CommentStatus::Approved).await?;
        Ok(ActionResult::success("Comment approved."))
    }
}
# fn main() {}
```

Each row that offers the action carries the patch in the action's state, computed from its record. The run is one of Inertia's optimistic visits, which shows the patched row until the server answers and keeps the row that it replaced, to put back. The run:

- waits, as every write does, until no other request is in flight (see [Requests and writes](panel.md#requests-and-writes));
- sends the row's version, since `optimistic` turns on [`requires_version`](#the-record-as-the-user-saw-it) as well, so a patch never stands in for a record that another user changed meanwhile. Such a run writes nothing, and the page lands with the record as the colleague left it, under the toast "The comment changed since you opened it.";
- puts the row back when the server refuses the run, as it refuses a moderator whom an admin moved to the authors' desk while the queue was open. The page stays where it is rather than showing the error page, and a danger toast gives the refusal;
- lands, once the run goes through, on the page as the server answers it, with the action's toast and, for an [undoable](#undoing-a-run) action such as The Forge's Approve, its Undo.

The patch shows on the rows and cards of the resource's list, of a relation manager's table and of a [table widget](panel.md#table-widgets). The headers of the edit and View pages have no row: there the action's modal closes at once, a refusal shows as a toast, and the page shows the outcome when the server answers.

Only a record action without input shows its outcome at once. `optimistic` belongs to a definition whose `Input` is `()`, since a modal with fields stays open until its input is valid. A bulk action has no single row to patch, so one that sets `optimistic` panics while it is listed, as it does for the other [per-record options](#on-each-record).

## Listing a resource's actions

Each place that shows actions has its own function on the resource, and shows the actions in the order in which that function adds them:

| Function | Place | Default |
|---|---|---|
| `record_actions(actions: Actions<Self>)` | Each of the list's rows | Edit and Delete, in the row's menu |
| `toolbar_actions(actions: BulkActions<Self>)` | The list's toolbar: its bulk actions in the selection bar while records are selected, and its resource actions, export and import in the toolbar's row | The bulk delete |
| `index_header_actions(actions: Actions<Self>)` | The list's header, beside New | The import and the export that the resource configures, unless the toolbar shows them |
| `create_header_actions(actions: Actions<Self>)` | The create page's header | None |
| `edit_header_actions(actions: Actions<Self>)` | The edit page's header | View, then Delete |
| `view_header_actions(actions: Actions<Self>)` | The View page's header | Edit alone |

Each function receives an empty list and returns it with what it adds:

| Method | Adds |
|---|---|
| `add::<A>()` | A record action to an `Actions` list, or a bulk action to a `BulkActions` list |
| `add_with::<A>(\|definition\| ..)` | An action, with a closure that adjusts its definition, as a [built-in action](#built-in-actions) often needs, or as a place shows an action its own way, with a label, an icon, a color or a visibility of its own |
| `add_collection::<A>()` | A [collection action](#collection-actions), which runs once on the whole selection |
| `add_resource_action::<A>()` | A [resource action](#resource-actions), which runs on no record |
| `add_url(action)` | A [URL action](#url-actions), which opens a page |
| `add_export()`, `add_import()` | The list's [export and import](#the-export-and-the-import) |
| `group(group)` | An `ActionGroup` or a `BulkActionGroup`, which gathers several actions into one menu (see [Groups](#groups)) |
| `in_panel::<P>(\|actions\| ..)` | The actions that the closure adds, which show and run in the panel `P` alone, for a resource that [several panels](#a-resource-or-a-page-that-several-panels-share) register |

A list that the resource declares replaces the default whole: the edit page keeps Delete only when `edit_header_actions` adds `DeleteAction`. The edit and View pages show each record action as their record's row would show it, with the resource actions beside them. A resource over a [record store](resources.md#a-resource-over-a-store) takes its defaults from its pages and its store: Edit only when it has an edit page, and Delete only when its store deletes.

**A page's header** sets its actions in one row at the end of the page's title, and keeps that row to one line at every width. The page's primary action comes last and is filled: the list's New, the View page's Edit, or on a custom page the first action with a color. The others are outlined, and those that don't fit the header's width move into a "More" menu, measured as the header narrows rather than counted, so a phone shows the primary action and the menu while a wide screen shows every button. A danger action, such as Delete, never stands in the row as a filled button: it ends the "More" menu, set apart from the others by a divider. The create and edit pages have no primary header action, since their form's Save is the page's primary action.

Some resources lack some of these places. A [simple resource](resources.md#simple-resources) has no create or edit page, so `create_header_actions` and `edit_header_actions` show nowhere, and its rows' Edit opens the list's modal. A [nested resource](resources.md#nested-resources) lives under a record of its parent and has no toolbar or list header of its own: its bulk actions and its list's header actions fail to compile, while its rows' actions and the headers of its edit and View pages work as a resource's do.

The compiler accepts an action into a list only when the action belongs to that list's resource. At boot, the panel checks every place again, and refuses to start, with a report that names the place and the action, when:

- a record action stands where there is no record, as in the list's header or the create page's, or a resource action stands in a row;
- the export or the import stands somewhere other than the list's header or the toolbar, stands without the `fn export` or `fn import` that configures it, or is configured and shown nowhere. `ExportBulkAction` counts as the export for this check, so it needs `fn export` as well;
- two actions that one place shows in one panel have the same name, or an action takes the name of a built-in action;
- a modal could never be submitted, because its fields' conditions depend on one another in a cycle (see [Modals and input](#modals-and-input));
- two key bindings of one page clash, or a binding is one that the browser can't match (see [Key bindings](#key-bindings));
- an [`ImpersonateAction`](#acting-as-another-user) stands in a panel without impersonation.

The Forge's moderators read a comment whole in a modal before they approve it, since the row cuts it short, and they approve a whole selection in one go as well. Each row shows Approve inline, among joined buttons, and keeps Edit and Delete in its menu:

```rust,standalone_crate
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

In The Forge itself, the row's buttons join Mark as spam to Approve, and its menu holds Edit, Delete, and the [trash's](#soft-deletes) Restore and Force delete. A moderator approves the comment that has the focus by pressing `A`.

### Groups

An `ActionGroup` gathers record actions into one dropdown menu, and a `BulkActionGroup` does the same for bulk actions. A record group's menu opens from an icon button named "Open actions", and a bulk group's from a "Bulk actions" button. Both take the [trigger](#triggers) options that shape that button, such as `label`, `icon`, `color` and `button()`. An `ActionGroup` also takes these:

| Option | Does |
|---|---|
| `group(ActionGroup::new().label("Editorial").add::<Feature>())` | Adds a section to the menu, set apart by a divider and headed by its label when it has one. Sections nest. The built-in Delete is always set apart from the actions above it. |
| `button_group()` | Shows the actions as a row of joined buttons rather than a menu. An icon button takes a button's outline, and each section becomes a menu at the end of the row. |
| `dropdown_placement(DropdownPlacement::TopStart)` | Where the menu opens beside its trigger, such as above a trigger at the foot of the page. It opens below the trigger, aligned with its end, unless set. |
| `dropdown_width(Width::Small)` | The menu's width, one of the panel's widths. The menu fits its longest label unless set. |
| `max_height(240)` | The height, in pixels, up to which the menu grows before it scrolls. It takes the room that the page leaves it unless set. |

`DropdownPlacement` lives in `halogen::schema`. A group, or a section of one, in which the record offers none of the actions is left out. A section's label lines up with the items under it. An `ActionGroup` takes record actions and URL actions, through `add`, `add_with` and `add_url`. Resource actions, the export and the import belong to the list itself, outside any group. A page's header gathers its actions with a [`PageActionGroup`](#menus-in-a-pages-header).

On The Forge's posts, each row shows Publish inline. Its menu puts the editorial calls, Feature, Change author and Copy category to selected, in a section of their own, above Open original, Edit and Delete:

```rust,standalone_crate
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

Every table lays out its rows' actions by the same rules, so the panel's lists look alike, and each trigger sits where the user found it on the row above:

- **A click on the row opens the record,** at the table's [`record_url`](columns.md#opening-a-record), so the built-in Edit and View belong in the row's menu. A table whose rows open nothing may show them inline: a table with `without_record_url`, one whose [`record_click`](columns.md#what-a-click-on-a-row-does) does something else, or a relation manager's.
- **One action at most shows inline:** the list's first action that isn't a danger action, such as a delete, or a `button_group()` group, such as the comments queue's Approve and Mark as spam.
- **Every other action waits in the menu at the end of the row,** behind the "Open actions" icon button. When the list is a single group, the menu keeps that group's label and sections. A delete, like any danger action, never shows as a link on the row, so a stray click can't start one.
- **The slots line up.** An action that some rows of the page show and others hide leaves its slot empty on the rows that hide it, so the triggers run in a straight line down the table.
- **Labels give way before the records do.** In a table narrower than 56 rem (the `4xl` container size), as beside a docked sidebar or on a tablet, an inline action shows its icon alone, with its label as its accessible name and its tooltip, so that the actions' column never takes most of the row.

The actions' column comes after every other column unless the table places it elsewhere. `.record_actions_position(RecordActionsPosition::BeforeColumns)` puts it between the checkboxes and the other columns, as the comments queue does so that moderators act without reading across the row. `RecordActionsPosition::BeforeCells` puts it before every column, the checkboxes included. Wherever it stands, it stays in view while the table scrolls sideways (see [Wide tables](columns.md#wide-tables)). On a phone, where each record is a card, the row's actions close the card (see [Phones and cards](columns.md#phones-and-cards)).

The keyboard moves the focus from row to row, and an action's [key binding](#key-bindings) runs it on the row that has the focus (see [The keyboard](columns.md#the-keyboard)). A user for whom a table is [read-only](columns.md#read-only-tables) gets none of its actions.

A change to a single value needs no action at all: an editable column, such as the comments queue's status select, writes its record from the row, under the policy's `update` and the record's version (see [Columns and tables](columns.md)).

### Elsewhere on the resource's pages

A few other places offer an action that one of the resource's lists already holds. Each runs it as the list's own place would, under the same checks and with the same modal:

| Option | Offers | Taken from |
|---|---|---|
| `TextColumn::action::<Approve>()` | A button around a cell's value, which runs the action on the cell's row. It shows only on the rows that offer the action and don't disable it, and screen readers name it by the value and the action, as in "Pending: Approve". | `record_actions`, or the panel doesn't boot |
| `suffix_action::<Publish>()` on an entry | A button after an entry's value on the View page, hidden or disabled as `authorize`, `visible` and `disabled` decide for the record. The Forge's post View offers Publish after "Published", in its "Publishing" section. | `record_actions` or `view_header_actions`, or the View page fails with a `500` that names the action |
| `Table::empty_state_action::<SyncPartnerFeed>()` | A button in the empty list, beside New, for a user who may run the action, as the way to fill a list that holds no records yet: an empty posts list offers to sync the syndication partners' feed. | `index_header_actions`, or the panel doesn't boot |
| `TableWidget::with_actions()` | The table's record actions on each row of a [table widget](panel.md#table-widgets), run and authorized as on the resource's list, with their modals over the page that shows the widget. The Forge's moderators approve comments from the dashboard as they do from the moderation queue. | `record_actions` |

An entry also takes `suffix_url_action(open_original())`, which shows a [URL action](#url-actions) after the value on each record whose URL the action may open; one without a `url` panics while the infolist is built. The Forge's post View opens the partner's original from the canonical URL this way. [Entries](entries.md#actions-beside-a-value) and [Columns and tables](columns.md#text-columns) show these options in their builders, and [Empty states and polling](columns.md#empty-states-and-polling) shows the empty list.

### In a relation manager

A [relation manager](resources.md#relation-managers) lists its table's actions as a resource lists its list's, in lists typed by the manager. `record_actions` takes an `Actions<Self>` and `toolbar_actions` a `BulkActions<Self>`, and both hold the manager's built-in actions, such as `DetachAction` and `DetachBulkAction`, beside the application's own. `header_actions` takes a `HeaderActions<Self>`, which holds Create, Attach and Associate alone.

An action runs in a manager's rows once it implements `Action` for the manager, and a bulk action in the manager's selection bar once it implements `BulkAction` for it. The Forge's `Publish` implements `Action<PostsRelationManager>` beside `Action<PostResource>`, so an editor publishes a writer's draft from the writer's staff record, and `Approve` and `MarkAsSpam` serve a post's comments as they serve the queue. A run reaches the manager's records alone, which are the owner's related records within the related resource's `query` scope. It needs the related policy's `update` on top of the action's own `authorize`, on its record or on each selected record of a bulk run. It dispatches `ActionRan` as on a resource's list, and refreshes the manager's table. The manager's rows carry the versions of the records whose actions [require them](#the-record-as-the-user-saw-it), and its selection bar sends the selected rows' versions, as a list's does. A manager's runs offer no [Undo](#undoing-a-run).

Where the manager stands decides what the owner needs:

- In a tab of the owner's edit page, the manager writes under the owner's `update`.
- On the owner's View page, the manager only reads: its rows keep `ViewAction` alone, and its header and toolbar show nothing.
- On a [relation page](resources.md#relation-pages) of the owner's, the manager's actions all show, and its writes need the owner's View alone. The Forge's moderators approve and mark as spam the comments on a post's Comments page, which they may only view.

An action in a manager takes every option of a definition, the modal's slide-over, width and steps included, with the exception of uploads: a manager's actions take none, and show their [file fields](#file-fields) locked. The manager's built-in Create, Edit and Delete can [write through code of your own](#replacing-a-built-in-actions-write) for that manager alone. When a venue falls through, The Forge's community team calls off a meetup from the venue's page, and gives the reason in a slide-over that keeps the venue in view:

```rust,standalone_crate
# use app::*;
use halogen::form::Textarea;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, Input, Notification};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::relation_managers::MeetupsRelationManager;
use crate::models::{Meetup, MeetupPolicy, User};

#[derive(Action)]
pub struct CancelMeetup;

#[derive(Input, Serialize, Deserialize)]
pub struct CancelMeetupInput {
    pub reason: String,
}

impl Action<MeetupsRelationManager> for CancelMeetup {
    type Input = CancelMeetupInput;

    fn definition(
        definition: ActionDefinition<Meetup, CancelMeetupInput>,
    ) -> ActionDefinition<Meetup, CancelMeetupInput> {
        definition
            .label("Cancel meetup")
            .icon(Icon::CalendarX)
            .color(Color::Danger)
            .slide_over()
            .modal_description_with(|meetup| format!("“{}” comes off the calendar.", meetup.title))
            .schema((Textarea::new(CancelMeetupInput::reason)
                .label("Reason")
                .helper_text("The event page tells the registrants.")
                .required()
                .max_length(500)
                .rows(4),))
            .modal_submit_action_label("Cancel meetup")
            .visible(|meetup| meetup.cancelled_at.is_none() && meetup.starts_at > Timestamp::now())
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: CancelMeetupInput) -> laravel::Result<ActionResult> {
        meetup
            .update()
            .cancelled_at(Some(Timestamp::now()))
            .cancellation_reason(Some(input.reason))
            .await?;
        Ok(ActionResult::success(
            Notification::new("Meetup cancelled.").body(meetup.title.clone()),
        ))
    }
}
# fn main() {}
```

A venue's meetups manager lists it in its rows with `actions.add::<EditAction>().add::<CancelMeetup>().add::<DeleteAction>()`.

## How an action shows

### Triggers

The user reaches an action through its trigger: a link in a table's row, in the [slot](#in-a-tables-rows) that the row keeps for it, or a button in a page's header. These options of the definition shape it:

| Option | Does |
|---|---|
| `label("..")`, `icon(Icon::Send)` | The trigger's text and icon. Without a label, the type's name reads as a sentence: "Publish selected" for `PublishSelected`. |
| `button()`, `link()`, `icon_button()`, `badge()` | Shows the trigger as a button, as a link, as its icon alone, or as a badge, which reads as a status that the user can act on. An icon button keeps its label as its accessible name and shows it as a tooltip. |
| `color(Color::Success)` | The trigger's color, from the panel's color tokens in both themes. It fills a button, colors the text of a link or an icon button, and tints a badge. A button without a color is outlined. In a group's menu, `Color::Danger` marks the item as destructive, and any other color tints its text. |
| `outlined()` | Outlines a button in its color instead of filling it, for an action less pressing than a filled one beside it. |
| `size(ActionSize::Large)` | The trigger's size: `ExtraSmall`, `Small`, which is the default and the size of a table row's controls, `Medium` or `Large`. On a touch screen, every size keeps a hit area of at least 44 px. |
| `icon_position(IconPosition::After)` | Puts the icon after the label. |
| `labeled_from(ContainerSize::Md)` | Shows the label once the trigger's container is that wide, 28 rem for `Md`, and the icon alone, named by the label, in a narrower one, such as a card on a phone or a slide-over. |
| `count_badge(Badge::new(12))` | A count on the trigger's corner, in the subtle tint of the badge's `color`, with the badge's `tooltip`. It is the [navigation's `Badge`](panel.md#navigation). |
| `tooltip("..")` | Text that shows while the pointer rests on the trigger or the trigger has the focus. On a disabled trigger, it gives the reason. |
| `visible(\|record\| ..)` | Hides the action on each record for which the closure returns false. |
| `disabled(\|record\| ..)` | Disables the action on each record for which the closure returns true. |
| `requires_confirmation()` | Asks the user to confirm before an action without fields runs. |
| `requires_password_confirmation()` | Runs the action only once the user has confirmed it's them recently (see [Requiring a password confirmation](#requiring-a-password-confirmation)). |
| `key_bindings([KeyBinding::new(Key::A)])` | Lets the keyboard run the action (see [Key bindings](#key-bindings)). |

`ActionSize`, `IconPosition` and `ContainerSize` live in `halogen::schema`. A container size measures the region that holds the trigger rather than the window, so one action reads the same in a page's header, a modal and a card (see [Layouts](fields.md#layouts)).

A disabled trigger that has a `tooltip` stays in the tab order and runs nothing. Its tooltip gives the reason, in a small popover that opens on hover, on a tap, or on Enter or Space, and assistive technology announces it as the trigger's description. A request that runs the action anyway, on a record where it is hidden or disabled, answers `403`.

A moderator marks a comment as spam with one click on an icon, whose tooltip says what the click does before they make it:

```rust,standalone_crate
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

A record action's trigger can take its words, its icon and its color from each record, so that one action reads as two opposite ones:

| Method | Gives, for each record |
|---|---|
| `label_with(\|record\| ..)` | The label, in place of `label`. The modal's heading follows it, unless the modal sets a heading of its own. |
| `icon_with(\|record\| ..)` | The icon, in place of `icon`. |
| `color_with(\|record\| ..)` | The color, in place of `color`. |
| `badge_with(\|record\| ..)` | The count badge, in place of `count_badge`, or `None` for no badge. |

These values travel in each record's state, beside the schema, while the schema keeps `label` as the action's fixed name, the one that a test's `assert_action_has_label` reads. The row's [patch](#showing-the-outcome-at-once) of an `optimistic` action travels the same way. Bulk, resource, page, user menu and form actions have no single record to read them from, so any of them that sets one of these methods panics while it is listed, and the panel doesn't boot.

With a single action, The Forge's editors pin a published post to the top of the home page, and unpin it:

```rust,standalone_crate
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

An action hides on every record whose `authorize` denies the user. Two options show it all the same, together with the reason why the user can't run it, and a third supplies that reason:

| Option | Shows |
|---|---|
| `authorization_tooltip()` | The action, disabled, with the denial's message as its reason, as every [disabled trigger](#triggers) gives one. |
| `authorization_notification()` | The action as usual. A click on it, or its key binding, shows the denial's message in a danger toast and runs nothing. |
| `authorization_message("..")` | The message of a denial that carries none, such as a policy's `false`, or that carries a status such as `404` in place of words. |

A denial without a message, and without an `authorization_message` to fall back on, keeps the action hidden, so no user meets a trigger that does nothing and explains nothing. A request that runs a denied action anyway answers `403`. Resource actions, page actions and [form actions](#form-actions) take the same three options. Feature, above, uses two of them: a writer sees it on their own published posts, and its toast tells them that an editor features posts.

### Requiring a password confirmation

Some actions change who may do what in the panel, and a colleague's unlocked laptop shouldn't be enough to run them. `requires_password_confirmation()` runs the action only for a user who confirmed it's them within the panel's `password_confirmation` timeout: three hours, as Laravel's `password.confirm` middleware keeps a confirmation, unless `Panel::password_confirmation(15.minutes())` sets another span. Every kind of action that runs on the server takes it: record, bulk, resource, page, user menu and form actions.

The policy decides who may run the action, and the confirmation decides only when. A run whose user hasn't confirmed recently runs nothing. A record action's run stops once it has found its record and authorized the action there, before the [rate limit](#rate-limits) counts it and before the input is validated, and every other kind stops at the same point of its own run. The panel then sends the browser to its confirm page, `{panel}/confirm-password`:

- The page asks for the user's password, or for a code or a passkey of their second factor once they turned one on (see [Multi-factor authentication](panel.md#multi-factor-authentication)). It allows 5 wrong answers a minute for a user from an address, under the panel's login rate limit for the address, and dispatches the security events `PasswordConfirmed` and `PasswordConfirmationFailed`.
- Once the user confirms, the page returns to the page that the run came from. A record action run from its resource's list opens its modal on the record again, through the URL that [Linking to an action](#linking-to-an-action) describes, so the user runs it on what they see now.
- A request that expects JSON, such as a script's, gets `423 Locked` instead of the visit.

The session keeps when its user confirmed, for that user alone, so a user who [acts as another](#acting-as-another-user) doesn't carry their own confirmation into the other's panel. A [Precognition](#modals-and-input) request runs nothing, so a modal validates its fields and moves through its steps without asking, and a [queued](#queued-actions) run's jobs go on under the confirmation of the request that queued them.

An admin of The Forge changes a colleague's role from the Staff list, since a role opens or closes whole desks of the panel. Their second factor confirms it's them, or their password while they have none, and the list then opens the modal again on the colleague:

```rust,standalone_crate
# use app::*;
use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Width};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::admin::resources::StaffResource;
use crate::models::{Role, User, UserPolicy};

#[derive(Action)]
pub struct ChangeRole;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeRoleInput {
    pub role: Role,
}

impl Action<StaffResource> for ChangeRole {
    type Input = ChangeRoleInput;

    fn definition(definition: ActionDefinition<User, ChangeRoleInput>) -> ActionDefinition<User, ChangeRoleInput> {
        definition
            .icon(Icon::ShieldUser)
            .schema((Select::new(ChangeRoleInput::role).enum_options().required(),))
            .fill(|member, _: &User| ChangeRoleInput { role: member.role })
            .modal_heading("Change their role")
            .modal_description("Their role decides what they can open and change in the panel.")
            .modal_submit_action_label("Change role")
            .modal_width(Width::Medium)
            .requires_password_confirmation()
    }

    async fn authorize(user: &User, member: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::change_role(user, member))
    }

    async fn handle(member: &mut User, _user: &User, input: ChangeRoleInput) -> laravel::Result<ActionResult> {
        member.update().role(input.role).await?;
        Ok(ActionResult::success("Role changed."))
    }
}
# fn main() {}
```

The Settings page's "Invite staff", a page action, asks the same of the admin who invites. In a test, `with_password_confirmed(&admin)` from `halogen::testing::ConfirmsPasswords` sends a request whose session confirmed just now, and a run without it answers `423` (see [Testing](testing.md#security-events)).

### Key bindings

`key_bindings` lets the keyboard run an action wherever its trigger shows: in a page's header, or on the table row that holds the focus. Pressing the key does what clicking the trigger does, so an action with a modal opens its modal.

A binding is a key on its own, `KeyBinding::new(Key::A)`, or a key with the platform's primary modifier, `KeyBinding::primary(Key::P)`, which is ⌘ on Apple devices and Ctrl elsewhere. `.alt()` and `.shift()` add those modifiers, as in Publish's `KeyBinding::new(Key::P).alt().shift()`. An action may have several bindings, and any of them runs it. `Key` and `KeyBinding` are in `halogen`; a `Key` is a letter, a digit, Enter, Backspace, Delete, `,`, `.` or `/`.

The schema and the boot's reports write a binding in a single form: its modifiers in the order `mod`, `alt`, `shift`, then its key, joined by `+`, as in `mod+shift+p` or `alt+shift+p`. Spaces separate an action's bindings, as in `p mod+shift+p`, and Shift with `/` is written `?`, the character that it types. `KeyBinding` writes this form through `Display` and reads it through `FromStr`.

The browser matches each kind of key in its own way:

- A letter or a digit matches by its physical key, so Publish's `alt+shift+p` works on keyboards for other alphabets, and on a Mac, where ⌥ changes the character that P types.
- `?` matches whichever keys the keyboard's layout uses to type it.
- `,`, `.` and `/` match only by the character that they type, which Alt and Shift change: ⌥, types `≤` on a Mac, and Shift with `,` types `<` on a US layout. The boot refuses these keys with Alt, and `,` or `.` with Shift, in a message that links the browser library's issue, [vercel-labs/ui#1974](https://github.com/vercel-labs/ui/issues/1974), and lifts the refusal once a release of the library matches them.

A character key without ⌘, Ctrl or Alt, with or without Shift, is a single-key shortcut, which doesn't run while the focus is in a field. Each user can turn single-key shortcuts off in the shortcut sheet, for speech input or against stray presses, and the browser keeps that choice across logins. An action bound both to a single key and to a combination keeps the combination while single keys are off. A binding with ⌘, Ctrl or Alt runs inside a field as well.

The panel keeps two shortcuts for itself:

- `?` opens the keyboard shortcut sheet, which lists the panel's shortcuts, the page's, those of the row that had the focus when the sheet opened, marked as that row's, and the keys that move between a table's rows.
- ⌘K or Ctrl+K opens the command palette, as the search field in the bar above the page does. The palette lists the records that the user opened most recently, Create on a list where the user may create, those of the page's header actions that have key bindings, and the pages of the navigation.

At boot, the panel checks every page's bindings, and refuses to start, with a report that names the actions, when:

- two actions of one page share a binding. A list page holds its rows' actions and its header's, while the create, edit and View pages, and every schema page, custom page and dashboard, hold their header's;
- an action claims a shortcut that belongs to the panel: `mod+k`, the command palette's, `?`, the shortcut sheet's, or `mod+s`, which saves the form on the create and edit pages;
- Enter is bound without ⌘, Ctrl or Alt, since Enter alone also presses the focused button;
- a binding puts Alt on `,`, `.` or `/`, or Shift on `,` or `.`, which the browser can't match on every keyboard;
- a bulk action declares a binding, since it runs on a selection rather than on one record. Form actions can't declare one either: their definition refuses bindings while the form is built.

## Modals and input

An action whose `Input` is `()` runs as soon as the user clicks its trigger, or once they confirm when its definition calls `requires_confirmation()`. An action that collects input names a struct that derives `halogen::Input`, `Serialize` and `Deserialize`. The derive gives each field of the struct a typed key, such as `PublishInput::published_at`, and the modal's [fields](fields.md) take those keys in `schema((..))`, as a resource's form fields take a model's columns.

The server validates the input by the fields' rules, as it validates a create form, decodes it into the struct and passes it to `handle`. A value that doesn't decode becomes its field's error. When a run fails, the modal stays open with the fields' errors or the error's toast, so the user corrects the input and sends it again.

A modal's fields behave as a form's do, conditions included, within a few limits, and the panel doesn't boot when a modal breaks one:

- No field can be `unique`, since an input has no table to check against.
- A relationship select offers what the resource's form offers in its select of the same column and title, so the two share one scope and one policy, and the resource's form must hold that select. Page and user menu actions belong to no resource, so their modals hold no relationship select.
- A modal holds neither a [live field](fields.md#live-fields) with `after_state_updated` nor a [form action](#form-actions), since a resource's create and edit forms are the only forms that send their state to the server.
- Neither a bulk action's modal nor a user menu action's holds a [file field](#file-fields), because those runs take no uploads.

A modal's fields lay out by the modal's own width, as a section's do by its own (see [Layouts](fields.md#layouts)): a form with `columns(2)` sets two fields side by side in a modal of `Width::TwoExtraLarge` and stacks them in a narrower one or on a phone, with no setting of the action's. A modal starts its repeaters as a create form does: with `min_items` blank items, or `default_items` when that is more, so the modal of The Forge's "Add speakers" opens on one speaker to fill in (see [Adding and deleting items](fields.md#adding-and-deleting-items)).

The endpoint of every action answers [Precognition](https://laravel.com/docs/precognition) requests. The server authorizes such a request as it would authorize the run, validates the whole input or only the fields that the request names, and stops before `handle`, answering `204` when the input is valid. The modal sends one before it moves to a wizard's next [step](#steps), and before it opens a [footer action](#footer-actions). A Precognition request runs nothing, so it doesn't count against the action's [rate limit](#rate-limits) and never asks for a [password confirmation](#requiring-a-password-confirmation); Precognition requests have a throttle of their own instead, 60 a minute for each user.

On a panel with [`unsaved_changes_alerts()`](panel.md#requests-and-writes), a modal whose fields the user changed asks whether to discard the changes before it closes, through Cancel, Escape, the close button or a click outside. Leaving the page asks as well, as it does from a form.

### Shaping the modal

Before the user commits, the modal tells them what the action does and what it runs on. The definition shapes it with these methods:

| Method | Sets | Default |
|---|---|---|
| `modal_heading` | The heading | The action's label, followed by the record's title for a record action, as in Publish “Hello”, or by the selection for a bulk action, as in Approve (3 comments) |
| `modal_description` | The text under the heading, such as what the action changes | "Are you sure you would like to do this?" in a confirmation, which is a modal without fields, content or footer actions, and where this text is the message to which the alert dialog points assistive technology. Any other modal has none, and says nothing beyond its heading and its button. |
| `modal_submit_action_label` | The label of the button that runs the action | The action's label, so the button says what it does |
| `modal_icon` | The icon beside the heading | A warning sign for a danger action, and none for any other, so a warning means what it says |
| `modal_icon_color` | That icon's color, such as `Color::Success` for an approval | The action's own color |
| `modal_width` | The widest the modal grows, as a `halogen::Width` | `Width::Medium` for a confirmation or a slide-over, `Width::TwoExtraLarge` for a modal with fields, content or footer actions |
| `modal_alignment` | How the icon, the heading, the description and the buttons align, as a `halogen::schema::Alignment` | Centered in a modal of `Width::Small`; elsewhere, the header at the start and the buttons at the end |
| `sticky_modal_header`, `sticky_modal_footer` | Keeps the heading, or the buttons, in view while the body scrolls | The whole dialog scrolls as one |
| `without_closing_by_clicking_away()` | Keeps the modal open when the user clicks outside it, for a form that would be costly to fill in twice | A click outside closes it. Escape, the close button and Cancel always do. |
| `slide_over()` | Opens the modal as a panel that slides in from the side of the page, with room for a long form and with its heading and buttons always in view | A dialog |
| `slide_over_position` | The side from which a slide-over enters, `SlideOverPosition::Start` or `End`, both of which follow the page's writing direction | The end |

The schema carries every modal's width, the default included, so each renderer sizes it alike. `modal_width` takes the sizes of the panel's [content width](panel.md#layout), from `Width::Small` to `Width::SevenExtraLarge`, and `Width::Full`. From the window's `sm` breakpoint up, 40 rem, a modal is a dialog centered in the window; below it, as on a phone, every modal except a slide-over opens as a sheet from the bottom of the screen, as wide as the window. The modal's buttons sit in one row, and those that don't fit move into a "More" menu, so a long footer never wraps onto a second line.

A meetup's organisers add guest speakers to its lineup in a slide-over, which stays open after a stray click beside it, because a list of speakers is tedious to type a second time:

```rust,standalone_crate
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

The slide-over is `Width::Medium`, 28 rem, which holds two columns of 14 rem, so each speaker's name and topic sit side by side; on a phone, the same items stack.

The button that runs the action takes the action's color as its fill, so a `Color::Danger` action has a solid red button. Where the focus lands depends on the modal:

- A confirmation focuses its button, so that Enter runs what the user asked for. A danger action's confirmation focuses the heading instead, so that Enter never deletes anything that the user hasn't read about yet.
- A modal with fields puts the focus on its heading, unless one of the fields sets `autofocus()`, so the user reads what the modal is for before reaching the first field.
- A modal with nothing to fill in, such as Approve's, which only shows the comment, behaves as a confirmation: a moderator approves the comment that has the focus with `A`, then Enter.

The built-in deletes write their own modals: a heading such as "Delete “Hello”?", a description of what the delete removes, and a button that reads "Delete post" or "Delete 3 posts". On a resource that [soft-deletes](#soft-deletes) its records, the delete asks nothing, since its toast offers to take it back.

### Opening on the record

A record action's modal can show the record that it opens for. As the modal opens, the page loads what it shows of the record through a partial reload of the page's `actionModal` prop. The server authorizes that request as it would authorize the run, so a user who may not run the action on the record gets the run's `403`, as a danger toast where the modal would have opened. The record may have changed in the meantime, so the page loads it again every time the modal opens.

| Method | Shows |
|---|---|
| `fill(\|record, user: &User\| Input { .. })` | The input that the fields start from, in place of their defaults. A relationship select shows the label of the record that it starts on, and a field that the user may not see receives nothing. |
| `modal_heading_with(\|record\| ..)` | The heading, worded for the record, in place of `modal_heading`. |
| `modal_description_with(\|record\| ..)` | The text under the heading, worded for the record, in place of `modal_description`. |
| `content(Infolist::new().components((..)))` | The record's entries, read-only, above the fields, as the View page shows its infolist (see [Entries](entries.md)). The modal shows them as it opens, so the infolist can't hold a lazy section, and one that does panics while the definition is built. |

The user that `fill` receives is the resource's user type, which the panel checks at boot. Bulk, resource, page and user menu actions have no single record to show, so the panel refuses to boot when one of them sets these methods.

Handing a post to another writer opens the modal on the post's current author, among the staff that the author select of the post form offers:

```rust,standalone_crate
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

### File fields

A [`FileUpload`](fields.md#uploads) in a modal uploads as one in a form does: each file on its own, to `{panel}/uploads`, as soon as the user picks it, checked against the field's rules, and answered with a token that the modal submits in the file's place. That token belongs to the action alone. It binds to the session, to the resource and the action or to the page and the action, and to the field's path, such as `slides` or a repeater item's `speakers.photo`, so neither the resource's form nor another action can take it.

An upload asks the same questions as the run:

- For a record action or a resource action, the user must be one to whom the record offers the action, or who may run an action that runs on no record, and whom the action's `authorize` admits. A [footer action's](#footer-actions) upload, named like its run, as in `publish.schedule-post`, checks each action along the way.
- For a page's header action, the user must be allowed to open the page, and the action's `authorize` must admit them.
- The user must see and be able to change the field, through its `visible_to` and `editable_by`, or the upload answers `403`; a path that names none of the modal's file fields answers `404`.

A modal starts empty, so its file fields submit fresh uploads alone, and any other value, such as a stored file's path, is the field's `422`. The run checks each file against the field's rules again, in case they changed since the upload, and copies it to the field's disk and directory under a random name of its own before `handle` receives the stored paths. A field with `store_file_names_in` gets the names that the files had on the user's computer, which the run writes itself from the uploads, whatever the input holds. The run keeps its copies once `handle` succeeds, after its write transaction commits when it has one, and deletes them when it fails, so the user can send the same uploads again.

Uploads belong to the actions on a resource's list and record pages, and to the header actions of a schema page, a custom page or a dashboard. A bulk action and a user menu action take none, and a file field in their modals keeps the panel from booting. A relation manager's actions take none either: they show their file fields locked, and a run that submits files to one fails. In the rows of a [table widget](panel.md#table-widgets), a record action's file fields show locked too, so the user uploads from the resource's own pages. [Files and rich content](fields.md#files-and-rich-content) covers the field's rules, images and storage.

After an evening, The Forge's "Upload slides" adds the speakers' decks to the meetup, and keeps the file names that the speakers gave them:

```rust,standalone_crate
# use app::*;
use std::collections::BTreeMap;

use halogen::form::{FileUpload, Hidden};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, MeetupPolicy, User};

#[derive(Input, Serialize, Deserialize)]
pub struct UploadSlidesInput {
    pub slides: Json<Vec<String>>,
    #[serde(default)]
    pub slide_names: Json<BTreeMap<String, String>>,
}

#[derive(Action)]
pub struct UploadSlides;

impl Action<MeetupResource> for UploadSlides {
    type Input = UploadSlidesInput;

    fn definition(
        definition: ActionDefinition<Meetup, UploadSlidesInput>,
    ) -> ActionDefinition<Meetup, UploadSlidesInput> {
        definition.icon(Icon::Presentation).schema((
            FileUpload::new(UploadSlidesInput::slides)
                .disk("public")
                .directory("slides")
                .accepted_file_types(["application/pdf"])
                .max_size_kb(20_480)
                .required()
                .max_files(8)
                .store_file_names_in(UploadSlidesInput::slide_names),
            Hidden::new(UploadSlidesInput::slide_names),
        ))
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    // `slides` holds the stored paths, and `slide_names` their names, which the run wrote itself.
    async fn handle(meetup: &mut Meetup, _user: &User, input: UploadSlidesInput) -> laravel::Result<ActionResult> {
        let mut slides = meetup.slides.0.clone();
        slides.extend(input.slides.0);
        let mut names = meetup.slide_names.0.clone();
        names.extend(input.slide_names.0);
        meetup.update().slides(Json(slides)).slide_names(Json(names)).await?;
        Ok(ActionResult::success("Slides uploaded."))
    }
}
# fn main() {}
```

### Steps

`steps([..])` splits a long modal into a wizard of `halogen::form::Step`s, which the user fills in one after another. It takes the place of `schema((..))`: a modal has one or the other, and a definition that sets both panics while it is built. "Next" sends the step's fields to the action's endpoint as a Precognition request, and moves on once they are valid; the last step runs the action. The row of steps keeps its place when a step shows errors. The modal keeps its current step to itself, out of the page's URL, and starts from the first step each time it opens. Every kind of action that has a modal can have steps.

From a venue's View page, The Forge's organisers plan a meetup in two steps: what the evening is, then when it runs, with its end after its start. The meetup takes the venue's capacity, and its edit page then opens for the remaining details:

```rust,standalone_crate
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

The venue resource places it in its View page's header: `view_header_actions` returns `actions.add::<ScheduleMeetup>().add::<EditAction>()`.

### Footer actions

`extra_footer_action::<A>()` puts another record action beside the modal's submit button, which the user runs in place of this one. A click on it first validates this modal's input with a Precognition request, then opens `A`'s modal over this one, starting from what `A`'s `FooterAction::fill` makes of that input.

- When `A` runs, it closes both modals.
- When `A`'s modal closes without a run, this modal is as the user left it, and the focus goes back to `A`'s button.
- `A` is authorized by its own `authorize`, and runs at its parent's endpoint under a combined name, such as `publish.schedule-post`.
- `A` may have footer actions of its own, but a modal that would offer one action twice panics while it is built.

Publish's modal offers "Schedule instead", which puts the post on the editorial calendar at the time entered in Publish's modal, rather than publishing it straight away:

```rust,standalone_crate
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

Publish's definition offers it with `.extra_footer_action::<SchedulePost>()`. A footer action whose `FooterAction` names an input other than its parent's, or a resource other than its parent's, fails to compile.

### Linking to an action

When the URL of a list page names one of its record actions and a record, as `/admin/posts?action=publish&record=12` does, the page authorizes the action on the record and then opens its modal there, as [Opening on the record](#opening-on-the-record) describes. A user who may not run the action there gets the refusal as a toast, without a modal. An action without a modal never runs from a URL, so a link alone can't run anything. A record's edit and View pages open their header actions the same way. The page then drops both parameters from its URL, so the modal opens only once. The confirm page of a [password confirmation](#requiring-a-password-confirmation) returns to the list through such a URL, so the modal of the action that asked for it opens again on its record.

The resource's `action_url::<A>(&key)` builds that URL, typed by the action and by the record's key, for instance for a notification's link. A post's reviewer finds "Review now" among their notifications, and it opens Publish on the post:

```rust,standalone_crate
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

What the user sees once a run ends comes from the `ActionResult` that `handle` returns:

| Result | Shows |
|---|---|
| `ActionResult::success("Published.")` | A success toast, from a title or from a whole `Notification`. |
| `ActionResult::danger("Nothing to send.")` | A danger toast, for a run that did none of what the user asked, such as a delivery that was refused. |
| `ActionResult::notify(notification)` | The notification, with whatever status it has, such as a warning about something that the run came across. |
| `ActionResult::none()` | No toast. A [schema page's](panel.md#schema-pages) `submit` shows "Saved." in its place. |
| `ActionResult::download(download)` | A file that the browser saves while the page stays as it is (see [Downloads](#downloads)). |
| `ActionResult::partial(completed, incomplete)` | A warning toast that lists the steps that the run finished and those it didn't (see [Partial work and data](#partial-work-and-data)). |

A result then says where the run leads, with `redirect` and its kin (see [Leaving the page](#leaving-the-page)), and may offer another record action under its toast to take the run back, with `undo::<A>()` (see [Undoing with another action](#undoing-with-another-action)).

A toast is a `Notification`. `Notification::new` starts one from a title, and these methods fill it in:

| Method | Gives the notification |
|---|---|
| `body("..")` | Text under the title, shown as written, such as a post's title. |
| `markdown_body("..")` | Markdown under the title, with GitHub's tables and strikethrough, as in `"The link in it confirms **mai@example.com**."`. The server renders it into HTML that keeps only the elements and link schemes that a [rich editor's](fields.md#files-and-rich-content) content keeps, so a body built from what users wrote can't run script in the panel. |
| `status(Status::Success)` | Its status, `Success`, `Warning`, `Danger` or `Info`, the default, which sets its icon and the icon's color. |
| `icon(Icon::..)`, `icon_color(Color::..)` | An icon, and its color, in place of the status's. |
| `color(Color::Info)` | A background tinted in one of the panel's colors, which a notification otherwise lacks, so that a toast that matters stands out from the stack. |
| `duration(duration)` | How long the toast shows before it closes on its own, in place of the panel's usual time. |
| `persistent()` | A toast that stays until the user dismisses it, as The Forge's "Published." toast from Publish does, with its "View post" link. |
| `actions([..])` | [Actions](#notification-actions) under the body: links, and runs of record actions. |

`body` and `markdown_body` replace each other, so whichever is called last wins.

An action's result is one of three ways for a notification to reach the user. `send()` shows it as a toast from anywhere in a request (see [Toasts](#toasts)), and `send_to_database(&user).await` stores it among the user's [database notifications](panel.md#database-notifications), whose drawer shows it as a toast would, with its Markdown body and its actions. The Forge stores one to tell a contributor that an editor published their post.

### Toasts

One response can carry several toasts, of which an action's result is only one. `Notification::send()` adds a toast to the page that the response leads to, from anywhere in the request: a resource's hook, a listener, a schema page's `submit`. The page shows every toast that the request sent, in the order in which they were sent, so a hook's toast appears beside the save's own. After The Forge's subscribers' `after_create` hook mails a pending reader the link that confirms their address, it tells the community team so, beside the create's "Created.":

```rust,standalone_crate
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

`send` shows a toast only when the request's response leads to a page. Anywhere else, such as in a queued import's job, which runs the resource's hooks one row after another, no page would show it, so `send` does nothing there. A notification whose actions fail the check of their URLs fails to send, and shows nothing.

The toasts stack at the place that the panel's `notifications_position` sets (see [Errors and breadcrumbs](panel.md#errors-and-breadcrumbs)). On a create or edit page, they rise above the form's sticky bar of buttons rather than over it, so Save stays in reach while a toast shows. The application's own React components push to the same stack with `toast` from `@halogenhq/react`, which takes the shape of a notification, as in `toast({ status: 'success', title: 'Rescheduled' })` (see [React components](plugins.md#react-components)).

### Notification actions

`actions([..])` places `NotificationAction`s under a notification's body. Each one starts from its label, whose kebab case gives its name, and shows as a link unless `button()` or `icon_button()` asks otherwise; `icon`, `color` and `tooltip` shape it as they shape every [trigger](#triggers). What it does comes from these methods:

| Method | Does |
|---|---|
| `url(url)` | Opens a link, such as "View post". A URL that is neither relative nor of the `http`, `https`, `mailto` or `tel` scheme keeps the notification from sending, and the renderer leaves such an action out as well. |
| `open_url_in_new_tab()` | Opens the link in another tab, and keeps the panel's page open. |
| `run::<CommentResource, Approve>(&comment.id)?` | Runs a record action on a record, as the record's own trigger does, without a modal. |
| `close()` | Closes the toast once the user picks the action. Picking a link, or an action with neither a URL nor a run, closes it in any case. |
| `mark_as_read()`, `mark_as_unread()` | Marks a database notification as read or unread once the user picks the action, before the link opens or the run is sent. |

`run::<R, A>(&key)` posts to the record action's own endpoint, `{panel}/{resource}/{key}/actions/{name}`, so the run goes through every step of a [record action's run](#record-actions): the resource's scope, `authorize`, `visible` and `disabled`, the [password confirmation](#requiring-a-password-confirmation) when the action requires one, and the action's [rate limit](#rate-limits). It answers with the action's toast and redirect. A user whom the action refuses on that record gets the refusal's toast, and the record stays as it was. A notification has no modal, so `A` collects no input: the compiler accepts only an action of `R` whose `type Input` is `()`. The run names `R` beside `A`, as a test's `call_action::<R, A>` does, because one action may serve several resources. `A` must be one of the actions that `R` lists, or its endpoint answers `404`. The URL comes from the panel of `R`'s users, so `run` fails when that panel isn't registered. After a run, the toast stays on the page unless the action says `close()`.

When a moderator adds a comment that a reader sent in by email, the toast that confirms it could offer to approve the comment, and close itself in the same click:

```rust,standalone_crate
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

A database notification's actions work in the drawer as they do in a toast (see [Database notifications](panel.md#database-notifications)), and one of its links can open an action's modal on a record, through the URL that [Linking to an action](#linking-to-an-action) builds. The panel's own toasts use the same buttons to offer an [undo](#undoing-a-run).

### Leaving the page

A run leaves the user on the page from which the action ran, unless its result sends them elsewhere:

| Method | Goes |
|---|---|
| `.redirect(url)` | To another page, through an Inertia visit, as "Schedule a meetup" opens the meetup's edit page with `.redirect(MeetupResource::url(ResourcePage::Edit(&meetup.id))?)` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). |
| `.redirect_external(url)` | To another site, through a full page load with `inertia::location`, such as a payment provider's checkout. |
| `.open_in_new_tab()` | Opens the redirect's URL in another tab, while the current page stays and shows the run's toast. |

A redirect to the list that the run came from keeps the list's search, filters and page, and leaves out the `create` or `edit` that opened a [simple resource's](resources.md#simple-resources) modal, which the run closed.

A full page load or another tab goes only to a URL that is relative or of the `http`, `https`, `mailto` or `tel` scheme, as a notification's links do. Any other URL, such as a `javascript:` URL, which could run script in the panel, fails the run with a `500` and leaves the page as it was. A [form action](#form-actions) and a schema page's `submit` can only visit a page, so a full page load, another tab or a download fails their run with a `500` as well.

### Downloads

A record action whose definition calls `downloads()` answers with a file, which `ActionResult::download` takes as a `laravel::http::Download`: bytes that the action holds already, through `Download::new`, or a file written as it is sent, through `Download::stream` or `Download::try_stream`. An Inertia visit can't make the browser save a file, so the run takes two requests, as the [export](#the-export-and-the-import) does:

1. The trigger's request authorizes the action on the record and validates the modal's input, as every run does, then answers with a signed link to the file, which works once, within five minutes, and only for the user who ran the action.
2. The browser follows the link and saves the file, while the page stays where it was and the modal closes. The link's request reads the record again, authorizes the action, applies its [rate limit](#rate-limits), runs it and streams back the file that `handle` returns. No toast follows a download.

A second visit to the link, a visit by another user, or one through another resource's URL answers `404`. Only the link's run counts against the rate limit and dispatches `ActionRan`. An action that answers with a file without declaring `downloads()`, or that declares it and answers without one, fails its run with a `500`.

Only record actions download. The panel refuses to boot when a bulk action declares `downloads()`, and the run of any other kind of action that answers with a file fails with a `500`. A [nested resource's](resources.md#nested-resources) action can't download either, since the link would name the resource without its parent record, so its run fails with a `500` too. `ExportBulkAction` saves a file of the selection without breaking these rules, because the export's own endpoint writes the file rather than a run (see [The export and the import](#the-export-and-the-import)).

From the staff list, The Forge's admins download what the magazine owes a freelance writer, as a statement whose rows stream out as they are read:

```rust,standalone_crate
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

In The Forge itself, the statement quotes each line with the `csv` crate, because a post's title may contain a comma.

### Partial work and data

Some actions do useful work before a later step fails, such as an issue mailed to its readers whose post to a partner's feed fails afterwards. A success toast would hide the failure, and a danger toast the work, so `ActionResult::partial(completed, incomplete)` reports the steps themselves. Each step is a label, or an `ActionStep` that also gives the reason why it didn't finish. The panel shows a warning toast, never a success, titled "Done in part", whose body lists both kinds, as in "Done: Emailed the readers. Not done: Posted to the partner feed (The feed is down).". `halogen::testing` asserts that warning with `assert_partial()` (see [Testing](testing.md#actions)).

```rust,standalone_crate
# use app::*;
use halogen::ActionResult;
use halogen::action::ActionStep;

fn sent() -> ActionResult {
    ActionResult::partial(
        ["Emailed the readers"],
        [ActionStep::new("Posted to the partner feed").reason("The feed is down")],
    )
}
# fn main() {}
```

A result can also carry the action's application data beside its presentation. `data(value)` takes any `Serialize` value, such as the time at which a post went out, as in `ActionResult::success("Published.").data(post.published_at)`. The panel's toast, redirect and download never show it, while the interfaces that read a run's outcome rather than its words return it. A value that doesn't serialize fails the run with a `500`.

## Bulk actions

A bulk action runs on the records that the user selected in a list, one record at a time. It implements `BulkAction<R>` as a record action implements `Action<R>`, except for its `handle`, which returns `laravel::Result<()>` for its one record and takes the input by reference, since the panel validates the input once for the whole run. The resource lists it in `toolbar_actions`, alone or in a `BulkActionGroup`, and a [relation manager](#in-a-relation-manager) lists one that implements `BulkAction` for it in its own toolbar:

```rust,standalone_crate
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

The panel authorizes every selected record on its own. A record that `authorize` denies, on which `visible` hides the action or `disabled` disables it, is rejected, and the run moves on to the next one. A row can be selected at all only when it allows at least one of the table's bulk actions.

The run loads the selection 100 records at a time. On a panel that wraps its writes in transactions, each record gets a transaction of its own: the run reads the record again, locks it and authorizes it again, then calls `handle`, and the record dispatches `halogen::events::BulkActionRan`. A record whose run fails leaves the others written. A run during the request stops between two records once it has gone on for 20 seconds, well within the timeout that a proxy commonly gives a request, and counts the records it didn't get to as not attempted; a selection too long for that runs on the queue instead (see [Queued actions](#queued-actions)). The toast then sums the run up: a success when the action ran on every selected record, a warning when it didn't on some, and a danger when it ran on none.

The selection stays after a run, so another bulk action can run on the same records, unless the action calls `deselect_records_after_completion()`. A Precognition request to a bulk action's endpoint validates the input once, whatever the selection holds. A bulk action's modal can't hold a [file field](#file-fields), since the run takes no uploads, and the action can't [download](#downloads) a file; `ExportBulkAction` writes the selection's file through the export's own dialog instead (see [The export and the import](#the-export-and-the-import)).

### The selection bar

A list's toolbar holds, in one row, its search, the toolbar's actions that run on no record, such as the export, its Filters button and its View button (see [Layout](filters.md#layout)). Its bulk actions show nowhere until the user selects a row, so the toolbar never offers a button that can't run yet. A click on a row's checkbox selects it, and a shift-click selects every row between the row clicked last and this one (see [Selecting records](columns.md#selecting-records)). The selection holds across the list's pages and through its polling, so the user can gather rows from several pages. A change to the list's search, a column search, a filter or the tab clears it, since the rows that it held were picked from a list that has changed.

As soon as a row is selected, the selection bar takes the toolbar's place:

- The bar takes the toolbar's row and is exactly as tall, so the rows never shift as the user selects one, and it gives the row back once the selection is cleared.
- It counts the selection, and its Clear button, a cross at its end, deselects every row and returns the focus to the table.
- Once the whole page is selected, it offers to select every record that the list matches, when the list knows how many records it matches, they are more than the page shows, they fit under the table's [`max_selectable_records`](columns.md#selecting-records), and the table doesn't keep to the page with `select_current_page_only()`. A row unticked after that leaves the match, and the bar counts what remains, as in "498 of 500 comments matching are selected."
- It holds the bulk actions in a toolbar of their own, in the order of `toolbar_actions`, as buttons while they fit and in a "More" menu once the bar has no room for them, so the actions that a resource lists first stay one click away on any width.
- An action that [requires versions](#each-records-outcome) runs on the rows as the user saw them, and only the page's rows carry versions, so it stays disabled while every matching record is selected, with the reason "Runs on the selected rows only."

A bulk action's modal says which selection it runs on, as in "Approve (3 comments)", and the bulk delete's button gives the count: "Delete 3 comments".

The Forge's moderators clear the comments queue from a phone this way: they tick the first comment of a spam wave and shift-click its last, and Approve, with Mark as spam and Delete in the bar's More menu, waits where the search stood.

### The selection

The page sends the selection to the action's endpoint, `{panel}/{resource}/bulk-actions/{name}`, as JSON beside the modal's `input`, in one of two shapes:

| Selection | Holds |
|---|---|
| `{ "keys": [..] }` | The route keys of the rows that the user ticked, on any of the list's pages. |
| `{ "all": true, "except": [..] }` | Every record that the list matches, but the rows that the user unticked after selecting every match. The run's query string carries the list's search, its column searches (`search_columns[name]`), its filters and its tab, as the list sends them; its sort and page play no part. |

The server resolves either shape to route keys, within the resource's `query` scope, before it authorizes a single record. A key of `except` that the scope doesn't hold, or that isn't a key at all, is ignored, so a run never tells whether such a record exists. A selection of more records than the table's [`max_selectable_records`](columns.md#selecting-records), 1,000 unless set, runs on none of them, and a danger toast gives the maximum, as in "Select at most 500 records at once." on the comments queue. The selection bar keeps under that limit, and any other client meets the same refusal, so no hand-made request runs an action on a million records.

The Forge's support team unsubscribes every reader whose address bounced, but for two whose mail server is being fixed: they filter the subscribers by their bounced status, select every match, untick the two, and run Unsubscribe. An Email search narrows the list in the same way: it clears the rows ticked before it, and a run on every match of the search but one reaches the search's other matches alone. `halogen::testing` runs such a selection with `call_bulk_action_on_matching_except::<SubscriberResource, UnsubscribeSelected>([kept.id, other.id], ())`, after the test request's `filter` and `search`, while `call_bulk_action_on_matching` runs one on every match and `call_bulk_action` one on its keys (see [Testing](testing.md#actions)).

### Each record's outcome

Every bulk run ends with a `BulkOutcome`, which holds a `RecordOutcome` for each selected route key, in the order of the selection, with the record's title wherever the run found the record:

| Outcome | When |
|---|---|
| `Succeeded` | The action ran on the record, and its writes stay. |
| `Rejected(reason)` | The action didn't run on it: its key is invalid or outside the resource's scope, `authorize` denied it, with the denial's message, `visible` hid it or `disabled` disabled it, the record changed since the user selected it, or `handle` returned `Err(Skip("not ready".into()).into())`. |
| `Failed(reason)` | `handle` failed on it, and its writes rolled back: `Err(Fail("the mail server refused it".into()).into())` gives the reason, and any other error fails it without one. |
| `NotAttempted(reason)` | The run didn't reach it, or rolled it back with the rest of an [atomic](#all-or-nothing) run that failed on another record, for that record's reason. |

The toast is drawn from these outcomes. Its title counts the run, as in "Publish selected: done for 1, skipped 3.", and its body groups the records that the run didn't write by outcome and reason. It names them by their titles, up to three and how many more, or counts them where the run didn't find each one: "Draft skipped: not ready. 2 skipped." Two options give the toast a title of your own in place of the count, while its body still lists the groups under it:

| Method | Titles the toast |
|---|---|
| `success_notification_title("..")` | When the run wrote every selected record |
| `failure_notification_title("..")` | When the run didn't write some records |

The page also receives the outcome in the flash, as `bulkOutcome`, for anything that reads a run's outcome instead of its toast. `halogen::testing` reads it with `bulk_outcome()`, and checks one record's with `assert_outcome(key, Outcome::Rejected)` (see [Testing](testing.md#actions)).

`requires_version()` makes a bulk action run on the selected records as the list showed them. The list's `recordVersions` prop holds the version of each row that such an action may select, the run sends back the versions of the selected rows, and a record whose version changed since then is rejected before `handle`, as "changed since you selected it". A selection of every matching record holds no versions, so the run refuses it with a danger toast, "Select the records on this page: this action runs on the records as you saw them.", and the selection bar disables the action while that selection lasts.

The Forge's "Publish selected" requires versions. Run on four posts, of which the author may publish two, one of those still a draft, it shows "Publish selected: done for 1, skipped 3." over "Draft skipped: not ready. 2 skipped.". A post that its writer rewrote after the editor selected it is skipped as "changed since you selected it".

### All or nothing

`atomic()` runs a bulk action on every selected record or on none of them. The whole run takes one transaction, with a savepoint for each record inside it. A `Skip` rolls back its own record's writes alone, while a `Fail`, or any other error, rolls back the whole run: the record that it came from fails, and every other record of the run, whether written already or not reached yet, is not attempted, for the same reason. On two meetups whose second has a full lineup, the toast reads "Rust Hanoi not attempted: Rust Saigon's lineup is full. Rust Saigon failed: Rust Saigon's lineup is full." The action makes this promise, so it takes its transaction even on a panel whose other writes run without one (see [Requests and writes](panel.md#requests-and-writes)). Only bulk actions can be atomic or title their toast, so a record action that sets `atomic()` or a notification title panics while it is listed. A resource over a [record store](resources.md#a-resource-over-a-store) has no transaction to hold such a promise, so an atomic action's run fails there and writes nothing.

A touring speaker joins every selected meetup of The Forge's or none of them, because a tour is announced whole. A meetup whose lineup the speakers would take past eight fails the whole run:

```rust,standalone_crate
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

A bulk collection action handles the selected records together, in one call, such as a single email to every selected reader. It implements `BulkCollectionAction<R>`, and a resource lists it with `add_collection::<A>()`, in its toolbar or in a `BulkActionGroup`. Its `handle` receives every selected record on which the user may run it, and returns an `ActionResult`, whose toast and redirect take the place of the panel's count; when the result shows no toast of its own, the toast counts the records.

The panel resolves the selection and authorizes each record as it does for a bulk action, under the same limit. It then reads the allowed records again, locks them, authorizes them once more and calls `handle` once, inside one transaction when the panel wraps its writes in them. Each record dispatches `BulkActionRan` with what `handle` changed in it, and an error from `handle` inside that transaction rolls every record back. A collection action already runs once for the whole selection, so one that sets `atomic()` panics while it is listed. `halogen::testing` runs one on the records whose route keys it receives, as in `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>([reader.id], input)` (see [Testing](testing.md#actions)).

The Forge's community team writes to a selection of readers in one go, with one email that copies them all blind:

```rust,standalone_crate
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

A record action can read the rows that the user selected as well, for work that carries something from one record to others, such as copying a post's category to the posts selected beside it. `access_selected_records(CopyCategoryInput::posts)` names a field of the input, a `Vec` of the model's route key type, which receives the keys of the selected rows whenever the action runs from a row. A field of any other type fails to compile.

The run drops every key outside the resource's `query` scope, and answers `422` when the list is longer than the table's `max_selectable_records`. A page's header has no selection, so the field arrives empty there. In a row, an action that reads the selection stays disabled, with the reason "Select records first.", until the user selects some rows.

Selecting a record authorizes nothing on it, so `handle` must ask the policy about each record that it writes. For such an action, [`selectable()`](columns.md#selecting-records) gives checkboxes to a table whose records no bulk action could select. The Forge's editors move a series to another section by selecting its posts and copying the category of one of them:

```rust,standalone_crate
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

In a test, `halogen::testing` receives the selection in that field of the input: `call_action::<PostResource, CopyCategoryToSelected>(&post.id, CopyCategoryInput { posts: vec![2, 3] })` (see [Testing](testing.md#actions)).

## Queued actions

`queued()` runs an action on the queue rather than during the request, for work that takes longer than a page should wait, such as a bulk action over a whole list or one that calls a slow service. The Forge's editors unsubscribe readers this way, and send an issue of the newsletter to its subscribers:

```rust,standalone_crate
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// Stops sending the newsletter to the selected readers, a chunk of them at a time on the queue, each
/// of which the policy checks again, so an editor can select the whole list and cancel it as it goes.
#[derive(Action)]
pub struct UnsubscribeSelected;

impl BulkAction<SubscriberResource> for UnsubscribeSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Subscriber>) -> ActionDefinition<Subscriber> {
        definition
            .label("Unsubscribe")
            .icon(Icon::MailX)
            .requires_confirmation()
            .visible(|subscriber| subscriber.status != SubscriberStatus::Unsubscribed)
            .queued()
    }

    async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::update(user, subscriber))
    }

    async fn handle(subscriber: &mut Subscriber, _user: &User, _input: &()) -> laravel::Result<()> {
        subscriber.update().status(SubscriberStatus::Unsubscribed).await
    }
}
# fn main() {}
```

The request validates the input, authorizes the run and counts it against the action's [rate limit](#rate-limits), then dispatches a queue batch and answers at once. The run's jobs check the panel's access rule, validate the input and authorize each record again, since the user may have lost access in between, and skip a record that they may no longer run the action on:

- a record action runs as one job;
- a bulk action freezes the selected keys and runs them in chunks of 100 records, one job each, on up to 100,000 records rather than the table's [`max_selectable_records`](#the-selection);
- a bulk [collection action](#collection-actions) runs as one job over every selected record that the user may run it on, under the table's `max_selectable_records`.

While the run goes on, every page shows it under the top bar with its progress and a button that cancels it. The progress arrives live on the user's channel in a panel that [broadcasts](panel.md#realtime), and the page polls it otherwise. Cancelling skips the jobs that haven't started. Once the run ends, a [database notification](panel.md#database-notifications) sums it up as a toast would: what ran, what was skipped and why, and what wasn't attempted. So a queued action needs the panel's `database_notifications()` and a [queue worker](deployment.md#queue-workers), and it neither downloads a file, nor shows its outcome at once, nor offers an undo. A queued action that [requires a password confirmation](#requiring-a-password-confirmation) asks for it in the request that queues it, and its jobs run under that confirmation. The jobs inherit the panel that the request served, so they find the action in the same panel's list.

`#[halogen::resource]` generates each resource's job and batch callback in the application's crate, as it does its queries, and the [test kit](testing.md) asserts that a run was queued and runs its batch.

## Undoing a run

A slip of the thumb shouldn't cost a moderator a trip to the record's edit page. A run's toast can take the run back in two ways:

- `undoable()` on the definition puts back the values that the run changed, on each record that it wrote, as described here;
- `ActionResult::undo::<A>()` on the result offers another record action that reverses the run, such as a restore after a delete into the trash (see [Undoing with another action](#undoing-with-another-action)).

An undoable run's toast gets an "Undo" under it, after the actions that the result gives it, which closes the toast once the user picks it. A run whose result shows no toast gets the panel's "Done." to carry it. The toast offers the Undo only when the run changed a form field of a record that the user may still edit. The Forge's moderators approve comments in bursts, from a row with `Approve` and from the selection with `ApproveSelected`, and both are undoable, so a comment approved by mistake goes back to the queue in one click:

```rust,standalone_crate
# use app::*;
use halogen::{Action, ActionDefinition, BulkAction, Icon};
use laravel::auth::Access;

use crate::admin::resources::CommentResource;
use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[derive(Action)]
pub struct ApproveSelected;

impl BulkAction<CommentResource> for ApproveSelected {
    type Input = ();

    fn definition(definition: ActionDefinition<Comment>) -> ActionDefinition<Comment> {
        definition
            .label("Approve")
            .icon(Icon::Check)
            .visible(|comment| comment.status != CommentStatus::Approved)
            .undoable()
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

What the undo puts back comes from the run's write events. Each record that the run writes dispatches `ActionRan` or `BulkActionRan` with the values that the run changed in the form's fields, before and after (see [Transactions and write events](resources.md#transactions-and-write-events)). The run also reads each record's version as it left it, inside its own transaction, so that a write that commits after the run never passes for the run's own. Once the run ends, the panel keeps, for each record that the run wrote, its values from before and that version, in the application's cache, under an ID that works for the user who ran the action alone. A bulk run keeps the records whose outcome is `Succeeded`, and none that it rolled back.

The undo lasts as long as its toast. Once the toast closes without the user picking Undo, the renderer forgets the undo with a `DELETE` to its URL, after the writes in flight, and an undo whose toast never told the server expires after ten minutes.

The Undo posts to `{panel}/{resource}/undo/{id}`, under the resource's whole slug, its cluster's path included. The endpoint:

1. finds the run's undo, once: a second undo, another user's, one through another resource's URL, a forgotten one or an expired one answers `404`;
2. writes, in one transaction, each record's values from before the run through the resource's update of those fields alone, so the policy's `update`, the fields' rules, who may write them, the resource's hooks and `RecordUpdated` apply as they do to a save;
3. keeps the values of a record whose version changed since the run, as a [stale save](resources.md#stale-saves) writes nothing, and of a record that the policy's `update` refuses the user by the time of the undo;
4. goes back with a toast: "Undone." as a success when it put every record back, a warning when it kept some, and "Nothing undone." as a danger when it kept them all. The body counts what it kept, as in "1 comment changed since and was kept." or "You may no longer change 1 comment, so it was kept."

A moderator who approves ten comments while a colleague marks one of them as spam gets nine back in the queue, and the spam stays spam. A resource that turns its version check off with `without_version_check` has no version to compare, so its undo writes every record back.

The undo covers the form's fields, since those are what the events report. A column that the form doesn't show, a file or a related record that `handle` writes beside the record stays as the run left it, and so does a secret value, such as a password hash, which the events mask. Only a resource's record and bulk actions offer an undo: an action that runs on no record panics while it is listed when it sets `undoable()`, and the runs of a relation manager and of a [nested resource](resources.md#nested-resources) show no Undo. The panel hears the events through a listener, so a test that fakes them with `event::fake()` starts the fake after the run that it undoes (see [Testing](testing.md#undoing-a-run)).

### Undoing with another action

Some runs are reversed by another action rather than by their values from before, as a restore reverses a delete into the trash. `ActionResult::undo::<A>()` puts the record action `A` under the run's toast, as in `Ok(ActionResult::success("Archived.").undo::<Unarchive>())`. The toast labels `A` as its trigger does, and then stays on screen until the user closes it, which gives the user time to reach it; a screen reader announces it as it does every toast.

`A` runs on the record as the record's own trigger runs it, through the same endpoint, under its `authorize`, `visible` and `disabled`, and closes the toast. The toast offers `A` only when the record, as the run left it, offers `A` to the user, so a user whom the policy refuses `A` sees the toast without it. Some rules hold `A` in place:

- `A` is one of the resource's record actions, or of its edit and View pages' headers, or the built-in `RestoreAction` of a resource that soft-deletes its records.
- A toast has no modal, so `A` collects no input, and an `A` that opens a modal or a URL fails the run.
- An `undoable()` action's own Undo takes the place of the one that its result names.

The built-in `DeleteAction` of a resource that [soft-deletes](#soft-deletes) its records ends this way, with `ActionResult::undo::<RestoreAction>()`, under the panel's "Restore". Its bulk form, `DeleteBulkAction`, offers the same Restore through the undo's endpoint: the toast stays until the user closes it, and a click restores in one transaction each record that the run put in the trash and that the policy's `restore` allows.

## Resource actions

A resource action runs on no record. It works for the resource as a whole, such as pulling a partner's feed into the posts, and implements `ResourceAction<R>`. Its `authorize` and `handle` receive the user alone, and its `definition` is an `ActionDefinition<(), I>`, whose `visible` and `disabled` closures take `&()`. Having no record, it has no version to require and no values to undo, so one that sets `requires_version()` or `undoable()` panics while it is listed.

A resource places one with `add_resource_action::<A>()`, in the header of any of its pages, list, create, edit and View alike, or in its table's toolbar, where it runs at once instead of waiting for a selection; the list's [empty state](#elsewhere-on-the-resources-pages) can offer one of the list's header actions too. It runs at `{panel}/{resource}/actions/{name}`, under its own `authorize`. A user whom it denies doesn't see it, unless it shows the denial as [When the policy denies](#when-the-policy-denies) describes, and a request that runs it anyway answers `403`. The relationship selects of its modal offer the records that the resource's form offers, as a record action's do, and its [file fields](#file-fields) upload for it.

A resource action locks no record, so its `handle` opens a transaction itself when its writes need one. The run dispatches no write event of its own, while the models that it writes dispatch theirs. From the list's header, The Forge's editors pull the syndication partners' feed into the posts, beside the import of the spreadsheet that some partners send instead, and from the toolbar they export what the list selects:

```rust,standalone_crate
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

The export and the import stand where resource actions stand, in the header or the toolbar, though they belong to the panel (see [The export and the import](#the-export-and-the-import)). `halogen::testing` runs a resource action with `call_resource_action::<PostResource, SyncPartnerFeed>(())`, and `assert_header_action_visible` finds it in the header of any of the resource's pages (see [Testing](testing.md#actions)).

## Page actions

A page action also works on no record. It runs from the header of one of the panel's own pages: a [schema page](panel.md#schema-pages), which Halogen draws from its form, a [custom page](plugins.md#custom-pages), whose content a component of an asset module renders, or a [dashboard](panel.md#dashboards), above its widgets. It implements `PageAction<P>` for its page `P`, of any of these kinds. Its `authorize` and `handle` take the user alone, and its `definition` is an `ActionDefinition<(), I>`, whose `visible` and `disabled` closures receive `&()`. The page lists it in `fn header_actions(actions: PageActions<Self>) -> PageActions<Self>`, as `actions.add::<PurgeCache>()`, or as `actions.add_with::<PurgeCache>(|definition| ..)` to adjust its definition on this page, and an action that belongs to another page fails to compile there.

A page action's modal collects input as a record action's does, as The Forge's "Invite staff" collects a repeater of colleagues in a slide-over, behind the admin's [password confirmation](#requiring-a-password-confirmation), and its [file fields](#file-fields) upload for it. A relationship select can't stand in it, since such a select needs a resource's form: a page that lists an action whose modal holds one panics as it lists it.

The page receives the actions of its header as the user may see them: without an action that `visible` hides, without one that `authorize` denies unless the action [shows the denial](#when-the-policy-denies), and with one that `disabled` disables shown disabled. An action runs at `POST {panel}/{slug}/actions/{name}`, under the page's own authorization first, then under the action's `authorize`, `visible` and `disabled`. A name that the page doesn't list in the panel that serves the request answers `404`, and an action that is denied, hidden or disabled answers `403`, since the page never sends such a request. The run happens inside the page's `transaction`: a schema page's is the panel's database transaction when the panel has [`database_transactions()`](panel.md#writes), as its `submit`'s is, while a custom page or a dashboard implements `PanelPage::transaction` itself, whose default runs the writes without one (see [Handlers](plugins.md#handlers)). The modal, the Precognition requests, the [rate limit](#rate-limits) and the result work as they do for any other action.

After a correction goes in, The Forge's Settings page purges the website's cache once the editor confirms:

```rust,standalone_crate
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

The policy method of a schema page's `#[halogen::page(policy = ..)]` authorizes the page, so Settings' actions run only for the users who may open Settings, and among those only for the users whom each action's `authorize` allows. A dashboard's `authorize` plays the same part for its header's actions: The Forge's Audience dashboard offers "Remove bounced readers", which takes the readers whose address bounced off the mailing list, to the users who may open the dashboard.

### Menus in a page's header

`PageActionGroup` gathers several of a page's actions into one menu, as `ActionGroup` does for a record's. `PageActions::group(group)` places it among the header's other actions, and the group takes the actions with `add::<A>()`, or `add_with::<A>(|definition| ..)`, typed by the same page. Its trigger is an icon button unless `button()` or `link()` shows it otherwise, and it takes the [trigger](#triggers) options that shape that button, such as `label`, `icon`, `color` and `outlined()`. A group added to the group with `group(section)` becomes a section of the menu, set apart from the others by a divider and headed by its label when it has one. `dropdown_placement` and `dropdown_width` place and size the menu as they do for an `ActionGroup`.

The menu shows the actions that the user may see, and a group in which the user sees none of them doesn't show at all. Every action keeps its own name across the header, inside groups and out, and one added twice panics as the page lists it. A run goes to the action's own endpoint, wherever the action stands.

The Forge's editors reach for the Settings page's form more often than for its upkeep, so its header keeps "Invite staff" and "Purge the website's cache" in one outlined Tools button:

```rust,standalone_crate
# use app::*;
use halogen::Icon;
use halogen::action::{PageActionGroup, PageActions};

use crate::admin::pages::{InviteStaff, PurgeCache, SettingsPage};

fn header_actions(actions: PageActions<SettingsPage>) -> PageActions<SettingsPage> {
    actions.group(
        PageActionGroup::new()
            .label("Tools")
            .icon(Icon::Wrench)
            .button()
            .outlined()
            .add::<InviteStaff>()
            .add::<PurgeCache>(),
    )
}
# fn main() {}
```

Viewers see neither tool, so the menu leaves their header empty. A header lays its actions out in one row, however many it holds: its primary action filled at the row's end, the others outlined before it in their order, and those that don't fit in a "More" menu, measured as the header narrows rather than at a fixed width. A destructive action, a danger action or the built-in Delete, stands apart at the end of that menu (see [Layout](panel.md#layout)).

### On a custom page

A custom page's header belongs to the panel, not to the page's component. `CustomPage::header_actions` lists the page's actions, none unless it adds some, with the same `PageActions<Self>`, `PageActionGroup<Self>` and `PageAction<P>` types as a schema page, so an action moves from one kind of page to the other by naming the other page type. The page's props carry the actions as `headerActions`, as the user may see them. The panel's renderer draws them in its layout's header, beside the page's title, with its own action components, whatever renders the content: a component written for the renderer and a [custom element](plugins.md#custom-elements) get the same header, and an element adds nothing to it.

The page's `authorize` stands in for a schema page's policy. A user whom it refuses gets `403` from a run, with the refusal's message, before the action's own `authorize` is consulted. The boot checks a custom page's actions as it does a schema page's: their labels, and their [key bindings](#key-bindings) against each other and against the panel's.

`laravel make:halogen-action ShareCalendar --page Calendar --input` writes a page action of the custom page `CalendarPage`, whose `authorize` calls `CalendarPage::authorize(user)`, together with its test, which runs it through `call_page_action::<CalendarPage, ShareCalendar>(..)` (see [Testing](testing.md#custom-pages)). For a schema page, the generated `authorize` asks the page's policy method instead.

## Several panels

An application may serve several audiences from [panels of their own](panel.md#several-panels), as The Forge serves its staff from `/admin` and its freelance contributors from `/write`. An action is written once, whichever panels show it: its input, its `authorize`, its confirmation, its handler and its toast. Each panel decides only where the action shows and how its trigger looks, through the lists of the resources and pages that the panel registers, and a panel that lists the action nowhere doesn't run it: a run posted there answers `404`, as for any action that a place doesn't have.

Filament configures an action that several panels share through each panel's own configuration, which names the panel by a string. Halogen keeps both the action and the panel types, so each list that shows the action is checked against the action's resource or page by the compiler, and a configuration for a panel that doesn't exist fails to compile.

### One action in each panel's resources

A panel usually lists a model through a resource of its own, as the contributors' portal lists the posts of its contributors as drafts, beside the staff's posts list in `/admin`. An action that implements `Action<R>` for every resource of its model serves both, and each resource lists it where its panel needs it, with `add_with` giving it a label, an icon, a color or a visibility of its own there. The Forge's writers send a draft to review from a row of the Posts list in `/admin`, and its contributors from the primary button of a draft's edit page in `/write`, labelled in the portal's own words; the policy, the confirmation and the toast are the same in both:

```rust,standalone_crate
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon, ModelResource};
use laravel::auth::Access;

use crate::models::{Post, PostPolicy, Stage, User};

/// Sends a draft to the editors' review, from any resource of the posts in any panel.
#[derive(Action)]
pub struct SubmitForReview;

impl<R: ModelResource<Model = Post, User = User>> Action<R> for SubmitForReview {
    type Input = ();

    fn definition(definition: ActionDefinition<Post, ()>) -> ActionDefinition<Post, ()> {
        definition
            .label("Submit for review")
            .icon(Icon::Send)
            .requires_confirmation()
            .modal_description("The editors read it next, and you can't change it while they do.")
            .visible(|post| post.stage == Stage::Draft)
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::update(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        post.update().stage(Stage::InReview).await?;
        Ok(ActionResult::success("Sent to review."))
    }
}
# fn main() {}
```

The staff's `PostResource` lists it in its rows with `actions.add::<SubmitForReview>()`, and the portal's drafts resource in its edit page's header with `actions.add_with::<SubmitForReview>(|action| action.label(Portal::SubmitForReview).button().color(Color::Primary))`, whose label comes from the portal's [catalog](panel.md#several-panels). A test of each runs the same type, `call_action::<PostResource, SubmitForReview>(..)` in `/admin` and `panel::<Write>().call_action::<DraftResource, SubmitForReview>(..)` in `/write`.

### A resource or a page that several panels share

A resource that several panels register, or a page that `page_with` and `custom_page_with` register in several panels, has one list of actions in each place. `in_panel::<P>(|actions| ..)` adds actions that show and run in the panel `P` alone, beside those that show in every panel. `Actions`, `BulkActions` and `PageActions` all take it, so a row, the toolbar, a page's header and a page action may each differ by panel:

```rust,standalone_crate
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
use halogen::{Admin, PanelId};

use crate::admin::actions::{Feature, Publish};
use crate::admin::resources::PostResource;

/// The contributors' portal.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

/// The staff publish and feature a post from its row, and the contributors only edit it.
fn record_actions(actions: Actions<PostResource>) -> Actions<PostResource> {
    actions
        .in_panel::<Admin>(|actions| {
            actions
                .add::<Publish>()
                .group(ActionGroup::new().add::<Feature>().add::<EditAction>().add::<DeleteAction>())
        })
        .in_panel::<Write>(|actions| actions.add_with::<EditAction>(|action| action.label("Keep writing")))
}
# fn main() {}
```

One action may be added once for each panel, with a label, an icon, a color or a visibility of its own in each, as `EditAction` is above. Two places that show one action in one panel, such as an `add` for every panel and an `in_panel` for one of them, keep the list from being built, with a panic that names the action. An `in_panel` nested in another names the panel of the outer one or none, and one that names another panel panics too. A page's header differs by panel the same way: the Calendar that both of The Forge's panels show could offer `actions.in_panel::<Write>(|actions| actions.add::<PitchTalk>())` to the contributors alone.

The panel's boot checks every place with every panel's actions in it, so a label, a modal or a key binding that one panel shows is checked as any other. Outside a panel's request, as in a test that calls the list's `to_schema()` itself, every action shows.

### The panel in the action's code

An action's handler, its `authorize` or its `definition`'s closures may differ by panel too. `halogen::is_panel::<Write>()` says whether the panel `Write` serves the request, or served the request that dispatched the current job, as for a [queued](#queued-actions) run, so a shared action decides by a type rather than a string: a toast that thanks a contributor in the portal and informs an editor in `/admin`, or a run that writes a note in the portal's own log. Outside a panel's request, no panel is current, and `is_panel` answers `false` (see [The panel in context](panel.md#the-panel-in-context)).

## User menu actions

A user menu action works on no record, on behalf of the user who is logged in. It implements `UserMenuAction<User>` for the panel's user type, as a page action implements `PageAction<P>`, and runs from the [user menu](panel.md#the-user-menu), at `{panel}/user-menu/actions/{name}`. The panel adds it with `user_menu_items([MenuItem::action::<ClearMyDrafts>()])`, and hides it from a user whom `authorize` denies.

An action with neither a modal nor a confirmation runs as soon as the user picks it, while any other shows its modal first. The menu belongs to no resource, so that modal holds no relationship select, and the run takes no uploads, so the modal holds no [file field](#file-fields) either. The Forge's writers clear their drafts once they confirm:

```rust,standalone_crate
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

A `UrlAction` opens a page rather than running on the server, so it has no type, no handler and no endpoint of its own. Its label, in kebab case, is its name.

- `url(|post| ..)` returns each record's URL, or `None` to hide the action on that record. `visible` hides it on further records.
- `open_url_in_new_tab()` opens the page in another tab, and leaves the panel's tab as it was.
- It opens only a URL that is relative or uses the `http`, `https`, `mailto` or `tel` scheme. Any other URL hides the action, because a `javascript:` URL could run script in the panel.
- It takes the [trigger](#triggers) options. `add_url` lists it in a row or in the header of the edit or View page, on its own or in a group, and an entry's `suffix_url_action` shows it after that entry's value on the View page (see [Elsewhere on the resource's pages](#elsewhere-on-the-resources-pages)).

A URL action writes nothing, so it has no `authorize`: every user who sees its place sees the action too. Link only to pages that those users may open, and let each page turn away anyone else.

A syndicated post links back to where it first ran:

```rust,standalone_crate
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

A URL action can also open another resource's create page with its form already filled in, through that resource's `create_url_with` (see [Linking to a resource's pages](resources.md#linking-to-a-resources-pages)). On a Forge post's View page, "Add comment" opens the comment form on that post, for a reader's comment that came in by email: `UrlAction::new("Add comment").url(|post: &Post| CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id)).ok())`.

## Form actions

A form action runs inside a form, on the state that the browser holds before the user saves. It implements `FormAction<M>` for the form's model, or for a schema page's data. Its `handle` changes the form through a `FormState<M>`, as a [live field's](fields.md#live-fields) `after_state_updated` does: the page shows the values that it sets as though the user had typed them, and the save validates and writes them with the rest of the form. The action itself writes nothing.

A form shows a form action in these places:

| Method | Shows the action |
|---|---|
| `hint_action::<A>()` | On any field, as a link beside the field's hint, at the end of its label's row. |
| `prefix_action::<A>()`, `suffix_action::<A>()` | On a `TextInput`, inside the input's box, before or after the value. |
| `Actions::new().add::<A>()` | In a row of its own among the form's components, for an action that no single field owns. |
| `Section::header_actions(Actions::new().add::<A>())` | Beside a section's heading, for an action on the section's fields as a whole. |
| `Section::footer_actions(Actions::new().add::<A>())` | Under a section's components. A footer can hold the built-in [`SaveSectionAction`](#built-in-actions) instead, as `footer_actions([SaveSectionAction])`. |
| `Callout::footer_actions(..)`, `Callout::control_actions(..)` | Under a callout's description, or at the end of its heading's row. |

An action on a field shows while its field shows, and an action in a layout while its layout shows. A `halogen::form::Actions` row spans the grid's columns unless `column_span` says otherwise, and a layout that hides its components hides their rows of actions with them, along with its own header and footer actions.

The Forge puts form actions where the work belongs:

- Under the venue form's address, a row holds "Locate on map", which asks OpenStreetMap for the address's coordinates through `laravel::http::client` and pins them on the map field below.
- On the Settings page, "Send a test email" sits beside the contact address, and writes to the address as the form holds it, before the editor saves it.
- In the header of the post form's "Publishing" section, "Publish now" is a link that switches the post's Published toggle on and sets its publishing time to the current moment, for the editors whom `PostPolicy::publish_posts` allows.
- An online meetup's form shows a callout about the stream's recording, with "Test stream" under it, which checks that the stream answers at its address before the organiser shares it:

```rust,standalone_crate
# use app::*;
use halogen::form::{Actions, Callout, Form, TextInput};
use halogen::Status;

use crate::admin::actions::TestStream;
use crate::models::Meetup;

fn stream(form: Form<Meetup>) -> Form<Meetup> {
    form.components((
        Callout::new("Online meetups are recorded")
            .description("Attendees agree to the recording when they join the stream.")
            .status(Status::Info)
            .footer_actions(Actions::new().add::<TestStream>()),
        TextInput::new(Meetup::stream_url).label("Stream URL").url().required(),
    ))
}
# fn main() {}
```

A form action's `definition` builds an `ActionDefinition<(), ()>`, whose `visible` and `disabled` closures receive `&()`. It has no modal, only a confirmation, which `requires_confirmation`, `modal_heading` and `modal_description` shape as they do for a record action: unless they are set, the heading and the button name the action, and the description asks whether to go on. A definition with fields, a `fill`, footer actions or key bindings panics while the form is built. `type User` is the panel's user type, which the boot checks. `authorize` receives the edit page's record, or `None` on a create page and on a schema page.

Beside the API token's field, The Forge's admins rotate the token of a writer who leaves, once they confirm, and copy a colleague's token to hand it over:

```rust,standalone_crate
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

An action can set only a field that the user may change, so the token's field is writable for the admins who see it, and `min_length` holds a token typed by hand to a generated one's length.

`handle` returns an `ActionResult`. Its toast shows on the page, its `redirect` leaves the page as a link would, and `ActionResult::none()` shows nothing, since the changed fields speak for themselves. A client error from `handle` shows its message in a danger toast, as `laravel::abort_with(422, "Enter the address and the city first.")` does when "Locate on map" has no address to look up. A validation error shows its first message the same way, such as the test email's check of the address with `laravel::validation::Rules`. Either way, the form keeps what the user entered.

### Where a form runs its actions

Only two kinds of form run form actions: a resource's create and edit pages, at `{panel}/{resource}/form-actions/{name}`, and a schema page with a `submit`, at `{panel}/{page}/form-actions/{name}`. Every other form refuses them:

- a form action in an action's modal, in a relation manager's form, in a [nested resource's](resources.md#nested-resources) form, on a [record page](resources.md#record-pages), in a dashboard's filters, or on a schema page without `submit`, whose form is read-only, keeps the panel from booting;
- one in a repeater's or a builder's items panics while the form is built, since a form action runs on the form's own state; a repeater's items take [client actions](#client-actions) instead;
- two form actions with one name in the same form keep the panel from booting.

Each action's state for the user comes in the page's `formActions` prop. An action that `authorize` denies is hidden there, unless `authorization_tooltip()` or `authorization_notification()` shows it with the denial's message (see [When the policy denies](#when-the-policy-denies)).

A run sends the form's state, and is authorized as the page's save would be: by the policy's `create`, by its `update` of the record within the resource's query scope, or by the schema page's policy. It is then checked against the way the page shows the action: one that the page doesn't show answers `404`, and one that is hidden, disabled or denied answers `403`. `handle` reads only the fields shown to the user, and what it sets reaches only the fields that the user may change.

Form actions run one at a time, never during a save, with a spinner on the trigger while they run. A field that the user edits in the meantime keeps what they typed, as it does while a live field answers.

### Client actions

A `ClientAction<M>` runs entirely in the browser, without a request: a typed change to the form's state, never script. It needs no `authorize`, since nothing that it does reaches the server before the user saves, and the save validates its values as it validates every other value.

| Action | Does |
|---|---|
| `ClientAction::set(label, column, from, using)` | Sets a text field from another, as `derive_from` does, with `Derive::Slug`, `Derive::Copy` or `Derive::Lowercase`, as though the user typed it. It shows disabled where the user can't change the field, and doesn't show on the View page. |
| `ClientAction::copy(label, column)` | Copies the field's value to the clipboard and confirms it with a toast. |

The action's name is its label in kebab case, and its trigger takes `icon`, `color`, `tooltip`, `button()`, `link()` and `icon_button()`. These places show one:

- a field, with `hint_client_action`, and a `TextInput` also with `prefix_client_action` and `suffix_client_action`;
- a row of actions, a section's included, with `Actions::add_client`;
- each item of a [repeater](fields.md#lists-and-blocks), with `extra_item_actions([..])`, which takes client actions of the item struct and runs them on that item's values, beside the item's own buttons. The panel fails to boot on one that names a field that the item form doesn't hold. A builder's blocks each have a struct of their own, so they take none.

A Forge category's slug follows its name until the editor edits the slug, and after a rename, "Generate from name" derives it again: `TextInput::new(Category::slug).derive_from(Category::name, Derive::Slug).hint_client_action(ClientAction::set("Generate from name", Category::slug, Category::name, Derive::Slug))`. On a meetup's form, each speaker of the lineup has "Copy email", with which the organisers copy a keynote speaker's address to write to them about the night: `extra_item_actions([ClientAction::copy("Copy email", Speaker::email)])`.

## Rate limits

`rate_limit(5)` lets each user run an action five times a minute, counted by the framework's rate limiter in the default cache store. `rate_limit_with(Limit::per_day(3))` takes any `laravel::rate_limit::Limit`, whose attempts come back one at a time over its period. A run past the limit doesn't happen: it answers `429`, with a toast that says when to try again.

`rate_limited_notification(|wait| ..)` words that toast from the `laravel::time::ExactDuration` that remains before the next attempt. It requires `rate_limit` or `rate_limit_with` first: a definition that sets it without a limit panics while it is built, as does one with `rate_limit(0)`.

Each kind of action counts its runs its own way:

- A record action and a form action count each user's runs per record: Change author's `rate_limit(5)` lets an editor hand over five different posts a minute, or one post five times. A toast's [run](#notification-actions) counts together with the record's own trigger.
- A bulk action counts each user's runs of it, whichever records the selection holds.
- A resource action, a page action and a user menu action count each user's runs of the action, having no record to count by.
- A download counts the request to its link, because that request is the one that runs the action, and a Precognition request doesn't count.
- A run that stops for a [password confirmation](#requiring-a-password-confirmation) doesn't count, since it ran nothing.

The form action beside the Settings page's contact address lets The Forge's editors send five test emails an hour at most, so that no mail provider takes the magazine for a spammer:

```rust,standalone_crate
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

Halogen's own actions are types too. `actions.add::<DeleteAction>()` lists one, `add_with::<ViewAction>(|definition| definition.in_modal())` adjusts one, and `halogen::testing` runs them as it runs the application's (see [Testing](testing.md#actions)). No action of yours may take a built-in action's name.

| Action | Where | Does |
|---|---|---|
| `EditAction` | Rows, the View page's header, a relation manager's rows | Opens the record's edit page for a user whom the policy's `update` allows. On a [simple resource](resources.md#simple-resources), it opens the list's edit modal, with the slide-over and width that `add_with` gives it, and in a relation manager, the manager's edit modal, whose save `EditAction::using` can [replace](#replacing-a-built-in-actions-write). |
| `ViewAction` | Rows, the edit page's header, a relation manager's rows | Opens the record's View page for a user whom the policy's `view` allows, or, with `in_modal()`, shows the record in a modal over the list. In a relation manager, it shows the record read-only in a modal of the manager's form. Only `ViewAction` opens in a modal, so any other action that sets `in_modal()` panics while it is listed. |
| `DeleteAction` | Rows, the edit page's header, a relation manager's rows | Deletes the record once the policy's `delete` allows it and the user confirms in a modal that names the record, then goes to the list. From a row, it returns to the list with its search, filters and page. On a resource that soft-deletes its records, it puts the record in the trash without asking, and its toast offers Restore (see [Soft deletes](#soft-deletes)). `DeleteAction::using` [replaces](#replacing-a-built-in-actions-write) its delete. |
| `ReplicateAction` | Rows, the edit and View pages' headers | Copies the record through the resource's form, once the policy's `create` allows it and the user confirms (see [Copying a record](#copying-a-record)). |
| `ImpersonateAction` | The rows and the edit and View pages' headers of a resource of the panel's users | Acts as the record's user, in a panel with impersonation (see [Acting as another user](#acting-as-another-user)). |
| `DeleteBulkAction` | The toolbar, a relation manager's toolbar | Deletes each selected record that the policy's `delete` allows, once the user confirms how many will go, and clears the selection. On a resource that soft-deletes its records, it puts them in the trash without asking, and its toast offers Restore. |
| `RestoreAction`, `RestoreBulkAction` | Rows, the edit and View pages' headers, and the toolbar, of a resource that soft-deletes its records | Takes a record in the trash out of it, or each selected one, under the policy's `restore`. |
| `ForceDeleteAction`, `ForceDeleteBulkAction` | The same places | Deletes a record in the trash from the database, or each selected one, under the policy's `force_delete`, once the user confirms. |
| `SaveSectionAction` | A form section's `footer_actions`, on the edit page | Saves the section's fields alone, through the page's own save, and leaves the changes to the other fields unsaved in the form (see [Saving a section alone](fields.md#saving-a-section-alone)). |
| The export, `add_export()` | The list's header or the toolbar | Opens the export's dialog, then downloads the records that the list's search, filters, tab and sort select (see [The export and the import](#the-export-and-the-import)). |
| `ExportBulkAction` | The toolbar, among the bulk actions | Opens the export's dialog from the selection bar, and downloads the selected records. |
| The import, `add_import()` | The list's header or the toolbar | Opens the import's dialog, which writes records from a CSV file or an Excel workbook. |
| `CreateAction` | A relation manager's header | Creates a related record through the relation, in a modal that holds the manager's form, or through `CreateAction::using`'s [write](#replacing-a-built-in-actions-write). |
| `AttachAction`, `DetachAction` | A `#[belongs_to_many]` relation manager's header and rows | Links existing records to the owner, and unlinks one, under the related policy's `update`, while the records themselves stay. |
| `AssociateAction`, `DissociateAction` | The header and rows of a relation manager with a `foreign_key` | Sets the foreign key of existing records to the owner, and clears it on one, under the related policy's `update`. |
| `DetachBulkAction`, `DissociateBulkAction` | A relation manager's toolbar | Detaches or dissociates each selected record, as `DetachAction` and `DissociateAction` do one, while the records themselves stay. |

All of them are in `halogen::action`, except `ExportBulkAction`, which is in `halogen::export`. The relation managers' own, from `CreateAction` down, are in `halogen::relation_manager` as well (see [Relation managers](resources.md#relation-managers), which also covers the pickers of Attach and Associate). On a resource over a [record store](resources.md#a-resource-over-a-store), the built-in View, Edit and Delete read and write through the store, `DeleteAction::using` included. Such a resource has no trash, no export and no import, which stand on a model, and a `ReplicateAction` in its rows fails its run, since a store creates its records from the Create page alone.

### Replacing a built-in action's write

A resource's `create_using`, `save_using` and `delete_using` replace the model's write on every page and modal of the resource (see [Replacing the write](resources.md#replacing-the-write)). Three built-in actions replace it for one place alone, through `add_with`, and leave every other write of the resource on its own:

| Method | Replaces | Where it runs |
|---|---|---|
| `CreateAction::using(write)` | The insert of a related record | A relation manager's header, which then relates the record that `write` returns to the owner: through its `#[belongs_to_many]` relation, unless the owner has the record already, or by the owner's key in the manager's `foreign_key`. A manager that could do neither fails to boot. |
| `EditAction::using(write)` | The update of a record | Where the action edits in a modal: a relation manager's rows and a simple resource's list. A resource whose `EditAction` opens its edit page fails to boot with it, since that page saves through the resource's `save_using`. |
| `DeleteAction::using(write)` | The delete of a record | The rows and headers that list it, between `before_delete` and `after_delete`. |

`write` is an `async fn` or an async closure shaped like the resource's replacement and typed by the action's model and the panel's user: `(data, user)` for a create, `(record, data, user)` for an update and `(record, user)` for a delete, each returning a `laravel::Result` of the record or of `()`. The action's write path keeps every step around it: the authorization, the version check, the validation, `mutate_before_*`, the transaction, the `after_*` hooks, the write event and the [activity log](activity-log.md). The Forge's post Tags manager gives an editor the magazine's tag of the handle that they type, rather than a second one, with `actions.add_with::<CreateAction>(CreateAction::using(Self::reuse_tag))`, while the Tags list's own Create keeps the insert that refuses a taken handle (see [One action's write](resources.md#one-actions-write)).

### Acting as another user

`ImpersonateAction` lets a user act as the record's user, as Filament's impersonation plugins do, so that an admin sees exactly the panel that a writer who can't find a draft or a button sees. It runs on the records of a resource whose model is the panel's user, which `halogen::auth::HasImpersonation` decides about:

| Method | Decides | Unless the application says otherwise |
|---|---|---|
| `can_impersonate(&self)` | Whether the user may act as others | Nobody may. |
| `can_be_impersonated(&self)` | Whether others may act as the user | Anyone who may not impersonate others, so an admin's account is never acted as. |
| `find_for_impersonation(id)` | The user of an ID, read again from the database | Required. |

The action shows to the users whom `can_impersonate` allows, on the records whose user `can_be_impersonated` allows and the panel's access rule lets in, and never on the user's own record. Its run leads the browser to a signed link of a minute, for the user who ran it, where the panel keeps the impersonator's key in the session and switches to the record's user. Every page then shows a banner with "Stop impersonating", which returns the impersonator to their own panel, and starting and stopping dispatch the security events `ImpersonationStarted` and `ImpersonationStopped` (see [Authentication pages](panel.md#authentication-pages)). A [password confirmation](#requiring-a-password-confirmation) belongs to the user who gave it, so the impersonator's doesn't follow them into the other's panel.

The panel's `impersonation()` turns the feature on. A resource that lists `ImpersonateAction` in its rows or in its edit or View page's header, in a panel without it, keeps the panel from booting with a report that names the resource: "the `staff` resource's `ImpersonateAction` acts as another user, which the panel's impersonation does: add `impersonation()` to the panel". The action runs on the panel's users alone, so it compiles only in a resource whose model is that user type.

The Forge's admins act as any writer from the Staff list, and an admin's own row offers nothing:

```rust,standalone_crate
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ImpersonateAction};

use crate::admin::resources::StaffResource;

fn record_actions(actions: Actions<StaffResource>) -> Actions<StaffResource> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add::<ImpersonateAction>()
            .add::<DeleteAction>(),
    )
}
# fn main() {}
```

`User` decides with `fn can_impersonate(&self) -> bool { self.is_admin() }`, and `can_be_impersonated` keeps its default. In a test, `impersonated_by(&admin)` from `halogen::testing::ImpersonatesUsers` sends a request as the impersonated user, and `AssertsImpersonation` checks the session that a run leaves (see [Testing](testing.md#security-events)).

### Soft deletes

A resource that names a nullable time column in `soft_deletes`, as `#[halogen::resource(model = Comment, policy = CommentPolicy, soft_deletes = Comment::deleted_at)]`, puts the records that it deletes in the trash: its delete sets the column to the current time through the model, rather than deleting the row. The column's type must be `Option<Timestamp>`, or the resource fails to compile. A [nested resource](resources.md#nested-resources) deletes its records for good, so it takes no `soft_deletes`.

The trash is out of sight. The list, its counts, the selection of every matching record, a relationship's options and a relation manager's rows leave out the records in it, and a [trashed filter](filters.md#trashed-filters) lists them again. A record's own pages and actions still reach a record in the trash by its key.

The policy of such a resource has two more methods, which it fails to compile without: `restore(user, record)` and `force_delete(user, record)`, each returning what the policy's other methods may. The built-in actions then serve the trash:

- `DeleteAction` and `DeleteBulkAction` put records in the trash. The delete asks for no confirmation, since its toast takes it back: the toast stays until the user closes it, with a Restore for a user whom the policy's `restore` allows (see [Undoing with another action](#undoing-with-another-action)). `DeleteAction` doesn't show on a record in the trash, and both refuse such a record.
- `RestoreAction` and `RestoreBulkAction`, named `restore`, show on the records in the trash alone, and clear their column under the policy's `restore`. Each restore dispatches `RecordUpdated`, and Restore's toast reads "Restored.".
- `ForceDeleteAction` and `ForceDeleteBulkAction`, named `force-delete`, show on the records in the trash alone. Once the user confirms, they delete the records from the database under the policy's `force_delete`, and each delete dispatches `RecordDeleted`. Force delete's toast reads "Deleted permanently.", and `ForceDeleteAction`'s run then goes to the list.

A record outside the trash refuses Restore and Force delete, as a record inside it refuses Delete; a bulk run rejects each such record and goes on with the others. A relation manager's delete puts a related record in the trash as well, when the related model's resource soft-deletes its records, with no Restore under its toast.

The Forge's moderators delete comments, its editors restore a fair one that went by a slip, and its admins erase a comment for good when a reader asks for it:

```rust,standalone_crate
# use app::*;
use halogen::action::{
    ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, ForceDeleteAction, ForceDeleteBulkAction,
    RestoreAction, RestoreBulkAction,
};
use halogen::form::{Form, Textarea};
use halogen::table::{Table, TextColumn, TrashedFilter};

use crate::models::{Comment, CommentPolicy};

#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    record_title_attribute = Comment::author_name,
    soft_deletes = Comment::deleted_at
)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((Textarea::new(Comment::body).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((TextColumn::new(Comment::body).searchable(),))
            .filters((TrashedFilter::new().label("Deleted comments"),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<DeleteAction>()
                .add::<RestoreAction>()
                .add::<ForceDeleteAction>(),
        )
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add::<DeleteBulkAction>()
            .add::<RestoreBulkAction>()
            .add::<ForceDeleteBulkAction>()
    }
}
# fn main() {}
```

The Forge's comments policy lets moderators delete, editors restore and admins delete for good, with these three methods:

```rust,standalone_crate
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Comment, User};

pub struct TrashPolicy;

#[policy]
impl TrashPolicy {
    pub fn delete(user: &User, _comment: &Comment) -> Access {
        match user.role.can_moderate() {
            true => Access::allow(),
            false => Access::deny("Only moderators and editors moderate comments."),
        }
    }

    pub fn restore(user: &User, _comment: &Comment) -> bool {
        user.role.can_edit()
    }

    pub fn force_delete(user: &User, _comment: &Comment) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

laravel-rust's models have no soft deletes of their own, so Halogen keeps the trash through the model's public query and update API. The application's other queries of the model, such as the website's, leave the trash out themselves, as `Comment::deleted_at.is_null()` does.

### The export and the import

A resource's `fn export` configures its list's export, and its `fn import` the import (see [Exports and imports](resources.md#exports-and-imports)). Unless the resource places them elsewhere, the list's header shows both. `add_export()` and `add_import()` put either one in `index_header_actions` or in `toolbar_actions`, where it stands as a resource action does and opens at once, without waiting for a selection. The boot refuses an export or an import placed anywhere else, placed without its `fn`, or configured and placed nowhere.

The Export button opens a dialog that tells how many records the file will hold, lists the export's columns as checkboxes, checked as the table shows them, and offers the file types that `fn export` allows. The file holds the records that the list's search, filters, tab and sort select. A CSV export streams through a link that works once. A list longer than the export's `max_rows`, an export marked `queued()` and an Excel workbook run on the queue instead, and a [database notification](panel.md#database-notifications) brings the user the link to their file.

`ExportBulkAction` exports a selection instead. It is a bulk action named `export`, which a resource lists among its bulk actions, as in `actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()`. Its button on the selection bar opens the same dialog, and the file holds the selected records alone, among those that the list's search, filters and tab select within the resource's `query` scope: the rows that the user ticked, or, once the user [selected every match](#the-selection), every matching record but the rows unticked since. It writes them with the export's columns, formats, row cap and queue, through the export's own endpoint rather than a run. It counts as the list's export: it needs `fn export`, the header leaves out its default Export button when the toolbar holds it, and since both are named `export`, a toolbar lists either `add_export()` or `ExportBulkAction`, never both. The Forge's community team sends a sponsor the readers who opted into its edition this way.

The import's dialog takes a CSV file, or an Excel workbook, `.xlsx`, through the `xlsx` feature, which is on by default, and maps the file's headers to the import's columns. It reads a CSV file's header row as the server does, and offers an example file of the columns. Each row goes through the resource's form, its rules, its policy and its hooks, as a write from the create or edit page does.

The resource's policy decides who sees them through two abilities of `halogen::ResourceAbility`:

| Ability | Asks |
|---|---|
| `Export` | `view_any`, then the policy's `export`, which allows when the policy has none. It decides the Export button and `ExportBulkAction` alike. |
| `Import` | The policy's `import`, or without one `create`, or `view_any` for an import that is `update_only()`. |

The list leaves out the buttons and `ExportBulkAction` for a user whom the ability refuses, and the panel asks the ability again when an export or an import starts, before a download, and in every job. The export and the import run at the list's own endpoints, `{panel}/{resource}/exports` and `{panel}/{resource}/import`, under the checks that [Exports and imports](resources.md#exports-and-imports) describes, with the caps on an import's file and the protection against formulas that [Security](security.md#exports-and-imports) covers. `halogen::testing` starts an export with `export::<R>()`, picks the dialog's columns, file and selection with `export_with::<R>(choice)`, and checks a queued one with `assert_export_queued` (see [Testing](testing.md#exports-and-imports)).

### Copying a record

`ReplicateAction` starts the copy from the record's values for the form's fields, as the edit page shows them, except for a password field, whose input starts blank, and a has-many repeater's records, which stay with the original. Two methods of its definition shape the copy:

| Method | Does |
|---|---|
| `excluded_attributes((Meetup::slides,))` | Leaves those columns out of the copy, for the form's defaults to fill. |
| `mutate_record_data_using(\|data, record\| ..)` | Changes the values through a `FormData` of the model, as in `data.set(Meetup::starts_at, ..)`, with the original record to read from. |

The copy is then created as the create page creates a record: under the policy's `create`, the form's validation, the resource's hooks and a transaction of its own, and it dispatches `RecordCreated` rather than `ActionRan`. An invalid copy, such as one that repeats a unique slug, answers `422` and writes nothing, so a resource with a unique column changes that column in `mutate_record_data_using`. A copy that succeeds shows the create's toast and opens the copy's edit page, or whichever of its pages the user may open. Only `ReplicateAction` makes copies, so any other action whose definition sets either method panics while it is listed.

The Forge's organisers plan next month's meetup by duplicating this month's and moving it on by a month:

```rust,standalone_crate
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
