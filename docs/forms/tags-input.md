---
title: TagsInput and KeyValue
description: Store a list of tags or edit text pairs with optional ordering.
type: reference
related:
  - forms/repeater
  - forms/select
  - forms/validation
---

Use tags for a sequence of values and key-value rows when each value needs a name.

## TagsInput [#tags-input]

`TagsInput` writes a list, with each tag shown as a chip.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/1]{meta='title="src/admin/resources/customers.rs" preview="A customer’s form with a Tags input holding wholesale and vip."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/customers.go#forms/tags-input/1]{meta='title="admin/customers.go"'}

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Text storage | `TagsInput::separated` | `NewSeparatedTagsInput` | Join the tags with a separator in a text column. |
| Suggestions | `suggestions` | `Suggestions` | Offer completions as the user types. |
| Entry | `split_keys` | `SplitKeys` | Add keys that finish a tag besides `Enter`. |
| Decoration | `tag_prefix`, `tag_suffix`, `color` | `TagPrefix`, `TagSuffix`, `Color` | Add text around each tag or color the chip. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Bound the number of tags. |
| Validation | `tag_rules` | `TagRules` | Check each tag separately. |
| Order | `reorderable`, `reorderable_with_buttons` | `Reorderable`, `ReorderableWithButtons` | Allow dragging or add move buttons. |
| Processing | `max_items_for_processing`, `without_max_items_for_processing` | `MaxItemsForProcessing`, `WithoutMaxItemsForProcessing` | Change or remove the 500-item request limit. |

Prefer a list when a tag can contain the separator. See [Transform values](expressions.md#transforming-values) for cleaning input.

<details>
<summary>Separators, keys and chip appearance</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/3]{meta='preview="A Keywords tags input with over-ear, noise cancelling, bluetooth and travel chips, over helper text about shopper searches."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/5]{meta='preview="Tags chips displaying #wholesale and #vip."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/6]{meta='preview="Tags chips displaying wholesale customer and vip customer."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/6]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/7]{meta='preview="A Tags input with blue wholesale and vip chips, each with a # before the tag."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/7]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Rules, order and cleaning</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/8]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/9]{meta='preview="Wholesale and vip tags in stored order, each with a drag handle."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/9]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/10]{meta='preview="Wholesale and vip tags with drag handles and backward and forward movement controls."'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/10]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input.rs#forms/tags-input/11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/tags-input/admin/fields.go#forms/tags-input/11]{meta='title="admin/customers.go"'}

</details>

## KeyValue [#key-value]

`KeyValue` edits a map of strings as two columns.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its specifications as rows of keys and values, such as Weight and 250 g."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Headings | `key_label`, `value_label` | `KeyLabel`, `ValueLabel` | Name the columns. |
| Empty cells | `key_placeholder`, `value_placeholder` | `KeyPlaceholder`, `ValuePlaceholder` | Suggest a key and value. |
| Rows | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | Remove add or delete controls. |
| Cells | `without_editing_keys`, `without_editing_values` | `WithoutEditingKeys`, `WithoutEditingValues` | Lock one side of existing rows. |
| Order | `reorderable_with_buttons` | `ReorderableWithButtons` | Add move buttons to ordered pairs. |

:::rust
<details>
<summary>A description cannot store key-value pairs</summary>

::include[../../rust/examples/shop/tests/compile_fail/forms/tags_input/key_value_description.rs#forms/tags-input/key-value-description]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

</details>
:::

<details>
<summary>Keep values fixed</summary>

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-3]{meta='preview="A Specifications list whose keys Weight, Battery and Bluetooth are locked beside their editable values, with no add or delete buttons."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-3]{meta='title="admin/products.go"'}

</details>

### Pairs in order

A map can't preserve row order. Use a JSON list of two-string pairs to let users drag rows and keep that order on save.

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-support-hours]{meta='title="src/admin/pages/settings.rs" preview="Support hours as rows of Days and Hours, Monday to Friday, Saturday and Sunday, each with a handle, up and down buttons and a delete button."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-support-hours]{meta='title="admin/settings.go"'}
