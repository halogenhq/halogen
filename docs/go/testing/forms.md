---
title: Test forms
description: Check field states, live patches, relationship option forms and session-bound uploads.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Test a form as the user who fills it in. Read the form that each role receives, then submit input to check what the server stores. Shop's `tests.New(t)` boots the application on its seed for each test, and `halogentest` checks every page and JSON answer that it reads against the contract.

## Assert on the fields

Visit the create page as an admin. Shop's product form has the SKU and category fields and shows the featured toggle. Read the page with `halogentest.ReadFormPage`, then name each field as the schema does.

::include[../../../go/examples/shop/docs/testing/forms/tests/products_test.go#testing/forms/1]{meta='title="tests/products_test.go"'}

`Field("sku")` returns the field's props, and the test reads `required` and `maxLength` for the 32-character limit. JSON numbers decode as `float64`, so the test compares with `32.0`. Check a field's default on the create page and its stored value on the edit page.

The assertions take a field by its name, inside a layout or not. A field in a repeater's items or a builder's blocks goes by its path through the list, as `items.product_id`, and a field of a layout over a related record by the relation's and the field's names, as `customer.email`.

For [validation](../../forms/validation.md) without a save, send the write from `browser.WithPrecognition()`. Check the answer with `AssertSuccessfulPrecognition` or `AssertUnprocessable().AssertInvalid("sku")`.

## Check hidden, disabled and read-only fields

A hidden field is still in the schema, so check it with `AssertFormFieldHidden`. A field that `VisibleFor` keeps from the user isn't on the page at all: check it with `AssertFormFieldDoesNotExist`. `AssertFormFieldDisabled` and `AssertFormFieldReadOnly` check the other two states. Then send a forged value for the field in a save, fetch the record again and check its stored value.

## Change a live field

A live field posts the form's state as the user changes it, and the answer holds what its `AfterStateUpdated` changed. Build that request from the form that holds the field:

| The field is in | Start from |
|---|---|
| A resource's or a schema page's form | `halogentest.ResourceAt(url).FormState(state)`, and `Record(key)` for a resource's edit page |
| A relation manager's form | The `FormState(state)` of the manager that `halogentest.NewRelationManager` returns, and `Record(key)` for the edit modal |
| An action's modal | `halogentest.ActionFormState(url, state)`, with the URL that runs the action |

`Set` names the field and its value, or an item's field by its path, as `items.0.product_id`. `Send` posts the change from a browser, as the user that it acts as. `AssertSet`, `AssertNotSet` and `Patch` read what the hook changed. The hook saves nothing, and an action's modal runs no action.

The route answers `403` when the user may not save the form, run the action or change the field. A field without `AfterStateUpdated`, a hidden field, an edit without a record and a record out of reach answer `404`. The route shares the live validation's rate limit. A slug from `DeriveFrom` needs a [browser test](browser-tests.md), since the browser derives it.

## Fetch a relationship select's options

Create Mai and Sam. As staff, search for `mai` among the options of the order form's `customer_id` select, at `GET {resource}/fields/{field}/options`. The answer is a list of `schema.SelectOption`, which the test compares whole with Mai's.

::include[../../../go/examples/shop/docs/testing/forms/tests/orders_test.go#testing/forms/2]{meta='title="tests/orders_test.go"'}

The value is Mai's ID as text, and the label her name. The related resource's scope and the tenant both narrow the choices.

Add `record` to the query string for the edit page's context, and `parent` or repeated `parent[]` for dependent options. Repeated `values[]` resolves the labels of chosen records. A table's relationship filter loads its options from `GET {resource}/filters/{filter}/options`, by the filter's declared name. A select of an action's modal loads them from `{action's URL}/fields/{field}/options`, by a key of the action's input, under the access that the run needs. A hidden field, or one that the user may not change, answers `403`, and a field without options `404`.

A select with [`TableSelect`](../../forms/relationship-select.md#manage-records-in-a-modal) loads its table from `GET {resource}/fields/{field}/table`, with a list's query string, such as `search` and `sort`. `halogentest.ReadSelectTable` reads the answer: the page's records, and the option of each.

## Create and edit the related record in place

A select's option forms load from `GET {resource}/fields/{field}/option-form` and `GET {resource}/fields/{field}/option-form/{key}`. They save with a `POST` to the first and a `PATCH` to the second, each with the related model's fields as JSON.

These writes run under the related resource's policy, validation and hooks. A save flashes `option.value` and `option.label`, which the select chooses or relabels. Invalid input answers a `422` that `AssertUnprocessable().AssertInvalid(fields...)` reads, a refused policy `403`, a record outside the related resource's scope `404`, and an edit that another save overtook `409`, since the modal holds no version.

## Upload a file

Fake the panel's files disk, where uploads wait, and the destination disk with `laraveltest.FakeDisk`. The files disk is the default `local` disk unless `Panel.FilesDisk` names another. Upload a file to the panel's `uploads` route, then put the token that it answers in the save. Send both from the same client, and check the saved path and the stored file.

::include[../../../go/examples/shop/docs/testing/forms/tests/uploads_test.go#testing/forms/3]{meta='title="tests/uploads_test.go"'}

`Submitted` returns what the edit form sends as the page opens, so the update changes the photos alone.

An upload's token belongs to the session that uploaded it, the field's path and the form that it serves, and expires after a day. That is why the save comes from the client that uploaded. A file field in a repeater's or a builder's items takes its path through the list, the list's name and the field's joined by a dot, and its token goes in the submitted item. A related value's field that takes uploads goes by its json name, as `reorder_below` would, and its tokens go in the field's value, which the value's `Check` finds with `check.Upload`. A token of another field, or a stored path that the record doesn't own, fails the save's validation.

A guest's upload answers `401`, a refused one `403`, and an unknown field or a record out of reach `404`. An invalid file answers `422` on `file`.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Explanation: [Form values and their lifecycle](../../forms/index.md#form-state)
- How-to: [Validate input](../../forms/validation.md)
- Reference: [Testing helpers and assertions](reference.md)
