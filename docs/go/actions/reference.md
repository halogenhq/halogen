---
title: Action definitions and results
description: Look up action interface contracts, IDs, definition options, results, URL actions and the lists that register them.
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

Choose an interface for the target, configure `action.Definition` for the trigger and return the result the user should see. [Write an action](write-an-action.md) gives a complete implementation. The [action package](https://pkg.go.dev/halogenhq.dev/halogen/action) lists full signatures.

## The interfaces [#the-traits]

| Interface | Constructor | `Handle` arguments after `ctx` | Returns |
|---|---|---|---|
| `Record[M, U, I]` | `NewRecordAction` | Record, user, input | `*Result`, `error` |
| `Bulk[M, U, I]` | `NewBulkAction` | One record, user, input | `error` |
| `BulkCollection[M, U, I]` | `NewBulkCollectionAction` | Slice of allowed records, user, input | `*Result`, `error` |
| `Resource[U, I]` | `NewResourceAction` | User, input | `*Result`, `error` |
| `Page[U, I]` | `NewPageAction` | User, input | `*Result`, `error` |
| `Panel[U, I]` | `NewPanelAction` | Signed-in user, input | `*Result`, `error` |
| `Form[M, U]` | `NewFormAction` | `*form.State`, the model's probe, user | `*Result`, `error` |

`Authorize` and `Handle` take a `context.Context` first and return an `error`. Record checks take the user and record. Form checks take a record that is `nil` on the create page. Actions without a record check the user alone. `Panel.ResourcesFunc` adds `PanelResource`, `PanelRecord` and `PanelBulk` actions to every resource. Their handlers take the resource's slug, and a record's key in place of a typed record, and each checks the policy ability that its `Ability` names.

Use `struct{}` for empty input, or a struct whose fields carry their JSON names. A second record action implementing `Footer[M, U, I, P]` runs on the parent's model and user and maps the parent's input `P` through `Fill(record, user, parent)`.

## The action's ID

The ID comes from the type's name, split into words. `MarkAsShipped` gives `mark-as-shipped` and `ExportCSV` gives `export-csv`. Give `ShipOrder` an explicit ID with `Name` to keep a name independent of the Go type.

::include[../../../go/examples/shop/docs/actions/reference/admin/ship_order.go#actions/reference/1]{meta='title="admin/ship_order.go"'}

An ID that isn't lowercase kebab case fails the panel's boot, with one suggested. Registration rejects two actions with the same ID in one list.

## Action definitions [#actiondefinition]

In `action.Definition[M, I]`, `M` is the model and `I` the input. An action without a record has `struct{}` for `M`.

### Triggers

| Methods | Takes | Purpose |
|---|---|---|
| `Label`, `LabelFunc` | Words or a catalog label, or a record function that returns either | Name the trigger. |
| `Icon`, `IconFunc` | `schema.Icon` or a record function | Choose its symbol. |
| `Color`, `ColorFunc` | `schema.Color` or a record function | Choose its tone. |
| `Button`, `Link`, `IconButton`, `Badge` | None | Select the presentation. |
| `Outlined` | None | Draw an outline. |
| `Size`, `IconPosition` | `schema.ActionSize`, `schema.IconPosition` | Set dimensions and position the icon. |
| `LabeledFrom` | `schema.ContainerSize` | Show text at this container width. |
| `CountBadge` | `schema.NavigationBadge` | Show a badge after the label, or on the corner of an icon button. |
| `BadgeFunc` | `func(ctx context.Context, record *M) *schema.NavigationBadge` | Read a badge from one row. |
| `CountBadgeFunc` | `func(ctx context.Context, user *U) (*schema.NavigationBadge, error)` | Read a badge for the user after the page loads. |
| `Tooltip` | Words or a catalog label | Explain the action on hover or focus. |
| `VisibleFunc`, `DisabledFunc` | `func(record *M) bool` | Show when the first predicate succeeds or disable when the second succeeds. |
| `KeyBindings` | `action.KeyBinding` values | Register keyboard shortcuts. |

An icon-only control keeps its accessible label. Only record actions can read a label, icon, color or badge from one record. For a resource or page action without a record, `CountBadgeFunc` reads a badge for the user. It loads after the page and replaces the fixed one. Returning `nil` shows no badge.

The panel fails to boot with `CountBadgeFunc` on a record action and on an action that `Panel.ResourcesFunc` adds.

```text
the mark-as-shipped action reads its badge for each request with CountBadgeFunc, which only an action on no record does: a record action reads one on each record with BadgeFunc
```

The callback must take the user type of the resource or page.

```text
the import-stock action's CountBadgeFunc takes a models.Customer, but its user is a models.User
```

### Modal

| Methods | Takes | Purpose |
|---|---|---|
| `Schema` | `func(in *I) []form.Component` | Collect values on one screen, or over several in a `form.NewWizard`. |
| `FillFunc` | `func(ctx context.Context, record *M) (I, error)` | Initialize from the record. |
| `Content` | `func(p *M) *entries.Infolist` | Show details above the controls. |
| `ModalHeading`, `ModalHeadingFunc` | Words or a catalog label, or a record function that returns either | Set the title. |
| `ModalDescription`, `ModalDescriptionFunc` | Words or a catalog label, or a record function that returns either | Explain consequences. |
| `ModalSubmitActionLabel` | Words or a catalog label | Name the operation. |
| `ModalIcon`, `ModalIconColor` | `schema.Icon`, `schema.Color` | Style the heading icon. |
| `ModalWidth`, `ModalAlignment` | `schema.Width`, `schema.Alignment` | Size and align the dialog. |
| `StickyModalHeader`, `StickyModalFooter` | None | Keep controls visible during scrolling. |
| `WithoutClosingByClickingAway` | None | Ignore outside clicks. |
| `SlideOver`, `SlideOverPosition` | None, `schema.SlideOverPosition` | Open from a chosen side. |
| `ExtraFooterAction`, on `*RecordAction` | A `Footer` action | Offer a second action. |

`FillFunc` and `Content` need a single record. On opening, a [modal](modals.md) loads footer state for that record. Hidden actions stay out, disabled actions can show a reason and `AuthorizationNotification` reports a denial when chosen.

### Confirmation and authorization

| Method | Purpose |
|---|---|
| `RequiresConfirmation` | Ask the user to review the decision. |
| `RequiresPasswordConfirmation` | Check for recent identity confirmation. |
| `Destructive` | Identify destructive work for MCP clients. |
| `AuthorizationTooltip` | Explain denial on a disabled trigger. |
| `AuthorizationNotification` | Toast the denial when chosen. |
| `AuthorizationMessage` | Supply a reason when the policy gives none. |

Page headers and resource triggers share these options. The server checks authorization again on every run.

### How the run behaves

| Method | Takes | Purpose |
|---|---|---|
| `RequiresVersion` | None | Check a supplied version before writing. |
| `Optimistic` | `func(p *M) *RowPatch` | Apply one patch to eligible rows with empty input. |
| `OptimisticFunc` | `func(record *M) *RowPatch` | Compute a patch from the record with empty input. |
| `Undoable` | None | Offer to restore earlier form values. |
| `Queued` | None | Run jobs after dispatch. |
| `RateLimit` | `rate.Limit` | Limit attempts within a window. |
| `RateLimitedNotificationFunc` | `func(wait time.Duration) Notification` | Explain how long to wait. |
| `Downloads` | None | Return a file from a record action. |
| `Atomic` | None | Use one transaction for bulk writes. |
| `WithoutDatabaseTransactions` | None | Run outside the panel's transaction, as an action that [calls a service](write-an-action.md#call-a-service) does. |
| `SuccessNotificationTitle`, `FailureNotificationTitle` | Words or a catalog label | Name the outcomes in the bulk report. |
| `DeselectRecordsAfterCompletion` | None | Clear the selection when done. |
| `AccessSelectedRecords` | `func(in *I) *[]K` | Fill a field with selected keys. |
| `InModal` | None | Open the page the action leads to over the list. |
| `ExcludedAttributes` | `func(p *M) []any` | Omit fields and related values from a replica. |
| `MutateRecordDataFunc` | `func(data *form.FormData[M], record *M)` | Edit the values to copy. |

The panel fails to boot with a queued action that downloads, patches rows at once or offers an undo. `ExcludedAttributes` and `MutateRecordDataFunc` belong to `NewReplicateAction`.

## Row patches [#rowpatch]

`action.NewRowPatch().Set(&p.Field, value)` takes a value of the field's type, so a mismatch fails compilation. `OptimisticFunc` also requests a version check. With `Optimistic` use `RequiresVersion` when the decision depends on the displayed record. The [prediction](optimistic.md) leaves authorization and persistence to the server.

## Action results [#actionresult]

| Function or method | Result |
|---|---|
| `Success`, `Danger`, `Notify`, `None` | Choose a toast status, keep the given status or omit the toast. |
| `Download` | Return a file. |
| `Partial` | Describe finished and unfinished steps. |
| `Redirect`, `RedirectExternal`, `OpenInNewTab` | Visit a destination or open it separately. |
| `Undo[A]` | Offer a reversal by action type. |
| `Data`, `DataValue` | Attach data or read its JSON value. |
| `IsPartial` | Check for a partial outcome. |

Use `action.NewStep(label).Reason(text)` to explain why a step didn't finish. [Return an action's result](results.md) covers the response options.

## Bulk outcomes [#bulkaction-and-bulkcollectionaction]

Each selected record ends as `schema.OutcomeSucceeded`, `OutcomeRejected`, `OutcomeFailed` or `OutcomeNotAttempted`. Return `action.Skip(reason)` for a rejection with a reason and `action.Fail(reason)` for a failure. A [collection handler](bulk-actions.md#handle-the-selection-in-one-call) gets the allowed records together and returns one `*Result`.

## URL actions [#urlaction]

| Builder | Registration | `URLFunc` callback |
|---|---|---|
| `NewURLAction[M]` | `RecordActions`, a group, `EditHeaderActions` or `ViewHeaderActions`, or an entry's `SuffixURLAction` | `func(ctx context.Context, record *M) (string, error)` |
| `NewResourceURLAction` | `IndexHeaderActions` or `CreateHeaderActions` | `func(ctx context.Context, user *U) (string, error)` |

Both [link types](url-actions.md) derive an ID from the label, take trigger options and support `OpenURLInNewTab`. Neither registers a run endpoint. The destination checks access. An unsafe URL or a denial from `VisibleFor` hides the link.

Record links also disappear for an empty URL or a false `VisibleFunc`. A resource link requires `URLFunc` at boot and can show a count that loads after the page.

## Groups and lists

| List | Holds |
|---|---|
| `RecordActions` | Record actions, record links and groups |
| `EditHeaderActions`, `ViewHeaderActions` | Record actions, record links, actions on no record and groups |
| `ToolbarActions` | Bulk and collection actions, actions on no record and groups |
| `IndexHeaderActions`, `CreateHeaderActions` | Actions on no record, resource links and groups |
| A page's `HeaderActions` | Page actions and groups |
| `form.NewActions` | Form actions |
| `Panel.UserMenuItems` | User menu actions, through `navigation.NewActionMenuItem` |
| `NewActionGroup` | Actions and nested groups, with dropdown layout |

## Testing

Use `halogentest.CallAction` for a record action, or a page's header action with the page's path in place of a record's, `CallFooterAction` for a footer action, `CallBulkAction` for a bulk or collection action and `CallResourceAction` for an action on no record. A form action runs through `halogentest.ResourceAt(list).FormAction(name, state)`. Load modal state with `ActionModal` or `FooterActionModal`. [Test actions](../testing/actions.md) shows how to check labels, visibility and disabled states separately.

## See also

- How-to: [Place actions on pages](placing-actions.md)
- Reference: [Built-in actions](built-in-actions.md)
- Testing: [Test actions](../testing/actions.md)
- Explanation: [The life of a write](../concepts/writes.md)
