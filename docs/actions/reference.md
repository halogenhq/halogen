---
title: Action and ActionDefinition
description: Look up action trait contracts, IDs, definition options, results, URL actions and the lists that register them.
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

Look up the action traits, their IDs, the definition's options, the result types and the lists that register actions; [docs.rs](https://docs.rs/halogen/latest/halogen/action/index.html) gives the full signatures and bounds.

## The traits

Derive `halogen::Action` to implement `ActionName`, then implement the trait of the operation's target:

| Trait | `authorize` arguments | `handle` arguments | Handler result | Guide |
|---|---|---|---|---|
| `Action<R>` | `&R::User`, `&R::Model` | `&mut R::Model`, `&R::User`, `Self::Input` | `ActionResult` | [Record actions](write-an-action.md) |
| `BulkAction<R>` | `&R::User`, `&R::Model` | `&mut R::Model`, `&R::User`, `&Self::Input` | `()` | [Bulk actions](bulk-actions.md) |
| `BulkCollectionAction<R>` | `&R::User`, `&R::Model` | `&mut [R::Model]`, `&R::User`, `&Self::Input` | `ActionResult` | [Collection actions](bulk-actions.md#handle-the-selection-in-one-call) |
| `ResourceAction<R>` | `&R::User` | `&R::User`, `Self::Input` | `ActionResult` | [Resource actions](placing-actions.md#run-an-action-on-no-record) |
| `PageAction<P>` | The page's user | The page's user, `Self::Input` | `ActionResult` | [Page actions](placing-actions.md#on-a-page-or-a-dashboard) |
| `UserMenuAction<U>` | `&U` | `&U`, `Self::Input` | `ActionResult` | [User menu actions](placing-actions.md#in-the-user-menu) |
| `FormAction<M>` | `&Self::User`, `Option<&M>` | `&mut FormState<M>`, `&Self::User` | `ActionResult` | [Form actions](../forms/form-actions.md) |

Authorization and handling are async and return `laravel::Result`. The synchronous `definition` configures the presentation and the run. An action's `Input` is `()` or a struct that derives `halogen::Input`, `Serialize` and `Deserialize`; see [Modal input](modals.md).

`FooterAction<P>` connects another record action to a parent modal's input `P`. Its `Resource` names the parent resource, and `fill(record, user, parent)` builds the other action's input. That action also implements `Action<R>`; see [Footer actions](modals.md#offer-another-action-in-the-footer).

## The action's ID

`ActionName::NAME` is the action's ID: the last segment of its URL, such as `…/actions/mark-as-shipped`, its key in the page's props and the start of its default label, "Mark as shipped". The derive takes it from the type's name by [Halogen's naming rule](../reference/routes.md#how-names-become-urls), which splits the name into words before each capital, a run of capitals counting as one word, and joins them with dashes: `MarkAsShipped` is `mark-as-shipped`, and `ExportCSV` is `export-csv`.

Declare the ID with `#[action(id = "..")]` to keep a URL that links and tests use after you rename the type, or when the type's name has letters outside ASCII:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
# use halogen::{ActionDefinition, ActionResult};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::{Order, User};
use halogen::Action;

#[derive(Action)]
#[action(id = "mark-as-shipped")]
pub struct ShipOrder;
# impl Action<OrderResource> for ShipOrder {
#     type Input = ();
#     fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
#         definition
#     }
#     async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
#     async fn handle(_order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }
# fn main() {}
```

An ID is in kebab case: lowercase ASCII letters and digits in words joined by single dashes. A declared ID that isn't, or a derived one from a name with letters outside ASCII, fails to compile. Two actions with one ID in the same list panic at registration, with a message that asks you to declare another for one of them.

## ActionDefinition

`ActionDefinition<M, I>` configures a trigger, its modal and its run. `M` is the record's model, or `()` for an action on no record; `I` is the input. The builder's methods return the definition for chaining.

### Triggers

| Method | Argument | Effect |
|---|---|---|
| `label` | `impl Into<Label>` | Overrides the label that the ID gives as a sentence |
| `label_with` | `Fn(&M) -> impl Into<Label>` | Computes the record's label and the default modal heading |
| `icon`, `icon_with` | `Icon`, `Fn(&M) -> Icon` | Sets a shared or a record's own icon |
| `color`, `color_with` | `Color`, `Fn(&M) -> Color` | Colors the trigger; a danger action takes the destructive place in menus |
| `button`, `link`, `icon_button`, `badge` | None | Chooses the trigger's presentation |
| `outlined` | None | Outlines a button rather than filling it |
| `size` | `ActionSize` | `ExtraSmall`, `Small` (the default), `Medium` or `Large` |
| `icon_position` | `IconPosition` | Puts the icon before or after the label |
| `labeled_from` | `ContainerSize` | Shows the label from this container size up |
| `count_badge` | `Badge` | Adds a count in the corner |
| `badge_with` | `Fn(&M) -> Option<Badge>` | Computes a record's count in the corner |
| `tooltip` | `impl Into<String>` | Text on hover or focus, a disabled trigger's reason included |
| `visible` | `Fn(&M) -> bool` | Hides the action on the records where it's false |
| `disabled` | `Fn(&M) -> bool` | Disables the action on the records where it's true |
| `key_bindings` | `IntoIterator<Item = KeyBinding>` | Assigns [keyboard shortcuts](key-bindings.md) |

An icon-only trigger keeps its label as its accessible name and its default tooltip. Touch targets stay at least 44 pixels. `ActionSize`, `IconPosition` and `ContainerSize` are in `halogen::schema`.

Registration refuses the record's own `label_with`, `icon_with`, `color_with` and `badge_with` on bulk, resource, page, user menu and form actions.

### Modal

| Method | Argument | Effect |
|---|---|---|
| `schema` | Field components | Collects typed input |
| `steps` | `IntoIterator<Item = Step>` | Collects the input in a wizard; excludes `schema` |
| `fill` | `Fn(&M, &User) -> I` | Starts the input from the record and the user |
| `content` | `Infolist<M>` | Shows the record's read-only entries above the fields |
| `modal_heading`, `modal_heading_with` | Text, `Fn(&M) -> String` | Sets a fixed or a record's own heading |
| `modal_description`, `modal_description_with` | Text, `Fn(&M) -> String` | Sets a fixed or a record's own description |
| `modal_submit_action_label` | Text | Sets the submit button's label |
| `modal_icon`, `modal_icon_color` | `Icon`, `Color` | Sets the heading's icon and its color |
| `modal_width` | `Width` | Limits the modal's width |
| `modal_alignment` | `Alignment` | Aligns the header and the buttons |
| `sticky_modal_header`, `sticky_modal_footer` | None | Keeps the heading or the buttons in view while scrolling |
| `without_closing_by_clicking_away` | None | Ignores clicks outside |
| `slide_over` | None | Opens from the side |
| `slide_over_position` | `SlideOverPosition` | Chooses the start or the end side |
| `extra_footer_action::<A>` | Type parameter | Offers another record action |

[Modal configuration](modals.md) lists the defaults and the fields' restrictions. `fill`, `content` and the record's own heading and description need a record action.

### Confirmation and authorization

| Method | Effect |
|---|---|
| `requires_confirmation` | Opens a [confirmation](confirmation.md) before the run |
| `requires_password_confirmation` | Requires a [recent identity check](confirmation.md#ask-for-the-password-first) |
| `destructive` | Marks destructive work for [MCP confirmation](confirmation.md#confirm-runs-that-come-from-ai-clients) and `destructiveHint` |
| `authorization_tooltip` | Shows the policy's denial on a disabled trigger |
| `authorization_notification` | Shows the policy's denial in a toast when triggered |
| `authorization_message` | Gives the text of a denial without a message |

### How the run behaves

| Method | Argument | Effect and scope |
|---|---|---|
| `requires_version` | None | Checks the submitted version for record and bulk actions; see [Versioned runs](optimistic.md#run-on-the-record-as-the-user-saw-it) |
| `optimistic` | `Fn(&M) -> RowPatch<M>` | Previews the row's changes and checks versions; record actions with `Input = ()` |
| `undoable` | None | Offers an automatic [Undo](undo.md); record and bulk actions |
| `queued` | None | [Queues](queued-actions.md) record, bulk or collection work |
| `rate_limit` | `u32` | Limits the attempts a minute |
| `rate_limit` | `Limit` | Uses another framework rate limit |
| `rate_limited_notification_with` | `Fn(ExactDuration) -> Notification` | Shapes the refusal once a limit is set; see [Rate limits](rate-limits.md) |
| `downloads` | None | Enables [file results](results.md#hand-the-user-a-file) on record actions |
| `atomic` | None | Rolls back bulk work when it fails; see [Atomic runs](bulk-actions.md#run-on-all-or-none) |
| `success_notification_title`, `failure_notification_title` | `impl Into<Label>` | Titles complete or incomplete bulk outcomes |
| `deselect_records_after_completion` | None | Clears the bulk selection |
| `access_selected_records` | An input field of `Vec<RouteKey>` | Passes the [selected keys](bulk-actions.md#read-the-selection-from-a-record-action) to a record action |
| `in_modal` | None | Opens `ViewAction` in a read-only modal |
| `excluded_attributes` | A tuple of model columns | Leaves values out when [replicating](built-in-actions.md#copy-a-record) |
| `mutate_record_data_with` | `Fn(&mut FormData<M>, &M)` | Adjusts the replicated values |

An invalid combination of options panics at registration. Queued actions can't download, patch rows optimistically or offer an automatic Undo. The copy options need `ReplicateAction`.

## RowPatch

`RowPatch::new()` builds an empty optimistic patch. Chain `set(column, value)` to add typed values, such as `RowPatch::new().set(Order::status, OrderStatus::Shipped)`. A value that doesn't fit its column fails to compile. [Optimistic actions](optimistic.md) describes the preview and the refusal.

## ActionResult

| Constructor or method | Effect |
|---|---|
| `success(notification)` | A success toast from a title or a notification |
| `danger(notification)` | A danger toast |
| `notify(notification)` | A toast that keeps the given status |
| `none()` | No toast |
| `download(download)` | Sends a `laravel::http::Download` |
| `partial(completed, incomplete)` | A warning that lists the finished and the unfinished steps |
| `.redirect(url)` | An Inertia visit |
| `.redirect_external(url)` | A full page load |
| `.open_in_new_tab()` | Opens the redirect's destination on its own |
| `.undo::<A>()` | Offers a record action that reverses the run |
| `.data(value)` | Attaches serializable application data |
| `.data_value()` | Reads the attached JSON data or its serialization error |
| `.is_partial()` | Whether the result reports partial work |

`ActionStep::new(label).reason(text)` adds a reason to a step of partial work. [Show the result](results.md) covers the presentation and the navigation.

## BulkAction and BulkCollectionAction

Both traits authorize each selected record and share one validated input. `BulkAction` calls `handle` for each record it may run on. Return `Skip` to refuse a record with a reason, or `Fail` to report a failure. `BulkOutcome` keeps the `RecordOutcome` values: `Succeeded`, `Rejected`, `Failed` and `NotAttempted`. See [Outcome reporting](bulk-actions.md#report-each-records-outcome).

`BulkCollectionAction` receives every record it may run on in one call and returns an `ActionResult`. `Skip`, `Fail` and the outcome types are in `halogen::action`; `Skip` and `Fail` are at the crate's root too.

## UrlAction

| Method | Argument | Effect |
|---|---|---|
| `UrlAction::new` | Label text | Builds the link and derives its kebab-case name from the label |
| `url` | `Fn(&M) -> impl Into<Option<String>>` | Gives a URL, or hides the link with `None` |
| `open_url_in_new_tab` | None | Opens it on its own |
| `visible` | `Fn(&M) -> bool` | Keeps it to some records |
| `visible_for` | A user policy ability | Keeps it to some users |

URL actions take the shared [trigger styling](#triggers), icons, badges and responsive labels included. [Link out with an action](url-actions.md) covers safe URLs and placement.

## Groups and lists

| Type | Contents | Registration and layout methods |
|---|---|---|
| `Actions<R>` | A resource's record, header and URL actions | `add`, `add_with`, `add_url`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `BulkActions<R>` | Bulk and toolbar actions | `add`, `add_collection`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `PageActions<P>` | A page's header actions | `add`, `add_with`, `group`, `in_panel` |
| `ActionGroup<R>` | Record and URL menu items | `add`, `add_with`, `add_url`, `group`, `button_group`, `dropdown_placement`, `dropdown_width`, `max_height` |
| `BulkActionGroup<R>` | Bulk menu items | `add`, `add_collection` |
| `PageActionGroup<P>` | Page menu items | `add`, `add_with`, `group`, `dropdown_placement`, `dropdown_width` |

Groups take the trigger's options too. [Place actions on pages](placing-actions.md) describes the order, the defaults and the overflow.

## Testing

Call actions through `halogen::testing`: `call_action::<R, A>`, `call_bulk_action::<R, A>`, `call_bulk_collection_action`, `call_resource_action::<R, A>`, `call_page_action::<P, A>` and `call_form_action::<R, A>`, each at the action's ID.

Inspect the drawn state with `assert_record_action_visible::<A>`, `assert_record_action_disabled::<A>`, `assert_header_action_visible::<A>` and `assert_action_has_label::<A>`. [Test actions](../testing/actions.md) gives the arguments and examples.

## See also

- How-to: [Write an action](write-an-action.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [Routes and query strings](../reference/routes.md)
- Reference: [`halogen::testing`](../testing/reference.md)
- Concept: [Actions](index.md)
