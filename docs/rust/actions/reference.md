---
title: Action definitions and results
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

An action's trait describes its target and its handler; `ActionDefinition` describes how it looks and runs. Use this lookup beside [Write an action](write-an-action.md). The full generic bounds are in the [action API](https://docs.rs/halogen/latest/halogen/action/index.html).

## The traits

| Trait | Target | Handler input | Result |
|---|---|---|---|
| `Action<R>` | Mutable record and user | Owned input | `ActionResult` |
| `BulkAction<R>` | One mutable selected record and user | Shared input reference | `()` |
| `BulkCollectionAction<R>` | Mutable allowed selection and user | Shared input reference | `ActionResult` |
| `ResourceAction<R>` | User, without a record | Owned input | `ActionResult` |
| `PageAction<P>` | Page user | Owned input | `ActionResult` |
| `UserMenuAction<U>` | Signed-in user | Owned input | `ActionResult` |
| `FormAction<M>` | Mutable unsaved form state and user | Form state | `ActionResult` |

Authorization and handling are async and return `laravel::Result`. A record action's authorization receives the user and the record; an action on no record's receives the user. `Input` is `()` or a struct deriving `Input`, `Serialize` and `Deserialize`.

`FooterAction<P>` maps a parent modal's input to another record action's with `fill(record, user, parent)`. It names the parent's resource and also implements its record action trait.

## The action's ID

The derive supplies `ActionName::NAME` from the type's name by Halogen's word-splitting rule: `MarkAsShipped` becomes `mark-as-shipped`, and `ExportCSV` becomes `export-csv`. Declare a stable ID when you need one:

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

A declared ID is lowercase ASCII kebab case, and an invalid one fails compilation. Two actions of one ID in a list panic at registration.

## Action definitions [#actiondefinition]

`ActionDefinition<M, I>` has the record's model `M` and the input `I`; an action on no record uses `()` for the model.

### Triggers

| Methods | Takes | Purpose |
|---|---|---|
| `label`, `label_with` | Label or record closure | Trigger wording |
| `icon`, `icon_with` | Icon or record closure | Trigger icon |
| `color`, `color_with` | Color or record closure | Trigger tone |
| `button`, `link`, `icon_button`, `badge` | No argument | Trigger form |
| `outlined` | No argument | Outlined button |
| `size`, `icon_position` | `ActionSize`, `IconPosition` | Size and icon placement |
| `labeled_from` | `ContainerSize` | Minimum width for a visible label |
| `count_badge` | `Badge` | Fixed badge on the trigger's corner |
| `badge_with` | `Fn(&M) -> Option<Badge>` | Badge per record |
| `count_badge_with` | `async Fn(U) -> laravel::Result<Option<Badge>>` | Badge per request, for the user |
| `tooltip` | Text | Hover and focus explanation |
| `visible_with`, `disabled_with` | `Fn(&M) -> bool` | Record eligibility |
| `key_bindings` | Typed bindings | Keyboard triggers |

The record's label, icon, color and badge closures are refused on an action without a record. `count_badge_with` is the reverse: only a resource's or a page's action on no record reads its badge for the request's user, in place of its `count_badge`, and `None` drops it. The panel refuses it on a record action and on an action that `Panel::resources_with` adds:

```text
the action `mark-as-shipped` reads its badge per request with `count_badge_with`, which only a resource's or a page's action on no record does: a record action reads one per record with `badge_with`
```

Its closure's user is the resource's or the page's, and one of another type fails the boot:

```text
the action `import-stock`'s `count_badge_with` takes a `app::models::customer::Customer`, but its user is a `app::models::user::User`
```

An icon-only trigger keeps its label as its accessible name.

### Modal

| Methods | Takes | Purpose |
|---|---|---|
| `schema` | Typed fields | Input form |
| `steps` | Typed steps | Wizard, exclusive with `schema` |
| `fill_with` | Record and user closure returning input | Initial values |
| `content` | `Infolist<M>` | Read-only record details |
| `modal_heading`, `modal_heading_with` | Text or record closure | Heading |
| `modal_description`, `modal_description_with` | Text or record closure | Consequence |
| `modal_submit_action_label` | Text | Submit wording |
| `modal_icon`, `modal_icon_color` | Icon, color | Heading icon |
| `modal_width`, `modal_alignment` | Width, alignment | Layout |
| `sticky_modal_header`, `sticky_modal_footer` | No argument | Fixed scrolling edges |
| `without_closing_by_clicking_away` | No argument | Outside-click opt-out |
| `slide_over`, `slide_over_position` | Flag, side | Side sheet |
| `extra_footer_action::<A>` | Action type | Alternate submission |

Record fills and content need a record. A record action's modal loads each footer action's state on its record as it opens: a footer action that its `visible_with` or its authorization hides stays out of the footer, a disabled one shows why, and one denied with `authorization_notification` toasts the denial when chosen. [Modal input](modals.md) covers uploads, relationship restrictions and footer actions.

