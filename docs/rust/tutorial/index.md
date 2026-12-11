---
title: Build the Shop
description: Build a store panel for catalog maintenance, customer orders and shipping, then verify and deploy that workflow.
type: tutorial
related:
  - tutorial/set-up
  - getting-started/compatibility
  - getting-started/example-apps
  - concepts
---

Build Shop, a panel where admins maintain products and categories while staff look after customers and ship orders. The chapters finish a defined workflow with an order View page, sales dashboard, request tests and a production build.

![Shop's orders list with status tabs, customer names, totals and shipping actions.](../../../art/orders-light.webp)

## Before you start

Read [Requirements and compatibility](../getting-started/compatibility.md). Have Rust, the Laravel CLI and a disposable development database ready. The framework's starter application also uses Node.js for its own frontend.

## The team has a panel

[Set up the shop](set-up.md) creates a Laravel for Rust application, installs Halogen and adds `Role::{Admin, Staff}`. Two development accounts can sign in to the branded dashboard.

Code blocks name their destination files. Hidden setup lines used by Shop's documentation harness aren't application code you need to copy. Keep module declarations and exports when replacing a complete file.

## The catalog and sales workflow have records

Follow these chapters in order:

1. [Manage products and categories](products.md) builds the catalog, tree choices and searchable product list.
2. [Decide who does what](roles.md) restricts catalog writes to admins.
3. [Manage customers](customers.md) adds contact records and their policy.
4. [Connect customers, products and orders](orders.md) adds order relations, customer counts and status tabs.

Each chapter ends with a visible result to inspect. The relation graph is built before the controls that rely on it. A relationship select needs the related resource registered so its scope and policy can bound its choices.

## The team can ship and inspect orders

[Ship orders with an action](actions.md) adds a typed single-record operation and a bulk counterpart. [Show an order](view-page.md) adds a View infolist and an items relation manager. [Build the shop's dashboard](dashboard.md) summarizes those same orders and customers.

The screenshot shows the finished store workflow; a chapter can display fewer controls until the following declarations are added. The [finished Shop comparison](../getting-started/example-apps.md) names companion functionality outside this tutorial.

## The application has verification and deployment steps

[Test the shop](tests.md) checks panel boot, the resources and role denials, shipping outcomes and each role's schema. It tests the workflow built by these chapters. [Deploy the shop](ship.md) inspects indexes, builds the release and configures the server and workers.

The full source is [`rust/examples/shop`](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop). Use a release or commit matching the docs when reading its seeders and assets.

## What you built

- A reading path through the store workflow.
- Defined Admin and Staff responsibilities.
- A bounded set of resources, actions and dashboard widgets.
- Verification and deployment steps for that application.

## Next

[Set up the shop](set-up.md)
