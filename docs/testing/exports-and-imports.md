---
title: Test exports and imports
description: Read export rows, import individual rows and test file requests, queued batches and import workflows.
type: how-to
related:
  - resources/exports
  - resources/imports
  - actions/queued-actions
  - testing/reference
prerequisites:
  - testing
---

Test export contents and import row handling directly, then exercise their file requests and background execution.

Before you start: [Set up tests](set-up.md). Configure the orders [export](../resources/exports.md) and customers [import](../resources/imports.md) used below.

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

`export_rows::<R>(&user)` reads CSV rows without creating a request, file or queue job. The first row contains headings. Subsequent rows follow the selected search, sort, filters, tab and table defaults, up to the export row cap.

Use `export_rows_with::<R>(&user, choice)` for an `ExportChoice`. Its defaults match the export dialog; `columns` selects named columns, `keys` selects route keys, and `format` chooses a file format. Relationship columns use their table names, such as `customer__name`. The row helper always reads CSV cells, including formula-protection prefixes, even when the choice requests XLSX.

Both helpers enforce export access: missing configuration returns `404`, denied panel or export access returns `403`, and unavailable columns return `422`.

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

`import_row::<R>(&user, cells, mapping)` executes one row without a file, queue or notification. Supply header/value pairs and an `ImportMapping` typed by the model's columns. Unmapped columns match names, labels or guesses without regard to case.

The result is `ImportOutcome::Imported` for a create or update, or `Failed(reason)` for a row rejected by validation or policy. Missing import configuration returns `404`, denied import or panel access returns `403`, and missing required column mappings produce validation errors. Server errors propagate rather than becoming failed-row messages.

## Start an export from the dialog

`export::<R>()` submits the dialog defaults; `export_with::<R>(choice)` submits explicit choices. A synchronous CSV export redirects to a single-use download link, which `follow_redirects()` can follow.

XLSX, always-queued exports and lists above the synchronous row cap dispatch a batch and return with "Export started". Under the queue fake:

- `assert_export_queued::<R, _>(jobs)` checks the number of jobs, one per 10,000 records.
- `queued_export::<R, _>()` exposes the jobs and callback for `app.job(job)` and `app.callback(finished)`. Change records between jobs to check that the export includes each record once.

Completion sends an "Export ready" [database notification](events-and-notifications.md#assert-a-database-notification). Its link expires after `exports_retention`, a week by default, and returns `410`. Advance the test clock to check expiry. Without database notifications, an over-cap export is refused with "Too many rows to export".

Invalid column selections return `422`; export authorization failures return `403` and emit a [security event](events-and-notifications.md#assert-a-security-event).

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

`import::<R>(file, mapping)` accepts anything implementing `AsRef<[u8]>`, including CSV text, encoded CSV bytes or workbook bytes. It submits multipart data named `import.xlsx` for a workbook archive and `import.csv` otherwise.

File validation runs during the request. Invalid formats, empty files and exceeded byte, row, column, cell or unpacked-workbook limits return `422` on `file`. Missing required mappings return `422` under `mapping.<column>`. Denied import access returns `403`.

Imports execute `<R as DurableImport>::Workflow` in the originating panel and tenant. With the test's `sync` queue, execution finishes during the request, so check stored records and the "Import finished" notification, including its failed-row download. With `workflow::fake()`, check `assert_started::<<CustomerResource as DurableImport>::Workflow>()` instead.

## Run an import's workflow step by step

Store a `halogen::import::QueuedImport` with `QueuedImport::store` inside the panel's `scope` so it retains the panel and tenant. Pass it and the user to `app.run_import_workflow::<R>(user, import)` from `RunsImportWorkflows`.

The returned workflow test supports `claim(&batch)`, `with_step("dispatch batch 0", ())`, `assert_waiting_for(&batch)`, `resume(&batch, ())`, `assert_step_ran("complete batch 0")` and `assert_completed()`. Use these pauses to change data between batches and inspect resumed execution.

## See also

- Guide: [Export records](../resources/exports.md)
- Guide: [Import records](../resources/imports.md)
- Guide: [Test actions](actions.md#test-a-queued-action)
- Reference: [`halogen::testing`](reference.md#rows-without-a-request)
