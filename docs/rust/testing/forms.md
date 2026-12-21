---
title: Test forms
description: Check field states, live patches, relationship option forms and session-bound uploads by typed field.
type: how-to
related:
  - testing/index
  - testing/resources
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Test a form as the user who fills it in. Open the [resource page](resources.md) to read the fields and their states, then send a write to check what the server stores.

## Assert on the fields

Visit the create page as an admin. Shop's product form has the SKU and category fields and shows the featured toggle. Type the page with `resource::<ProductResource>()`, then name each field by its column.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/1]{meta='title="tests/products.rs"'}

`form_field(Product::sku)` returns the field's props, and the test reads `required` and `maxLength` for the 32-character limit. Check a field's default on the create page and its stored value on the edit page.

The field assertions take a column of the resource's model, a key of its extra input, or a `FieldPath`, so a column of another model doesn't compile. A field in a repeater's items is `FieldPath::item(Customer::addresses, Address::city)`, and one in a builder's blocks `FieldPath::block(Category::page, PageBlock::banner, BannerBlock::image)`. A field of a layout over a related record is `FieldPath::related(Order::customer, Customer::email)`, and a `belongs_to_many` select `FieldPath::relationship(Product::tags)`. A plugin's field over a related value is `FieldPath::related_value("reorder_below")`, by the name that `CustomField::related` gives it.

For [validation](../../forms/validation.md) without a save, send the write as a `precognitive()` request. Check the answer with `assert_successful_precognition` or `assert_precognition_invalid([Product::sku])`.

## Check hidden, disabled and read-only fields

A hidden field is still in the schema, so check it with `assert_form_field_hidden`. A field that `visible_for` keeps from the user isn't on the page at all: check it with `assert_form_field_does_not_exist`. `assert_form_field_disabled` and `assert_form_field_read_only` check the other two states. Then send a forged value for the field in a save, fetch the record again and check its stored value.

## Change a live field

A live field posts the form's state as the user changes it, and the answer holds what its `after_state_updated` changed. Pass the form's values as they stand to the helper of the form that holds the field:

| The field is in | Start from |
|---|---|
| A resource's form | `form_state::<R>(input)`, and `record(key)` for the edit form |
| A schema page's form | `page_form_state::<P>(input)` |
| A relation manager's form | The manager's `form_state(input)`, and `record(key)` for the edit modal |
| A record action's modal | `action_form_state::<R, A>(key, input)`, or the manager's `action_form_state::<A>(key, input)` |
| A bulk action's modal | `bulk_action_form_state::<R, A>(input)`, or the manager's `bulk_action_form_state::<A>(input)` |
| The modal of an action on no record | `resource_action_form_state::<R, A>(input)` or `page_action_form_state::<P, A>(input)` |

Change a field with `set(column, value)`, an item's with `set_item(list, index, column, value)`, a block's with `set_block_item` and a related record's with `set_related(relation, column, value)`. Send the request as the user, with `acting_as_past_challenge` where the panel asks for a second factor, and read the patch with `assert_set`, `assert_not_set` or `patch`. The hook saves nothing, and an action's modal runs no action.

The route answers `403` when the user may not save the form, run the action or change the field. A field without a hook, a hidden field, an edit without a record and a record out of reach answer `404`. The route shares the live validation's rate limit. A slug from `derive_from` needs a [browser test](browser-tests.md), since the browser derives it.

## Fetch a relationship select's options

Create Mai and Sam with `create!`. As staff, search for `mai` among the options of the order form's `Order::customer_id` select. The test imports `SelectOption` from `halogen::schema` to compare the whole answer with one option.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/2]{meta='title="tests/orders.rs"'}

The value is Mai's ID as text, and the label her name. The related resource's scope and the tenant both narrow the choices.

Add `record` to the query string for the edit page's context, and `parent` or repeated `parent[]` for dependent options. `values[]` resolves the labels of chosen records, and `page` asks for the next page, which `assert_option_page()` reads with its totals. A table's relationship filter loads its options from `filter_options::<R>(name)`, by the filter's declared name, and a select column's cell from `column_options::<R, _>(column)`. A select of an action's modal loads them from `action_options::<R, A>(key, field)`, `resource_action_options`, `bulk_action_options` or `page_action_options`, by a key of the action's input, under the access that the run needs. A hidden field, or one that the user may not change, answers `403`, and a field without options `404`.

A select with [`table_select`](../../forms/relationship-select.md#manage-records-in-a-modal) answers its table to `select_table::<R>(field)`, which `search`, `filter` and `sort` narrow as a list's. `assert_select_table()` reads the page's records and the option of each.

## Create and edit the related record in place

Open the select's modal with `option_form` or `edit_option_form`, by the select's column or `FieldPath::relationship`. `assert_option_form()` reads its heading, resource, form, record and labels. Save a `FormData` of the related model with `create_option` or `update_option`.

These writes run under the related resource's policy, validation and hooks. A save flashes `option.value` and `option.label`, which the select chooses or relabels. Invalid input answers a `422` that `assert_halogen_invalid([Customer::email])` reads, a refused policy `403`, a record outside the related resource's scope `404`, and an edit that another save overtook `409`, since the modal holds no version.

## Upload a file

Fake the public disk and open the product's edit page. Upload an 800 by 800 image from `Attachment::fake_image` with `edit_upload`, then save what the edit page submits with the token in `Product::images`. Use the product's slug in every request, and carry the upload's cookies into the save.

::include[../../../rust/examples/shop/docs/testing/tests/samples/forms.rs#testing/forms/3]{meta='title="tests/products.rs"'}

`assert_upload_token()` reads the token for the `laravel::db::Json` list. `submitted()` keeps the product's name, slug, SKU, price and category as the form sends them. After the save, read the stored path, check its `products/` prefix and find the file on the fake disk.

An upload's token belongs to the session that uploaded it, the field's path and the form that it serves, and expires after a day. That is why the save takes `with_cookies_from(&uploaded)`. Upload for a field in a list's items by its `FieldPath`, such as the banner block's `page.banner.image`, and put the token inside the item. A related value's field that takes uploads goes by `FieldPath::related_value`, and the save sends its tokens in the field's value, which the value's `check` finds with `Check::upload`. An action's modal takes `action_upload::<R, A>(key, field, file)`, by a key of the action's input, a schema page `page_upload` and a record page `record_page_upload`. A token of another field, or a stored path that the record doesn't own, fails the save's validation.

A guest's upload answers `401`, a refused one `403`, and an unknown field or a record out of reach `404`. An invalid file answers `422` on `file`, which `assert_upload_invalid()` checks.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Test resource pages and writes](resources.md)
- **Testing** [Smoke-test every resource](smoke-tests.md)
- **Reference** [Testing helpers and assertions](reference.md)
