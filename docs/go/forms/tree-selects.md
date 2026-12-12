---
title: Select parents and related records from a tree
description: Choose a category or parent from a hierarchy and prevent a category from becoming its own ancestor.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
---

Shop uses the category tree twice. A category can sit directly at the root. Every product must belong to one category. Register the category resource in the panel so its scope applies to both pickers.

## Pick the parent from a tree

Pass the nullable foreign key, its `belongs_to` relation, the label column and the parent column to `form.NewTreeSelect`. Use pointers into the same category probe for the first two arguments. Halogen resolves the column names at boot.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/1]{meta='title="admin/categories.go"'}

`IgnoreRecord` removes the category being edited. Its descendants have no visible path to a root, so the user can't move it under one of them. Clearing the parent makes the category a root.

## Pick a related record from a tree

Bind the product's `CategoryID` to its `Category` relation. Both column names describe categories. The product doesn't need a parent column. Use `Required` to prevent an uncategorized product.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/2]{meta='title="admin/categories.go"'}

## Know what the tree shows

Halogen loads up to 1,000 records in title order under the related resource's listing ability and scope. A node whose parent isn't available has no branch in the picker. `QueryFunc` can narrow the query further for both choices and validation.

The path to the selected category opens initially. Show the whole hierarchy with `Expanded` when it has few levels.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/3]{meta='title="admin/categories.go"'}

## Know what the server refuses

A submitted key must pass the relationship check even if the request bypasses the picker. With `IgnoreRecord`, an update walks up the proposed parent's ancestry, including rows outside the visible choices. The walk locks the rows in the save transaction. Choosing the category itself or a descendant gives a field error.

## Know the tree's limits

The tree changes how you choose a value. The list still shows rows, and filtering on a parent finds direct children. For a catalog larger than the tree limit, use a searchable relationship select. Use a relation manager when staff need a separate list to manage the related records.

## See also

- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
