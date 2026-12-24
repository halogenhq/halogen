---
title: Testing Resources
description: Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.
type: how-to
related:
  - testing/index
  - testing/actions-and-accounts
  - users/authorization
  - forms/validation
  - resources/exporting
---

## Introduction

A resource test opens a page as a user, reads what the page shows and checks the database after a save. This page follows a resource from its list to its forms:rust[, permissions, exports and widgets]:go[, permissions, exports and widgets]:php[, its permissions and its pages].

This test searches the orders for a number, then opens the Edit page of the order it finds:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/orders_test.go#test-and-deploy/test-resources/1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/FindAnOrderTest.php#test-and-deploy/test-resources/1]{meta='title="tests/Feature/FindAnOrderTest.php"'}

:rust[You name an order by its number, because the number is its key in the address.]:go[You name an order by its number, because the number is its key in the address.] The second order proves that the search leaves something out.

:::rust
The `app.halogen()` helper has a method for each page: `index`, `create`, `show` and `edit`. If you need an address, use `index_url`, `create_url`, `show_url` or `edit_url`.

Call `resource` on the page to check a column or a field by its name in your model. Without it, you may still read any value with `prop`, `equals`, `has`, `has_count` and `missing`. To check which page came back, use `component`, as in `component("Halogen/Resources/Index")`.

If your panel puts a resource in a [cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) that the resource doesn't name itself, call `in_cluster` before `index`. Then read the page with `resource_at` and its path, such as `website/redirects`.
:::

:::go
Read a list with `ReadList`, a form with `ReadFormPage` and a View page with `ReadInfolist`. For any other value of the page, use Laravel's `AssertProp` and `AssertPropMissing`.
:::

:::php
The page that `resource` gives you has a method for each address: `index`, `create`, `show` and `edit`. Each returns a page with its assertions.

Name a record by its model or its key. Name a column or a field by its name, or with `Columns` as in your resource. For any other value of the page, use `assertProp` and `assertMissingProp`, or read it with `prop`.
:::

## Testing the list [#tables]

### Searching, sorting and filtering

You may combine a search, a sort and filters in one request. Check the order of the rows too:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/products_test.go#test-and-deploy/test-resources/tables-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/FilterProductsTest.php#test-and-deploy/test-resources/tables-1]{meta='title="tests/Feature/FilterProductsTest.php"'}

