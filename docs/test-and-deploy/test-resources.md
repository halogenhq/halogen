---
title: Test resources, forms and tables
description: Check what each role sees, submit the values a form loads and verify the result in the database.
type: how-to
related:
  - test-and-deploy/set-up-tests
  - test-and-deploy/test-actions
  - users-and-access/authorization
  - forms/validation
  - resources/exports
---

Open the list and Edit page as the same user. Identify an order by its route key, the number. Create a second order so the test can catch a search that returns every row.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/1]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/orders_test.go#test-and-deploy/test-resources/1]{meta='title="tests/orders_test.go"'}

## Save and delete a record

Read the saved customer after each write. Start the update from :rust[`submitted()`]:go[`Submitted()`] on Edit so the request carries everything the form would send.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/3]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/customers_test.go#test-and-deploy/test-resources/3]{meta='title="tests/customers_test.go"'}

For a simple resource, open `?edit=<key>` or `?create=1` on the list. Check `recordModal` and the toast on return.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/4]{meta='title="tests/categories.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/categories_test.go#test-and-deploy/test-resources/4]{meta='title="tests/categories_test.go"'}

A JSON validation failure returns `422`. To test the form's error messages, use :rust[`submitted_from`]:go[`SubmittedFrom`] and check the redirect back.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/5]{meta='title="tests/customers.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/validation_test.go#test-and-deploy/test-resources/5]{meta='title="tests/validation_test.go"'}

### Catch a stale save

Keep the version from Edit. Change the shipping country separately, then submit the original version. Check that `conflict.theirs.shipping_country` and the database both hold the other writer's choice.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/6]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/conflict_test.go#test-and-deploy/test-resources/6]{meta='title="tests/conflict_test.go"'}

### Check View and Create

Read the infolist entry's value and check that the user can edit the order. For restricted data, check that the entry is absent or hidden as your policy requires.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/7]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/view_test.go#test-and-deploy/test-resources/7]{meta='title="tests/view_test.go"'}

Follow a link from a customer to Create. Check the selected customer's ID before saving.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources.rs#test-and-deploy/test-resources/8]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tests/create_test.go#test-and-deploy/test-resources/8]{meta='title="tests/create_test.go"'}

Use `_another=1` to create another record, `_section` for a section save and :rust[`autosave`]:go[`Autosave`] to autosave Edit without a success toast. Test [restore and permanent deletion](../resources/soft-deletes.md) separately.

## Forms

Inspect the SKU's required flag and length. Send the write with :rust[`precognitive()`]:go[`WithPrecognition()`] to check validation before saving.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/products_test.go#test-and-deploy/test-resources/forms-1]{meta='title="tests/products_test.go"'}

Distinguish a hidden field from a missing, disabled or read-only one. For nested fields, use :rust[`FieldPath::item`, `block`, `related`, `relationship` or `related_value`]:go[dotted names such as `items.product_id`]. Change live input with :rust[`form_state` and `set`, `set_item`, `set_block_item` or `set_related`]:go[`FormState` and `Set`]. Check the patch with :rust[`assert_set` and `assert_not_set`]:go[`AssertSet` and `AssertNotSet`].

### Check choices and uploads

Search a [relationship select](../forms/relationship-select.md) as its user. Test selected labels with `values[]`, dependent choices with `parent` or `parent[]`, and Edit with `record`. For a table picker, check sorting and filters. Submit an inline option form and verify `option.value` and `option.label`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/orders_test.go#test-and-deploy/test-resources/forms-2]{meta='title="tests/orders_test.go"'}

:::rust
Use `filter_options` or `column_options` for table choices. For an action, select `action_options`, `resource_action_options`, `bulk_action_options` or `page_action_options` by placement. Open an inline form with `option_form` or `edit_option_form`, then submit with `create_option` or `update_option`.
:::

:::go
For a filter, request `{resource}/filters/{filter}/options`. For a modal, append `/fields/{field}/options` to the action URL. Read a table picker with `ReadSelectTable`. Open the inline form at `{resource}/fields/{field}/option-form`, appending the key for Edit.
:::

Keep the upload session for the save. Submit the token and check the file on the destination disk.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/forms.rs#test-and-deploy/test-resources/forms-3]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/forms/tests/uploads_test.go#test-and-deploy/test-resources/forms-3]{meta='title="tests/uploads_test.go"'}

## Tables

Combine a search, sort and filter. :rust[`load_table().await`]:go[`halogentest.LoadTable`] follows a deferred load. Count the rows on this page separately from `total`.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/products_test.go#test-and-deploy/test-resources/tables-1]{meta='title="tests/products_test.go"'}

Test `tab`, `group`, `sort=-status,placed_at`, `search_columns[email]`, `page` and `per_page` through the [list query](../tables/search.md). Inspect `filterIndicators` for a compound filter. For [saved views](../tables/saved-views.md), use :rust[`SavedViewChoice` with `layout`, `shared` and `as_default`]:go[`View` with `Layout`, `Shared` and `IsDefault`]. Save, reopen, update and delete the view. Check [global search](../resources/global-search.md) by result group and destination URL.

A custom source needs a stable order when values tie. Request adjacent pages and compare their keys.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/tables.rs#test-and-deploy/test-resources/tables-3]{meta='title="tests/late_parcels.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/tables/tests/shipping_rates_test.go#test-and-deploy/test-resources/tables-3]{meta='title="tests/shipping_rates_test.go"'}

## Authorization

Check `canCreate` and the row's abilities, then send the forbidden write. Verify the response and confirm that the product stayed unchanged.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/authorization.rs#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/products_test.go#test-and-deploy/test-resources/authorization-1]{meta='title="tests/products_test.go"'}

For a relation manager, use :rust[`relation_manager`]:go[`NewRelationManager` and `ReadRelationManager`]. Open a nested resource with :rust[`under` and the parent's route key]:go[`ResourceAt` and the full parent path]. Try a child of another parent and expect `404`.

Keep a schema snapshot per role. A missing or changed snapshot gets written and fails the test. Review the diff in :rust[`tests/snapshots`]:go[`testdata/snapshots`] before rerunning.

::include[../../rust/examples/shop/tests/schema_snapshots.rs#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_snapshots.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/authorization/tests/schema_test.go#test-and-deploy/test-resources/authorization-2]{meta='title="tests/schema_test.go"'}

## Exports and imports

Use `ExportChoice` to test the columns, format, options and selected route keys. :rust[Filter the list on the test panel and pass the choice to `export_rows_with`.]:go[Use `Query` for the list filters and `Except` for deselected keys when exporting all matches.]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/exports_test.go#test-and-deploy/test-resources/exports-and-imports-1]{meta='title="tests/exports_test.go"'}

Test the mapping on one row before sending a file. Pass import options with :rust[`ImportMapping::options`]:go[`ImportRowWith` or `ImportWith`]. Include a rejected row and check its reason.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/rows_test.go#test-and-deploy/test-resources/exports-and-imports-2]{meta='title="tests/imports_test.go"'}

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/exports_and_imports.rs#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/exports-and-imports/tests/imports_test.go#test-and-deploy/test-resources/exports-and-imports-3]{meta='title="tests/imports_test.go"'}

For queued exports, inspect :rust[`queued_export_plan`]:go[`QueuedExportPlan`], check the range count with :rust[`assert_export_queued`]:go[`AssertExportQueued`] and run the completion callback. With a workflow fake, use :rust[`run_import_workflow`]:go[`RunImportWorkflow`] to advance an import and verify the saved rows.

## Pages and widgets

Load deferred data with :rust[`widget_data`]:go[`StatsOverviewData`, `ChartData`, `TableWidgetData` or `CustomWidgetData`] before comparing totals. For a filtered dashboard, check `filters`, `optionLabels` and `filterErrors`. A restricted widget should be missing even on reload.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/pages_and_widgets.rs#test-and-deploy/test-resources/pages-and-widgets-1]{meta='title="tests/dashboard.rs"'}

::include[../../go/examples/shop/tests/samples/testing_pages_and_widgets_test.go#test-and-deploy/test-resources/pages-and-widgets-1]{meta='title="tests/dashboard_test.go"'}

Open a schema page and check `page.submit` or `page.submitDenial` before saving. For a record page, also verify `record` and `subNavigation`. On a custom page, check the component's props and header actions. Validate dynamic render hook props with :rust[`assert_render_hook_props`]:go[`AssertRenderHookProps`].

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_resources/pages_and_widgets.rs#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-resources/pages-and-widgets/tests/profile_test.go#test-and-deploy/test-resources/pages-and-widgets-2]{meta='title="tests/profile_test.go"'}
