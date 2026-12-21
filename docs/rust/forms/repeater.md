---
title: Repeater
description: Repeater edits a typed list by repeating the same item form, over a JSON column, a has-many relation or a join table's rows.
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

`Repeater` lets users edit a list of items that share one typed form.

## Usage

In `CustomerResource`, each address has a two-column `Form<Address>`. The team can add up to five addresses and fold each one under its label. `distinct` on the primary toggle allows at most one primary address.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with two addresses, Home and Office, each a card of its label, Primary toggle, street, postal code, city and country, and an Add address button."'}

Derive `halogen::Input`, `Serialize` and `Deserialize` on `Address`. Give members the form can omit a serde default. Here `postal_code` can be absent and `primary` defaults to false.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/2]{meta='title="src/models/customer.rs"'}

**Binds to:** `Json<Vec<T>>` or its nullable form for typed input items. Use [has_many](#repeaterhas_many) for related records, and [belongs_to_many](#records-of-a-join-table) for the rows of a join table.

**Compiles only on:** a list of inputs whose component types match the item form. A string list needs a field such as [TagsInput](tags-input.md).

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: the trait bound `String: Input` is not satisfied
   |
   |     form.components((Repeater::new(Customer::tags),))
   |                      ------------- ^^^^^^^^^^^^^^ the trait `Input` is not implemented for `String`
   |                      |
   |                      required by a bound introduced by this call
   |
   = note: required for `Option<laravel::db::json::Json<Vec<String>>>` to implement `ItemList`
```

</details>

Inside `Form<Address>`, bind fields to `Address`. A field bound to the enclosing customer fails the component check.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: `halogen::form::TagsInput<Customer>` isn't a component of a `Form<Address>`
   |
   |     address.components((TagsInput::new(Customer::tags),))
   |             ----------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this component isn't bound to a column of `Address`
   |             |
   |             required by a bound introduced by this call
   |
   = note: a form's fields take its own model's columns, as in `TextInput::new(Post::title)` in a `Form<Post>`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item fields](#schema) | `schema` | `FnOnce(Form<T>) -> Form<T>` | Defines one item form. |
| [Table rows](#table) | `table` | `TableColumn`s | Presents items as rows. |
| [Item columns](#grid) | `grid` | a number, or a `Responsive` value | Lays cards out in columns. |
| [Single-field items](#simple) | `simple` | one field | Shows one field per item. |
| [Reduced spacing](#compact) | `compact` | None | Reduces spacing. |
| [Item heading value](#item_label) | `item_label` | a column of `T` | Uses a field value as the heading. |
| [Item positions](#item_numbers) | `item_numbers` | None | Numbers labelled items. |
| [Wrapped item headings](#without_item_label_truncation) | `without_item_label_truncation` | None | Wraps long headings. |
| [Add-button label](#add_action_label) | `add_action_label` | `impl Into<Label>` | Names the add button. |
| [Add-button position](#add_action_alignment) | `add_action_alignment` | `Alignment` | Aligns the add button. |
| [Insertion between items](#add_between) | `add_between` | None | Inserts between cards. |
| [Minimum count](#min_items) | `min_items` | `u32` | Sets the minimum count. |
| [Maximum count](#max_items) | `max_items` | `u32` | Sets the maximum count. |
| [Initial item count](#default_items) | `default_items` | `u32` | Chooses the starting count. |
| [Copying items](#cloneable) | `cloneable` | None | Duplicates an item. |
| [Folding items](#collapsible) | `collapsible` | None | Allows folding. |
| [Initially folded items](#collapsed) | `collapsed` | None | Starts folded. |
| [Insertion controls](#without_adding) | `without_adding` | None | Hides insertion controls. |
| [Removal controls](#without_deleting) | `without_deleting` | None | Prevents removal through the control. |
| [Confirmation before removal](#requires_delete_confirmation) | `requires_delete_confirmation` | None | Confirms removal. |
| [Actions on item values](#extra_item_actions) | `extra_item_actions` | `ClientAction<T>`s | Runs a local action on an item. |
| [Fixed insertion order](#without_reordering) | `without_reordering` | None | Hides movement controls. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | None | Offers up and down buttons. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Bounds processing work. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | None | Lifts the processing cap. |
| [Persistent item positions](#order_column) | `order_column` | an integer column | Stores related positions. |
| [Hooks on related records](#hooks-on-related-records) | `after_create` | `async Fn(&N, &U) -> laravel::Result<()>` | Runs after an insert. |
| [Hooks on related records](#hooks-on-related-records) | `after_save` | `async Fn(&N, &U) -> laravel::Result<()>` | Runs after a change. |
| [Hooks on related records](#hooks-on-related-records) | `before_delete` | `async Fn(&N, &U) -> laravel::Result<()>` | Runs before removal. |
| [Hooks on related records](#hooks-on-related-records) | `after_delete` | `async Fn(&N, &U) -> laravel::Result<()>` | Runs after removal. |
| [Records of a join table](#records-of-a-join-table) | `related_label` | `impl Into<Label>` | Labels the select of each item's record. |

See [Field basics](field-basics.md) for shared settings and [Validation rules](validation-rules.md) for list and field errors.

## Items

Each JSON item submits an object. The second address's city has the path `addresses.1.city`. Expressions, dependent choices and [live hooks](live-fields.md#fill-an-items-fields) read values in that item. A relationship select still uses the related resource.

Uploads need a token for the item's field path or a file already held by that field in one of the record's items. Because a save replaces the entire JSON list, denying access to one item field makes the list read-only. A related-record repeater can update individual permitted fields.

`distinct` flags a repeated value on the later item. It skips `false`, `null` and blank text. That's why several addresses can have the primary switch off. Applying `distinct` outside a repeater or builder stops boot.

### Item fields [#schema]

`Repeater::schema` takes a closure over `Form<T>`. Use layouts or nested JSON lists inside it. A has-many repeater needs a record as its parent, so it can nest only in [related-record items](#lists-inside-related-record-items).

Item forms reject server form actions, option modals, wizard step `after_validation` callbacks and `unique`. A model-level uniqueness check here gives this boot error.

```text
the `label` field of the `addresses` repeater's items can't be `unique`, which only a model's column can be
```

[`Repeater::schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.schema)

