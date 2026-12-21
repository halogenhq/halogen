---
title: Repeater and Builder
description: Repeat a form for JSON items or related rows, or mix block types in one list.
type: reference
related:
  - forms/relationship-select
  - forms/layout
  - forms/validation
---

Use a repeater when all items share a form and a builder when each item chooses its own form.

## Repeater

`Repeater` edits a list of items, with validation errors attached to the field inside each item.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with two addresses, Home and Office, each a card of its label, Primary toggle, street, postal code, city and country, and an Add address button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/customers.go#forms/repeater/1]{meta='title="admin/customers.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

<details>
<summary>The item type</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#forms/repeater/2]{meta='title="models/customer.go"'}

</details>

| Option | Rust | Go | Does |
|---|---|---|---|
| Item form | `schema`, `Form::columns` | `Schema`, `Columns` | Set fields and column count inside each item. |
| Single field | `simple` | `Simple` | Show one field per item. |
| Arrangement | `grid`, `table`, `compact` | `Grid`, `Table`, `Compact` | Arrange cards in columns, align items as rows or reduce spacing. |
| Headings | `item_label`, `item_numbers`, `without_item_label_truncation` | `ItemLabel`, `ItemNumbers`, `WithoutItemLabelTruncation` | Identify items by value or position and let long labels wrap. |
| Table headers | `TableColumn::new`, `hidden_header_label`, `mark_as_required`, `wrap_header` | `NewTableColumn`, `HiddenHeaderLabel`, `MarkAsRequired`, `WrapHeader` | Hide a heading, mark it required or allow wrapping. |
| Table cells | `alignment`, `width` | `Alignment`, `Width` | Control alignment and column width. |
| Initial count | `default_items` | `DefaultItems` | Start an empty form with items filled from defaults. |
| Item actions | `extra_item_actions` | `ExtraItemActions` | Add client actions for individual items. |
| Related records | `Repeater::has_many` | `NewHasManyRepeater` | Edit children with their parent. |
| Position | `order_column` | `OrderColumn` | Store the order of related items. |
| Child hooks | `after_create`, `after_save`, `before_delete`, `after_delete` | `AfterCreate`, `AfterSave`, `BeforeDelete`, `AfterDelete` | Run work inside the parent's transaction. |
| Join rows | `Repeater::belongs_to_many`, `related_label` | `NewBelongsToManyRepeater`, `RelatedLabel` | Choose a related record and edit the link's fields. |

Give a table one column for each field, in the same order. On Create, the minimum count can raise the initial item count. Edit loads the stored items.

<details>
<summary>Rows, grids, single fields and compact cards</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/7]{meta='preview="An Addresses table with Home and Office rows under Label, Street, City and Country headers."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/7]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/8]{meta='preview="Home and Office address cards side by side, each with its Label, Street, City and Country inputs."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/9]{meta='preview="An Addresses list of two plain street inputs, 1480 Valencia Street and 600 Montgomery Street, above an Add to Addresses button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/9]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/10]{meta='preview="Home and Office address cards with compact spacing around their Label, Street, City and Country inputs."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/10]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Labels and numbering</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/11]{meta='preview="Address cards headed Home and Office, each with its Label, Street, City and Country inputs."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/11]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/12]{meta='preview="Address cards headed 1. Home and 2. Office."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/12]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/13]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/13]{meta='title="admin/customers.go"'}

</details>

### Manage items and blocks

These controls also apply to Builder.

| Option | Rust | Go | Does |
|---|---|---|---|
| Add button | `add_action_label`, `add_action_alignment`, `add_between` | `AddActionLabel`, `AddActionAlignment`, `AddBetween` | Name and position the button or allow insertion between items. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Validate the size of the list. |
| Copy | `cloneable` | `Cloneable` | Insert a copy after the original. |
| Collapse | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | Allow collapsing or start collapsed. |
| Changes | `without_adding`, `without_deleting`, `requires_delete_confirmation` | `WithoutAdding`, `WithoutDeleting`, `RequiresDeleteConfirmation` | Prevent additions or removals or ask before deletion. |
| Order | `without_reordering`, `reorderable_with_buttons` | `WithoutReordering`, `ReorderableWithButtons` | Keep the order fixed or offer move buttons. |
| Processing | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the 500-item processing limit. An oversized submission returns `413` before validation. |

