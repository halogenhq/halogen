---
title: Testing Resources
description: Test the lists, forms, permissions, exports, pages and widgets of your panel as each role.
---

## Introduction

To test a resource, open one of its pages as a user and check what the page shows. After a save, check the database too. This page starts with the list and the form, then covers :rust[permissions, exports, pages and widgets]:go[permissions, exports, pages and widgets]:php[permissions, exports, pages and widgets].

This test searches the orders for a number, then opens the Edit page of the order that it finds:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/orders_test.go#test-and-deploy/test-resources/1]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/FindAnOrderTest.php#test-and-deploy/test-resources/1]{meta='title="tests/Feature/FindAnOrderTest.php"'}

:rust[The test names an order by its number, because Shop uses the number in the address.]:go[The test names an order by its number, because Shop uses the number in the address.] The second order proves that the search leaves something out.

:::rust
Open a page with `index`, `create`, `show` or `edit`. If you only need its address, use `index_url`, `create_url`, `show_url` or `edit_url`.

Call `resource` on the page to check columns and fields by their names in your model. You may also read any value of the page with `prop`, `equals`, `has`, `has_count` and `missing`. To check which page came back, use `component`, as in `component("Halogen/Resources/Index")`.

Your panel may put a resource in a [cluster](../resources/labels-and-urls.md#sharing-a-url-prefix) that the resource itself doesn't name. In that case, call `in_cluster` before `index`. Then read the page with `resource_at` and its path, such as `website/redirects`.
:::

:::go
Read a list with `ReadList`, a form with `ReadFormPage` and a View page with `ReadInfolist`. Read any other value of the page with Laravel's `AssertProp` and `AssertPropMissing`.
:::

:::php
Call `resource` on the panel, then open a page with `index`, `create`, `show` or `edit`. Each returns the page with its assertions.

Name a record by its model or its key. Name a column or a field by its name, or with `Columns` as in your resource. Check any other value of the page with `assertProp` and `assertMissingProp`, or read it with `prop`.

If you check a panel's page with Inertia's own `assertInertia`, pass `false` as the second argument of `component`, as in `component('Halogen/Resources/Index', false)`. Inertia looks for a page's file in your application, and the panel's pages are in the package.
:::

## Testing the list [#tables]

### Searching, sorting and filtering

You may combine a search, a sort and filters in one request. Check the order of the rows as well:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/products_test.go#test-and-deploy/test-resources/tables-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/FilterProductsTest.php#test-and-deploy/test-resources/tables-1]{meta='title="tests/Feature/FilterProductsTest.php"'}

The count covers every record that matches, on all pages. If the list has a [count limit](../tables/sorting-and-pagination.md#limiting-the-count), the number isn't exact above that limit. If the list [skips the count](../tables/sorting-and-pagination.md#skipping-the-count), you get the number of rows on this page.

:::rust
A few filters and sorts have methods of their own:

- `filter_relationship` filters by a related record, and `sort_relationship` sorts by one.
- `filter_named` sets a filter that has its own name instead of a column's.
- `sort_computed` sorts by a [computed column](../tables/index.md). Check that the list has this column with `assert_computed_column_exists`.
- `query` adds anything else to the address, such as `[("page", 2)]`.
:::

:::go
Write the search, the sort and the filters in the address, as the browser does. For example, `sort=-status,placed_at` sorts by status from Z to A, then by date.
:::

:::php
To sort equal rows by a second column, call `sort` again. To add anything else to the address, use `query`, as in `query('page', 2)`. You may check one value of a row with `assertTableColumnState`, which takes the column, the value and the record.
:::

The address also takes `tab`, `group`, `page` and `per_page`. To search in one column, add `search_columns[email]`. The labels above a filtered list are in `filterIndicators`.

:::rust
Some lists [load their rows after the page](../production/performance.md). Call `load_table` before you check these rows. If the page already has its rows, `load_table` returns it unchanged. To prove that the rows do load later, check first that `records` is missing.
:::

:::go
Some lists [load their rows after the page](../production/performance.md). Call `LoadTable` before you check these rows. If the page already has its rows, `LoadTable` returns it unchanged. To prove that the rows do load later, check first that `records` is missing.
:::

:::php
Some lists [load their rows after the page](../production/performance.md). The `index` method loads these rows for you.
:::

### Testing tabs and saved views

This test opens the **Pending** tab. The tab must list a pending order and leave out a shipped one:

::include[../../rust/examples/shop/docs/tables/tests/samples/saved_views.rs#tables/saved-views/tabs-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/tables/saved-views/tabs/tests/orders_test.go#tables/saved-views/tabs-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/PendingTabTest.php#tables/saved-views/tabs-5]{meta='title="tests/Feature/PendingTabTest.php"'}

:::rust
You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `save_view` and a `SavedViewChoice`, which has `layout`, `shared` and `as_default`.
- Read it with `saved_view`, or read them all with `saved_views`.
- Change it with `update_view`, and delete it with `delete_view`.
- Check that another user can't see it with `assert_saved_view_missing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.
:::

:::go
You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `SaveView` and a `View`, which has `Layout`, `Shared` and `IsDefault`.
- Read it with `SavedView`, or read them all with `SavedViews`.
- Change it with `UpdateView`, and delete it with `DeleteView`.
- Check that another user can't see it with `AssertSavedViewMissing`.

For a [lens](../resources/lenses.md), open its address, such as `/admin/products/lenses/low-stock`.
:::

:::php
You may also test each step of a [saved view](../tables/tabs-and-saved-views.md):

- Save it with `saveView`, which takes a name, a `layout`, `isShared` and `isDefault`.
- Read it with `savedView`, or read them all with `savedViews`.
- Change it with `updateView`, and delete it with `deleteView`.
- Check that another user can't see it with `assertSavedViewMissing`.

For a [lens](../resources/lenses.md), call `lens` with its name before `index`.
:::

### Testing the global search

The page about [global search](../resources/global-search.md#testing-global-search) has a test that finds a record. :rust[Send a search with `global_search`, and read the answer with `assert_global_search`. Then check the results:]:go[Send a search with `GlobalSearch`, and read the answer with `AssertGlobalSearch`. Then check the results:]:php[Send a search with `globalSearch`, which returns the groups that the user finds. Then check the results:]

:::rust
- Check that a resource found something with `assert_global_search_group`, or nothing with `assert_global_search_group_missing`.
- Check a single record with `assert_global_search_result` or `assert_global_search_result_missing`.
- Check which page a result opens with `assert_global_search_result_url`.
:::

:::go
- Read what a resource found with `AssertGlobalSearchGroup`, or check that it found nothing with `AssertGlobalSearchGroupMissing`.
- Check which page a result opens with `AssertGlobalSearchResultURL`.
- Check that no result opens a page with `AssertGlobalSearchResultMissing`.
:::

:::php
- Each group has a `label` and its `results`.
- Each result has a `title`, a `url` and its `details`.
- If the user finds nothing, `globalSearch` returns an empty array.
:::

### Testing an editable column

A cell saves without the form, so test who may change it. In Shop, staff can't feature a product:

::include[../../rust/examples/shop/docs/tables/tests/samples/editable_cells.rs#tables/editable-cells/5]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/tables/editable-cells/tests/products_test.go#tables/editable-cells/5]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/FeatureAProductTest.php#tables/editable-cells/5]{meta='title="tests/Feature/FeatureAProductTest.php"'}

If the column [turns off its control](../tables/editable-columns.md#disabling-a-cell) for some records, check the cells of the list using :rust[`assert_cell_disabled`]:go[`AssertCellDisabled`]:php[`assertCellDisabled`] and :rust[`assert_cell_enabled`]:go[`AssertCellEnabled`]:php[`assertCellEnabled`]. :rust[Pass them the record's key and the column]:go[Pass them the record's key and the column's name]:php[Pass them the column and the record]. For a select of related records, :rust[`assert_cell_label`]:go[`AssertCellLabel`]:php[`assertCellLabel`] checks the name that the cell shows.

If the list sends the version of each record, pass it on :rust[with `versions`]:go[as the last argument, which `TableRecordVersion` reads from the list]:php[as the last argument]. Without one, the kit writes over any version. To test [reordering](../tables/reordering.md), call :rust[`reorder`]:go[`Reorder`]:php[`reorder`] with the keys in their new order. For a [tree](../tables/tree.md#testing-a-move), call :rust[`move_record`]:go[`Move`]:php[`move`] with the record's new parent.

### Testing rows from another source

If your table reads its rows from [another source](../tables/custom-data.md), that source sorts them. Rows with equal values must always come in the same order, or a row may show up on two pages:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-3]{meta='title="tests/late_parcels.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/shipping_rates_test.go#test-and-deploy/test-resources/tables-3]{meta='title="tests/shipping_rates_test.go"'}

::include[../../php/examples/shop/tests/Samples/ShippingRatesTest.php#test-and-deploy/test-resources/tables-3]{meta='title="tests/Feature/ShippingRatesTest.php"'}

## Testing a form [#forms]

### Creating, editing and deleting

Read the record again after each save. :rust[Start an edit from `submitted`, which holds everything that the open form would send.]:go[Start an edit from `Submitted`, which holds everything that the open form would send.]:php[Start an edit from `submitted`, which holds everything that the open form would send, and check the save with `assertSaved`.] :go[It leaves out the version of the record, so [add it](#testing-a-stale-save) if the save must notice other changes. ]:php[It leaves out the version of the record, so [pass it](#testing-a-stale-save) if the save must notice other changes. ]Shop's test adds, renames and deletes a customer:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/3]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/customers_test.go#test-and-deploy/test-resources/3]{meta='title="tests/customers_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerLifeTest.php#test-and-deploy/test-resources/3]{meta='title="tests/Feature/CustomerLifeTest.php"'}

:::rust
To send values that your form doesn't have, use `store_raw` or `update_raw`. Use them to test a request that somebody wrote by hand.
:::

:::rust
You may want to test a few other saves:

- To save and create another record, call `query([("_another", 1)])` before `store`.
- To save one section of the form, call `query([("_section", 1)])` before `update`.
- To click a [button of the form](../resources/drafts-and-publishing.md), call `query([("_button", "publish")])` before `store` or `update`.
- For a form that saves itself, use `autosave`. This save shows no message.
:::

:::go
You may want to test a few other saves:

- To save and create another record, send the form to the resource's address with `?_another=1`.
- To save one section of the form, send it to the record's address with `?_section=1`.
- To click a [button of the form](../resources/drafts-and-publishing.md), send it with `?_button=` and the name of the button.
- For a form that saves itself, use `Autosave`. This save shows no message.
:::

:::php
You may want to test a few other saves:

- To save and create another record, send a `POST` to the resource's address with `?_another=1`.
- To save one section of the form, send a `PATCH` to the record's address with `?_section=1`.
- To click a [button of the form](../resources/drafts-and-publishing.md), send it with `?_button=` and the name of the button.
- For a form that saves itself, use `autosave`. This save shows no message.
:::

Some resources have [no pages of their own](../resources/listing-records.md), and open their forms over the list. :rust[Open the list with `?edit=<key>` or `?create=1`, and read the form in `recordModal`:]:go[Open the list with `?edit=<key>` or `?create=1`, and read the form in `recordModal`:]:php[The `edit` and `create` methods open these forms too, and their values are in `recordModal`:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/4]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/categories_test.go#test-and-deploy/test-resources/4]{meta='title="tests/categories_test.go"'}

::include[../../php/examples/shop/tests/Samples/RenameACategoryTest.php#test-and-deploy/test-resources/4]{meta='title="tests/Feature/RenameACategoryTest.php"'}

### Testing validation

If a request asks for JSON, wrong values answer `422`. The form in the browser works differently: it goes back to its page and shows a message on each field. :rust[To test this, send the form from its page with `submitted_from`, then open the page again:]:go[To test this, send the form from its page with `SubmittedFrom`, then open the page again:]:php[Your test sends the form as the browser does, so open the page again to see the message:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/validation_test.go#test-and-deploy/test-resources/5]{meta='title="tests/validation_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerValidationTest.php#test-and-deploy/test-resources/5]{meta='title="tests/Feature/CustomerValidationTest.php"'}

:::rust
If the save must succeed, check the page with `assert_has_no_form_errors`. If you expect a `422`, name the wrong fields with `assert_halogen_invalid`.

To check the values without saving them, add `precognitive`. To check only some fields, use `precognitive_only`, as in `precognitive_only([Customer::email])`. Then read the errors with `assert_precognition_invalid`. If you link records in a relation manager, use `assert_precognition_link_invalid` instead.
:::

:::go
If the save must succeed, check the page with `AssertHasNoFormErrors`.

To check the values without saving them, call Laravel's `WithPrecognition` on the browser. To check a single field, also send its name in the `Precognition-Validate-Only` header.
:::

:::php
If the save must succeed, use `assertSaved`. It fails if a field is wrong or if the panel refuses the save.

To check the values without saving them, call `validate`. To check only some fields, name them in `only`.
:::

### Testing the fields

You may check that a form has a field, :rust[and read its settings]:go[and read its settings]:php[and check its rules with `validate`]:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/products_test.go#test-and-deploy/test-resources/forms-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductFieldsTest.php#test-and-deploy/test-resources/forms-1]{meta='title="tests/Feature/ProductFieldsTest.php"'}

Each state of a field has its own check:

- **Missing:** the browser never receives the field. Use :rust[`assert_form_field_does_not_exist`]:go[`AssertFormFieldDoesNotExist`]:php[`assertFormFieldDoesNotExist`] to check that a role can't read it.
- **Hidden:** the browser receives the field but doesn't show it. Use :rust[`assert_form_field_hidden`]:go[`AssertFormFieldHidden`]:php[`assertFormFieldHidden`], or :rust[`assert_form_field_visible`]:go[`AssertFormFieldVisible`]:php[`assertFormFieldVisible`] for a field that shows.
- **Disabled:** the field shows, but the form doesn't send it. Use :rust[`assert_form_field_disabled`]:go[`AssertFormFieldDisabled`]:php[`assertFormFieldDisabled`] or :rust[`assert_form_field_enabled`]:go[`AssertFormFieldEnabled`]:php[`assertFormFieldEnabled`].
- **Read-only:** the user can't change the field. Use :rust[`assert_form_field_read_only`]:go[`AssertFormFieldReadOnly`]:php[`assertFormFieldReadOnly`].

:::rust
Name a field inside another one with `FieldPath`. Use `item` for a list and `block` for a builder. For a related record, use `related`, `relationship` or `related_value`.
:::

:::go
Name a field inside another one with dots, such as `items.product_id`.
:::

### Testing a field that changes others

This test chooses a customer, and checks that the form fills in the country:

::include[../../rust/examples/shop/docs/forms/tests/samples/expressions.rs#forms/expressions/live-fields-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/tests/orders_test.go#forms/expressions/live-fields-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/OrderFormTest.php#forms/expressions/live-fields-5]{meta='title="tests/Feature/OrderFormTest.php"'}

:::rust
If the field is inside a list, a block or a related record, use `set_item`, `set_block_item` or `set_related`. Check that a field stays as it was with `assert_not_set`. To read all the changes, use `patch`.
:::

:::go
Check that a field stays as it was with `AssertNotSet`. To read all the changes, use `Patch`.
:::

:::php
The `formState` method answers with JSON, and the changed fields are in `state`. Check that a field stays as it was with `assertJsonMissingPath`.
:::

To test the Edit form, :rust[add `record` with the key]:go[add `Record` with the key]:php[pass the record as the last argument]. :rust[For the form of an action, use `action_form_state`, `bulk_action_form_state`, `resource_action_form_state` or `page_action_form_state`. For the form of a page, use `page_form_state`.]:go[For the form of an action, use `ActionFormState` with the action's address.]

### Testing the choices of a select

Search a [relationship select](../forms/relationship-select.md) as the user who sees it. This test finds a customer by name:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/orders_test.go#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/Samples/CustomerSelectTest.php#test-and-deploy/test-resources/forms-2]{meta='title="tests/Feature/CustomerSelectTest.php"'}

You may add these to the address:php[, as in `/admin/orders/fields/customer_id/options?search=Mai`]:

- `values[]` reads the labels of records that are already chosen.
- `parent` sends the value of the field that the choices depend on. If that field holds several values, repeat `parent[]` for each.
- `record` names the record that you edit.

:::rust
If the choices load page by page, read the answer with `assert_option_page`.

Selects in other places have their own methods:

- A filter has `filter_options`, and a select in a [filter's form](../tables/filters.md#schema) has `filter_field_options`. An editable column has `column_options`.
- An action has `action_options`, `bulk_action_options`, `resource_action_options` or `page_action_options`.
- A page has `page_options`, a record page has `record_page_options` and a dashboard filter has `dashboard_options`.
- A select that opens a table has `select_table`. Read its rows with `assert_select_table`.

If the select can create a record, open its form with `option_form` and read it with `assert_option_form`. Save the form with `create_option`, then check `option.value` and `option.label` in the flash. To edit a choice, use `edit_option_form` and `update_option`.
:::

:::go
Selects in other places have their own addresses:

- The choices of a filter are at `{resource}/filters/{filter}/options`. For a select in a [filter's form](../tables/filters.md#schema), use `{resource}/filters/{filter}/fields/{field}/options`.
- The choices in an action's form are at the action's address, followed by `/fields/{field}/options`.

If a select opens a table, read its rows with `ReadSelectTable`.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. To edit a choice, add its key. After the save, check `option.value` and `option.label` in the flash.
:::

:::php
Selects in other places have their own addresses:

- The choices of a filter are at `{resource}/filters/{filter}/options`. For a select in a [filter's form](../tables/filters.md#schema), use `{resource}/filters/{filter}/fields/{field}/options`.
- The choices in an action's form are at the action's address, followed by `/fields/{field}/options`.

If the select can create a record, its form is at `{resource}/fields/{field}/option-form`. To edit a choice, add its key. After the save, check `option.value` and `option.label` in the flash.
:::

### Testing an upload

An upload answers with a token, and the form then sends this token in place of the file. :rust[Keep the cookies of the upload for the save:]:go[Keep the cookies of the upload for the save:]:php[Fake two disks, the one for waiting files and the one that keeps them:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-3]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/uploads_test.go#test-and-deploy/test-resources/forms-3]{meta='title="tests/uploads_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductPhotoTest.php#test-and-deploy/test-resources/forms-3]{meta='title="tests/Feature/ProductPhotoTest.php"'}

Check that the file is on its disk, as this test does. The token alone doesn't prove that the file was kept.

:::rust
Use `upload` for the Create form and `edit_upload` for the Edit form. An action has `action_upload`, a page has `page_upload` and a record page has `record_page_upload`. If the panel must refuse the file, check this with `assert_upload_invalid`.
:::

### Testing a stale save

Two people may edit the same order at once. To test this, keep `record.$version` from the first page, change the order, then save :rust[with that version, using `version` on the form data]:go[with that version, using `AtVersion`]:php[with that version as the last argument]:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/6]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/conflict_test.go#test-and-deploy/test-resources/6]{meta='title="tests/conflict_test.go"'}

::include[../../php/examples/shop/tests/Samples/StaleOrderTest.php#test-and-deploy/test-resources/6]{meta='title="tests/Feature/StaleOrderTest.php"'}

The save must write nothing. The values that the other person saved are in `conflict.theirs`. Without a version, the kit saves over any version, as `If-Match: *` does.

### Filling the form from a link

A link may open the Create page with some values already filled in. Check the customer that the form starts with:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/8]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/create_test.go#test-and-deploy/test-resources/8]{meta='title="tests/create_test.go"'}

::include[../../php/examples/shop/tests/Samples/NewOrderTest.php#test-and-deploy/test-resources/8]{meta='title="tests/Feature/NewOrderTest.php"'}

## Testing the View page

Check the values that the page shows, and the buttons in its header:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/mod.rs#test-and-deploy/test-resources/7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/view_test.go#test-and-deploy/test-resources/7]{meta='title="tests/view_test.go"'}

::include[../../php/examples/shop/tests/Samples/ViewAnOrderTest.php#test-and-deploy/test-resources/7]{meta='title="tests/Feature/ViewAnOrderTest.php"'}

If only some roles may see a value, open the page as a role that may not. Check that the value is gone with :rust[`assert_infolist_entry_hidden`]:go[`AssertInfolistEntryHidden`]:php[`assertMissingProp`, as in `assertMissingProp('record.total')`].

:::rust
A section that loads later isn't on the page yet. Load it with `reload_only`, and put `lazyEntries` before its name, as in `reload_only(&["lazyEntries.activity"])`. Its values are then in `lazyEntries.activity.values`.

If an entry isn't a column of the model, name it with `EntryName`. Use `relationship` for a related record, `computed` for a value of your own and `related_value` for a related value.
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
The same helper tests the rest of the table:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `view`, `edit` and `update`.
- Load only the table again with `reload`. Pass it the panel's `asset_version`, and read the answer with `assert_halogen_partial_reload`.
- Run an action with `call_action` or `call_bulk_action`.
- Link records with `link`, or with `attach` if the link has values of its own.
- Find the records that a user may link with `linkable` or `linkable_table`.

For the form and the files of the table, it also has `options`, `select_table`, `form_state`, `export`, `export_with` and `import`. For the form of an action, use `action_form_state`, `action_options`, `bulk_action_form_state` or `bulk_action_options`.
:::

:::go
The same helper tests the rest of the table:

- Search the lines with `Search` and `Query`.
- Open and save a line with `View`, `Edit` and `Update`.
- Load only the table again with `Reload`.
- Run an action with `CallAction` or `CallBulkAction`.
- Link records with `Link`, or with `AttachWith` if the link has values of its own.
- Find the records that a user may link with `Linkable` or `LinkableTable`.

For the form of the table, it also has `Options`, `SelectTable` and `FormState`. If you need an address, use `PageURL` for the Edit page and `ViewPageURL` for the View page. `Prop` tells you where the table is among the page's values.
:::

:::php
The same helper tests the rest of the table:

- Search the lines with `search`, `sort`, `filter` and `query`.
- Open and save a line with `edit` and `update`.
- Run an action with `callAction` or `callBulkAction`.
- Link records with `associate` or `attach`, which also takes the values of the link.
- Find the records that a user may link with `linkable`.

Read the table on the Edit page with `table`, and on the View page with `viewTable`. If a field changes others, use `formState`.
:::

For a [nested resource](../resources/nested-resources.md), :rust[call `under` with the parent's key.]:go[use the full address, such as `/admin/customers/3/orders`.]:php[call `under` with the parent record.] Then try a record of another parent, which must answer `404`.

## Testing permissions

First check what the page offers, then send the request that it doesn't offer. The second half matters most, because a hidden button protects nothing by itself:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/authorization.rs#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/products_test.go#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/CatalogPermissionsTest.php#test-and-deploy/test-resources/authorization-1]{meta='title="tests/Feature/CatalogPermissionsTest.php"'}

To check a single row, use :rust[`assert_record_allowed`]:go[`AssertRecordAllowed`]:php[`assertRecordAllowed`] and :rust[`assert_record_forbidden`]:go[`AssertRecordForbidden`]:php[`assertRecordForbidden`] with an ability, such as :rust[`delete`]:go[`delete`]:php[`RecordAbility::Delete`].

### Comparing what each role sees

You may keep the fields, columns and actions that a role sees in a file. If they change, the test fails, so nobody shows a field to a role by mistake:

::include[../../rust/examples/shop/tests/schema_snapshots.rs#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/schema_test.go#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrderSchemaTest.php#test-and-deploy/test-resources/authorization-2]{meta='title="tests/Feature/OrderSchemaTest.php"'}

The first run writes the file in :rust[`tests/snapshots`]:go[`testdata/snapshots`]:php[`tests/snapshots`] and passes. Commit it with the test, because a missing file fails wherever `CI` is set. After a change, the test writes the file again and fails once. Read the difference before you commit it.

If you run a formatter over your project, such as Prettier, leave this directory out. The test fails if a formatter changes even the spaces of a file.

The file describes the form and the table, but holds no records. It leaves out the choices of a relationship filter. Dates, secrets and defaults that depend on the user are replaced with a placeholder. To test the values themselves, send a request.

## Testing exports and imports [#exports-and-imports]

### Testing an export

Read the rows of the file and check them. :rust[Set the columns and records that the user picks with an `ExportChoice`:]:go[Set the columns and records that the user picks with an `ExportChoice`:]:php[You may name the columns and the records that the user picks:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/exports_test.go#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports_test.go"'}

::include[../../php/examples/shop/tests/Samples/ExportOrdersTest.php#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/Feature/ExportOrdersTest.php"'}

:::rust
The search and the filters of `app.halogen()` apply to the export too. If the dialog offers formats or options, set them with `format` and `options` on the `ExportChoice`. To test the download itself, use `export` or `export_with`.
:::

:::go
Set the search and the filters with `Query`. If the user picks every row but a few, name those few in `Except`. If the dialog offers formats or options, set `Format` and `Options`. To test the download itself, use `Export`, and read the file with `ReadCSV`.
:::

:::php
The search, the filters and the tab of the list apply to the export too. Pass the selected records as `records`. If the user picks every row but a few, pass those few as `except`. If the dialog asks for options, pass the answers as `options`. To test the download itself, use `export`, which also takes a `format`.
:::

### Testing an export in the queue

:::rust
A large export runs [in the queue](../production/queues-and-files.md). Its first job, the plan, chooses the records and queues the jobs that write them. Fake the queue and start the export, then follow these steps:

1. Run the job that `queued_export_plan` returns.
2. Check how many jobs the plan queued with `assert_export_queued`.
3. Run the jobs that `queued_export` returns. Then call `then` on its callback if they succeeded, or `catch` if one failed.
4. Run the job that `queued_export_finish` returns.
:::

:::go
A large export runs [in the queue](../production/queues-and-files.md). Its first job, the plan, chooses the records and queues the jobs that write them. Fake the queue and start the export, then follow these steps:

1. Run the job that `QueuedExportPlan` returns.
2. Check how many jobs the plan queued with `AssertExportQueued`, and run them.
3. Call `RunBatchThen` if the jobs succeeded, or `RunBatchCatch` if one failed. Then run the job that `QueuedExportFinish` returns.
:::

:::php
A large export runs [in the queue](../production/queues-and-files.md). By default, your tests use Laravel's `sync` connection, which runs every job before the request ends. Call `Notification::fake()` and start the export. Then check that the user hears about the file with `assertDatabaseNotificationSent($user, 'Export ready')`.
:::

### Testing a format of your own

If a plugin of yours exports to [a file format of its own](../resources/exporting.md#writing-your-own-format), you may use a fake format in your tests. Create it with an ID and a file extension, as in :rust[`FakeExportFormat::new("json-lines", "jsonl")`]:go[`NewFakeExportFormat("json-lines", "jsonl")`]:php[`FakeExportFormat::make('json-lines', 'jsonl')`]. Then add it to the formats of the export.

After an export, check the columns and the number of rows with :rust[`assert_wrote`]:go[`AssertWrote`]:php[`assertWrote`]. If the export must write no file, use :rust[`assert_nothing_written`]:go[`AssertNothingWritten`]:php[`assertNothingWritten`].

### Testing an import

:rust[Test a single row first, which needs no file. Include a row that must be refused, and check the reason:]:go[Test a single row first, which needs no file. Include a row that must be refused, and check the reason:]:php[Import a small file with a row that must be refused. Then check the records, and the message that the user finds under the bell:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/rows_test.go#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/rows_test.go"'}

:rust[If the import has options of its own, pass them with `options` on the `ImportMapping`.]:go[If the import has options of its own, pass them with `ImportRowWith`, or with `ImportWith` for a file.]

:rust[Then send a whole file once:]:go[Then send a whole file once:]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/imports_test.go#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports_test.go"'}

::include[../../php/examples/shop/tests/Samples/ImportCustomersTest.php#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/Feature/ImportCustomersTest.php"'}

:::go
If you fake the queue, check the import with `AssertImportQueued`.
:::

:::php
The `mapping` names the file's header for each column of the import. Leave it out if the import finds the headers by itself. If the dialog asks for options, pass the answers as `options`.
:::

:::rust
An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in your test with `run_import_workflow`. The workflow stops each time it waits for its jobs, and your test continues it:

1. Before you start the workflow, give the step `dispatch batch 0` an ID with `with_step`. This ID stands in for the jobs of the first rows.
2. Check that the import waits for these jobs with `assert_waiting_for`. Pass it the `batch_token(0)` of the import.
3. Continue with `resume` and the same token, then check the end with `assert_completed`.
:::

:::go
An import that [survives a restart](../production/queues-and-files.md#preparing-for-imports) runs as a workflow. Start it in your test with `RunImportWorkflow`. The workflow stops each time it waits for its jobs, and your test continues it:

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
Each kind of widget has its own helper: `StatsOverviewData`, `ChartData`, `TableWidgetData` or `CustomWidgetData`.
:::

:::php
The `widgetData` method returns what the browser receives. If the widget is on another page, pass the path of that page, such as `reports`.
:::

If the widget fails, so does the test. While `APP_DEBUG` is on, its message holds the error.

If a role may not see a widget, check this with :rust[`assert_widget_hidden`]:go[`AssertWidgetHidden`]:php[`assertWidgetHidden`]. If the dashboard has filters, their values are in `filters`, and the labels of the chosen records are in `optionLabels`. Wrong values are in `filterErrors`.

### Testing a page with a form

This test sends the :rust[profile]:go[profile]:php[settings] page without a name, and finds the message on the field:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/pages_and_widgets.rs#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/pages-and-widgets/tests/profile_test.go#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile_test.go"'}

::include[../../php/examples/shop/tests/Samples/SettingsPageTest.php#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/Feature/SettingsPageTest.php"'}

You may also check these values of the page:

- `page.submit` is true if the page has a form to save.
- `page.submitDenial` holds the reason if this user may not save it.
- `subNavigation` holds the links to the other pages of a :rust[record or a ]:go[record or a ]cluster.

:::rust
Check that you opened the right page with `schema_page`. If your panel gave the page another address, use `schema_page_at` with that address.

Open a [record page](../resources/record-pages.md) with `record_page`, and save it with `submit_record_page`. The page also has its record in `record`.
:::

:::go
A [record page](../resources/record-pages.md) also has its record in `record`. You may read a whole page into its type with `ReadPage`.
:::

:::php
Open a [record page](../resources/record-pages.md) with `page`, and save it with `savePage`. Both take the page's class and the record.
:::

### Testing a render hook

If a [render hook](../customization/render-hooks.md) computes its values on each request, check them with :rust[`assert_render_hook_props`]:go[`AssertRenderHookProps`]:php[`assertRenderHookProps`]. It compares the values with the schema file of the component. :php[Pass the name of the component, the path of the schema file and the page to visit, as in `assertRenderHookProps('ProductSales', resource_path('js/halogen/product-sales.schema.json'), "products/{$product->id}/edit")`. This needs [`opis/json-schema`](plugins-and-apis.md).]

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
| Rows | `assert_can_see_table_records`, `assert_can_not_see_table_records`, `assert_count_table_records` | `AssertCanSeeTableRecords`, `AssertCanNotSeeTableRecords`, `AssertCountTableRecords`, `Keys` | `assertCanSeeTableRecords`, `assertCanNotSeeTableRecords`, `assertCountTableRecords`, `recordKeys` | Check the rows and how many match. |
| Columns, filters | `assert_table_column_exists`, `assert_computed_column_exists`, `assert_table_filter_exists` | `AssertTableColumnExists`, `AssertTableFilterExists` | `assertTableColumnExists`, `assertTableColumnDoesNotExist`, `assertTableFilterExists`, `assertTableColumnState` | Check what the list has. |
| Late rows | `load_table`, `reload_only` | `LoadTable` | `index` | Load what the page leaves for later. |
| Saved views | `save_view`, `update_view`, `delete_view`, `saved_view`, `saved_views`, `assert_saved_view_missing` | `SaveView`, `UpdateView`, `DeleteView`, `SavedView`, `SavedViews`, `AssertSavedViewMissing` | `saveView`, `updateView`, `deleteView`, `savedView`, `savedViews`, `assertSavedViewMissing` | Test a saved view. |
| Cells, order | `update_column`, `reorder`, `move_record`, `versions` | `UpdateColumn`, `Reorder`, `Move`, `TableRecordVersion` | `updateColumn`, `reorder`, `move` | Change a cell, the order of the rows or a row's place in a tree. |
| Save | `store`, `update`, `store_raw`, `update_raw`, `autosave` | `Store`, `Update`, `Autosave` | `store`, `update`, `autosave`, `assertSaved` | Save a record. |
| Form values | `submitted`, `submitted_from` | `Submitted`, `SubmittedFrom` | `submitted` | Send the form as the browser does. |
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
| Cell state | `assert_cell_enabled`, `assert_cell_disabled`, `assert_cell_label` | `AssertCellEnabled`, `AssertCellDisabled`, `AssertCellLabel` | `assertCellEnabled`, `assertCellDisabled`, `assertCellLabel` | Check one cell. |
| Snapshot | `assert_schema_snapshot` | `AssertSchemaSnapshot` | `assertSchemaSnapshot` | Compare what a role sees with a file. |
| Export | `export`, `export_with`, `export_rows`, `export_rows_with` | `Export`, `ExportRows`, `ReadCSV` | `export`, `exportRows` | Test an export. |
| Queued export | `assert_export_queued`, `queued_export_plan`, `queued_export`, `queued_export_finish` | `AssertExportQueued`, `QueuedExportPlan`, `QueuedExportFinish`, `RunBatchThen`, `RunBatchCatch` | `assertDatabaseNotificationSent` | Test an export in the queue. |
| Export format | `FakeExportFormat`, `assert_wrote`, `assert_nothing_written` | `NewFakeExportFormat`, `AssertWrote`, `AssertNothingWritten` | `FakeExportFormat`, `assertWrote`, `assertNothingWritten` | Stand in for your own format. |
| Import | `import`, `import_row` | `Import`, `ImportWith`, `ImportRow`, `ImportRowWith`, `AssertImportQueued` | `import` | Test an import. |
| Import workflow | `run_import_workflow` | `RunImportWorkflow` | | Run a durable import, up to its next jobs. |
| Pages | `page`, `submit`, `record_page`, `submit_record_page` | `Get`, `Patch` | `get`, `page`, `savePage` | Open and save a page. |
| Widgets | `widget_data`, `assert_widget_visible`, `assert_widget_hidden` | `StatsOverviewData`, `ChartData`, `TableWidgetData`, `CustomWidgetData`, `AssertWidgetVisible`, `AssertWidgetHidden` | `widgetData`, `assertWidgetVisible`, `assertWidgetHidden` | Check a widget. |
| Render hook | `assert_render_hook_props` | `AssertRenderHookProps` | `assertRenderHookProps` | Check the values of a render hook. |