## Layout

The following customer forms use label, street, city and country. The omitted address members have serde defaults.

### Table rows [#table]

Give `table` one `TableColumn` for each item component. Headers replace visible field labels while controls retain accessible names. A count mismatch stops boot.

```text
the `addresses` repeater's table has 3 columns for the 6 components of its items
```

The four fields below have matching headers in the same order.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/7]{meta='preview="An Addresses table with Home and Office rows under Label, Street, City and Country headers."'}

[`table` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.table)

### Item columns [#grid]

`grid(2)` places two address cards side by side where each has at least 14 rem. Use `Responsive` for explicit container thresholds.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/8]{meta='preview="Home and Office address cards side by side, each with its Label, Street, City and Country inputs."'}

[`grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.grid)

### Single-field items [#simple]

`simple` displays one control without a card or heading. Each item still decodes as an object. This street-only layout needs defaults for `label`, `city` and `country` before it can save an `Address`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/9]{meta='preview="An Addresses list of two plain street inputs, 1480 Valencia Street and 600 Montgomery Street, above an Add to Addresses button."'}

[`simple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.simple)

### Reduced spacing [#compact]

`compact` reduces padding within address cards. It also works on table cells.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/10]{meta='preview="Home and Office address cards with compact spacing around their Label, Street, City and Country inputs."'}

[`compact` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.compact)

### Item heading value [#item_label]

`item_label` uses the current `Address::label` so the heading changes as the user edits it.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/11]{meta='preview="Address cards headed Home and Office, each with its Label, Street, City and Country inputs."'}

[`item_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_label)

### Item positions [#item_numbers]

Add `item_numbers` to prefix each address label with its position, starting at one.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/12]{meta='preview="Address cards headed 1. Home and 2. Office."'}

[`item_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_numbers)

### Wrapped item headings [#without_item_label_truncation]

Use the street as the heading and `without_item_label_truncation` to show long street names on several lines.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/13]{meta='title="src/admin/resources/products.rs"'}