<details>
<summary>Adding and limiting items</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/14]{meta='preview="Home and Office address cards above an Add address button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/14]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/15]{meta='preview="Home and Office address cards with the Add to Addresses button aligned to the end."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/15]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/16]{meta='preview="Home and Office address cards with an insertion button between them."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/16]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/17]{meta='preview="Home and Office address cards at the two-item limit, with no add button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/17]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Copying, collapsing, deleting and moving items</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/19]{meta='preview="Home and Office address cards with copy controls beside their headings."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/19]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/20]{meta='preview="Expanded Home and Office address cards with collapse controls."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/20]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/21]{meta='preview="Home and Office address headings with their fields folded away."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/21]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/22]{meta='preview="Home and Office address cards with no add button below them."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/22]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/23]{meta='preview="Home and Office address cards with drag handles and no delete controls."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/23]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/24]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/24]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/25]{meta='preview="Home and Office address cards with a Copy street action on each."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/25]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/26]{meta='preview="Home and Office address cards without drag handles."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/26]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/27]{meta='preview="Home and Office address cards with up and down movement buttons beside their drag handles."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/27]{meta='title="admin/customers.go"'}

</details>

### Edit related records

Register the child resource so its policy can check each write. An item with a retained child key updates that child. A copy creates another record. Without an order column, items load in key order. A denied child operation rolls back the parent save.

:::warning
Omitting a child from the submitted list deletes it unless you disable deletion. Use a relation manager when users should work on only part of a collection.
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/28]{meta='preview="An Items table of two rows, Aria Wireless Headphones at $249.00 and Pulse Sport Earbuds at $129.00, one of each, with an Add item button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/orders.go#forms/repeater/28]{meta='title="admin/orders.go"'}

<details>
<summary>Nested items, ordering and child hooks</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/29]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/customer_orders.go#forms/repeater/29]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/30]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/categories.go#forms/repeater/30]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/31]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/order_stock.go#forms/repeater/31]{meta='title="admin/orders.go"'}

</details>

For a many-to-many relationship, put fields such as the supplier's price on the join row. Each item chooses its related record first. Each key can appear once. The save synchronizes those links and their join values in the same transaction.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater.rs#forms/repeater/join-rows]{meta='title="src/admin/resources/suppliers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/suppliers/suppliers.go#forms/repeater/join-rows]{meta='title="admin/suppliers.go"'}

## Builder

`Builder` stores a JSON list of typed blocks. Each block's type determines which form validates its data. Keep type names stable so saved blocks keep their form.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-1]{meta='title="src/admin/resources/categories.rs" preview="A category’s form ending in its page as three blocks, a banner with its heading and subheading, a Markdown text and a featured product, each headed by its icon and type."'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/categories.go#forms/repeater/builder-1]{meta='title="admin/categories.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Block type | `block`, `Block::new` | `Block`, `NewBuilderBlock` | Register a named type and its form in picker order. |
| Picker entry | `label`, `icon`, `group` | `Label`, `Icon`, `Group` | Set the block's title, icon and group. |
| Per-type limit | `max_items` | `MaxItems` | Limit instances of this type independently of the whole list. |
| Picker layout | `block_picker_columns`, `block_picker_width` | `BlockPickerColumns`, `BlockPickerWidth` | Set column count and width. |
| Search | `searchable` | `Searchable` | Filter block types by label. |
| Headings | `block_icons`, `without_block_numbers`, `without_block_label_truncation` | `BlockIcons`, `WithoutBlockNumbers`, `WithoutBlockLabelTruncation` | Show icons, omit positions or wrap labels. |
| Preview | `block_previews` | `BlockPreviews` | Show block values before opening the form. |

:::go
Use `BuilderBlock.Columns` to lay out one block type's fields.
:::

<details>
<summary>Block data and picker layout</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-2]{meta='title="src/models/category.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/repeater/builder-2]{meta='title="models/catalog.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/builder.rs#forms/repeater/builder-5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/builder/admin/picker.go#forms/repeater/builder-5]{meta='title="admin/categories.go"'}

</details>