### Confirmation and authorization

| Method | Purpose |
|---|---|
| `requires_confirmation` | Ask before running |
| `requires_password_confirmation` | Require a recent confirmation of the user's identity |
| `destructive` | Mark destructive MCP work |
| `authorization_tooltip` | Keep a disabled trigger with the denial's text |
| `authorization_notification` | Report the denial in a toast |
| `authorization_message` | Fallback wording for a denial |

These options change presentation and grant nothing. The endpoint repeats the action's authorization. They apply to a page's header as they do to a resource's.

### How the run behaves

| Method | Takes | Purpose |
|---|---|---|
| `requires_version` | No argument | Compare a supplied record version |
| `optimistic_with` | `Fn(&M) -> RowPatch<M>` | Predict a record action's values; empty input only |
| `undoable` | No argument | Cache changed form values for Undo |
| `queued` | No argument | Dispatch background work |
| `rate_limit` | `Limit` | Cap attempts over a period |
| `rate_limited_notification_with` | `Fn(ExactDuration) -> Notification` | Explain throttling |
| `downloads` | No argument | Enable record file results |
| `atomic` | No argument | Roll back bulk work together |
| `success_notification_title`, `failure_notification_title` | Label | Bulk summary headings |
| `deselect_records_after_completion` | No argument | Clear the completed selection |
| `access_selected_records` | Typed input field | Supply the selected route keys |
| `in_modal` | No argument | Read-only View modal |
| `excluded_attributes` | Typed columns | Replication exclusions |
| `mutate_record_data_with` | Data and original-record closure | Replication changes |

Queueing can't combine with downloads, optimistic patches or automatic Undo. `in_modal` belongs to View and the replication options to Replicate. An invalid combination panics at registration.

## Row patches [#rowpatch]

`RowPatch::new().set(column, value)` builds typed optimistic values, and a mismatched value fails compilation. The server still runs the handler's write and the version check; a patch predicts a result and grants nothing.

## Action results [#actionresult]

| Constructor or method | Result |
|---|---|
| `success`, `danger`, `notify`, `none` | Toast outcome or silence |
| `download` | Framework download |
| `partial` | Completed and incomplete `ActionStep` lists |
| `redirect`, `redirect_external`, `open_in_new_tab` | Navigation |
| `undo::<A>` | Typed reversal |
| `data`, `data_value` | Attach or read serializable result data |
| `is_partial` | Inspect a partial outcome |

`ActionStep::new(label).reason(text)` names a step and its reason. [Return an action's result](results.md) explains the choices a user sees.

## Bulk outcomes [#bulkaction-and-bulkcollectionaction]

`BulkOutcome` tracks `RecordOutcome::{Succeeded, Rejected, Failed, NotAttempted}`. `Skip` rejects a record with a reason, and `Fail` records a failure. A collection handler receives the allowed selection at once and returns one `ActionResult`.

## URL actions [#urlaction]

| Builder | Placed with | URL from | Hidden when |
|---|---|---|---|
| `UrlAction<M>` | `add_url` in record actions and the Edit and View headers, `ActionGroup::add_url`, an entry's `suffix_url_action` | `url_with(Fn(&M) -> Option<String>)` | No URL, an unsafe URL, `visible_with` is false, or `visible_for` denies |
| `ResourceUrlAction<R>` | `add_resource_url` in a resource's headers | `url_with(Fn(&User) -> laravel::Result<String>)` | An unsafe URL, or `visible_for` denies |

Each derives its ID from its label, takes the shared trigger options and `open_url_in_new_tab`, and has no endpoint: the page it opens authorizes its own requests. `visible_for` takes an ability without a record, such as `ProductPolicy::create`. A `ResourceUrlAction` also takes `count_badge_with`, read for the user on each request, and fails the boot without a URL. [Link out with an action](url-actions.md) shows both.

## Groups and lists

| List | Registration |
|---|---|
| `Actions<R>` | `add`, `add_with`, `add_url`, `add_resource_action`, `add_resource_url`, `add_export`, `add_import`, `group`, `in_panel` |
| `BulkActions<R>` | `add`, `add_collection`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `PageActions<P>` | `add`, `add_with`, `group`, `in_panel` |
| `ActionGroup<R>` | Record and URL actions, nested groups, dropdown layout |
| `BulkActionGroup<R>` | Bulk and collection actions |
| `PageActionGroup<P>` | Page actions and nested groups |

## Testing

The typed endpoint helpers are `call_action`, `call_footer_action`, `call_bulk_action`, `call_bulk_collection_action`, `call_resource_action`, `call_page_action` and `call_form_action`; `action_modal` and `footer_action_modal` load a record modal as the page does. The drawn-state assertions tell hidden, disabled and labelled triggers apart on resource pages and page headers. [Test actions](../testing/actions.md) gives their arguments.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [Testing helpers](../testing/reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
