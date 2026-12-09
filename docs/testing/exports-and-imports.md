---
title: Test exports and imports
description: Read an export's rows, write an import's row, and test the export and import dialogs' requests, their queued batches and their workflows.
type: how-to
related:
  - resources/exports
  - resources/imports
  - actions/queued-actions
  - testing/reference
prerequisites:
  - testing
---

Test what a list's export holds and what an import makes of each row, first without a file or a queue, then through the dialogs' own requests.

Before you start: [Set up tests](set-up.md), with an export on Shop's orders, as [Export records](../resources/exports.md) adds, and an import of its customers, as [Import records](../resources/imports.md) adds.

## Read an export's rows

`export_rows::<R>(&user)` reads an export without a request, a file or a queue: the rows as its CSV file holds them, for the records that the panel's `search`, `sort` and `filter` select, under the table's defaults and up to the export's row cap. The header row comes first, then each record's row as a list of its cells. `export_rows_with::<R>(&user, choice)` reads the columns and records that an `ExportChoice` picks, as the export dialog does:

```rust,no_run,test_harness {title="tests/exports.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_pending_orders_export_alone(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    create!(Order::factory() { number: "10263" }).await?;
    create!(Order::factory() { number: "10264", status: OrderStatus::Shipped }).await?;
    let panel = app.halogen();

    let rows = panel
        .clone()
        .filter(Order::status, OrderStatus::Pending)
        .export_rows::<OrderResource>(&staff)
        .await?;
    assert_eq!(rows.len(), 2, "the header and one order");
    assert!(rows[1].iter().any(|cell| cell == "10263"));

    let choice = ExportChoice::new().columns(["number"]).keys(["10264"]);
    let rows = panel
        .export_rows_with::<OrderResource>(&staff, choice)
        .await?;
    assert_eq!(rows[1], ["10264"]);
    Ok(())
}
```

`ExportChoice::new()` is the dialog as it opens: the columns it checks, its first kind of file, and the records the list selects. `columns(["number"])` checks those columns alone, a relationship column by its name in the table, as `customer__name`; `format(ExportFormat::Xlsx)` picks the kind of file; and `keys([..])` exports those records alone, as `ExportBulkAction` exports a selection. `export_rows_with` reads the rows as CSV, whatever kind of file the choice names.

A cell that a spreadsheet would run as a formula keeps the leading `'` that makes it text. Both helpers refuse as the export's request does: `404` when the resource has no export, `403` when the user may not export its records or use the panel, and `422` for a column the export doesn't offer.

## Write an import's row

`import_row::<R>(&user, cells, mapping)` writes one row the way a job of the import's batch would, with no file, no queue and no notification. `cells` pairs each of the file's headers with the row's value, and an `ImportMapping`, typed by the model's columns, assigns headers to the import's columns:

```rust,no_run,test_harness {title="tests/imports.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_adds_its_customers(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let panel = app.halogen();
    let mapping = || ImportMapping::new().column(Customer::name, "Full name");

    let added = panel
        .import_row::<CustomerResource>(
            &staff,
            [
                ("Full name", "Mai Pham"),
                ("Email", "mai@example.com"),
                ("Country", "Vietnam"),
            ],
            mapping(),
        )
        .await?;
    assert_eq!(added, ImportOutcome::Imported);

    let refused = panel
        .import_row::<CustomerResource>(
            &staff,
            [
                ("Full name", "Sam Rivera"),
                ("Email", "not an address"),
                ("Country", "Canada"),
            ],
            mapping(),
        )
        .await?;
    assert_eq!(
        refused,
        ImportOutcome::Failed("The email field must be a valid email address.".into())
    );
    Ok(())
}
```

The outcome is `ImportOutcome::Imported` when the row created or updated a record, and `ImportOutcome::Failed` with the reason that the file of failed rows would list: the fields' validation messages, or the policy's. A column the mapping leaves out reads the header that matches its name, its label or one of its guesses, whatever its case, so `Email` and `Country` need no entry. `import_row` errs where the import's request would: `404` for a resource without an import, `403` for a user who may not import or use the panel, and a validation error for a row that lacks a required column. A server error during the write comes back as the error itself, not as the row's reason, so the test shows its cause.

