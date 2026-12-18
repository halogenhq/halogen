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

Choose a trait for the target, configure `ActionDefinition` for the trigger and return the result the user should see. [Write an action](write-an-action.md) gives a complete implementation. The [action API](https://docs.rs/halogen/latest/halogen/action/index.html) lists full bounds.

## The traits

| Trait | Handler arguments in order | Success value |
|---|---|---|
| `Action<R>` | Mutable record, user, owned input | `ActionResult` |
| `BulkAction<R>` | One mutable record, user, borrowed input | `()` |
| `BulkCollectionAction<R>` | Mutable slice of allowed records, user, borrowed input | `ActionResult` |
| `ResourceAction<R>` | Resource user, owned input | `ActionResult` |
| `PageAction<P>` | Page user, owned input | `ActionResult` |
| `PanelAction<U>` | Signed-in user, owned input | `ActionResult` |
| `FormAction<M>` | Mutable `FormState<M>`, user | `ActionResult` |

`authorize` and `handle` are async and return `laravel::Result`. Record checks take the user and record. Form checks take an optional record. Actions without a record check the user alone.

Use `()` for empty input or derive `Input`, `Serialize` and `Deserialize` on a struct. A second record action implementing `FooterAction<P>` names the parent's resource and maps parent input `P` through `fill(record, user, parent)`.

## The action's ID

The derive sets `ActionName::NAME` by splitting the type name into words. `MarkAsShipped` gives `mark-as-shipped` and `ExportCSV` gives `export-csv`. Give `ShipOrder` an explicit ID to keep a name independent of the Rust type.

::include[../../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

An explicit ID must be lowercase ASCII kebab case or compilation fails. Registration rejects two actions with the same ID in one list.

## Action definitions [#actiondefinition]

In `ActionDefinition<M, I>`, `M` is the model and `I` the input. Set `M` to `()` for a recordless action.

### Triggers

| Methods | Takes | Purpose |
|---|---|---|
| `label`, `label_with` | Label or record closure | Name the trigger. |
| `icon`, `icon_with` | Icon or record closure | Choose its symbol. |
| `color`, `color_with` | Color or record closure | Choose its tone. |
| `button`, `link`, `icon_button`, `badge` | No argument | Select the presentation. |
| `outlined` | No argument | Draw an outline. |
| `size`, `icon_position` | `ActionSize`, `IconPosition` | Set dimensions and position the icon. |
| `labeled_from` | `ContainerSize` | Show text at this container width. |
| `count_badge` | `Badge` | Show a badge after the label, or on the corner of an icon button. |
| `badge_with` | `Fn(&M) -> Option<Badge>` | Read a badge from one row. |
| `count_badge_with` | `async Fn(U) -> laravel::Result<Option<Badge>>` | Read a badge for the user after the page loads. |
| `tooltip` | Text | Explain the action on hover or focus. |
| `visible_with`, `disabled_with` | `Fn(&M) -> bool` | Show when the first predicate succeeds or disable when the second succeeds. |
| `key_bindings` | Typed bindings | Register keyboard shortcuts. |

An icon-only control keeps its accessible label. Only record actions can read a label, icon, colour or badge from one record. For a resource or page action without a record, `count_badge_with` reads a badge for the user. It loads after the page and replaces the fixed one. Returning `None` leaves the fixed badge, or none.

Registration rejects `count_badge_with` on record actions and on actions added through `Panel::resources_with`.

```text
the action `mark-as-shipped` reads its badge per request with `count_badge_with`, which only a resource's or a page's action on no record does: a record action reads one per record with `badge_with`
```

The callback must take the user type of the resource or page.

```text
the action `import-stock`'s `count_badge_with` takes a `app::models::customer::Customer`, but its user is a `app::models::user::User`
```

### Modal

| Methods | Takes | Purpose |
|---|---|---|
| `schema` | Typed fields | Collect values on one screen. |
| `steps` | Typed steps | Collect the same input over several screens instead of `schema`. |
| `fill_with` | Record and user closure returning input | Initialize from the record. |
| `content` | `Infolist<M>` | Show details above the controls. |
| `modal_heading`, `modal_heading_with` | Text or record closure | Set the title. |
| `modal_description`, `modal_description_with` | Text or record closure | Explain consequences. |
| `modal_submit_action_label` | Text | Name the operation. |
| `modal_icon`, `modal_icon_color` | Icon, color | Style the heading icon. |
| `modal_width`, `modal_alignment` | Width, alignment | Size and align the dialog. |
| `sticky_modal_header`, `sticky_modal_footer` | No argument | Keep controls visible during scrolling. |
| `without_closing_by_clicking_away` | No argument | Ignore outside clicks. |
| `slide_over`, `slide_over_position` | Flag, side | Open from a chosen side. |
| `extra_footer_action::<A>` | Action type | Offer a second action. |

`fill_with` and `content` need a single record. On opening, a [modal](modals.md) loads footer state for that record. Hidden actions stay out, disabled actions can show a reason and `authorization_notification` reports a denial when chosen.

### Confirmation and authorization

| Method | Purpose |
|---|---|
| `requires_confirmation` | Ask the user to review the decision. |
| `requires_password_confirmation` | Check for recent identity confirmation. |
| `destructive` | Identify destructive work for MCP clients. |
| `authorization_tooltip` | Explain denial on a disabled trigger. |
| `authorization_notification` | Toast the denial when chosen. |
| `authorization_message` | Supply a reason when the policy gives none. |

Page headers and resource triggers share these options. The server checks authorization again on every run.

### How the run behaves

| Method | Takes | Purpose |
|---|---|---|
| `requires_version` | No argument | Check a supplied version before writing. |
| `optimistic` | `RowPatch<M>` | Apply one patch to eligible rows with empty input. |
| `optimistic_with` | `Fn(&M) -> RowPatch<M>` | Compute a patch from the record with empty input. |
| `undoable` | No argument | Offer to restore earlier form values. |
| `queued` | No argument | Run jobs after dispatch. |
| `rate_limit` | `Limit` | Limit attempts within a window. |
| `rate_limited_notification_with` | `Fn(ExactDuration) -> Notification` | Explain how long to wait. |
| `downloads` | No argument | Return a file from a record action. |
| `atomic` | No argument | Use one transaction for bulk writes. |
| `without_database_transactions` | No argument | Run outside the panel's or the resource's transaction, as an action that [calls a service](write-an-action.md#call-a-service) does. |
| `success_notification_title`, `failure_notification_title` | Label | Name the outcomes in the bulk report. |
| `deselect_records_after_completion` | No argument | Clear the selection when done. |
| `access_selected_records` | Typed input field | Fill a field with selected keys. |
| `in_modal` | No argument | Open View over the page. |
| `excluded_attributes` | Typed columns and `Attribute::related_value` names | Omit fields and related values from a replica. |
| `mutate_record_data_with` | Data and original-record closure | Edit the values to copy. |

Registration rejects queued downloads, optimistic queue runs and automatic Undo on the queue. Reserve `in_modal` for View and the copy settings for Replicate.

## Row patches [#rowpatch]

`RowPatch::new().set(column, value)` requires a value compatible with the typed column. A mismatch fails compilation. `optimistic_with` also requests a version check. With a fixed patch use `requires_version` when the decision depends on the displayed record. The [prediction](optimistic.md) leaves authorization and persistence to the server.

## Action results [#actionresult]

| Constructor or method | Result |
|---|---|
| `success`, `danger`, `notify`, `none` | Choose a toast status, keep the given status or omit the toast. |
| `download` | Return a file. |
| `partial` | Describe finished and unfinished steps. |
| `redirect`, `redirect_external`, `open_in_new_tab` | Visit a destination or open it separately. |
| `undo::<A>` | Offer a reversal by action type. |
| `data`, `data_value` | Attach data or read its JSON value. |
| `is_partial` | Check for a partial outcome. |

Use `ActionStep::new(label).reason(text)` to explain why a step didn't finish. [Return an action's result](results.md) covers the response options.

## Bulk outcomes [#bulkaction-and-bulkcollectionaction]

`BulkOutcome` records `Succeeded`, `Rejected`, `Failed` or `NotAttempted` for each record. Use `Skip` for a rejection with a reason and `Fail` for a failure. A [collection handler](bulk-actions.md#handle-the-selection-in-one-call) gets the allowed records together and returns one `ActionResult`.

## URL actions [#urlaction]

| Builder | Registration | `url_with` callback |
|---|---|---|
| `UrlAction<M>` | `add_url` on a row, group or Edit or View header, or `suffix_url_action` on an entry | `Fn(&M) -> Option<String>` |
| `ResourceUrlAction<R>` | `add_resource_url` on a resource header | `Fn(&User) -> laravel::Result<String>` |

Both [link types](url-actions.md) derive an ID from the label, take trigger options and support `open_url_in_new_tab`. Neither registers a run endpoint. The destination checks access. An unsafe URL or a denial from `visible_for` hides the link.

Record links also disappear for `None` or a false `visible_with`. A resource link requires a URL builder at boot and can show a count that loads after the page.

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

Use `call_action`, `call_footer_action`, `call_bulk_action`, `call_bulk_collection_action`, `call_resource_action`, `call_page_action` or `call_form_action` for the corresponding endpoint. Load modal state with `action_modal` or `footer_action_modal`. [Test actions](../testing/actions.md) shows how to check labels, visibility and disabled states separately.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- Reference: [Testing helpers](../testing/reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
