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

Test the conversion of rows first, then the file requests and the background delivery. [Set up the tests](set-up.md) first, and give the resource its export and its import.

## Read an export's rows

`halogentest.ExportRows(t, browser, list, choice)` starts the export of the list at `list`, as its dialog does, and returns the rows of the CSV file that it streams: the headings first, then the rows that follow the choice's query string and the export's defaults. `ExportChoice` holds that `Query`, the chosen `Columns`, the `Format` and the selected `Keys`, or with every matching record selected the keys in `Except`, and in `Options` the input of the options that the dialog asks for. Columns left out export those that the dialog starts with checked.

The cells are what the file holds: a column's prefix, suffix and format are in them. The request enforces the export's access: a resource without an export answers `404`, a user whom the policy doesn't let export `403`, and a column that the sheet doesn't have, a choice of none, a format that the export doesn't offer or an invalid option `422`.

::include[../../../go/examples/shop/docs/testing/exports-and-imports/tests/exports_test.go#testing/exports-and-imports/1]{meta='title="tests/exports_test.go"'}

The order number's column has the `#` prefix, so its cells read `#` and the number, while the keys that choose the rows are the numbers as stored.

## Write an import's row

`halogentest.ImportRow(t, ctx, panel, tenant, resource, &user, row, mapping)` writes one row as a job of the import's batch writes it, with no file, no queue and no notification. `row` holds the file's headers with the row's cells, and `mapping` the header that each of the import's columns reads; the import guesses the header of a column that the mapping leaves out. `tenant` is the tenant's route key, empty in a panel without tenants. `ImportRowWith` takes the input of the import's options last.

It returns `ImportOutcomeImported()`, or `ImportOutcomeFailed(reason)` when the policy or the validation refuses the row, with the reason that the file of failed rows gives. It fails as the import's request does: a resource without an import with a `404`, a user who may not import or use the panel with a `403`, and a row without a column that the import requires with a `422`. A server error comes back as the error, so the test shows its cause.

::include[../../../go/examples/shop/docs/testing/exports-and-imports/tests/rows_test.go#testing/exports-and-imports/2]{meta='title="tests/imports_test.go"'}

## Start an export from the dialog

`halogentest.Export(browser, list, choice)` sends what the dialog sends. A list within the export's row cap streams its CSV file from a signed link, which works once, within five minutes, for the user who started it. A larger list, an export that always queues and a format that doesn't stream run over a queue batch, and the list opens again with a toast. A user starts ten exports a minute.

A queued export plans first: the plan freezes the matching keys in the list's order, in ranges of `halogen.ExportRangeRows`, 10,000, then batches a job for each range and a job that writes the file. Under `queuetest.New(client)`, run the plan from `halogentest.QueuedExportPlan` with `client.Attempt`, find the batch with `halogentest.AssertExportQueued(t, queue, slug, ranges)`, attempt its jobs, run its callback with `RunBatchThen`, then attempt the job that `QueuedExportFinish` returns. `RunBatchCatch` plays a batch that failed, whose finishing job deletes what the export wrote and tells the user. Without a fake, the test's synchronous queue finishes during the request: read the file and the notification that it's ready.

A queued export's file is kept for seven days unless the panel sets `ExportsRetention`, and its link then answers `410`.

## Send a file to the import dialog

`halogentest.Import(browser, list, name, file, mapping)` uploads `file`, named `name`, as the import's dialog sends it, with `mapping` as the headers that the columns read. `halogentest.ImportWith(t, browser, list, name, file, mapping, options)` sends the import's options too. A file that the import can't read, a mapping without a required column, an invalid option, and an import while the user's last one into the same list still runs answer `422`, and a user whom the policy doesn't let import `403`. A user starts five imports a minute.

The import starts a workflow that keeps the panel's and the tenant's context. With the synchronous queue, check the records and the notification that the import finished, its failed rows included.

::include[../../../go/examples/shop/docs/testing/exports-and-imports/tests/imports_test.go#testing/exports-and-imports/3]{meta='title="tests/imports_test.go"'}

## Run an import's workflow step by step

Install `queuetest.New(client)` and `workflowtest.New(client)` before the import's request. `halogentest.RunImportWorkflow(t, client, workflows, slug)` then runs the import's workflow in the test until it waits for the batch of its chunks. `AssertImportQueued(t, queue, slug, chunks)` finds the batch, `client.Attempt` runs its jobs, `RunBatchFinally` resumes the run, and the run's `Advance().AssertCompleted()` checks that it finished. Change records or access while the run waits to test what it does when it resumes. Each row's receipt in `imported_rows` keeps a chunk that runs again from writing its rows twice.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Testing: [Test resource pages and writes](resources.md)
