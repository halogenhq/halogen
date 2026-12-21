---
title: Test exports and imports
description: Verify exported cells, imported rows, file requests and background completion.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

With [exports](../../resources/exports.md#exports) and [imports](../../resources/exports.md#imports) registered, start by checking a single row in a [test application](set-up.md). Send a file request when you also need to exercise the dialog, queue or delivery.

## Read an export's rows

`export_rows` returns the headings followed by formatted cells in list order, up to the export cap. It applies the query and export defaults without sending an HTTP request or writing a file.

Compare the **Pending** tab with an explicit selection. For an exact two-row assertion, use unused order numbers and narrow the query to the test orders so seeded pending orders stay out.

::include[../../../rust/examples/shop/docs/testing/tests/samples/exports_and_imports.rs#testing/exports-and-imports/1]{meta='title="tests/exports.rs"'}

The first call includes the heading row in its count. The second uses `ExportChoice` to select the number column and one shipped order. Select by the stored number. Expect the column's `#` prefix in the returned cell. `ExportChoice::options` takes the input of the [options](../../resources/exports.md#collect-export-options) that the dialog asks for.

`export_rows_with` returns CSV cells even for an XLSX choice, including formula protection. Use names such as `customer__name` for relationship columns. Check `404` for a missing export, `403` for denied access and `422` for a disallowed column or an invalid option.

## Write an import's row

Give `import_row` header and value pairs. Map **Full name** to `Customer::name` with `ImportMapping`. The importer matches the remaining headers against names, labels and guesses without regard to case. `ImportMapping::options` takes the input of the import's [options](../../resources/exports.md#collect-import-options).

::include[../../../rust/examples/shop/docs/testing/tests/samples/exports_and_imports.rs#testing/exports-and-imports/2]{meta='title="tests/imports.rs"'}

Mai's row returns `ImportOutcome::Imported`. Sam's returns `Failed` with the email validation message. A policy can also reject a row. A server error fails the test.

The helper skips file handling, queue dispatch and notifications. It takes the same cache lock as a worker. Run two calls with `laravel::task::join!` to check that rows resolving to one customer take turns writing.

## Start an export from the dialog

Use `export` for the defaults or `export_with` for a selection. Follow a streamed CSV redirect once. XLSX, explicitly queued exports and lists over the cap require a plan. The worker freezes keys in list order in ranges of up to 10,000.

With a queue fake, run `queued_export_plan` through `app.job` before calling `assert_export_queued`. Run the jobs and callback from `queued_export`. With the synchronous queue, read the completed file and notification after the request.

Check the denial event on a `403`. Without database notifications an over-cap request fails. A queued file expires after seven days by default. Its link then returns `410`.

## Send a file to the import dialog

Pass CSV text or file bytes and a mapping to `import::<R>`. This test sends the signup sheet as staff. The synchronous queue finishes during the request, so the test can find Mai by email and check her country after the redirect.

::include[../../../rust/examples/shop/docs/testing/tests/samples/exports_and_imports.rs#testing/exports-and-imports/3]{meta='title="tests/imports.rs"'}

Expect `422` on `file` for an empty, unreadable or oversized upload. Check limits on bytes, rows, columns, cells and unpacked workbooks. Missing required mappings report errors on `mapping.<column>`, and invalid options on `options.<field>`. A missing import gives `404` and denied access gives `403`.

Check the completion notice and failed rows with real delivery. With `workflow::fake()`, check that the resource's `DurableImport::Workflow` started.

## Run an import's workflow step by step

Store a `QueuedImport` in the panel's scope. Call `app.run_import_workflow::<R>(user, import)`, claim the batch and supply the dispatch steps. Check that the workflow waits. Change access or records before resuming it.

Verify completion under the original panel and tenant. Retry a chunk and check that row receipts prevent duplicate writes.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
