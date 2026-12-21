---
title: Relationship selects
description: Choose related records by title, search a resource, edit an option or browse a tree.
type: reference
related:
  - forms/select
  - forms/checkbox-list
  - forms/repeater
  - forms/field-basics
---

A relationship select shows a record's title and writes its key or synchronizes links through a join table.

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with a Customer select on Ethan Carter, the customer the order belongs to."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/orders.go#forms/relationship-select/1]{meta='title="admin/orders.go"'}

## Options

See [Field basics](field-basics.md) for shared options and [Setter grammar](setters.md) for naming conventions.

| Option | Rust | Go | Does |
|---|---|---|---|
| Foreign key | `Select::relationship` | `NewSelect`, `Relationship` | Choose one record by title. |
| Join table | `Select::belongs_to_many`, `pivot_data` | `NewBelongsToManySelect`, `PivotData` | Synchronize links and set join values on added and retained rows. |
| Scope | `query_with` | `QueryFunc` | Narrow both search and allowed writes. |
| Search | `searchable_columns` | `SearchableColumns` | Search other columns in place of the title. |
| Presentation | `option_label_with`, `option_description_with`, `option_image_with` | `OptionLabelFunc`, `OptionDescriptionFunc`, `OptionImageFunc` | Build a label, description or image URL from each record. |
| Loading | `preload`, `options_limit` | `Preload`, `OptionsLimit` | Fetch on display or change the batch size from 50. |
| Self-reference | `ignore_record` | `IgnoreRecord` | Exclude the record being edited. |
| Create | `create_option_form`, `create_option_form_with` | `CreateOptionForm`, `CreateOptionFormWith` | Open the related resource's form or a smaller form. |
| Edit | `edit_option_form` | `EditOptionForm` | Edit one chosen record and refresh its label. |
| Table | `table_select` | `TableSelect` | Offer the related resource's searchable table without its actions. |

### Limit the choices

Register the related resource in the panel. Its list policy and query determine what the user can find. Apply the field's scope to limit orders to eligible customers. A custom label changes presentation alone.

<details>
<summary>Customer keys, tags and extra join values</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/4]{meta='title="src/admin/resources/products.rs" preview="A form for the Aria Wireless Headphones with a Category tree select on Headphones and a Tags select holding Wireless, Noise cancelling, Bestseller and Travel."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/products.go#forms/relationship-select/4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/relationship-select/pivot-data]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/relationship-select/pivot-data]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Scope the query and customize search results</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/6]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/8]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/9]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/10]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/11]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/11]{meta='title="admin/categories.go"'}

</details>

### Manage records in a modal

Use option forms on a resource form. Creation and editing run the related resource's policy, validation and hooks. Include every required create field in a smaller form and keep its fields within the resource's own form. Creating selects the result. Editing needs a single selection.

<details>
<summary>Create, edit and browse in a table</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/12]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/12]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/13]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/13]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/14]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/14]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/15]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/order_forms.go#forms/relationship-select/15]{meta='title="admin/orders.go"'}

</details>

## MorphToSelect [#morph-to-select]

A banner can link to a product or a category. Bind the type and key together with :rust[`MorphToSelect::new`]:go[`form.NewMorphToSelect`]. Declare each target with :rust[`MorphToSelectType`]:go[`form.NewMorphToSelectType`]. Set its title column and override the type name with :rust[`label`]:go[`Label`] if needed. Changing the type calls for a choice from that type's resource.

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-banner-model]{meta='title="src/models/banner.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/models/banner.go#forms/relationship-select/morph-to-select-banner-model]{meta='title="models/banner.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-banner-form]{meta='title="src/admin/resources/banners.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-banner-form]{meta='title="admin/banners.go"'}

Set the query, search columns, option presentation, limit, table and create or edit forms separately on each type. In a repeater, put both columns on the item.

<details>
<summary>Limit products and configure each type's modal</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-active-products]{meta='title="src/admin/resources/banners.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-active-products]{meta='title="admin/banners.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-type-modals]{meta='title="src/admin/resources/banners.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-type-modals]{meta='title="admin/banners.go"'}

</details>

<details>
<summary>Choose a destination for each carousel slide</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-carousel-model]{meta='title="src/models/carousel.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/models/carousel.go#forms/relationship-select/morph-to-select-carousel-model]{meta='title="models/carousel.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/morph_to_select.rs#forms/relationship-select/morph-to-select-carousel-form]{meta='title="src/admin/resources/carousels.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/morph-to-select/admin/banners.go#forms/relationship-select/morph-to-select-carousel-form]{meta='title="admin/carousels.go"'}

</details>

## Tree selects [#tree-selects]

Use :rust[`Select::tree`]:go[`form.NewTreeSelect`] with the title and parent columns to fetch the hierarchy together. The resource list stays flat. For a category's own parent, :rust[`ignore_record`]:go[`IgnoreRecord`] also excludes descendants so the category can't become its own ancestor.

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/tree_selects.rs#forms/relationship-select/tree-selects-1]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/tree-selects/admin/categories.go#forms/relationship-select/tree-selects-1]{meta='title="admin/categories.go"'}

Use :rust[`expanded`]:go[`Expanded`] to open every branch. Otherwise the tree opens the path to the selection.

<details>
<summary>Pick a product category and open its branches</summary>

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select.rs#forms/relationship-select/5]{meta='preview="A required Category tree select on Headphones, for the Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/relationship-select/admin/product_forms.go#forms/relationship-select/5]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/tree_selects.rs#forms/relationship-select/tree-selects-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/tree-selects/admin/categories.go#forms/relationship-select/tree-selects-2]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms-fields/src/relationship_select/tree_selects.rs#forms/relationship-select/tree-selects-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/relationship-select/tree-selects/admin/categories.go#forms/relationship-select/tree-selects-3]{meta='title="admin/categories.go"'}

</details>
