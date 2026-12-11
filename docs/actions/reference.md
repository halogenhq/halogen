---
title: Action and ActionDefinition
description: Look up action trait contracts, definition options, results, URL actions and the lists that register them.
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

Look up action traits, definition options, result types and registration lists; [docs.rs](https://docs.rs/halogen/latest/halogen/action/index.html) provides full signatures and bounds.

## The traits

Derive `halogen::Action` to implement `ActionName`. Its `NAME` is the type name in kebab case, such as `mark-as-shipped`. Implement the trait for the operation's target:

| Trait | `authorize` arguments | `handle` arguments | Handler result | Guide |
|---|---|---|---|---|
| `Action<R>` | `&R::User`, `&R::Model` | `&mut R::Model`, `&R::User`, `Self::Input` | `ActionResult` | [Record actions](write-an-action.md) |
| `BulkAction<R>` | `&R::User`, `&R::Model` | `&mut R::Model`, `&R::User`, `&Self::Input` | `()` | [Bulk actions](bulk-actions.md) |
| `BulkCollectionAction<R>` | `&R::User`, `&R::Model` | `&mut [R::Model]`, `&R::User`, `&Self::Input` | `ActionResult` | [Collection actions](bulk-actions.md#handle-the-selection-in-one-call) |
| `ResourceAction<R>` | `&R::User` | `&R::User`, `Self::Input` | `ActionResult` | [Resource actions](placing-actions.md#run-an-action-on-no-record) |
| `PageAction<P>` | Page user | Page user, `Self::Input` | `ActionResult` | [Page actions](placing-actions.md#on-a-page-or-a-dashboard) |
| `UserMenuAction<U>` | `&U` | `&U`, `Self::Input` | `ActionResult` | [User menu actions](placing-actions.md#in-the-user-menu) |
| `FormAction<M>` | `&Self::User`, `Option<&M>` | `&mut FormState<M>`, `&Self::User` | `ActionResult` | [Form actions](../forms/form-actions.md) |

Authorization and handling are async and return `laravel::Result`. The synchronous `definition` configures presentation and execution. For actions with an associated `Input`, use `()` or a struct deriving `halogen::Input`, `Serialize` and `Deserialize`; see [Modal input](modals.md).

`FooterAction<P>` connects an alternate record action to a parent modal's input `P`. Its `Resource` names the parent resource, and `fill(record, user, parent)` constructs the alternate input. The alternate also implements `Action<R>`; see [Footer actions](modals.md#offer-another-action-in-the-footer).

## ActionDefinition

`ActionDefinition<M, I>` configures a trigger, modal and run. `M` is the record model, or `()` for recordless actions; `I` is the input. Builder methods return the definition for chaining.

### Triggers

| Method | Argument | Effect |
|---|---|---|
| `label` | `impl Into<Label>` | Override the sentence-case type label |
| `label_using` | `Fn(&M) -> impl Into<Label>` | Compute the record label and default modal heading |
| `icon`, `icon_using` | `Icon`, `Fn(&M) -> Icon` | Set a shared or record-specific icon |
| `color`, `color_using` | `Color`, `Fn(&M) -> Color` | Color the trigger; danger actions receive destructive menu placement |
| `button`, `link`, `icon_button`, `badge` | None | Choose trigger presentation |
| `outlined` | None | Outline a button instead of filling it |
| `size` | `ActionSize` | `ExtraSmall`, `Small` (default), `Medium` or `Large` |
| `icon_position` | `IconPosition` | Place the icon before or after the label |
| `labeled_from` | `ContainerSize` | Show the label at this container size and above |
| `count_badge` | `Badge` | Add a corner count |
| `badge_using` | `Fn(&M) -> Option<Badge>` | Compute a corner count per record |
| `tooltip` | `impl Into<String>` | Text on hover or focus, including a disabled reason |
| `visible` | `Fn(&M) -> bool` | Hide records where false |
| `disabled` | `Fn(&M) -> bool` | Disable records where true |
| `key_bindings` | `IntoIterator<Item = KeyBinding>` | Assign [keyboard shortcuts](key-bindings.md) |

Icon-only triggers retain their label as an accessible name and default tooltip. Touch targets remain at least 44 pixels. `ActionSize`, `IconPosition` and `ContainerSize` are in `halogen::schema`.

The record-dependent `label_using`, `icon_using`, `color_using` and `badge_using` options are rejected during registration on bulk, resource, page, user menu and form actions.

### Modal

| Method | Argument | Effect |
|---|---|---|
| `schema` | Field components | Collect typed input |
| `steps` | `IntoIterator<Item = Step>` | Collect input in a wizard; mutually exclusive with `schema` |
| `fill` | `Fn(&M, &User) -> I` | Initialize input from the record and user |
| `content` | `Infolist<M>` | Show read-only record entries above fields |
| `modal_heading`, `modal_heading_using` | Text, `Fn(&M) -> String` | Set a fixed or record-specific heading |
| `modal_description`, `modal_description_using` | Text, `Fn(&M) -> String` | Set a fixed or record-specific description |
| `modal_submit_action_label` | Text | Set the submit button label |
| `modal_icon`, `modal_icon_color` | `Icon`, `Color` | Set the heading icon and color |
| `modal_width` | `Width` | Limit modal width |
| `modal_alignment` | `Alignment` | Align header and buttons |
| `sticky_modal_header`, `sticky_modal_footer` | None | Keep heading or buttons visible while scrolling |
| `without_closing_by_clicking_away` | None | Ignore outside clicks |
| `slide_over` | None | Open from the side |
| `slide_over_position` | `SlideOverPosition` | Choose start or end side |
| `extra_footer_action::<A>` | Type parameter | Offer an alternate record action |

[Modal configuration](modals.md) lists defaults and field restrictions. `fill`, `content` and the record-specific heading and description require a record action.

### Confirmation and authorization

| Method | Effect |
|---|---|
| `requires_confirmation` | Open a [confirmation](confirmation.md) before running |
| `requires_password_confirmation` | Require [recent identity verification](confirmation.md#ask-for-the-password-first) |
| `destructive` | Mark destructive work for [MCP confirmation](confirmation.md#confirm-runs-that-come-from-ai-clients) and `destructiveHint` |
| `authorization_tooltip` | Show policy denial on a disabled trigger |
| `authorization_notification` | Show policy denial in a toast when triggered |
| `authorization_message` | Supply fallback text for a denial without a message |

### How the run behaves

| Method | Argument | Effect and scope |
|---|---|---|
| `requires_version` | None | Check the submitted version for record and bulk actions; see [Versioned runs](optimistic.md#run-on-the-record-as-the-user-saw-it) |
| `optimistic` | `Fn(&M) -> RowPatch<M>` | Preview row changes and enable version checks; record actions with `Input = ()` |
| `undoable` | None | Offer automatic [Undo](undo.md); record and bulk actions |
| `queued` | None | [Queue](queued-actions.md) record, bulk or collection work |
| `rate_limit` | `u32` | Limit attempts per minute |
| `rate_limit` | `Limit` | Use another framework rate limit |
| `rate_limited_notification_using` | `Fn(ExactDuration) -> Notification` | Customize refusal after setting a limit; see [Rate limits](rate-limits.md) |
| `downloads` | None | Enable [file results](results.md#hand-the-user-a-file) on record actions |
| `atomic` | None | Roll back bulk work on failure; see [Atomic runs](bulk-actions.md#run-on-all-or-none) |
| `success_notification_title`, `failure_notification_title` | `impl Into<Label>` | Title complete or incomplete bulk outcomes |
| `deselect_records_after_completion` | None | Clear the bulk selection |
| `access_selected_records` | Input field of `Vec<RouteKey>` | Pass [selected keys](bulk-actions.md#read-the-selection-from-a-record-action) to a record action |
| `in_modal` | None | Open `ViewAction` in a read-only modal |
| `excluded_attributes` | Tuple of model columns | Omit values when [replicating](built-in-actions.md#copy-a-record) |
| `mutate_record_data_using` | `Fn(&mut FormData<M>, &M)` | Adjust replicated values |

Invalid option combinations panic during registration. Queued actions cannot download, patch rows optimistically or offer automatic Undo. Copy options require `ReplicateAction`.

## RowPatch

`RowPatch::new()` constructs an empty optimistic patch. Chain `set(column, value)` to add typed values, such as `RowPatch::new().set(Order::status, OrderStatus::Shipped)`. A value incompatible with its column fails to compile. [Optimistic actions](optimistic.md) describes preview and refusal behavior.

## ActionResult

| Constructor or method | Effect |
|---|---|
| `success(notification)` | Success toast from a title or notification |
| `danger(notification)` | Danger toast |
| `notify(notification)` | Toast retaining the supplied status |
| `none()` | No action toast |
| `download(download)` | Send a `laravel::http::Download` |
| `partial(completed, incomplete)` | Warning listing finished and unfinished steps |
| `.redirect(url)` | Inertia visit |
| `.redirect_external(url)` | Full page load |
| `.open_in_new_tab()` | Open the redirect destination separately |
| `.undo::<A>()` | Offer a record action to reverse the run |
| `.data(value)` | Attach serializable application data |
| `.data_value()` | Read attached JSON data or its serialization error |
| `.is_partial()` | Test whether the result reports partial work |

`ActionStep::new(label).reason(text)` adds a reason to a partial-work step. [Show the result](results.md) covers presentation and navigation.

## BulkAction and BulkCollectionAction

Both traits authorize each selected record and share one validated input. `BulkAction` calls `handle` for each allowed record. Return `Skip` to reject a record with a reason or `Fail` to report a failure. `BulkOutcome` retains `RecordOutcome` values: `Succeeded`, `Rejected`, `Failed` and `NotAttempted`. See [Outcome reporting](bulk-actions.md#report-each-records-outcome).

`BulkCollectionAction` receives all allowed records in one call and returns an `ActionResult`. `Skip`, `Fail` and outcome types are in `halogen::action`; `Skip` and `Fail` are also available at the crate root.

## UrlAction

| Method | Argument | Effect |
|---|---|---|
| `UrlAction::new` | Label text | Construct the link and derive its kebab-case name |
| `url` | `Fn(&M) -> impl Into<Option<String>>` | Supply a URL or hide the link with `None` |
| `open_url_in_new_tab` | None | Open separately |
| `visible` | `Fn(&M) -> bool` | Restrict visible records |
| `visible_to` | User policy ability | Restrict visible users |

URL actions accept the shared [trigger styling](#triggers), including icons, badges and responsive labels. [Link out with an action](url-actions.md) covers safe URLs and placement.

## Groups and lists

| Type | Contents | Registration and layout methods |
|---|---|---|
| `Actions<R>` | Resource record, header and URL actions | `add`, `add_with`, `add_url`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `BulkActions<R>` | Bulk and toolbar actions | `add`, `add_collection`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `PageActions<P>` | Page header actions | `add`, `add_with`, `group`, `in_panel` |
| `ActionGroup<R>` | Record and URL menu items | `add`, `add_with`, `add_url`, `group`, `button_group`, `dropdown_placement`, `dropdown_width`, `max_height` |
| `BulkActionGroup<R>` | Bulk menu items | `add`, `add_collection` |
| `PageActionGroup<P>` | Page menu items | `add`, `add_with`, `group`, `dropdown_placement`, `dropdown_width` |

Groups also accept trigger options. [Place actions on pages](placing-actions.md) describes ordering, defaults and overflow.

## Testing

Call actions through `halogen::testing`: `call_action::<R, A>`, `call_bulk_action::<R, A>`, `call_bulk_collection_action`, `call_resource_action::<R, A>`, `call_page_action::<P, A>` and `call_form_action::<R, A>`.

Inspect rendered state with `assert_record_action_visible::<A>`, `assert_record_action_disabled::<A>`, `assert_header_action_visible::<A>` and `assert_action_has_label::<A>`. [Test actions](../testing/actions.md) provides arguments and examples.

## See also

- How-to: [Write an action](write-an-action.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [`halogen::testing`](../testing/reference.md)
- Concept: [Actions](index.md)