The count covers the rows on this page only. The number of all matching rows is in `records.total`. :rust[With a [count limit](../production/performance.md#counting-less), this number never passes the limit by more than one. A list that [skips the count](../tables/sorting-and-pagination.md#skipping-the-count) has no `total`.]:go[With a [count limit](../production/performance.md#counting-less), this number never passes the limit by more than one. A list that [skips the count](../tables/sorting-and-pagination.md#skipping-the-count) has no `total`.]

:::rust
A few filters and sorts have methods of their own:

- `filter_relationship` filters by a related record, and `sort_relationship` sorts by one.
- `filter_named` sets a filter that has a name of its own instead of a column.
- `sort_computed` sorts by a [computed column](../tables/index.md), and `assert_computed_column_exists` checks that the list has it.
- `query` adds anything else to the address, such as `[("page", 2)]`.
:::

:::go
You write the search, sort and filters in the address, as the browser does. For example, `sort=-status,placed_at` sorts by status from Z to A, then by date.
:::

:::php
Call `sort` again to sort equal rows by another column. To add anything else to the address, use `query`, as in `query('page', 2)`.
:::

The address also takes `tab`, :rust[`group`, ]:go[`group`, ]`page`, `per_page` and `search_columns[email]` for a search in one column. The labels above a filtered list are in `filterIndicators`.

:::rust
If the list [loads its rows after the page](../production/performance.md), call `load_table` before you check them. It returns a page that already has its rows as it is, so also check that `records` is missing at first.
:::

:::go
If the list [loads its rows after the page](../production/performance.md), call `LoadTable` before you check them. It returns a page that already has its rows as it is, so also check that `records` is missing at first.
:::

### Testing tabs and saved views

This test opens the **Pending** tab, which must hold a pending order and leave out a shipped one:

::include[../../rust/examples/shop/docs/tables/tests/samples/saved_views.rs#tables/saved-views/tabs-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/tests/orders_test.go#tables/saved-views/tabs-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/PendingTabTest.php#tables/saved-views/tabs-5]{meta='title="tests/Feature/PendingTabTest.php"'}

:::rust
You may also test a [saved view](../tables/tabs-and-saved-views.md) from start to end:

- Save it with `save_view` and a `SavedViewChoice`, which has `layout`, `shared` and `as_default`.
- Read it with `saved_view` or `saved_views`.
- Change it with `update_view` and delete it with `delete_view`.
- Check that another user can't see it with `assert_saved_view_missing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.
:::

:::go
You may also test a [saved view](../tables/tabs-and-saved-views.md) from start to end:

- Save it with `SaveView` and a `View`, which has `Layout`, `Shared` and `IsDefault`.
- Read it with `SavedView` or `SavedViews`.
- Change it with `UpdateView` and delete it with `DeleteView`.
- Check that another user can't see it with `AssertSavedViewMissing`.

For a [lens](../resources/lenses.md), open its address, such as `/admin/products/lenses/low-stock`.
:::

:::php
You may also test a [saved view](../tables/tabs-and-saved-views.md) from start to end:

- Save it with `saveView`, which takes a name, a `layout`, `isShared` and `isDefault`.
- Read it with `savedView` or `savedViews`.
- Change it with `updateView` and delete it with `deleteView`.
- Check that another user can't see it with `assertSavedViewMissing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.
:::

### Testing the global search

The page about [global search](../resources/global-search.md#testing-global-search) has a test that finds a record. :rust[Send the search with `global_search` and read the answer with `assert_global_search`. Then check the results:]:go[Send the search with `GlobalSearch` and read the answer with `AssertGlobalSearch`. Then check the results:]:php[Send the search with `globalSearch`, which returns the groups that the user finds. Then check the results:]

:::rust
- Check that a resource found something with `assert_global_search_group`, or nothing with `assert_global_search_group_missing`.
- Check one record with `assert_global_search_result` or `assert_global_search_result_missing`.
- Check the page that a result opens with `assert_global_search_result_url`.
:::

:::go
- Read what a resource found with `AssertGlobalSearchGroup`, or check that it found nothing with `AssertGlobalSearchGroupMissing`.
- Check the page that a result opens with `AssertGlobalSearchResultURL`.
- Check that no result opens a page with `AssertGlobalSearchResultMissing`.
:::

:::php
- Read the name of a group from its `label`, and what it found from its `results`.
- Read the `title`, the `url` and the `details` of a result.
- If a search must find nothing, check that `globalSearch` returns an empty array.
:::

### Testing an editable column

A cell saves without opening the form, so test who may change it. In Shop, staff can't feature a product:

::include[../../rust/examples/shop/docs/tables/tests/samples/editable_cells.rs#tables/editable-cells/5]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/tests/products_test.go#tables/editable-cells/5]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/FeatureAProductTest.php#tables/editable-cells/5]{meta='title="tests/Feature/FeatureAProductTest.php"'}

If the cell sends the version of its record, pass it :rust[with `versions`]:go[with the last argument, which `TableRecordVersion` reads from the list]:php[as the last argument]. To test [reordering](../tables/reordering.md), call :rust[`reorder`]:go[`Reorder`]:php[`reorder`] with the keys in their order.

### Testing rows from another source

If your table reads its rows from [another source](../tables/custom-data.md), the source sorts them itself. Rows with equal values must keep one order, or a row may show up on two pages:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-3]{meta='title="tests/late_parcels.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/shipping_rates_test.go#test-and-deploy/test-resources/tables-3]{meta='title="tests/shipping_rates_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShippingRatesTest.php#test-and-deploy/test-resources/tables-3]{meta='title="tests/Feature/ShippingRatesTest.php"'}

## Testing a form [#forms]

### Creating, editing and deleting

Read the record again after each save. :rust[To edit, start from `submitted`, which holds everything that the open form would send.]:go[To edit, start from `Submitted`, which holds everything that the open form would send.]:php[Send every field of the form, as the browser does, and check the save with `assertSaved`.] :go[It leaves out the record's version, so [add it](#testing-a-stale-save) if you want the save to notice other changes. ]Shop's test adds, renames and deletes a customer:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/3]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/customers_test.go#test-and-deploy/test-resources/3]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerLifeTest.php#test-and-deploy/test-resources/3]{meta='title="tests/Feature/CustomerLifeTest.php"'}

:::rust
To send values that your form doesn't have, use `store_raw` or `update_raw`. This is how you test a request that somebody wrote by hand.
:::

:::rust
A few other saves are worth a test:

- Add `_another=1` to the values to save and create another record.
- Add `_section` to the values to save one section of the form.
- Use `autosave` for a form that saves itself. It shows no message.
:::

:::go
A few other saves are worth a test:

- Add `_another=1` to the values to save and create another record.
- Add `_section` to the values to save one section of the form.
- Use `Autosave` for a form that saves itself. It shows no message.
:::

Some resources have [no pages of their own](../resources/listing-records.md) and edit their records in the list. :rust[Open `?edit=<key>` or `?create=1` on the list, and read the form in `recordModal`:]:go[Open `?edit=<key>` or `?create=1` on the list, and read the form in `recordModal`:]:php[The `edit` and `create` methods open the form over the list, and its values are in `recordModal`:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/4]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/categories_test.go#test-and-deploy/test-resources/4]{meta='title="tests/categories_test.go"'}

::include[../../php/examples/shop/tests/Samples/RenameACategoryTest.php#test-and-deploy/test-resources/4]{meta='title="tests/Feature/RenameACategoryTest.php"'}

### Testing validation

A request that sends JSON answers wrong values with `422`. The browser's form goes back to its page instead, with a message on each field. :rust[To test this, send the form from its page with `submitted_from`, then open the page again:]:go[To test this, send the form from its page with `SubmittedFrom`, then open the page again:]:php[Your test sends the form as the browser does. Open the page again to see the message:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/validation_test.go#test-and-deploy/test-resources/5]{meta='title="tests/validation_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerValidationTest.php#test-and-deploy/test-resources/5]{meta='title="tests/Feature/CustomerValidationTest.php"'}

:::rust
If the save must go through, check the page with `assert_has_no_form_errors`. For a `422`, name the fields that must be wrong with `assert_halogen_invalid`.

To check the values without saving them, add `precognitive`. To check some of the fields, use `precognitive_only`, as in `precognitive_only([Customer::email])`. Then read the errors with `assert_precognition_invalid`. When you link records in a relation manager, use `assert_precognition_link_invalid` instead.
:::

:::go
If the save must go through, check the page with `AssertHasNoFormErrors`.

To check the values without saving them, call Laravel's `WithPrecognition` on the browser. To check a single field, also send its name in the `Precognition-Validate-Only` header.
:::

:::php
If the save must go through, use `assertSaved`. It fails when a field is wrong or when the panel refuses the save.

To check the values without saving them, call `validate`. Name the fields to check in `only`.
:::

### Testing the fields

You may check that a field is there, :rust[and read its settings]:go[and read its settings]:php[and check its rules with `validate`]:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/products_test.go#test-and-deploy/test-resources/forms-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductFieldsTest.php#test-and-deploy/test-resources/forms-1]{meta='title="tests/Feature/ProductFieldsTest.php"'}

Each state of a field has its own check:

- A missing field never reaches the browser. Use :rust[`assert_form_field_does_not_exist`]:go[`AssertFormFieldDoesNotExist`]:php[`assertFormFieldDoesNotExist`] to check that a role can't read it.
- A hidden field reaches the browser but doesn't show. Use :rust[`assert_form_field_hidden`]:go[`AssertFormFieldHidden`]:php[`assertFormFieldHidden`], or :rust[`assert_form_field_visible`]:go[`AssertFormFieldVisible`]:php[`assertFormFieldVisible`] for one that shows.
- A disabled field shows but isn't sent. Use :rust[`assert_form_field_disabled`]:go[`AssertFormFieldDisabled`]:php[`assertFormFieldDisabled`] or :rust[`assert_form_field_enabled`]:go[`AssertFormFieldEnabled`]:php[`assertFormFieldEnabled`].
- A read-only field can't be changed. Use :rust[`assert_form_field_read_only`]:go[`AssertFormFieldReadOnly`]:php[`assertFormFieldReadOnly`].

:::rust
Name a field inside another one with `FieldPath`: `item` for a list, `block` for a builder, and `related`, `relationship` or `related_value` for a related record.
:::

:::go
Name a field inside another one with dots, such as `items.product_id`.
:::

### Testing a field that changes others

This test chooses a customer, and checks that the form fills the country:

::include[../../rust/examples/shop/docs/forms/tests/samples/expressions.rs#forms/expressions/live-fields-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/tests/orders_test.go#forms/expressions/live-fields-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/OrderFormTest.php#forms/expressions/live-fields-5]{meta='title="tests/Feature/OrderFormTest.php"'}

:::rust
Use `set_item`, `set_block_item` or `set_related` for a field inside a list, a block or a related record. Check a field that must stay as it was with `assert_not_set`, and read all the changes with `patch`.
:::

:::go
Check a field that must stay as it was with `AssertNotSet`, and read all the changes with `Patch`.
:::

:::php
The `formState` method answers with JSON. The fields that changed are in `state`, so check one that must stay as it was with `assertJsonMissingPath`.
:::

For the Edit form, add :rust[`record` with the key]:go[`Record` with the key]:php[the record as the last argument]. :rust[For the form of an action, use]:go[For the form of an action, use] :rust[`action_form_state`, `bulk_action_form_state`, `resource_action_form_state` or `page_action_form_state`]:go[`ActionFormState` with the action's address]:rust[.]:go[.] :rust[The form of a page has `page_form_state`.]

### Testing the choices of a select

Search a [relationship select](../forms/relationship-select.md) as the user who sees it. This test finds a customer by name:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/orders_test.go#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerSelectTest.php#test-and-deploy/test-resources/forms-2]{meta='title="tests/Feature/CustomerSelectTest.php"'}

You may add these to the address:php[, as in `/admin/orders/fields/customer_id/options?search=Mai`]: `values[]` reads the labels of chosen records, `parent` sends the value of the field that the choices depend on, and `record` names the record you edit. If that field holds several values, repeat `parent[]` for each. :rust[For a list that loads page by page, read the answer with `assert_option_page`.]

:::rust
Other places have their own methods:

- A filter has `filter_options`, a select in a [filter's form](../tables/filters.md#schema) has `filter_field_options`, and an editable column has `column_options`.
- An action has `action_options`, `bulk_action_options`, `resource_action_options` or `page_action_options`.
- A page has `page_options`, a record page `record_page_options` and a dashboard filter `dashboard_options`.
- A select that opens a table has `select_table`. Read it with `assert_select_table`.

If the select can create a record, open its form with `option_form` and read it with `assert_option_form`. Save it with `create_option`, and check `option.value` and `option.label` in the flash. To edit a choice, use `edit_option_form` and `update_option`.
:::

:::go
Other places have their own address:

- A filter's choices are at `{resource}/filters/{filter}/options`, and those of a select in its [form](../tables/filters.md#schema) at `{resource}/filters/{filter}/fields/{field}/options`.
- An action's choices are at the action's address, followed by `/fields/{field}/options`.
- Use `ReadSelectTable` to read the rows of a select that opens a table.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. Add the key to edit a choice. After the save, check `option.value` and `option.label` in the flash.
:::

:::php
Other places have their own address:

- A filter's choices are at `{resource}/filters/{filter}/options`, and those of a select in its [form](../tables/filters.md#schema) at `{resource}/filters/{filter}/fields/{field}/options`.
- An action's choices are at the action's address, followed by `/fields/{field}/options`.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. Add the key to edit a choice. After the save, check `option.value` and `option.label` in the flash.
:::

### Testing an upload

An upload answers with a token, and the form sends this token instead of the file. :rust[Keep the cookies of the upload for the save:]:go[Keep the cookies of the upload for the save:]:php[Fake both disks, the one for waiting files and the one that keeps them:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-3]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/uploads_test.go#test-and-deploy/test-resources/forms-3]{meta='title="tests/uploads_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductPhotoTest.php#test-and-deploy/test-resources/forms-3]{meta='title="tests/Feature/ProductPhotoTest.php"'}

Check the file on its disk, as this test does, because the token alone doesn't prove that the file was kept.

:::rust
Use `upload` for the Create form and `edit_upload` for the Edit form. An action has `action_upload`, a page `page_upload` and a record page `record_page_upload`. If the file must be refused, check it with `assert_upload_invalid`.
:::

### Testing a stale save

Two people may edit the same order. Keep the version from the first page, change the order, then save with that old version:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/6]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/conflict_test.go#test-and-deploy/test-resources/6]{meta='title="tests/conflict_test.go"'}

::include[../../php/examples/shop/tests/Samples/StaleOrderTest.php#test-and-deploy/test-resources/6]{meta='title="tests/Feature/StaleOrderTest.php"'}

The save must write nothing. The values of the other person are in `conflict.theirs`.

### Filling the form from a link

A link may open the Create page with some values filled in. Check the customer that the form starts with:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/8]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/create_test.go#test-and-deploy/test-resources/8]{meta='title="tests/create_test.go"'}

::include[../../php/examples/shop/tests/Samples/NewOrderTest.php#test-and-deploy/test-resources/8]{meta='title="tests/Feature/NewOrderTest.php"'}

## Testing the View page

Check the values that the page shows, and the buttons in its header:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/view_test.go#test-and-deploy/test-resources/7]{meta='title="tests/view_test.go"'}

::include[../../php/examples/shop/tests/Samples/ViewAnOrderTest.php#test-and-deploy/test-resources/7]{meta='title="tests/Feature/ViewAnOrderTest.php"'}

If only some roles may see a value, open the page as another role. Check that the value is gone with :rust[`assert_infolist_entry_hidden`]:go[`AssertInfolistEntryHidden`]:php[`assertMissingProp`, as in `assertMissingProp('record.total')`].

:::rust
A section that loads later isn't on the page yet. Load it with `reload_only` and the word `lazyEntries` before its name, as in `reload_only(&["lazyEntries.activity"])`. Its values are then in `lazyEntries.activity.values`.

To name an entry that isn't a column of the model, use `EntryName`: `relationship` for a related record, `computed` for a value of your own and `related_value` for a related value.
:::

:::go
To read all the settings of an entry, use `Entry`. On a list, `Keys` returns the keys of the rows in their order.
:::

## Testing related records

A [relation manager](../resources/managing-relationships.md) shows the related records under a record. This test adds a product to an order, then reads the order's lines:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/relation_managers.rs#testing/resources/relation-manager]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/items_test.go#testing/resources/relation-manager]{meta='title="tests/items_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrderLinesTest.php#testing/resources/relation-manager]{meta='title="tests/Feature/OrderLinesTest.php"'}

:::rust
You may test the rest of the table with the same helper:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `view`, `edit` and `update`.
- Load only the table again with `reload`.
- Run an action with `call_action` or `call_bulk_action`.
- Link records with `link`, or with `attach` if the link has values of its own.
- Find the records that a user may link with `linkable` or `linkable_table`.
:::

:::go
You may test the rest of the table with the same helper:

- Search the lines with `Search` and `Query`.
- Open and save a line with `View`, `Edit` and `Update`.
- Load only the table again with `Reload`.
- Run an action with `CallAction` or `CallBulkAction`.
- Link records with `Link`, or with `AttachWith` if the link has values of its own.
- Find the records that a user may link with `Linkable` or `LinkableTable`.
:::

:::php
You may test the rest of the table with the same helper:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `edit` and `update`.
- Run an action with `callAction` or `callBulkAction`.
- Link records with `associate` or `attach`, which also takes the values of the link.
- Find the records that a user may link with `linkable`.

The `table` method reads the table on the Edit page, and `viewTable` reads it on the View page. Use `formState` for a field that changes others.
:::

:::rust
It also has `options`, `select_table`, `form_state`, `export`, `export_with` and `import` for its own form and files. For the form of an action, use `action_form_state`, `action_options`, `bulk_action_form_state` or `bulk_action_options`.

The `reload` method needs the panel's `asset_version`. Read its answer with `assert_halogen_partial_reload`.
:::

:::go
It also has `Options`, `SelectTable` and `FormState` for its own form. If you need an address, use `PageURL` for the Edit page and `ViewPageURL` for the View page. The table's place among the page's values is in `Prop`.
:::

:::rust
For a [nested resource](../resources/nested-resources.md), call `under` with the parent's key. Then try a record of another parent, which must answer `404`.
:::

:::go
For a [nested resource](../resources/nested-resources.md), use the full address, such as `/admin/customers/3/orders`. Then try a record of another parent, which must answer `404`.
:::

:::php
For a [nested resource](../resources/nested-resources.md), call `under` with the parent record. Then try a record of another parent, which must answer `404`.
:::

## Testing permissions

Check what the page offers, then send the request it doesn't offer. A hidden button protects nothing by itself, so the second half matters most:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/authorization.rs#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/products_test.go#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/CatalogPermissionsTest.php#test-and-deploy/test-resources/authorization-1]{meta='title="tests/Feature/CatalogPermissionsTest.php"'}

To check a single row, use :rust[`assert_record_allowed` and `assert_record_forbidden`]:go[`AssertRecordAllowed` and `AssertRecordForbidden`]:php[`assertRecordAllowed` and `assertRecordForbidden`] with an ability, such as :rust[`delete`]:go[`delete`]:php[`RecordAbility::Delete`]. :go[For a single cell, use `AssertCellEnabled`, `AssertCellDisabled` and `AssertCellLabel`.]

### Comparing what each role sees

You may save the fields, columns and actions that a role sees in a file. The test fails when they change, so nobody shows a field to a role by mistake:

::include[../../rust/examples/shop/tests/schema_snapshots.rs#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/schema_test.go#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrderSchemaTest.php#test-and-deploy/test-resources/authorization-2]{meta='title="tests/Feature/OrderSchemaTest.php"'}

The first run writes the file in :rust[`tests/snapshots`]:go[`testdata/snapshots`]:php[`tests/snapshots`] and fails. After a change, the test writes the file again and fails once more. Read the difference before you commit it.

The file describes the form and the table, not the records. It leaves out the choices of a relationship filter, and replaces dates, secrets and defaults that depend on the user with a placeholder. Test the values themselves with a request.

## Testing exports and imports [#exports-and-imports]

### Testing an export

:rust[Check the rows of the file, and use an `ExportChoice` for the columns and records that the user picks:]:go[Check the rows of the file, and use an `ExportChoice` for the columns and records that the user picks:]:php[Check the rows of the file, and name the columns and the records that the user picks:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/exports_test.go#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports_test.go"'}

::include[../../php/examples/shop/tests/Samples/ExportOrdersTest.php#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/Feature/ExportOrdersTest.php"'}

:::rust
The search and the filters of `app.halogen()` also apply to the export. If the dialog offers formats or options, set them with `format` and `options` on the `ExportChoice`. To test the download itself, use `export` or `export_with`.
:::

:::go
Set the search and the filters with `Query`. If the user picks all rows but a few, name those few in `Except`. If the dialog offers formats or options, set `Format` and `Options`. To test the download itself, use `Export`, and read the file with `ReadCSV`.
:::

:::php
The search, the filters and the tab of the list also apply to the export. Pass the ticked records as `records`. If the user picks all rows but a few, pass those few as `except`. If the dialog asks for options, pass the answers as `options`. To test the download itself, use `export`, which also takes a `format`.
:::

### Testing an export in the queue

:::rust
A large export runs [in the queue](../production/queues-and-files.md). It starts with one job, the plan, which chooses the records and queues the jobs that write them. Fake the queue, start the export and follow these steps:

1. Run the job that `queued_export_plan` returns.
2. Check the number of jobs it sent with `assert_export_queued`.
3. Run the jobs that `queued_export` returns, then its last step.
:::

:::go
A large export runs [in the queue](../production/queues-and-files.md). It starts with one job, the plan, which chooses the records and queues the jobs that write them. Fake the queue, start the export and follow these steps:

1. Run the job that `QueuedExportPlan` returns.
2. Check the number of jobs it sent with `AssertExportQueued`, and run them.
3. Call `RunBatchThen` if they succeeded, or `RunBatchCatch` if one failed. Then run the job that `QueuedExportFinish` returns.
:::

:::php
A large export runs [in the queue](../production/queues-and-files.md). Your tests use Laravel's `sync` connection by default, which runs every job before the request ends. Call `Notification::fake()`, start the export and check that the user hears of the file with `assertDatabaseNotificationSent($user, 'Export ready')`.
:::

### Testing a format of your own

If you wrote a plugin that offers its own [file format](../resources/exporting.md#writing-your-own-format), a fake may stand in for it. Create it with an ID and a file extension, as in :rust[`FakeExportFormat::new("json-lines", "jsonl")`]:go[`NewFakeExportFormat("json-lines", "jsonl")`]:php[`FakeExportFormat::make('json-lines', 'jsonl')`], and add it to the formats of the export.

After an export, check the columns and the number of rows with :rust[`assert_wrote`]:go[`AssertWrote`]:php[`assertWrote`]. If no file must be written, use :rust[`assert_nothing_written`]:go[`AssertNothingWritten`]:php[`assertNothingWritten`].

### Testing an import

:rust[Test one row first, without a file. Include a row that must be refused, and check the reason:]:go[Test one row first, without a file. Include a row that must be refused, and check the reason:]:php[Import a small file with a row that must be refused. Then check the records and the message that the user finds under the bell:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/rows_test.go#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/rows_test.go"'}

:rust[The import may have options of its own. Pass them with `options` on the `ImportMapping`.]:go[The import may have options of its own. Pass them with `ImportRowWith`, or `ImportWith` for a file.]

:rust[Then send a whole file once:]:go[Then send a whole file once:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/imports_test.go#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports_test.go"'}

::include[../../php/examples/shop/tests/Samples/ImportCustomersTest.php#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/Feature/ImportCustomersTest.php"'}

:::go
With a fake queue, check the import with `AssertImportQueued`.
:::

:::php
The `mapping` holds the file's header for each column of the import. Leave it out if the import finds them by itself. If the dialog asks for options, pass the answers as `options`.
:::

:::rust
An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in the test with `run_import_workflow`. It runs until it waits for its jobs, so your test continues it:

1. Before you start it, give the step `dispatch batch 0` an ID with `with_step`. This stands in for the jobs of the first rows.
2. Check with `assert_waiting_for` that the import waits for them. Pass it the `batch_token(0)` of the import.
3. Continue with `resume` and the same token, then check the end with `assert_completed`.
:::

:::go
An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in the test with `RunImportWorkflow`. It runs until it waits for its jobs, so your test continues it:

1. Fake the queue, and run the jobs of the batch that `AssertImportQueued` returns.
2. Call `RunBatchFinally` with this batch.
3. Call `Advance` on the workflow, then `AssertCompleted`.
:::

## Testing pages and widgets [#pages-and-widgets]

### Testing the dashboard

Widgets load their numbers after the page. :rust[This test loads them, and compares the counts before and after three orders:]:go[This test loads them, and compares the counts before and after three orders:]:php[This test loads them, and checks how many orders have each status:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/pages_and_widgets.rs#test-and-deploy/test-resources/pages-and-widgets-1]{meta='title="tests/dashboard.rs"'}

::include[../../go/examples/shop/tests/samples/testing_pages_and_widgets_test.go#test-and-deploy/test-resources/pages-and-widgets-1]{meta='title="tests/dashboard_test.go"'}

::include[../../php/examples/shop/tests/Samples/DashboardTest.php#test-and-deploy/test-resources/pages-and-widgets-1]{meta='title="tests/Feature/DashboardTest.php"'}

:::go
Each kind of widget has its own reader: `StatsOverviewData`, `ChartData`, `TableWidgetData` and `CustomWidgetData`.
:::

:::php
`widgetData` returns what the browser receives, and fails the test if the widget does. For a widget on another page, pass the path of the page, such as `reports`.
:::

If a role may not see a widget, check it with :rust[`assert_widget_hidden`]:go[`AssertWidgetHidden`]:php[`assertWidgetHidden`]. If the dashboard has filters, read their values in `filters`, the labels of the chosen records in `optionLabels` and the mistakes in `filterErrors`.

### Testing a page with a form

This test sends the :rust[profile]:go[profile]:php[settings] page without a name, and finds the message on the field:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/pages_and_widgets.rs#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/pages-and-widgets/tests/profile_test.go#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile_test.go"'}

::include[../../php/examples/shop/tests/Samples/SettingsPageTest.php#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/Feature/SettingsPageTest.php"'}

A few other values of the page are worth a check:

- A page that can be saved has `page.submit` set to true.
- If the user may not save it, `page.submitDenial` holds the reason.
- The links to the other pages of a :rust[record or a ]:go[record or a ]cluster are in `subNavigation`.

:::rust
Check that you opened the right page with `schema_page`. If your panel gave the page another address, use `schema_page_at` with it.

Read a [record page](../resources/record-pages.md) with `record_page`, and save it with `submit_record_page`. It also has the record in `record`.
:::

:::go
A [record page](../resources/record-pages.md) also has the record in `record`. You may read a whole page into its type with `ReadPage`.
:::

:::php
Open a [record page](../resources/record-pages.md) with `page`, and save it with `savePage`. Both take the page's class and the record.
:::

### Testing a render hook

If a [render hook](../customization/render-hooks.md) computes its values on each request, check them with :rust[`assert_render_hook_props`]:go[`AssertRenderHookProps`]:php[`assertRenderHookProps`]. It compares them with the schema file of the component. :rust[This check needs the [`contract-checks` feature](index.md#adding-the-helpers).]:php[Pass the name of the component, the path of the file and the page to visit, as in `assertRenderHookProps('ProductSales', resource_path('js/halogen/product-sales.schema.json'), "products/{$product->id}/edit")`.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Open a page | `index`, `create`, `show`, `edit` | `Get` | `index`, `create`, `show`, `edit` | Open a page of the resource. |
| Address | `index_url`, `create_url`, `show_url`, `edit_url`, `page_url` | The address | The address | Get the address of a page. |
| Read a page | `resource`, `resource_at`, `schema_page`, `schema_page_at`, `component` | `ReadList`, `ReadFormPage`, `ReadInfolist`, `ReadPage` | `assertComponent` | Check the page by your model's fields. |
| Page values | `prop`, `equals`, `has`, `has_count`, `missing`, `flash` | `AssertProp`, `AssertPropMissing` | `prop`, `assertProp`, `assertMissingProp` | Check any value of the page. |
| List query | `search`, `sort`, `sort_relationship`, `sort_computed`, `filter`, `filter_relationship`, `filter_named`, `query` | The address | `search`, `sort`, `filter`, `tab`, `query` | Search, sort and filter the list. |
| Lens, parent | `lens`, `under`, `in_cluster` | The address | `lens`, `under` | Open a lens, a nested resource or a cluster. |
| Global search | `global_search`, `assert_global_search`, `assert_global_search_group`, `assert_global_search_group_missing`, `assert_global_search_result`, `assert_global_search_result_missing`, `assert_global_search_result_url` | `GlobalSearch`, `AssertGlobalSearch`, `AssertGlobalSearchGroup`, `AssertGlobalSearchGroupMissing`, `AssertGlobalSearchResultURL`, `AssertGlobalSearchResultMissing` | `globalSearch` | Search the whole panel. |
| Rows | `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records` | `AssertCanSeeTableRecords`, `AssertCanNotSeeTableRecords`, `AssertCountTableRecords`, `Keys` | `assertCanSeeTableRecords`, `assertCanNotSeeTableRecords`, `assertCountTableRecords`, `recordKeys` | Check the rows on the page. |
| Columns, filters | `assert_table_column_exists`, `assert_computed_column_exists`, `assert_table_filter_exists` | `AssertTableColumnExists`, `AssertTableFilterExists` | `assertTableColumnExists`, `assertTableColumnDoesNotExist`, `assertTableFilterExists`, `assertTableColumnState` | Check what the list has. |
| Late rows | `load_table`, `reload_only` | `LoadTable` | | Load what the page leaves for later. |
| Saved views | `save_view`, `update_view`, `delete_view`, `saved_view`, `saved_views`, `assert_saved_view_missing` | `SaveView`, `UpdateView`, `DeleteView`, `SavedView`, `SavedViews`, `AssertSavedViewMissing` | `saveView`, `updateView`, `deleteView`, `savedView`, `savedViews`, `assertSavedViewMissing` | Test a saved view. |
| Cells, order | `update_column`, `reorder`, `versions` | `UpdateColumn`, `Reorder`, `TableRecordVersion` | | Change a cell or the order of the rows. |
| Save | `store`, `update`, `store_raw`, `update_raw`, `autosave` | `Store`, `Update`, `Autosave` | `store`, `update`, `assertSaved` | Save a record. |
| Form values | `submitted`, `submitted_from` | `Submitted`, `SubmittedFrom` | | Send the form as the browser does. |
| Errors | `assert_has_form_errors`, `assert_has_no_form_errors`, `assert_halogen_invalid` | `AssertHasFormErrors`, `AssertHasNoFormErrors` | `assertInvalid` | Check the messages on the form. |
| Check without saving | `precognitive`, `precognitive_only`, `assert_precognition_invalid`, `assert_precognition_link_invalid` | `WithPrecognition` | `validate` | Validate and save nothing. |
| Field | `form_field`, `assert_form_field_exists`, `assert_form_field_does_not_exist` | `Field`, `AssertFormFieldExists`, `AssertFormFieldDoesNotExist` | `assertFormFieldExists`, `assertFormFieldDoesNotExist` | Read a field, or check that it's there. |
| Field state | `assert_form_field_visible`, `assert_form_field_hidden`, `assert_form_field_enabled`, `assert_form_field_disabled`, `assert_form_field_read_only` | `AssertFormFieldVisible`, `AssertFormFieldHidden`, `AssertFormFieldEnabled`, `AssertFormFieldDisabled`, `AssertFormFieldReadOnly` | `assertFormFieldVisible`, `assertFormFieldHidden`, `assertFormFieldEnabled`, `assertFormFieldDisabled`, `assertFormFieldReadOnly` | Check how a field shows. |
| Field path | `FieldPath` | Dots | | Name a field inside another. |
| Change a field | `form_state`, `set`, `set_item`, `set_block_item`, `set_related`, `record` | `FormState`, `Set`, `Record` | `formState` | Change a field that updates others. |
| Field changes | `patch`, `assert_set`, `assert_not_set` | `Patch`, `AssertSet`, `AssertNotSet` | `assertJsonPath`, `assertJsonMissingPath` | Check what the change filled. |
| Choices | `options`, `filter_options`, `filter_field_options`, `column_options`, `assert_options`, `assert_option_page`, `select_table` | The address, `ReadSelectTable` | `options` | Read the choices of a select. |
| Create a choice | `option_form`, `create_option`, `edit_option_form`, `update_option` | The address | The address | Create or edit a choice. |
| Upload | `upload`, `edit_upload`, `action_upload`, `page_upload`, `record_page_upload`, `assert_upload_invalid` | `Upload` | The address | Send a file. |
| View page | `assert_infolist_entry_exists`, `assert_infolist_entry_hidden`, `assert_infolist_entry_state` | `Entry`, `AssertInfolistEntryExists`, `AssertInfolistEntryHidden`, `AssertInfolistEntryState` | `assertProp`, `assertMissingProp` | Check a value on the View page. |
| Entry name | `EntryName` | A string | | Name an entry that isn't a column. |
| Related records | `relation_manager` | `NewRelationManager`, `ReadRelationManager` | `relationManager` | Test a relation manager. |
| Row permissions | `assert_record_allowed`, `assert_record_forbidden` | `AssertRecordAllowed`, `AssertRecordForbidden` | `assertRecordAllowed`, `assertRecordForbidden` | Check what the user may do with a row. |
| Cell permissions | | `AssertCellEnabled`, `AssertCellDisabled`, `AssertCellLabel` | | Check one cell. |
| Snapshot | `assert_schema_snapshot` | `AssertSchemaSnapshot` | `assertSchemaSnapshot` | Compare what a role sees with a file. |
| Export | `export`, `export_with`, `export_rows`, `export_rows_with` | `Export`, `ExportRows`, `ReadCSV` | `export`, `exportRows` | Test an export. |
| Queued export | `assert_export_queued`, `queued_export_plan`, `queued_export` | `AssertExportQueued`, `QueuedExportPlan`, `QueuedExportFinish`, `RunBatchThen`, `RunBatchCatch` | `assertDatabaseNotificationSent` | Test an export in the queue. |
| Export format | `FakeExportFormat`, `assert_wrote`, `assert_nothing_written` | `NewFakeExportFormat`, `AssertWrote`, `AssertNothingWritten` | `FakeExportFormat`, `assertWrote`, `assertNothingWritten` | Stand in for your own format. |
| Import | `import`, `import_row` | `Import`, `ImportWith`, `ImportRow`, `ImportRowWith`, `AssertImportQueued` | `import` | Test an import. |
| Import workflow | `run_import_workflow` | `RunImportWorkflow` | | Run a durable import, up to its next jobs. |
| Pages | `page`, `submit`, `record_page`, `submit_record_page` | `Get`, `Patch` | `get`, `page`, `savePage` | Open and save a page. |
| Widgets | `widget_data`, `assert_widget_visible`, `assert_widget_hidden` | `StatsOverviewData`, `ChartData`, `TableWidgetData`, `CustomWidgetData`, `AssertWidgetVisible`, `AssertWidgetHidden` | | Check a widget. |
| Render hook | `assert_render_hook_props` | `AssertRenderHookProps` | `assertRenderHookProps` | Check the values of a render hook. |
