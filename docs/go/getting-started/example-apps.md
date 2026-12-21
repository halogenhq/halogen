---
title: Shop and The Forge
description: Run the documentation store and use the reference magazine to inspect broader feature interactions and their tests.
type: explanation
related:
  - tutorial
  - test-and-deploy
  - concepts
  - extending/build-a-plugin
---

Shop is the store behind the documentation's samples. The Forge is the reference magazine used to verify feature interactions. Choose Shop to follow a declaration in a small domain, or The Forge to inspect a feature alongside policies, tenants and other workflows.

![Shop's dashboard with revenue, order and customer statistics and charts.](../../../art/dashboard-light.webp)

## The tutorial's store workflow

The [tutorial](../tutorial/index.md) builds products and categories, team policies, customers, orders and order items. It adds shipping actions, an order View page, a dashboard, focused tests and deployment configuration.

Admins maintain the catalog. Staff read it, look after customers and ship open orders. Both roles see the same sales figures because they can read all of this store's orders and customers.

The tutorial's result is bounded. It doesn't require installing every companion feature from the complete application before its tests can run.

## The finished documentation application

[`go/examples/shop`](https://github.com/halogenhq/halogen/tree/main/go/examples/shop) also supports samples outside the tutorial. Its complete panel adds product tags and a product View page, account features, a notification bell, a Store cluster with its settings page, and a low-stock plugin with a CSV download.

Additional customer preferences, delivery fields and tenancy models support focused guide samples. The running panel configures no tenant. A guide's sample in `docs/<section>/<page>` can declare a smaller resource over an existing Shop model without changing the complete application's panel, and its test builds its own panel.

| Tutorial result | Companion functionality in finished Shop |
|---|---|
| Product form and list | Tags, cost visibility and product View page |
| Customer contact form | Addresses, preferences and other field examples |
| Order workflow and shipping | Additional delivery fields and form actions |
| Team login | Profile, password reset and second factors |
| Sales dashboard | Notification and plugin integrations |
| Focused workflow tests | Companion tests and preview scenes |

Read a companion guide before taking those files. Copying all model and panel files introduces dependencies and storage requirements outside the tutorial's workflow.

## Run Shop

Choose a disposable development database and configure it before migration:

```shell
git clone https://github.com/halogenhq/halogen
cd halogen/go/examples/shop
export DATABASE_URL=sqlite:storage/database.sqlite
go run . migrate:fresh --seed
go run . serve --port=8080
```

The example uses port 8080. Open `http://localhost:8080/admin`. `DATABASE_URL` chooses SQLite, PostgreSQL, MySQL or MariaDB, whose drivers `bootstrap/app.go` registers, and can live in `.env` too.

:::warning
The reset command drops the configured database's tables and seeds development accounts. Use a dedicated local database and keep those credentials out of production.
:::

The deterministic seed creates eight categories, eighteen products, sixty customers and 320 orders, the same records as Rust Shop's. Olivia Martin, `admin@example.com`, has the Admin role. Sam Rivera, `staff@example.com`, has Staff. Both development accounts use `password`.

## The Forge's reference workflows

[`go/examples/demo`](https://github.com/halogenhq/halogen/tree/main/go/examples/demo) models a software magazine and its community, on the same domain and seed as the Rust Forge. Its personas are policy roles, including editors, authors, contributors, moderators and viewers. Use its [README](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/README.md) for local configuration and login requirements.

The coverage map names each feature's domain use and links its source and tests. HTTP cases live in `conformance/http`, the schema corpus in `conformance/corpus`, and browser scenarios in `conformance/browser`. Builder parity checks declarations against corpus data. The Forge's Go feature tests live beside their domain areas under `go/examples/demo/tests`.

The [public demo](https://demo.halogenhq.dev) lets you inspect the reference workflows. Local testing gives you controlled data and logs for investigating a particular request.

## Why it works this way

A documentation store keeps products, orders and users understandable while teaching an API. A reference magazine gives broader feature combinations an honest domain purpose.

Keeping the two applications distinct lets the tutorial finish a defined workflow. The shared contract and conformance cases still hold every language to the same observable behaviour, without requiring tutorial readers to reproduce the framework's entire verification application.

## See also

- Tutorial: [Test the shop](../tutorial/tests.md)
- Explanation: [How Halogen fits together](../concepts/index.md)
- Testing: [Testing overview](../../test-and-deploy/index.md)
- How-to: [Build a plugin](../../extending/build-a-plugin.md)
