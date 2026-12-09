---
title: Action and ActionDefinition
description: Every action trait and its functions, every ActionDefinition option by group, and ActionResult, RowPatch, UrlAction, the groups and the lists.
type: reference
related:
  - actions/write-an-action
  - actions/built-in-actions
  - actions/placing-actions
  - testing/actions
prerequisites:
  - actions
filament: Action
---

The traits an action implements, the options of the definition that shapes it, and the types its run returns. Signatures, bounds and generics are on [docs.rs](https://docs.rs/halogen/latest/halogen/action/index.html); this page says what each item does and links the guide that uses it.

## The traits

Each action is a type that derives `halogen::Action`, which implements `ActionName`: its name on the wire, the type's name in kebab case, as `mark-as-shipped` for `MarkAsShipped`, in `ActionName::NAME`. The trait of its kind ties it to what it runs on.

| Trait | `authorize` receives | `handle` receives | `handle` returns | Guide |
|---|---|---|---|---|
| `Action<R>` | `&R::User`, `&R::Model` | `&mut R::Model`, `&R::User`, `Self::Input` | `ActionResult` | [Write an action](write-an-action.md) |
| `BulkAction<R>` | `&R::User`, `&R::Model`, for each selected record | `&mut R::Model`, `&R::User`, `&Self::Input` | `()` | [Act on many records](bulk-actions.md) |
| `BulkCollectionAction<R>` | `&R::User`, `&R::Model`, for each selected record | `&mut [R::Model]`, `&R::User`, `&Self::Input` | `ActionResult` | [Handle the selection in one call](bulk-actions.md#handle-the-selection-in-one-call) |
| `ResourceAction<R>` | `&R::User` | `&R::User`, `Self::Input` | `ActionResult` | [Run an action on no record](placing-actions.md#run-an-action-on-no-record) |
| `PageAction<P>` | the page's user | the page's user, `Self::Input` | `ActionResult` | [On a page or a dashboard](placing-actions.md#on-a-page-or-a-dashboard) |
| `UserMenuAction<U>` | `&U` | `&U`, `Self::Input` | `ActionResult` | [In the user menu](placing-actions.md#in-the-user-menu) |
| `FormAction<M>` | `&Self::User`, `Option<&M>` | `&mut FormState<M>`, `&Self::User` | `ActionResult` | [Form actions](../forms/form-actions.md) |

Every function is `async` but `definition`, and every result is a `laravel::Result`. `type Input` is `()` for an action without fields, or a struct that derives `halogen::Input`, `Serialize` and `Deserialize` ([Ask for input in a modal](modals.md)). A record action's or a bulk action's `definition` takes and returns `ActionDefinition<R::Model, Self::Input>`; an action that runs on no record takes `ActionDefinition<(), Self::Input>`; a form action takes `ActionDefinition<(), ()>`.

`FooterAction<P>` is implemented beside `Action<R>` by an action that another action's modal offers in its footer, where `P` is the parent's input. Its `type Resource` names the parent's resource, and `fill(record, user, parent)` builds its input from the parent's validated input ([Offer another action in the footer](modals.md#offer-another-action-in-the-footer)).

## ActionDefinition

`ActionDefinition<M, I>` shapes an action: its trigger, its modal, its checks and its run. `M` is the record's model, or `()` for an action that runs on no record, and `I` is the input. Each closure receives the typed record. Every method returns the definition, so the options chain.

### Triggers

| Method | Takes | Does |
|---|---|---|
| `label` | `impl Into<Label>` | The trigger's text. Without one, the type's name reads as a sentence: **Mark as shipped** for `MarkAsShipped`. |
| `label_with` | `Fn(&M) -> impl Into<Label>` | The label for each record, which the modal's heading follows |
| `icon` | `Icon` | The trigger's icon |
| `icon_with` | `Fn(&M) -> Icon` | The icon for each record |
| `color` | `Color` | The trigger's color from the panel's color tokens. It fills a button, colors a link or an icon button, and tints a badge. `Color::Danger` marks the action as destructive in a menu. |
| `color_with` | `Fn(&M) -> Color` | The color for each record |
| `button`, `link`, `icon_button`, `badge` | | Shows the trigger as a button, a link, its icon alone or a badge. An icon button keeps its label as its accessible name and its tooltip. |
| `outlined` | | Outlines a button in its color instead of filling it |
| `size` | `ActionSize` | `ExtraSmall`, `Small` (the default, a table row's size), `Medium` or `Large`. A touch screen keeps a hit area of at least 44 px at every size. |
| `icon_position` | `IconPosition` | Puts the icon after the label with `IconPosition::After` |
| `labeled_from` | `ContainerSize` | Shows the label once the trigger's container is that wide, and the icon alone in a narrower one |
| `count_badge` | `Badge` | A count on the trigger's corner |
| `badge_with` | `Fn(&M) -> Option<Badge>` | The count for each record, or `None` for no badge |
| `tooltip` | `impl Into<String>` | Text shown on hover or focus. On a disabled trigger, the reason. |
| `visible` | `Fn(&M) -> bool` | Hides the action on each record for which it returns false |
| `disabled` | `Fn(&M) -> bool` | Disables the action on each record for which it returns true |
| `key_bindings` | `IntoIterator<Item = KeyBinding>` | Runs the action from the keyboard ([Bind keys to actions](key-bindings.md)) |

`ActionSize`, `IconPosition` and `ContainerSize` live in `halogen::schema`. `label_with`, `icon_with`, `color_with` and `badge_with` read one record, so a bulk, resource, page, user menu or form action that sets them panics while it is listed.

### Modal

| Method | Takes | Does |
|---|---|---|
| `schema` | the modal's fields, as a tuple | The fields that collect the input |
| `steps` | `IntoIterator<Item = Step>` | A wizard of steps in place of `schema`; setting both panics |
| `fill` | `Fn(&M, &User) -> I` | The input the fields start from on the record |
| `content` | `Infolist<M>` | The record's entries, read-only, above the fields |
| `modal_heading`, `modal_heading_with` | `impl Into<String>`, `Fn(&M) -> String` | The heading |
| `modal_description`, `modal_description_with` | `impl Into<String>`, `Fn(&M) -> String` | The text under the heading |
| `modal_submit_action_label` | `impl Into<String>` | The label of the button that runs the action |
| `modal_icon`, `modal_icon_color` | `Icon`, `Color` | The icon beside the heading, and its color |
| `modal_width` | `Width` | The widest the modal grows |
| `modal_alignment` | `Alignment` | How the header and buttons align |
| `sticky_modal_header`, `sticky_modal_footer` | | Keeps the heading, or the buttons, in view while the body scrolls |
| `without_closing_by_clicking_away` | | Keeps the modal open on a click outside it |
| `slide_over`, `slide_over_position` | `SlideOverPosition` | Opens the modal from the side of the page |
| `extra_footer_action::<A>` | | Offers another record action beside the submit button |

[Ask for input in a modal](modals.md) gives each option's default. `fill`, `content` and the `_with` methods read one record, so only a record action takes them.

### Confirmation and authorization

| Method | Does |
|---|---|
| `requires_confirmation` | Asks the user to confirm before an action without fields runs ([Confirm before running](confirmation.md)) |
| `requires_password_confirmation` | Runs the action only once the user has confirmed it's them recently ([Ask for the password first](confirmation.md#ask-for-the-password-first)) |
| `destructive` | Marks an action that can't be undone, which an MCP client confirms with its user and annotates with `destructiveHint` ([Confirm runs that come from AI clients](confirmation.md#confirm-runs-that-come-from-ai-clients)) |
| `authorization_tooltip` | Shows a denied action disabled, with the denial's message as its tooltip |
| `authorization_notification` | Shows a denied action, and a click shows the denial's message in a toast |
| `authorization_message` | The message of a denial that carries none |

### How the run behaves

| Method | Takes | Does | Only on |
|---|---|---|---|
| `requires_version` | | Runs on the record as the page showed it, or stops ([Run on the record as the user saw it](optimistic.md#run-on-the-record-as-the-user-saw-it)) | Record and bulk actions |
| `optimistic` | `Fn(&M) -> RowPatch<M>` | Shows the outcome in the row before the server answers, and turns on `requires_version` ([Show the outcome at once](optimistic.md)) | Record actions without input |
| `undoable` | | Offers an **Undo** that puts back the values the run changed ([Let users undo](undo.md)) | Record and bulk actions |
| `queued` | | Runs on the queue rather than during the request ([Run long actions in the background](queued-actions.md)) | Record, bulk and collection actions |
| `rate_limit` | `u32` | Runs at most that many times a minute for each user ([Limit how often an action runs](rate-limits.md)) | |
| `rate_limit_with` | `Limit` | Any `laravel::rate_limit::Limit` | |
| `rate_limited_notification` | `Fn(ExactDuration) -> Notification` | The toast past the limit | After a limit |
| `downloads` | | Answers with a file ([Hand the user a file](results.md#hand-the-user-a-file)) | Record actions |
| `atomic` | | Runs on every selected record or none ([Run on all or none](bulk-actions.md#run-on-all-or-none)) | Bulk actions |
| `success_notification_title`, `failure_notification_title` | `impl Into<Label>` | Titles the bulk run's toast | Bulk actions |
| `deselect_records_after_completion` | | Clears the selection after the run | Bulk actions |
| `access_selected_records` | an input field of `Vec<RouteKey>` | Receives the keys of the selected rows ([Read the selection from a record action](bulk-actions.md#read-the-selection-from-a-record-action)) | Record actions |
| `in_modal` | | Shows the record in a modal over the list | `ViewAction` |
| `excluded_attributes` | the model's columns, as a tuple | Leaves columns out of a copy ([Copy a record](built-in-actions.md#copy-a-record)) | `ReplicateAction` |
| `mutate_record_data_using` | `Fn(&mut FormData<M>, &M)` | Changes a copy's values | `ReplicateAction` |

An option set on a kind of action it doesn't belong to panics while the action is listed, so the panel doesn't boot. A [queued](queued-actions.md) action can't also be `downloads`, `optimistic` or `undoable`.

## RowPatch

`RowPatch::new()` starts the values an [optimistic](optimistic.md) run shows in its row, and `set(column, value)` adds one by its typed column, as `RowPatch::new().set(Order::status, OrderStatus::Shipped)`. A value that doesn't fit the column doesn't compile.

## ActionResult

| Constructor or method | Does |
|---|---|
| `ActionResult::success(notification)` | A success toast, from a title or a `Notification` |
| `ActionResult::danger(notification)` | A danger toast |
| `ActionResult::notify(notification)` | The notification with its own status |
| `ActionResult::none()` | No toast |
| `ActionResult::download(download)` | A file, from a `laravel::http::Download` |
| `ActionResult::partial(completed, incomplete)` | A warning toast that lists the steps done and not done, each a label or an `ActionStep::new(label).reason(..)` |
| `.redirect(url)` | Goes to another page of the panel |
| `.redirect_external(url)` | Goes to another site through a full page load |
| `.open_in_new_tab()` | Opens the redirect in another tab |
| `.undo::<A>()` | Offers the record action `A` under the toast to reverse the run |
| `.data(value)` | Carries `Serialize` data for the MCP server and the HTTP API |

[Show the result](results.md) covers each, and the notification's own methods.

A bulk action's `handle` ends a record's run with `Err(Skip(reason).into())` to skip it, or `Err(Fail(reason).into())` to fail it with a reason. The run's `BulkOutcome` holds a `RecordOutcome` for each key: `Succeeded`, `Rejected`, `Failed` or `NotAttempted`, with its reason ([Report each record's outcome](bulk-actions.md#report-each-records-outcome)).

## BulkAction and BulkCollectionAction

A bulk action's definition is an `ActionDefinition<R::Model, Self::Input>`, as a record action's, and takes the trigger and modal options above except those that read one record. Its `authorize` runs on each selected record, and its `handle` on each allowed one, with the input by reference. A collection action's `handle` receives every allowed record at once and returns an `ActionResult`. `Skip`, `Fail` and the outcome types are in `halogen::action`, and `Skip` and `Fail` at the crate's root too.

## UrlAction

| Method | Takes | Does |
|---|---|---|
| `UrlAction::new` | `impl Into<String>` | Starts a URL action from its label, whose kebab case is its name |
| `url` | `Fn(&M) -> impl Into<Option<String>>` | The record's URL, or `None` to hide the action there |
| `open_url_in_new_tab` | | Opens the URL in another tab |
| `visible` | `Fn(&M) -> bool` | Hides the action on further records |
| `visible_to` | a policy ability of the user | Shows the action only to the users the ability allows |

It also takes every [trigger option](#triggers) that doesn't read a record or run anything, from `label` and `icon` to `badge` and `labeled_from`. [Link out with an action](url-actions.md) shows where it goes.

## Groups and lists

| Type | Holds | Takes |
|---|---|---|
| `Actions<R>` | A resource's record actions, header actions and their URL actions | `add`, `add_with`, `add_url`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `BulkActions<R>` | A list's toolbar | `add`, `add_collection`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `PageActions<P>` | A page's header | `add`, `add_with`, `group`, `in_panel` |
| `ActionGroup<R>` | One menu of record and URL actions | `add`, `add_with`, `add_url`, `group`, `button_group`, `dropdown_placement`, `dropdown_width`, `max_height`, and the trigger options |
| `BulkActionGroup<R>` | One menu of bulk actions | `add`, `add_collection`, and the trigger options |
| `PageActionGroup<P>` | One menu of a page's actions | `add`, `add_with`, `group`, `dropdown_placement`, `dropdown_width`, and the trigger options |

[Place actions on pages](placing-actions.md) shows each in place.

## Testing

`halogen::testing` runs each kind by its type: `call_action::<R, A>(key, input)`, `call_bulk_action::<R, A>(keys, input)`, `call_bulk_collection_action`, `call_resource_action::<R, A>(input)`, `call_page_action::<P, A>(input)` and `call_form_action::<R, A>(data)`. On a page, `assert_record_action_visible::<A>(key)`, `assert_record_action_disabled::<A>(key, tooltip)`, `assert_header_action_visible::<A>()` and `assert_action_has_label::<A>(label)` read what the user sees. [Test actions](../testing/actions.md) covers them all.

## See also

- How-to: [Write an action](write-an-action.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [`halogen::testing`](../testing/reference.md)
- Concept: [Actions](index.md)
