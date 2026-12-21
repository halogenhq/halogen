---
title: Repeater
description: Repeater edits a list by repeating one item form, over a JSON column, the records of a has-many relationship or a join table's rows.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - resources/relation-managers
  - testing/forms
prerequisites:
  - forms/form-state
filament: Repeater
---

`Repeater` lets users edit a list of items that share one form.

## Usage

The customers' form lists the addresses that an order can ship to. The team adds up to five and folds each one under its label. `Distinct` on the primary toggle allows at most one primary address.

::include[../../../go/examples/shop/docs/forms/repeater/admin/customers.go#forms/repeater/1]{meta='title="admin/customers.go"'}

`Schema` receives a probe of one item, and its fields point into it. Each address is a struct with JSON names:

::include[../../../go/examples/shop/models/customer.go#forms/repeater/2]{meta='title="models/customer.go"'}

**Binds to:** a `db.JSON[[]T]` field over a list of structs, or a pointer to one for a nullable column. [NewHasManyRepeater](#repeaterhas_many) repeats related records.

**Checked at boot:** the item type that `Schema`'s function takes is the column's, and each field of the item form points into the item. A list of strings needs a field such as [TagsInput](tags-input.md).

<details>
<summary>Boot error</summary>

For a repeater of `models.Address` over a customer's tags, a `*db.JSON[[]string]`, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 4: the tags repeater's items are string, but its Schema's function takes items of type models.Address
```

</details>

A save writes a JSON list whole. A member of the item that the form leaves out takes its zero value, so give each member that must survive a save a field of its own.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item fields](#schema) | `Schema`, `Columns` | `func(item *T) []form.Component`, `int` | Defines one item form, and how many columns it lays out in. |
| [Table rows](#table) | `Table` | `...*form.TableColumn` | Shows the items as rows. |
| [Item columns](#grid) | `Grid` | `int` | Lays the cards out in columns. |
| [Single-field items](#simple) | `Simple` | `func(item *T) form.Component` | Shows one field per item. |
| [Reduced spacing](#compact) | `Compact` | None | Reduces the spacing. |
| [Item heading value](#item_label) | `ItemLabel` | `func(item *T) *V` | Heads each item with a field's value. |
| [Item positions](#item_numbers) | `ItemNumbers` | None | Numbers the headings. |
| [Wrapped item headings](#without_item_label_truncation) | `WithoutItemLabelTruncation` | None | Wraps long headings. |
| [Add-button label](#add_action_label) | `AddActionLabel` | `string` or an `i18n.Label` | Names the add button. |
| [Add-button position](#add_action_alignment) | `AddActionAlignment` | `schema.Alignment` | Aligns the add button. |
| [Insertion between items](#add_between) | `AddBetween` | None | Offers a button between cards. |
| [Minimum count](#min_items) | `MinItems` | `int` | Sets the minimum count. |
| [Maximum count](#max_items) | `MaxItems` | `int` | Sets the maximum count. |
| [Initial item count](#default_items) | `DefaultItems` | `int` | Chooses the starting count. |
| [Copying items](#cloneable) | `Cloneable` | None | Duplicates an item. |
| [Folding items](#collapsible) | `Collapsible` | None | Lets the user fold items. |
| [Initially folded items](#collapsed) | `Collapsed` | None | Starts with the items folded. |
| [Insertion controls](#without_adding) | `WithoutAdding` | None | Hides the controls that add items. |
| [Removal controls](#without_deleting) | `WithoutDeleting` | None | Hides the controls that remove items. |
| [Confirmation before removal](#requires_delete_confirmation) | `RequiresDeleteConfirmation` | None | Confirms a removal. |
| [Actions on item values](#extra_item_actions) | `ExtraItemActions` | `func(item *T) []form.Action` | Runs a browser action on an item. |
| [Fixed insertion order](#without_reordering) | `WithoutReordering` | None | Hides the movement controls. |
| [Movement buttons](#reorderable_with_buttons) | `ReorderableWithButtons` | None | Offers up and down buttons. |
| [Processing limit](#max_items_for_processing) | `MaxItemsForProcessing` | `int` | Bounds the work of a request. |
| [Unbounded processing](#without_max_items_for_processing) | `WithoutMaxItemsForProcessing` | None | Lifts the processing cap. |
| [Persistent item positions](#order_column) | `OrderColumn` | `func(record *R) *V` over an integer column | Stores the related records' positions. |
| [Hooks on related records](#hooks-on-related-records) | `AfterCreate` | `func(ctx context.Context, record *R) error` | Runs after an insert. |
| [Hooks on related records](#hooks-on-related-records) | `AfterSave` | `func(ctx context.Context, record *R) error` | Runs after a change. |
| [Hooks on related records](#hooks-on-related-records) | `BeforeDelete` | `func(ctx context.Context, record *R) error` | Runs before a removal. |
| [Hooks on related records](#hooks-on-related-records) | `AfterDelete` | `func(ctx context.Context, record *R) error` | Runs after a removal. |
| [Records of a join table](#records-of-a-join-table) | `RelatedLabel` | words or an `i18n.Label` | Labels the select of each item's record. |

See [Field basics](field-basics.md) for the settings that every field shares and [Validation rules](validation-rules.md) for list and field errors.

## Items

An item submits an object. The second address's city has the path `addresses.1.city`, and an error on it shows under that input. Expressions, dependent choices and [live fields](live-fields.md#fill-an-items-fields) read the values of their own item.

An upload in an item takes a token for that item's field, or a file that the field already holds in one of the record's items. Because a save replaces the whole JSON list, denying a user one of the item's fields makes the list read-only for them. A repeater of related records writes each field that the user may change.

`Distinct` marks the later of two items that hold the same value. It skips `false` and blank text, so several addresses can have the primary switch off.

### Item fields [#schema]

`Schema` takes a function over a probe of the item, and returns its fields and layouts. `Columns` lays them out in columns, one unless set. An item form can hold another JSON repeater. A repeater of related records needs a record as its parent, so it nests only in [related-record items](#lists-inside-related-record-items).

Item forms refuse `Unique`, `FillOnCreateFunc`, a belongs-to-many field, an action that runs on the server and a layout with `VisibleFor`. `Unique` on an address's label gives this boot error:

```text
the label field of the addresses repeater's items can't be unique, which only a model's column can be
```

[`Repeater.Schema` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Schema)

## Layout

The forms below share `addressFields`, the address's label, street, city and country.

### Table rows [#table]

Give `Table` one `form.NewTableColumn` for each component of the item, in the same order. The headers replace the visible labels, which screen readers still read. A count that doesn't match stops the boot:

```text
the addresses repeater's table has 3 columns for the 4 components of its items
```

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/7]{meta='title="admin/customers.go"'}

A column takes `Width`, `Alignment`, `WrapHeader`, `HiddenHeaderLabel` and `MarkAsRequired`.

[`Repeater.Table` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Table)

### Item columns [#grid]

`Grid(2)` places two address cards side by side where each has at least 14 rem.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/8]{meta='title="admin/customers.go"'}

[`Repeater.Grid` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Grid)

### Single-field items [#simple]

`Simple` shows one control without a card or a heading. Each item is still saved as an object, so this form stores addresses that have a street alone and blank text in their other members.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/9]{meta='title="admin/customers.go"'}

[`Repeater.Simple` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Simple)

### Reduced spacing [#compact]

`Compact` reduces the padding of the cards, or of a table's cells.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/10]{meta='title="admin/customers.go"'}

[`Repeater.Compact` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Compact)

### Item heading value [#item_label]

`ItemLabel` heads each card with the address's label, which follows what the user types.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/11]{meta='title="admin/customers.go"'}

[`Repeater.ItemLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.ItemLabel)

### Item positions [#item_numbers]

`ItemNumbers` starts each heading with the item's position, from one.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/12]{meta='title="admin/customers.go"'}

[`Repeater.ItemNumbers` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.ItemNumbers)

### Wrapped item headings [#without_item_label_truncation]

A heading stays on one line and is cut where it runs out of room. `WithoutItemLabelTruncation` wraps it, as for a long street name.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/13]{meta='title="admin/customers.go"'}

[`Repeater.WithoutItemLabelTruncation` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.WithoutItemLabelTruncation)

## Adding and deleting

Adding, copying and removing items changes the unsaved list. The server checks the counts when the form is submitted.

### Add-button label [#add_action_label]

`AddActionLabel` says what the button inserts. It takes words or a [label of your catalog](../../panels/languages.md#label-your-own-fields-from-a-catalog).

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/14]{meta='title="admin/customers.go"'}

[`Repeater.AddActionLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.AddActionLabel)

### Add-button position [#add_action_alignment]

`AddActionAlignment` moves the button from the start of the line to `schema.AlignmentCenter` or `schema.AlignmentEnd`.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/15]{meta='title="admin/customers.go"'}

[`Repeater.AddActionAlignment` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.AddActionAlignment)

### Insertion between items [#add_between]

`AddBetween` offers a button between two cards. Grids and tables keep the add button at the end alone.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/16]{meta='title="admin/customers.go"'}

[`Repeater.AddBetween` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.AddBetween)

### Minimum count [#min_items]

`MinItems` refuses a shorter list on the server, and a form without a value starts with that many items. A minimum above the maximum stops the boot.

[`Repeater.MinItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.MinItems)

### Maximum count [#max_items]

This form holds two addresses. At two, the control stops offering additions, and the server refuses a longer list.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/17]{meta='title="admin/customers.go"'}

