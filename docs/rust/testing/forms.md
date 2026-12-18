---
title: Test forms
description: Check field states, live patches, relationship option forms and session-bound uploads by typed field.
type: how-to
related:
  - testing/index
  - testing/resources
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test a form as the user who fills it out. Open the [resource page](resources.md) to inspect the fields and their state. Send a separate request to check which values the server writes.

## Assert on the fields

Visit Create as an admin. Shop's product form should include the SKU and category fields and show the featured toggle. Type the page with `resource::<ProductResource>()`, then name each field by its column.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/1]{meta='title="tests/products.rs"'}

`form_field(Product::sku)` returns the field's props. The test reads `required` and `maxLength` to check the 32-character limit. Check initial values on Create and stored values on Edit.

The field assertions take a column of the resource's model, a key of its extra input, or a `FieldPath`. A column of another model doesn't compile. A field in a repeater's items is `FieldPath::item(Customer::addresses, Address::city)`, in a builder's blocks `FieldPath::block(Category::page, PageBlock::banner, BannerBlock::image)`, in a layout over a related record `FieldPath::related(Order::customer, Customer::email)`, a `belongs_to_many` select `FieldPath::relationship(Product::tags)`, and a plugin's field over a related value `FieldPath::related_value("reorder_below")`, by the name that `CustomField::related` gives it.

For [validation](../forms/validation.md) without a save, send a `precognitive()` request. Check the result with `assert_successful_precognition` or `assert_precognition_invalid([Product::sku])`.

## Check hidden, disabled and read-only fields

A hidden field can still appear in the schema, so check it with `assert_form_field_hidden`. When `visible_for` removes a field entirely, use `assert_form_field_does_not_exist`. For a disabled or read-only field, try to change it in a submission. Fetch the record again and check its stored value.

## Change a live field

A live field posts the form's state as the user changes it, and the answer holds what its `after_state_updated` changed. Pass the form's values as they stand to the helper of the form that holds the field:

| The field is in | Start from |
|---|---|
| A resource's form | `form_state::<R>(input)`, and `record(key)` for the edit form |
| A schema page's form | `page_form_state::<P>(input)` |
| A relation manager's form | `form_state(input)` of the manager, and `record(key)` for the edit modal |
| A record action's modal | `action_form_state::<R, A>(key, input)`, or the manager's `action_form_state::<A>(key, input)` |
| A bulk action's modal | `bulk_action_form_state::<R, A>(input)`, or the manager's `bulk_action_form_state::<A>(input)` |
| The modal of an action on no record | `resource_action_form_state::<R, A>(input)` or `page_action_form_state::<P, A>(input)` |

Change a field with `set(column, value)`, an item's with `set_item(list, index, column, value)` or a block's with `set_block_item`. Send the request as the user, with `acting_as_past_challenge` where the panel asks for a second factor, and inspect the patch with `assert_set`, `assert_not_set` or `patch`. The hook saves nothing, and an action's modal runs no action.

The route answers `403` when the user may not save the form, run the action or change the field. A field without a hook, a hidden one and a record out of reach answer `404`. The route shares the live validation's rate limit. Check a slug from `derive_from` [in the browser](browser-tests.md).

## Fetch a relationship select's options

Create Mai and Sam with `create!`. As staff, search for `mai` on the order form's `Order::customer_id` select. The test imports `SelectOption` from `halogen::schema` to compare the whole result with one option.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/2]{meta='title="tests/orders.rs"'}

The value is Mai's ID as a string. The label is her name. Both the related resource's scope and the tenant narrow the choices.

Send `record` for Edit. For dependent options use `parent` or repeated `parent[]`. Resolve selected labels with `values[]`. Table filters use `filter_options::<R>(name)`, by the filter's declared name. A select of an action's modal uses `action_options::<R, A>(key, field)`, `resource_action_options`, `bulk_action_options` or `page_action_options`, by a key of the action's input, under the access that the run needs. Expect `403` for a hidden or uneditable field and `404` for one without options.

A select with [`table_select`](../forms/relationship-select.md#table_select) answers its table to `select_table::<R>(field)`, which `search`, `filter` and `sort` narrow as a list's. `assert_select_table()` reads the page's records and the option of each.

## Create and edit the related record in place

Open the modal with `option_form` or `edit_option_form`, by the select's column or `FieldPath::relationship`. Use `assert_option_form()` to inspect the heading, resource, form, record and labels. Submit the related model's `FormData` with `create_option` or `update_option`.

Check the related resource's policy, validation and hooks. A successful submission flashes `option.value` and `option.label`. Invalid JSON input gives a `422` that `assert_halogen_invalid([Customer::email])` reads, a refusal gives `403` and a record outside the scope gives `404`.

## Upload a file

Fake the public disk and open the product's Edit page. Upload an 800 by 800 image from `Attachment::fake_image` with `edit_upload`, then save what the Edit page submits with the token in `Product::images`. Use the product's slug in every request and carry the upload's cookies into the save.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/3]{meta='title="tests/products.rs"'}

`assert_upload_token()` reads the token for the `laravel::db::Json` list. `submitted()` keeps the product's name, slug, SKU, price and category as the form sends them. After saving, read the stored path, check its `products/` prefix and look for the file on the fake disk.

An upload's token belongs to the session that uploaded it, the field's path and the form it serves, and expires after a day. That is why the save takes `with_cookies_from(&uploaded)`. Upload for a field in a list's items by its `FieldPath`, such as the banner block's `page.banner.image`, and put the token inside the item. A related value's field that takes uploads goes by `FieldPath::related_value`, and the save sends its tokens in the field's value, which the value's `check` finds with `Check::upload`. For an action's modal, `action_upload::<R, A>(key, field, file)` names the action and a key of its input. Try a token from another field and a stored path that the record doesn't own: both saves fail.

Check anonymous requests (`401`), denied access (`403`) and unknown fields or unreachable records (`404`). An invalid file answers `422` on `file`, which `assert_upload_invalid()` checks.

## See also

- **Explanation** [Types, boot checks and request checks](../concepts/type-safety.md)
- **Testing** [Test resource pages and writes](resources.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