[`without_item_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_item_label_truncation)

## Adding and deleting

Adding, copying and removing items changes the unsaved list. The server checks counts on submission.

### Add-button label [#add_action_label]

`add_action_label` tells the user exactly what **Add address** inserts. It takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/14]{meta='preview="Home and Office address cards above an Add address button."'}

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_label)

### Add-button position [#add_action_alignment]

Import `Alignment` from `halogen::schema`. This variant moves the button from `Start` to `End`. Use `Center` to center it.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/15]{meta='preview="Home and Office address cards with the Add to Addresses button aligned to the end."'}

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_alignment)

### Insertion between items [#add_between]

`add_between` lets users insert an address between cards. Grids and tables keep the add button at the end.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/16]{meta='preview="Home and Office address cards with an insertion button between them."'}

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_between)

### Minimum count [#min_items]

`min_items` sets a server rule and starts an unfilled form with at least that many items. A minimum above the maximum stops boot.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.min_items)

### Maximum count [#max_items]

This form allows two addresses. At two, the control stops offering additions. The server rejects longer lists.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/17]{meta='preview="Home and Office address cards at the two-item limit, with no add button."'}

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items)

### Initial item count [#default_items]

`default_items` fills an empty form with item defaults. The count rises to `min_items` if needed. Edit uses stored items. A starting count above `max_items` stops boot.

```text
the `addresses` repeater starts with 6 items, but holds at most 5
```

[`default_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.default_items)

### Copying items [#cloneable]

`cloneable` inserts a copy after the selected address so the user can edit only the parts that differ.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/19]{meta='preview="Home and Office address cards with copy controls beside their headings."'}

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.cloneable)

### Folding items [#collapsible]

`collapsible` starts addresses open and lets the team fold each one to its label.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/20]{meta='preview="Expanded Home and Office address cards with collapse controls."'}

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsible)

### Initially folded items [#collapsed]

`collapsed` shows the labels first. An error opens the address containing the invalid field.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/21]{meta='preview="Home and Office address headings with their fields folded away."'}

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsed)

### Insertion controls [#without_adding]

`without_adding` hides the controls for adding addresses. Use `max_items` to limit submitted counts.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/22]{meta='preview="Home and Office address cards with no add button below them."'}

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_adding)

### Removal controls [#without_deleting]

`without_deleting` hides the removal buttons. For a has-many list it also preserves omitted records, their files and their nested records on save.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/23]{meta='preview="Home and Office address cards with drag handles and no delete controls."'}

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_deleting)

### Confirmation before removal [#requires_delete_confirmation]

`requires_delete_confirmation` asks the team to confirm before the form removes an address.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/24]{meta='title="src/admin/resources/products.rs"'}

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.requires_delete_confirmation)

### Actions on item values [#extra_item_actions]

Import `ClientAction` from `halogen::action`. **Copy street** reads the street of the selected address. An action targeting a field outside the item form stops boot.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/25]{meta='preview="Home and Office address cards with a Copy street action on each."'}

[`extra_item_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.extra_item_actions)

## Ordering

Drag a handle or press `Space` or `Enter` to pick up an item. Move with the arrows, `Home` or `End`. Press `Space` or `Enter` to drop, or `Escape` to restore the original position. The control announces movement and emits one field change on drop.

### Fixed insertion order [#without_reordering]

`without_reordering` removes movement controls so addresses stay in insertion order.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/26]{meta='preview="Home and Office address cards without drag handles."'}

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_reordering)

### Movement buttons [#reorderable_with_buttons]

`reorderable_with_buttons` adds up and down buttons next to the drag handles.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/27]{meta='preview="Home and Office address cards with up and down movement buttons beside their drag handles."'}

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.reorderable_with_buttons)

## Limits

Each list has its own processing cap, including lists inside another item. It applies to stored and submitted lists independently of `max_items`.

### Processing limit [#max_items_for_processing]

`max_items_for_processing` defaults to 500. A longer list returns `413` before child processing. Edit reads at most one related record beyond the cap to detect an oversized relation.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` removes the early check. Keep a finite cap when each request needs to bound the work per list.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_max_items_for_processing)

## Related-record items [#repeaterhas_many]

Use `Repeater::has_many` on `Order::items` to edit related `OrderItem` records. Each row pairs a required product with a quantity of at least one and a nonnegative unit price. The table headers mark all three required.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/28]{meta='preview="An Items table of two rows, Aria Wireless Headphones at $249.00 and Pulse Sport Earbuds at $129.00, one of each, with an Add item button."'}

