---
title: Select parents and related records from a tree
description: Choose a category parent or a related category from a scoped hierarchy and reject parent cycles on the server.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
---

Use a tree to pick a category by its place in the catalogue. Register the category resource first. To let a category have a parent, give it a nullable `parent_id` and matching `parent` relation.

## Pick the parent from a tree

`Select::tree` takes the key to write, the column to display and the column that links each choice to its parent. In `CategoryResource`, `Category::parent_id` fills both key roles. The compiler checks the key types.

::include[../../../rust/examples/shop/src/docs/forms/tree_selects.rs#forms/tree-selects/1]{meta='title="src/admin/resources/categories.rs"'}

The simple resource edits categories in a modal. `ignore_record` removes the category being edited and its descendants. Clearing **Parent** makes the category a root.

## Pick a related record from a tree

On `ProductResource`, change the first argument to `Product::category_id`. Keep the title and parent on `Category`. A product must have a category, so the picker is required.

::include[../../../rust/examples/shop/src/docs/forms/tree_selects.rs#forms/tree-selects/2]{meta='title="src/admin/resources/products.rs"'}

## Know what the tree shows

The category resource's listing policy and query scope limit the tree. `query_with` can narrow both the choices and the keys accepted on save. The picker loads up to 1,000 records and sorts siblings by title. If a parent is missing, its branch disappears with it.

The path to the selected node opens automatically. Replace the product picker with this field to open every branch.

::include[../../../rust/examples/shop/src/docs/forms/tree_selects.rs#forms/tree-selects/3]{meta='title="src/admin/resources/products.rs"'}

## Know what the server refuses

Halogen checks the submitted key against the related records the user may select. When a category changes parent, the server also walks the proposed parent's ancestors, including those outside the visible scope. Choosing the category itself or one of its descendants gives a field error.

The walk holds row locks until the transaction ends. Updates to a resource with a tree run in a transaction even when the resource would otherwise skip it.

## Know the tree's limits

The hierarchy belongs to the picker. The resource list stays flat, and a parent relationship filter finds direct children. For more than 1,000 choices, use a searchable [relationship select](relationship-select.md). Use a relation manager for a separate table of related records.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