[`Repeater.MaxItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.MaxItems)

### Initial item count [#default_items]

`DefaultItems` starts a form without a value with that many items of the item form's defaults, or with `MinItems` when that's more. The edit page shows the stored items. A starting count above `MaxItems` stops the boot:

```text
the addresses repeater starts with 6 items, but holds at most 5
```

[`Repeater.DefaultItems` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.DefaultItems)

### Copying items [#cloneable]

`Cloneable` inserts a copy after the address, so the user edits only what differs.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/19]{meta='title="admin/customers.go"'}

[`Repeater.Cloneable` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Cloneable)

### Folding items [#collapsible]

`Collapsible` starts the addresses open and lets the user fold each one to its heading.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/20]{meta='title="admin/customers.go"'}

[`Repeater.Collapsible` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Collapsible)

### Initially folded items [#collapsed]

`Collapsed` starts with the headings alone. An error opens the address that holds the invalid field.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/21]{meta='title="admin/customers.go"'}

[`Repeater.Collapsed` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.Collapsed)

### Insertion controls [#without_adding]

`WithoutAdding` hides the controls that add an address. It shapes the control alone, so use `MaxItems` to bound what a request submits.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/22]{meta='title="admin/customers.go"'}

[`Repeater.WithoutAdding` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.WithoutAdding)

### Removal controls [#without_deleting]

`WithoutDeleting` hides the removal buttons. Over related records, a save also keeps the records that a request leaves out, with their files and their own related records.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/23]{meta='title="admin/customers.go"'}

[`Repeater.WithoutDeleting` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.WithoutDeleting)

### Confirmation before removal [#requires_delete_confirmation]

`RequiresDeleteConfirmation` asks the user to confirm before the form removes an address.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/24]{meta='title="admin/customers.go"'}

[`Repeater.RequiresDeleteConfirmation` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.RequiresDeleteConfirmation)

### Actions on item values [#extra_item_actions]

`ExtraItemActions` adds browser actions to each item. **Copy street** copies the street of its own address. An action that runs on the server stops the boot.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/25]{meta='title="admin/customers.go"'}

[`Repeater.ExtraItemActions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.ExtraItemActions)

