---
title: Test exports and imports
description: Verify exported cells, imported rows, file requests and background completion.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Test row conversion directly, then test the request and background delivery. Configure [exports](../resources/exports.md), [imports](../resources/imports.md) and [tests](set-up.md) first.

## Read an export's rows

`export_rows` returns CSV cells without HTTP, files or queue work. The first row is headings; later rows follow query state and defaults up to the cap. `export_rows_with` accepts `ExportChoice` for columns, keys and format. It still returns CSV cells, including formula-protection prefixes, for XLSX choices.

These helpers enforce export access: missing exports return `404`, denied users `403`, and forbidden column choices `422`. Relationship names use forms such as `customer__name`.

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

## Write an import's row

`import_row` takes header/value pairs and a model-typed mapping. Unmapped columns match names, labels or guesses without case sensitivity. It returns `Imported` or `Failed(reason)` for policy and validation failures; server errors propagate.

Missing imports return `404`, denied panel or import access `403`, and missing required mappings fail validation. The helper performs no file processing, queueing or notification.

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

## Start an export from the dialog

`export` uses dialog defaults; `export_with` takes a choice. Streamed CSV redirects to a one-use download. XLSX, explicitly queued exports and over-cap lists queue an export plan. The worker freezes matching keys in list order, 10,000 per range, before dispatching batch jobs and assembly.

Under the queue fake, run `queued_export_plan` through `app.job`, check `assert_export_queued`, then run `queued_export` jobs and callback. Without a fake, the synchronous queue completes during the request. Inspect the file and completion notification.

Downloads expire after the configured retention, seven days by default, and return `410`. Without database notifications, over-cap exports are refused. Forbidden columns return `422`; refused exports return `403` and emit a security event.

## Send a file to the import dialog

`import::<R>(file, mapping)` accepts bytes or CSV text and chooses the multipart filename by format. Invalid format, empty input and exceeded byte, row, column, cell or unpacked-workbook limits return `422` on `file`. Required mapping errors use `mapping.<column>`; access denials return `403`.

The durable workflow keeps panel and tenant context. With a synchronous queue, inspect records and the completion notification, including failed rows. With `workflow::fake()`, assert the resource’s `DurableImport::Workflow` started.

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

## Run an import's workflow step by step

Store `QueuedImport` within panel scope, then call `app.run_import_workflow::<R>(user, import)`. Claim a batch, supply dispatch steps, assert waiting, resume and check completion. Change records or access while waiting to test resumed behavior. Row receipts prevent duplicate writes on retry.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
