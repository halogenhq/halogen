---
title: Test the shop
description: Exercise five resources, verify shipping and refusal against stored orders and review a schema snapshot for each role.
type: tutorial
related:
  - test-and-deploy/test-resources
  - actions
  - tutorial/ship
prerequisites:
  - tutorial/dashboard
---

Check that Sam can ship an open order, can't ship a delivered one and can still read the catalog. Run these checks against the five resources you built.

![Shop's orders list with status tabs and the shipping actions exercised by the tests.](../../../art/orders-light.webp)

## Before you start

Finish [Build the shop's dashboard](dashboard.md). Point `DATABASE_URL` at a dedicated test database. The starter's `tests.New` uses [Laravel's database isolation](https://laravel.com/go/docs/0.x/testing). A PostgreSQL test user needs permission to create databases.

Use your application's imports throughout. In particular, replace `shop/docs/tutorial/admin` in the examples with your module's `admin` package. The longer path selects the tutorial panel inside the example repository.

## The registered panel passes its boot check

Keep the installer's test in package `admin_test`. It checks the declarations together, including the relationships that supply form choices.

::include[../../../go/examples/shop/docs/tutorial/tests/panel_test.go#tutorial/tests/1]{meta='title="admin/panel_test.go"'}

```shell
go test ./admin -run TestThePanelBoots
```

A failure reports the declarations to fix. The [deployment check](ship.md) inspects the database itself.

## Each built resource has request coverage

Put the remaining files in package `tests`, alongside the starter's `New` function. Each factory makes its own records, so the tests can run without the sales seed.

::include[../../../go/examples/shop/docs/tutorial/tests/smoke_test.go#tutorial/tests/2]{meta='title="tests/smoke_test.go"'}

```shell
go test ./tests -run TestResourceSmoke
```

`AssertResourceSmoke` visits lists, sorts, filters, tabs and forms as an admin. It updates, deletes and recreates a record. For categories it opens the modals on the list.

The staff argument asks the helper to try each operation the policy denies. That covers catalog writes and deletion of customers and orders. Both roles can maintain order items, so that call has no denied user.

## Shipping checks persistence and refusal

The smoke helper follows the policy's answers. Test the shipping rule directly by naming the expected outcomes.

::include[../../../go/examples/shop/docs/tutorial/tests/mark_as_shipped_test.go#tutorial/tests/3]{meta='title="tests/mark_as_shipped_test.go"'}

```shell
go test ./tests -run TestShip
```

The first test checks the success toast, then reads the order back by ID to verify the status and timestamp. The second expects `403` on a delivered order. The mixed selection must report **Mark as shipped: done for 1, skipped 1.** and leave the delivered order intact.

## Snapshots preserve each role's schema

Record the order form, infolist, table and actions under each user's role.

::include[../../../go/examples/shop/docs/tutorial/tests/schema_test.go#tutorial/tests/4]{meta='title="tests/schema_test.go"'}

```shell
go test ./tests -run TestOrderSchema
```

A missing or changed snapshot makes the assertion write the file and fail. Review `tests/testdata/snapshots/orders.admin.json` and `orders.staff.json`. Look for the status tabs and the `shipped` patch on both shipping actions. The two schemas can match even though only Olivia can delete orders.

Keep the reviewed files with the tests. Rerun the snapshot test and the application suite.

```shell
go test ./tests -run TestOrderSchema
go test ./...
```

## What you built

- A boot check for the panel and smoke coverage for five resources.
- Direct tests for shipping, refusal and a mixed selection.
- A reviewable order schema for each role.

## Next

[Deploy the shop](ship.md)