## Ordering

Drag a handle, or press `Space` or `Enter` on it to pick up an item. Move the item with the arrows, `Home` or `End`. Press `Space` or `Enter` to drop it, or `Escape` to put it back. The control announces each movement and changes the field once, on the drop.

### Fixed insertion order [#without_reordering]

`WithoutReordering` removes the movement controls, so the addresses stay in the order they were added.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/26]{meta='title="admin/customers.go"'}

[`Repeater.WithoutReordering` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.WithoutReordering)

### Movement buttons [#reorderable_with_buttons]

`ReorderableWithButtons` adds up and down buttons beside the drag handles.

::include[../../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/27]{meta='title="admin/customers.go"'}

[`Repeater.ReorderableWithButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.ReorderableWithButtons)

## Limits

Each list has its own processing cap, a list inside another item included. The cap covers stored and submitted lists, whatever `MaxItems` says.

### Processing limit [#max_items_for_processing]

`MaxItemsForProcessing` defaults to 500. A save of a longer list returns `413` before any item is read, and so does the edit page of a record that holds more. The edit page reads at most one related record beyond the cap.

Laravel Go's [limit on a request's fields](https://laravel.com/go/docs/0.x/routing#request-limits), `SERVER_MAX_INPUT_VARS`, doesn't count a panel's forms. Its 2 MiB limit on the body does apply.

[`Repeater.MaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.MaxItemsForProcessing)

