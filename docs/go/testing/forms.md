---
title: Test forms
description: Check field states, live patches, relationship option forms and session-bound uploads.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Check the form that each role receives, then submit input to prove that the server enforces the same rules. Shop's `tests.New(t)` boots the application on its seed for each test, and `halogentest` checks every page and JSON response that it reads against the contract.

## Assert on the fields

Read a create or edit page with `halogentest.ReadFormPage`, then check the fields' presence, labels, states and rules. A field's default is a concern of the create page, and its stored value one of the edit page. `Field` returns a field's props, such as its `required` and `maxLength`:

::include[../../../go/examples/shop/docs/testing/forms/tests/products_test.go#testing/forms/1]{meta='title="tests/products_test.go"'}

## Check hidden, disabled and read-only fields

Hidden, disabled and read-only fields submit differently. Check their states with `AssertFormFieldHidden`, `AssertFormFieldDisabled` and `AssertFormFieldReadOnly`, then send a forged value and check what the record stores. A field that `VisibleFor` keeps from the user isn't on the page at all: use `AssertFormFieldDoesNotExist` rather than a hidden field's assertion.

## Change a live field

A live field posts the form's state as the user changes it, and the answer holds what its `AfterStateUpdated` changed. Build that request from the form that holds the field:

| The field is in | Start from |
|---|---|
| A resource's or a page's form | `halogentest.ResourceAt(url).FormState(state)`, and `Record(key)` for a resource's edit page |
| A relation manager's form | `FormState(state)` of the manager that `halogentest.NewRelationManager` returns |
| An action's modal | `halogentest.ActionFormState(url, state)`, with the address that runs the action |

`Set` names the field and its value, or an item's field by its path, as `items.0.product_id`. `Send` posts the change as a browser. `AssertSet`, `AssertNotSet` and `Patch` read what the hook changed, and nothing is saved.

The route answers `403` when the user may not save the form, run the action or change the field. A field with no `AfterStateUpdated`, an edit without a record and a record outside the resource's scope answer `404`. The route shares the live validation's rate limit. A slug derived in the browser needs a browser test, since `DeriveFrom` runs there.

## Fetch a relationship select's options

A relationship select loads its options from `GET {resource}/fields/{field}/options`, with `search` for the text that the user typed. Add `record` for an edit page's context, and `parent` or repeated `parent[]` for dependent choices. The related resource's scope and tenant ownership still apply, and the answer is a list of `schema.SelectOption`:

::include[../../../go/examples/shop/docs/testing/forms/tests/orders_test.go#testing/forms/2]{meta='title="tests/orders_test.go"'}

A select with [`TableSelect`](../forms/relationship-select.md#table_select) loads its table from `GET {resource}/fields/{field}/table`, with the query string of a list, such as `search` and `sort`. `halogentest.ReadSelectTable` reads the answer: the page's records, and the option of each.

A table's relationship filter loads its options from `GET {resource}/filters/{filter}/options`, and resolves chosen records' labels from repeated `values[]`. A select of an action's modal loads them from `{action's URL}/fields/{field}/options`, under the access that the run needs. A hidden field, or one that the user may not change, answers `403`, and a field that loads no options `404`.

## Create and edit the related record in place

A select's option forms load from `GET {resource}/fields/{field}/option-form` and `GET {resource}/fields/{field}/option-form/{key}`, and save with a `POST` to the first and a `PATCH` to the second, each with the related model's fields as JSON.

These writes run under the related resource's policy, validation and hooks. A save flashes `option.value` and `option.label`, which the select chooses or relabels. Invalid JSON input answers `422`, a refused policy `403`, a record outside the related resource's scope `404`, and an edit that another save overtook `409`.

## Upload a file

Fake the panel's files disk, where uploads wait, which is the default `local` disk unless `Panel.FilesDisk` names another, and the destination disk with `laraveltest.FakeDisk`. Upload a file to the panel's `uploads` route, then put the token that it answers in the save. Send both from the same client: a token belongs to the session that uploaded it and expires after a day. Then check the saved path and the stored file:

::include[../../../go/examples/shop/docs/testing/forms/tests/uploads_test.go#testing/forms/3]{meta='title="tests/uploads_test.go"'}

`Submitted` returns what the edit form sends as the page opens it, so the update changes the photos alone. A file field in a repeater's or a builder's items takes its path through the list, the list's name and the field's joined by a dot, and its token goes in the submitted item. A related value's field that takes uploads goes by its json name, as `reorder_below` would, and its tokens go in the field's value, which the value's `Check` finds with `check.Upload`. A guest's upload answers `401`, a refused one `403`, an unknown field or a record outside the scope `404`, and an invalid file `422` on `file`. A token of another field, or a path that the record doesn't hold, fails the save's validation.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [Form values and their lifecycle](../forms/form-state.md)
- How-to: [Validate input](../forms/validation.md)
- Reference: [FileUpload](../forms/file-upload.md)
