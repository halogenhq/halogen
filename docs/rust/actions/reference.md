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

Action traits describe the target and handler; `ActionDefinition` describes presentation and execution. Use this lookup beside [Write an action](write-an-action.md). Full generic bounds belong to the [action API](https://docs.rs/halogen/latest/halogen/action/index.html).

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

Authorization and handling return `laravel::Result` asynchronously. Record authorization receives the user and record; recordless authorization receives the user. `Input` is `()` or a struct deriving `Input`, `Serialize` and `Deserialize`.

`FooterAction<P>` maps parent modal input to another registered record action with `fill(record, user, parent)`. It declares the parent resource and also implements its record action trait.

## The action's ID

The derive supplies `ActionName::NAME` from the type name using Halogen's word-splitting rule: `MarkAsShipped` becomes `mark-as-shipped`, and `ExportCSV` becomes `export-csv`. Declare a stable ID explicitly when required:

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

Declared IDs use lowercase ASCII kebab case. Invalid IDs fail compilation. Duplicate action IDs within one list panic at registration.

## Action definitions [#actiondefinition]

`ActionDefinition<M, I>` has record model `M` and input `I`; recordless definitions use `()` for the model.

### Triggers

| Methods | Takes | Purpose |
|---|---|---|
| `label`, `label_with` | Label or record closure | Trigger wording |
| `icon`, `icon_with` | Icon or record closure | Trigger icon |
| `color`, `color_with` | Color or record closure | Trigger tone |
| `button`, `link`, `icon_button`, `badge` | No argument | Trigger form |
| `outlined` | No argument | Outlined button |
| `size`, `icon_position` | `ActionSize`, `IconPosition` | Size and icon placement |
| `labeled_from` | `ContainerSize` | Minimum width for visible label |
| `count_badge`, `badge_with` | `Badge` or `Fn(&M) -> Option<Badge>` | Count badge |
| `tooltip` | Text | Hover and focus explanation |
| `visible_with`, `disabled_with` | `Fn(&M) -> bool` | Record eligibility |
| `key_bindings` | Typed bindings | Keyboard triggers |

Record-dependent label, icon, color and badge closures are rejected on actions without an individual record. Icon-only triggers retain their accessible label.

### Modal

| Methods | Takes | Purpose |
|---|---|---|
| `schema` | Typed fields | Input form |
| `steps` | Typed steps | Wizard, mutually exclusive with `schema` |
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

Record fills and content require a record. [Modal input](modals.md) covers uploads and relationship restrictions.

### Confirmation and authorization

| Method | Purpose |
|---|---|
| `requires_confirmation` | Ask before running |
| `requires_password_confirmation` | Require recent identity confirmation |
| `destructive` | Mark destructive MCP work |
| `authorization_tooltip` | Keep a disabled trigger with denial text |
| `authorization_notification` | Report denial in a toast |
| `authorization_message` | Fallback denial wording |

Presentation cannot grant permission. The endpoint repeats the action's authorization.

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
| `deselect_records_after_completion` | No argument | Clear completed selection |
| `access_selected_records` | Typed input field | Supply selected route keys |
| `in_modal` | No argument | Read-only View modal |
| `excluded_attributes` | Typed columns | Replication exclusions |
| `mutate_record_data_with` | Data and original-record closure | Replication changes |

Queueing cannot combine with downloads, optimistic patches or automatic Undo. `in_modal` is View-only; replication options are Replicate-only. Invalid combinations panic during registration.

## Row patches [#rowpatch]

`RowPatch::new().set(column, value)` builds typed optimistic values. A mismatched value fails compilation. The server still performs the handler's write and version check; a patch predicts a result rather than granting it.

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

`ActionStep::new(label).reason(text)` names a step and its reason. [Return an action's result](results.md) explains the user-facing choices.

## Bulk outcomes [#bulkaction-and-bulkcollectionaction]

`BulkOutcome` tracks `RecordOutcome::{Succeeded, Rejected, Failed, NotAttempted}`. `Skip` rejects a record with a reason; `Fail` records a failure. Collection handlers receive the allowed selection together and return one `ActionResult`.

## URL actions [#urlaction]

`UrlAction::new(label)` derives a link ID. `url_with` computes an optional URL; `visible_with` limits records and `open_url_in_new_tab` selects a separate tab. Shared trigger options style the link. The destination authorizes its own requests.

## Groups and lists

| List | Registration |
|---|---|
| `Actions<R>` | `add`, `add_with`, `add_url`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `BulkActions<R>` | `add`, `add_collection`, `add_resource_action`, `add_export`, `add_import`, `group`, `in_panel` |
| `PageActions<P>` | `add`, `add_with`, `group`, `in_panel` |
| `ActionGroup<R>` | Record and URL actions, nested groups, dropdown layout |
| `BulkActionGroup<R>` | Bulk and collection actions |
| `PageActionGroup<P>` | Page actions and nested groups |

## Testing

Use typed endpoint helpers such as `call_action`, `call_bulk_action`, `call_bulk_collection_action`, `call_resource_action`, `call_page_action` and `call_form_action`. Drawn-state assertions distinguish hidden, disabled and labelled triggers. [Test actions](../testing/actions.md) gives their arguments.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [Testing helpers](../testing/reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