Register the related resource or boot fails. The parent save writes its record first, then its items in the same transaction. The version includes the items. Halogen locks the related records and checks for [concurrent edits](../../resources/lifecycle-hooks.md#stale-saves) before matching them.

Only keys belonging to this parent match. The first match updates the record if anything changed. Unmatched items and clones create records through the relation, which supplies the foreign key. Omitted records are deleted unless `without_deleting` preserves them.

The related policy checks `create` once per save and `update` or `delete` per record. A denial or hook failure rolls back the entire save. Model hooks and events run on each write. The parent's `RecordUpdated` includes one `FieldChange` for the list.

Use a [relation manager](../../resources/relation-managers.md) for large collections or records that need separate saves, scopes or actions.

[`Repeater::has_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.has_many)

### Persistent item positions [#order_column]

`order_column` takes an `i16`, `i32` or `i64` column on the related model. Positions start at one. Edit loads in position order and saves write changed positions. Without that column, Edit orders by key and disables movement.

[`order_column` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.order_column)

### Lists inside related-record items

The customer form below repeats `Customer::orders`. Each `Form<Order>` includes a full-width repeater for `Order::items`. Halogen writes an order and its items before moving to the next order.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/29]{meta='title="src/admin/resources/customers.rs"'}

Each inner list has its own cap and parent. A key from a different parent creates a record without moving the original. An error on the first line of the second order can appear at `orders.1.items.0.quantity`.

Deletion works inside out under each policy and hook. When `without_deleting` keeps inner records, deleting their parent fails with `403`. A JSON item or builder block can't own a has-many relation.

### Files in related-record items

In the category form, **Manuals** edits existing products without offering insertion or removal. Each product has a name and a PDF upload.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/30]{meta='title="src/admin/resources/categories.rs"'}

The file field accepts a token for `products.manual` or a path already held by that field on a related record. Other paths give `422` on the item field. The product stores the file path.

After commit, Halogen removes replaced files and those of deleted records. A failed save removes the uploads it stored. A retained record whose file field wasn't written keeps its file.

### Hooks on related records

Pass async callbacks over `&OrderItem` and `&User`. Here `after_create` subtracts the inserted quantity and `after_delete` adds it back. `restock` finds the product and updates its stock. These two hooks don't adjust stock when a user edits an existing quantity.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/31]{meta='title="src/admin/resources/orders.rs"'}

`after_create` runs before nested lists. `after_save` runs after a changed update. `before_delete` follows policy approval and `after_delete` receives the original record. Errors roll back the transaction and return the hook's status.

A wrong record type gives `E0631`. A wrong user type stops boot and names the repeater, setter and types. Related model hooks still run.

[`after_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.after_create)

### Records of a join table

`Repeater::belongs_to_many` repeats the links of a `#[belongs_to_many]` relation whose join row has columns of its own. A select of the related record heads each item, labelled and searched by the title column, and `schema` lays out the join row's fields over its `#[join_row]` struct. Here each item of a supplier's form is a product and its supply terms.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/join-rows]{meta='title="src/admin/resources/suppliers.rs"'}

The field takes the relation's name, `products`. Each item holds the product's key under the product's key column beside the join row's columns, as `{ "id": 7, "preferred": true, "lead_time_days": 5 }`, and Edit lists the linked products by key. `related_label` names the select, which the related model's name labels by default, and goes before `schema`.

A save writes the supplier, then links it to exactly the chosen products with the relation's `sync` in the same transaction, writing each item's fields into its join row. A product appears once among the items, and each must be one that the select offers from the product resource's scope, or the item's `id` gets a `422`. The supplier's `RecordUpdated` carries one `FieldChange` for the list.

A `schema` that lays out no join column doesn't compile: choose the records with `Select::belongs_to_many` instead. A join table with a model and key of its own takes a has-many relation to that model and [has_many](#repeaterhas_many). For many links, a search or separate saves, use a [relation manager](../../resources/relation-managers.md) with its join-row form.

[`Repeater::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.belongs_to_many)

## Testing

With the address form registered, this [test](../testing/forms.md) builds **Home** and **Office** with both primary flags set. The second flag violates `distinct`, so the staff update expects `422` and `addresses.1.primary`.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/repeater.rs#forms/repeater/32]{meta='title="tests/customers.rs"'}

## See also

- How-to: [Validate input](validation.md)
- How-to: [Manage related records](../../resources/relation-managers.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
