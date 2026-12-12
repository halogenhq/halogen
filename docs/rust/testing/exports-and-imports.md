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

Test the conversion of rows directly, then the request and the background delivery. Configure [exports](../resources/exports.md), [imports](../resources/imports.md) and [tests](set-up.md) first.

## Read an export's rows

`export_rows` returns the CSV cells without HTTP, files or queued work. The first row holds the headings, and the rows after it follow the query string's state and the export's defaults, up to its cap. `export_rows_with` takes an `ExportChoice` of columns, keys and format. It returns CSV cells for an XLSX choice too, formula-protection prefixes included.

The cells are what the file holds: a column's prefix, suffix and format are in them. These helpers enforce the export's access: a resource without exports answers `404`, a denied user `403`, and a column that the user may not choose `422`. A relationship's column takes a name such as `customer__name`.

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
    assert!(rows[1].iter().any(|cell| cell == "#10263"));

    let choice = ExportChoice::new().columns(["number"]).keys(["10264"]);
    let rows = panel
        .export_rows_with::<OrderResource>(&staff, choice)
        .await?;
    assert_eq!(rows[1], ["#10264"]);
    Ok(())
}
```

The order number's column has the `#` prefix, so its cells read `#10263` and `#10264`, while the keys that choose the rows are the numbers as stored.

## Write an import's row

`import_row` takes a row's header and value pairs and a mapping typed by the model. A column that the mapping leaves out matches a header by its name, its label or a guess, whatever their case. It returns `Imported`, or `Failed(reason)` when the policy or the validation refuses the row; a server error fails the test.

A resource without imports answers `404`, a user that the panel or the import denies `403`, and a mapping that leaves out a required column fails its validation. The helper processes no file, queues nothing and sends no notification. A row runs as a queued row runs, under the cache lock of the record that its resolved value names, so two imports that resolve one record write it one after the other, which a test runs with `laravel::task::join!` over two `import_row` calls.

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

`export` sends the dialog's defaults, and `export_with` a choice. A streamed CSV redirects to a download that works once. An XLSX file, an export queued on purpose and a list over the cap queue an export plan: the worker freezes the matching keys in the list's order, 10,000 to a range, then dispatches the batch jobs and the file's assembly.

Under the queue fake, run `queued_export_plan` through `app.job`, check `assert_export_queued`, then run the `queued_export` jobs and their callback. Without a fake, the synchronous queue finishes during the request. Inspect the file and the notification that the export is ready.

A download expires after the configured retention, seven days by default, and then answers `410`. Without database notifications, an export over the cap is refused. A column that the user may not choose answers `422`, and a refused export `403`, with a security event.

## Send a file to the import dialog

`import::<R>(file, mapping)` takes bytes or CSV text and names the multipart file by its format. A wrong format, an empty file and a file over the limits of bytes, rows, columns, cells or an unpacked workbook answer `422` on `file`. A missing required mapping answers its error on `mapping.<column>`, and a denied user `403`.

The durable workflow keeps the panel's and the tenant's context. With a synchronous queue, inspect the records and the notification that the import finished, its failed rows included. With `workflow::fake()`, assert that the resource's `DurableImport::Workflow` started.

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

Store a `QueuedImport` in the panel's scope, then call `app.run_import_workflow::<R>(user, import)`. Claim a batch, supply the dispatch steps, assert that the workflow waits, then resume it and check that it finished. Change records or access while it waits to test what the resumed run does. The rows' receipts keep a retry from writing a row twice.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