## Start an export from the dialog

`export::<R>()` starts the list's export as its dialog does when the user confirms it unchanged, and `export_with::<R>(choice)` with what the user picks. A list within the export's row cap streams a CSV file during the request: the answer redirects to a link that works once, which `follow_redirects()` downloads.

An XLSX export, an export that is always queued, and a list above the row cap run over a queue batch instead, and go back to the list with the toast "Export started". The framework's queue fake holds the batch without running it:

- `assert_export_queued::<R, _>(jobs)` checks that it was queued with that many jobs, one for each 10,000 records of the list's order;
- `queued_export::<R, _>()` returns those jobs and the batch's callback, which `app.job(job)` and `app.callback(finished)` run one at a time, so a test can change the list between them and check that the file holds each record once.

Once the batch has written the file, a [database notification](events-and-notifications.md#assert-a-database-notification), "Export ready", links the user to it. After the panel's `exports_retention`, a week unless set, the link answers `410` with a page that says the file expired, which a test reaches with `app.travel(..)`. In a panel without database notifications, a list above the row cap isn't exported, and its toast, "Too many rows to export", asks the user to narrow it.

A column the export doesn't offer answers `422`, and a user the policy doesn't let export gets `403`, whose refusal the panel records as a [security event](events-and-notifications.md#assert-a-security-event).

## Send a file to the import dialog

`import::<R>(file, mapping)` sends a file as the import dialog does. `file` is anything `AsRef<[u8]>`: CSV text, the bytes of a CSV file in another encoding, such as Windows-1252, or an Excel workbook's bytes. The helper names the file by its bytes, `import.xlsx` for a workbook's archive and `import.csv` otherwise:

```rust,no_run,test_harness {title="tests/imports.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let sheet = "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n";

    app.halogen()
        .import::<CustomerResource>(
            sheet,
            ImportMapping::new().column(Customer::name, "Full name"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();
    let mai = Customer::query()
        .filter(Customer::email.eq("mai@example.com"))
        .first()
        .await?
        .expect("Mai is imported");
    assert_eq!(mai.country, "Vietnam");
    Ok(())
}
```

The file is read and checked during the request, so its refusals come back at once as `422` on `file`: a file that is neither CSV nor a workbook, one past the import's caps of bytes, rows, columns or cell size, a workbook that unpacks past its cap, and a file without rows. A file that lacks a column the import requires is a `422` under `mapping.<column>`. The user needs the policy's import ability, or gets `403`.

An import runs on its resource's durable workflow, `<R as DurableImport>::Workflow`, under the panel and the tenant of the request that started it, so each row it writes belongs to that tenant. The tests' `sync` queue runs the workflow, its batches and its notification within the request, as above, so the test asserts on the records written and, under the notification fake, on the "Import finished" notification that links the user to its file of failed rows. The framework's `workflow::fake()` records the workflow without running it instead, and `workflows.assert_started::<<CustomerResource as DurableImport>::Workflow>()` checks that the import started.

## Run an import's workflow step by step

`app.run_import_workflow::<R>(user, import)`, from `RunsImportWorkflows`, runs a stored import's workflow in the test's process, over the framework's workflow test helpers, as a worker would, and stops where the test says, so a test can stop a batch, change what it reads, and resume it. Its `import` is a `halogen::import::QueuedImport` that the test stores with `QueuedImport::store`, which keeps the rows for the import's jobs and the panel and the tenant it is stored under, so the test stores it inside `scope`. The run then reads as the framework's workflow tests do: `claim(&batch)`, `with_step("dispatch batch 0", ())`, `assert_waiting_for(&batch)`, `resume(&batch, ())`, `assert_step_ran("complete batch 0")` and `assert_completed()`.

## See also

- Guide: [Export records](../resources/exports.md)
- Guide: [Import records](../resources/imports.md)
- Guide: [Test actions](actions.md#test-a-queued-action)
- Reference: [`halogen::testing`](reference.md#rows-without-a-request)
