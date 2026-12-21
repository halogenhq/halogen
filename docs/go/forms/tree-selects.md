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

Shop uses the category tree twice. A category can sit directly at the root, and every product belongs to one category. Register the category resource in the panel so that its scope applies to both pickers.

## Pick the parent from a tree

Pass `form.NewTreeSelect` the nullable foreign key, its `belongs_to` relationship, the title column and the parent column. The first two arguments are pointers into the same category probe, which Halogen resolves to columns at boot.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/1]{meta='title="admin/categories.go"'}

`IgnoreRecord` leaves out the category being edited, with the categories under it, so the user can't move it under one of its own. Clearing the parent makes the category a root. `IgnoreRecord` on a relationship of another model stops the boot.

## Pick a related record from a tree

Bind the product's `CategoryID` to its `Category` relationship. Both columns name categories, so the product needs no parent column of its own. `Required` rules out an uncategorized product.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/2]{meta='title="admin/categories.go"'}

## Know what the tree shows

Halogen loads up to 1,000 records in title order, under the related resource's listing ability and scope. A record whose parent isn't loaded leaves the tree with it. `QueryFunc` narrows the query further, for the choices and the validation alike.

The path to the selected category starts open. `Expanded` opens every branch, for a hierarchy of few levels.

::include[../../../go/examples/shop/docs/forms/tree-selects/admin/categories.go#forms/tree-selects/3]{meta='title="admin/categories.go"'}

## Know what the server refuses

A submitted key must pass the relationship check even when the request bypasses the picker. With `IgnoreRecord`, an update walks up the proposed parent's ancestry, including rows outside the visible choices, and locks them in the save's transaction. Choosing the category itself or one under it fails with the `exists` rule's message, which [Validation rules](validation-rules.md) gives. [Form values and their lifecycle](form-state.md) says when the check runs.

## Know the tree's limits

The hierarchy belongs to the picker. The resource's list stays flat, and a parent filter finds direct children. For more than 1,000 choices, use a searchable [relationship select](relationship-select.md). Use a [relation manager](../../resources/relation-managers.md) for a separate table of the related records.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
