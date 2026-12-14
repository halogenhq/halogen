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

Test a form as the user who fills it out. Open the [resource page](resources.md) to inspect the fields and their state. Send a separate request to check which values the server writes.

## Assert on the fields

Visit Create as an admin. Shop's product form should include the SKU and category fields and show the featured toggle. Check the SKU's rules on the field itself.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/1]{meta='title="tests/products.rs"'}

`form_field("sku")` returns the field props. The test reads `required` and `maxLength` to check the 32-character limit. Check initial values on Create and stored values on Edit.

For [validation](../forms/validation.md) without a save, send a `precognitive()` request. Check the result with `assert_precognition_valid` or `assert_precognition_invalid`.

## Check hidden, disabled and read-only fields

A hidden field can still appear in the schema. When `visible_for` removes a field entirely, use `assert_form_field_does_not_exist`. For a disabled or read-only field, try to change it in a submission. Fetch the record again and check its stored value.

## Change a live field

Give `form_state::<R>(input)` the original form state. Change a field with `set(column, value)`. For Edit, select `record(key)`. Send the request as the user and inspect the patch with `assert_set`, `assert_not_set` or `patch`. The hook leaves storage alone.

A denied write returns `403`. A missing hook, missing field or unreachable record returns `404`. The endpoint shares the live validation rate limit. Check a slug from `derive_from` [in the browser](browser-tests.md).

## Fetch a relationship select's options

Create Mai and Sam with `create!`. As staff, search for `mai` on the order form's `customer_id` select. The test imports `SelectOption` from `halogen::schema` to compare the full result with one option.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/2]{meta='title="tests/orders.rs"'}

The value is Mai's ID as a string. The label is her name. Both the related resource's scope and the tenant restrict the choices.

Send `record` for Edit. For dependent options use `parent` or repeated `parent[]`. Resolve selected labels with `values[]`. Table filters use `filter_options::<R>`. Expect `403` for a hidden or uneditable field and `404` for one without option support.

## Create and edit the related record in place

Open the modal with `option_form` or `edit_option_form`. Use `assert_option_form()` to inspect the heading, resource, form, record and labels. Submit the related model's `FormData` with `create_option` or `update_option`.

Check the related resource's policy, validation and hooks. A successful submission flashes `option.value` and `option.label`. Invalid JSON input gives `422`, a refusal gives `403` and a record outside the scope gives `404`.

## Upload a file

Fake the public disk. Upload an 800 by 800 image from `Attachment::fake_image` with `edit_upload`. Use the product slug in both requests and carry the upload cookies into the save.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/3]{meta='title="tests/products.rs"'}

`assert_upload_token()` supplies the token for the `laravel::db::Json` list. The example sends the images field alone. For Shop's full Edit form, include the product's name, slug, SKU, price and category in the update too. After saving, read the stored path, check its `products/` prefix and look for the file on the fake disk.

An upload token belongs to one session and expires after a day. For a nested field, upload to its dotted path and put the token inside the item. Try a token from another field and a stored path the record doesn't own. Both saves should fail.

Check anonymous requests (`401`), denied access (`403`), unknown fields or unreachable records (`404`) and invalid files (`422` on `file`).

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
