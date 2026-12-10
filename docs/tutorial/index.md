---
title: Introduction
description: Build Shop's admin panel through nine chapters covering its catalog, orders, team, dashboard, tests and deployment.
type: tutorial
related:
  - tutorial/set-up
  - getting-started/quickstart
  - getting-started/example-apps
  - core-concepts/index
---

Build Shop, an admin panel for a small online store. Admins maintain the catalog; staff look after customers and ship orders. The tutorial walks through the order workflow, adds Shop's supporting features and prepares the application for deployment.

![Shop's orders list with status tabs, customer names, totals and shipping actions](../../art/orders-light.webp)

## What you'll build

The finished panel has products in nested categories, customers with their orders, and a shipping action for one order or a selection. Each order has a View page with its items. The dashboard compares revenue, order counts and customer signups across 30-day periods and charts weekly revenue and order statuses.

Policies let both roles read the catalog and reserve its writes for admins. Tests exercise the resources, the shipping rules and the schemas each role receives. The final chapter checks the database with `halogen:doctor` and builds a release binary.

Shop's finished source lives in Halogen's repository at [`rust/examples/shop`](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop). The chapters write the main workflow in full. The testing chapter brings in Shop's companion files for account features, catalog details and the low-stock plugin. Take those files from the same release or development commit as the docs you're following.

## What you need

Install Rust 1.99 or later, Node.js, Git and the `laravel` command following the [Laravel for Rust installation guide](https://laravel.com/rust/docs/0.x/installation). Have a PostgreSQL server available for the application and its tests. The chapters also name the database settings that differ for MySQL, MariaDB and SQLite.

The panel's renderer ships prebuilt in its Rust crate. Node.js serves the starter application's own frontend during development; you don't build the panel's assets yourself.

For background before you start, read [Halogen for Rust developers](../getting-started/new-to-laravel.md) or [Halogen for Filament developers](../getting-started/coming-from-filament.md).

## How the chapters work

Follow the chapters in order. Each one starts from the previous chapter's application and ends with a browser result or a check you can run. Code blocks name their destination files and show complete declarations or functions. Rust samples compile against Shop as documentation tests; hidden harness lines supply their surrounding context.

## Guides

1. [Set up the shop](set-up.md): create the app, assign team roles and log in.
2. [Manage products](products.md): create the catalog models, seed data, product form and list.
3. [Decide who does what](roles.md): restrict catalog writes to admins.
4. [Add categories, customers and orders](relations.md): connect records and organize orders by status.
5. [Ship orders with an action](actions.md): ship individual orders and selections.
6. [Show an order](view-page.md): display order details and manage its items.
7. [Build the shop's dashboard](dashboard.md): add statistics and charts.
8. [Test the shop](tests.md): bring in the companion features and test the finished panel.
9. [Ship it](ship.md): inspect indexes and configure the release.

## Next

[Set up the shop](set-up.md)
