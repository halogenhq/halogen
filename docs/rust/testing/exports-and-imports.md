---
title: Test exports and imports
description: Read export rows, import individual rows and test file requests, queued exports and import workflows.
type: how-to
related:
  - resources/exports
  - resources/imports
  - actions/queued-actions
  - testing/reference
prerequisites:
  - testing
---

Test what an export writes and how an import handles each row directly, then exercise the file requests and the work that runs in the background.

Before you start: [Set up tests](set-up.md). Configure the orders [export](../resources/exports.md) and the customers [import](../resources/imports.md) that the samples below use.

## Read an export's rows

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
        .query([("tab", "pending")])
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

`export_rows::<R>(&user)` reads the CSV rows without a request, a file or a queue job. The first row holds the headings. The rows after it follow the list's search, sort, filters, tab and table defaults, up to the export's row cap.

`export_rows_with::<R>(&user, choice)` takes an `ExportChoice`, whose defaults are the export dialog's: `columns` picks columns by name, `keys` picks records by route key, and `format` chooses the file's format. A relationship column goes by its table name, such as `customer__name`. The helper always reads CSV cells, formula-protection prefixes included, even when the choice asks for XLSX.

Both helpers check access to the export: a resource without one answers `404`, a user whom the panel or the export's ability refuses gets `403`, and a column the user can't see is a `422`.

## Write an import's row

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

`import_row::<R>(&user, cells, mapping)` runs one row with no file, queue or notification. Pass the row as header and value pairs, with an `ImportMapping` typed by the model's columns. A column the mapping leaves out matches a header by its name, its label or a guess, whatever their case.

The result is `ImportOutcome::Imported` when the row created or updated a record, or `Failed(reason)` when validation or the policy refused it. A resource without an import answers `404`, a user whom the import or the panel refuses gets `403`, and a required column with no mapping is a validation error. A server error comes back as an error rather than as a failed row's message.

## Start an export from the dialog

`export::<R>()` submits the dialog with its defaults, and `export_with::<R>(choice)` with an `ExportChoice`. A CSV export that streams redirects to a download link that works once, which `follow_redirects()` follows.

An XLSX workbook, an export marked `queued()` and a list above the streamed row cap go to the queue instead, and the request returns with "Export started". It queues one job, the export's plan, which a worker runs away from the request: it reads the keys of the list's records in its order, freezes them on the files disk 10,000 to a range, and queues a batch with a job for each range, then a callback that writes the file. Under the queue fake, run each step yourself:

- `queued_export_plan::<R, _>()` returns the plan of the export queued last, which `app.job(plan)` runs as a worker would. It panics when no export was queued.
- `assert_export_queued::<R, _>(jobs)` then checks the batch that the plan queued and its number of jobs, one for each 10,000 records.
- `queued_export::<R, _>()` returns the batch's jobs and its callback, for `app.job(job)` and `app.callback(finished)`. Change records between the jobs to check that the file holds each record once.

The three come from `BatchAssertions`, on the fake that `queue::fake()` returns. Without the fake, the tests' `sync` queue runs the plan, the batch's jobs and its callback during the request, so the test checks the file and the notification instead.

The finished export sends an "Export ready" [database notification](events-and-notifications.md#assert-a-database-notification). Its link expires after `exports_retention`, a week by default, and then answers `410`; move the test's clock on to check it. Without database notifications, an export above the cap is refused with "Too many rows to export".

A column selection the user can't make answers `422`. A refused export answers `403` and records a [security event](events-and-notifications.md#assert-a-security-event).

## Send a file to the import dialog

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

`import::<R>(file, mapping)` takes anything that implements `AsRef<[u8]>`: CSV text, encoded CSV bytes or a workbook's bytes. It submits them as multipart data, named `import.xlsx` for a workbook archive and `import.csv` otherwise.

The request validates the file. An unknown format, an empty file and a file past the limits on bytes, rows, columns, cells or a workbook's unpacked size answer `422` on `file`. A required column with no mapping answers `422` under `mapping.<column>`. A user whom the import refuses gets `403`.

An import runs `<R as DurableImport>::Workflow` under the panel and the tenant it came from. On the tests' `sync` queue it finishes during the request, so check the stored records and the "Import finished" notification, with its download of the failed rows. Under `workflow::fake()`, check `assert_started::<<CustomerResource as DurableImport>::Workflow>()` instead.

## Run an import's workflow step by step

Store a `halogen::import::QueuedImport` with `QueuedImport::store` inside the panel's `scope`, so that it keeps the panel and the tenant. Pass it with its user to `app.run_import_workflow::<R>(user, import)` from `RunsImportWorkflows`.

The workflow test that it returns takes `claim(&batch)`, `with_step("dispatch batch 0", ())`, `assert_waiting_for(&batch)`, `resume(&batch, ())`, `assert_step_ran("complete batch 0")` and `assert_completed()`. Change data while the workflow waits between batches, then check what the resumed run does with it.

## See also

- Guide: [Export records](../resources/exports.md)
- Guide: [Import records](../resources/imports.md)
- Guide: [Test actions](actions.md#test-a-queued-action)
- Reference: [`halogen::testing`](reference.md#rows-without-a-request)