### Unbounded processing [#without_max_items_for_processing]

`WithoutMaxItemsForProcessing` removes the cap. Keep a finite one when each request must bound the work that a list costs.

[`Repeater.WithoutMaxItemsForProcessing` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.WithoutMaxItemsForProcessing)

## Related-record items [#repeaterhas_many]

`form.NewHasManyRepeater` takes a pointer to a has-many relationship's field and repeats a form of the related model. An order's form writes its lines, each an `OrderItem` with a product, a quantity and a unit price:

::include[../../../go/examples/shop/docs/forms/repeater/admin/orders.go#forms/repeater/28]{meta='title="admin/orders.go"'}

The panel needs a resource of the related model, whose policy decides the writes. Without it, the boot stops:

```text
its items repeater writes the records of models.OrderItem, which the panel has no resource of: add that model's resource, whose policy decides who writes them
```

A save writes the order first, then its lines, in one transaction. The record's version covers the lines, so a colleague's change to one of them is a [conflict](../../resources/lifecycle-hooks.md#stale-saves) too.

Each submitted item carries the key of its record:

| Item | The save |
|---|---|
| Has the key of one of this order's lines | Updates that line, or writes nothing when nothing changed |
| Has no key, a key used earlier in the list or another order's | Creates a line of this order |
| Was left out | Deletes the line, unless the repeater is `WithoutDeleting` |

A relationship select in an item takes a record that it offers the user. A line also keeps the product that it has, even one that the user can't see.

The related policy decides `Create` once per save, and `Update` or `Delete` for each record. A denial or a hook's error rolls back the whole save. The related model's own hooks and events run on each write, and the order's `RecordUpdated` event has one change for the whole list.

Edit a large collection, or records that need separate saves, filters or actions, through a [relation manager](../../resources/relation-managers.md) or a [nested resource](../../resources/relation-managers.md#nested-resources).

[`form.NewHasManyRepeater` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewHasManyRepeater)

### Persistent item positions [#order_column]

`OrderColumn` takes a function that returns a pointer to an integer column of the related model, as `OrderColumn(func(p *models.Photo) *int32 { return &p.Position })`. A save writes each record's position, from one, and the edit page lists the records by it. Without an order column, the records follow their keys and the items can't move.

[`Repeater.OrderColumn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.OrderColumn)

### Lists inside related-record items

The customer form below repeats a customer's orders, and each order repeats its lines. A save writes an order and its lines before the next order.

::include[../../../go/examples/shop/docs/forms/repeater/admin/customer_orders.go#forms/repeater/29]{meta='title="admin/customers.go"'}

Each inner list has its own cap and its own parent. The key of a line under another order creates a line and leaves the other order's alone. An error on the first line of the second order has the path `orders.1.items.0.quantity`.

Deleting an order deletes its lines first, each under its policy and hooks. When the inner repeater is `WithoutDeleting` and the order has lines, the delete is refused with a `403`. A JSON item can't hold a repeater of related records.

### Files in related-record items

On a category's form, **Manuals** edits the category's products without adding or removing any. Each product has a name and a PDF.

::include[../../../go/examples/shop/docs/forms/repeater/admin/categories.go#forms/repeater/30]{meta='title="admin/categories.go"'}

The file field takes a token for `products.manual`, or a path that the field already holds on one of the category's products. Any other path fails with `422` on the item's field.

After the commit, Halogen removes the files that the save replaced and those of the records it deleted. A failed save removes the uploads that it stored. A record whose file field wasn't written keeps its file.

### Hooks on related records

A hook takes the request's context and the related record. Here `AfterCreate` takes a new line's units out of the product's stock, and `AfterDelete` puts a removed line's back. Neither runs when the user changes the quantity of an existing line.

::include[../../../go/examples/shop/docs/forms/repeater/admin/order_stock.go#forms/repeater/31]{meta='title="admin/orders.go"'}

`AfterCreate` runs before the record's own nested lists are written, and `AfterSave` only after an update that changed something. `BeforeDelete` runs once the policy allows the delete, and `AfterDelete` receives the record as it was. An error rolls back the transaction and answers with its own status.

A hook over another model stops the boot:

```text
the items repeater: its AfterCreate takes a *models.Order, but its records are models.OrderItem
```

[`Repeater.AfterCreate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Repeater.AfterCreate)

### Records of a join table

`form.NewBelongsToManyRepeater` repeats the links of a belongs_to_many relationship whose join table has columns of its own. A select of the related record heads each item, shown and searched by the title column, and `Schema` lays out the join row's fields over a probe of the join row's struct. Here each item of a supplier's form is a product and its supply terms.

::include[../../../go/examples/shop/docs/forms/repeater/suppliers/suppliers.go#forms/repeater/join-rows]{meta='title="admin/suppliers.go"'}

The field takes the relationship's name, `products`. Each item holds the product's key under the product's key column beside the join row's columns, as `{ "id": 7, "preferred": true, "lead_time_days": 5 }`, and Edit lists the linked products by key. `RelatedLabel` names the select, which the related model's name labels by default.

A save writes the supplier, then links it to exactly the chosen products in the same transaction, writing each item's fields into its join row. A product appears once among the items, and each must be one that the select offers from the product resource's scope, or the item's `id` gets a `422`.

A repeater of join rows without a `Schema` stops the boot: choose the records with `NewBelongsToManySelect` instead. A join table with a model and key of its own takes a has-many relationship to that model and [NewHasManyRepeater](#repeaterhas_many). For many links, a search or separate saves, use a [relation manager](../../resources/relation-managers.md) with its join-row form.

## Testing

This [test](../testing/forms.md) submits **Home** and **Office** as primary addresses. The second one breaks `Distinct`, so the update answers `422` with an error at `addresses.1.primary`:

::include[../../../go/examples/shop/docs/forms/repeater/tests/customers_test.go#forms/repeater/32]{meta='title="tests/customers_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Manage related records](../../resources/relation-managers.md)
- How-to: [Nest a resource under its parent](../../resources/relation-managers.md#nested-resources)
- Reference: [RepeatableEntry](../infolists/repeatable-entry.md)
- Explanation: [The life of a write](../concepts/writes.md)
