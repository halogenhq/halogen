---
title: Introduction
description: Build Shop, a small online store's admin panel, from a Laravel for Rust app to a release build, in nine chapters.
type: tutorial
related:
  - tutorial/set-up
  - getting-started/quickstart
  - getting-started/example-apps
  - core-concepts/index
---

Build Shop, the admin panel of a small online store. Admins keep its catalog; the staff look after customers and ship orders. You start with a Laravel for Rust app and end with a tested panel in one release binary.

![Shop's orders list: tabs for each status with the pending and processing orders counted, a search, colored status badges, a Mark as shipped button on each open order, and pagination](../../art/orders-light.webp)

## What you'll build

By the last chapter, Shop has:

- a login for its team, where an admin runs the whole shop and the staff ship orders, look after customers and read the catalog;
- a catalog of products, each with a rich-text description, a price, its stock, its status and its photos, filed in a tree of categories;
- customers, and their orders, which the team works through by status and ships one at a time or a selection at once;
- a page for each order that shows what the customer bought;
- a dashboard of the last 30 days' revenue, orders and new customers, with a chart of revenue per week and the orders by status;
- tests that check the panel boots, that each resource works for each role, that shipping behaves, and what each role sees;
- a release build that `halogen:doctor` has checked against the database.

The finished app is [`examples/shop`](https://github.com/halogenhq/halogen/tree/main/examples/shop) in Halogen's repository. Its models, migrations, panel, actions, widgets and tests are the tutorial's finished state. The chapters write the order workflow in full; the testing chapter integrates the companion files for account features and the wider catalog before testing the complete panel. It leaves out the welcome page and the Vite frontend that the starter app comes with, which the tutorial never touches.

## What you need

- Rust 1.99 or later, and the `laravel` command, as the [Laravel for Rust installation guide](https://laravel.com/rust/docs/0.x/installation.md) installs them.
- Node.js and Git for the starter application's setup and development commands. Halogen's panel assets come prebuilt in the renderer crate.
- PostgreSQL running on your machine. MySQL, MariaDB and SQLite work too; the chapters say where a step differs.
- An hour or two. Each chapter takes 10 to 20 minutes.

You don't need to know Laravel, Filament or React. Where a chapter uses something Laravel for Rust provides, such as a migration or a policy, it links to that guide. If you know Rust and want the background first, read [Halogen for Rust developers](../getting-started/new-to-laravel.md). If you know Filament, read [Halogen for Filament developers](../getting-started/coming-from-filament.md).

## How the chapters work

Each chapter adds one part of Shop and ends with something you can see: a page in the browser, a command's output or a passing test. Rust samples show whole files or whole functions, with their paths above them; changed lines are marked. The supporting features use the version-matched companion files, with links to their guides. Every sample compiles against Shop in Halogen's CI, so what you paste builds.

The chapters explain only what the step needs. When you want the reasons behind a step, follow its link to the concept page.

1. [Set up the shop](set-up.md): the starter app, Halogen installed, the team and their roles, the first login.
2. [Manage products](products.md): the catalog's tables and models, and a list and a form for products.
3. [Decide who does what](roles.md): policies that keep the catalog the admins'.
4. [Add categories, customers and orders](relations.md): a tree of categories, customers, and orders with their status tabs.
5. [Ship orders with an action](actions.md): a typed action for one order and for a selection.
6. [Show an order](view-page.md): a View page with the order's details and its items.
7. [Build the shop's dashboard](dashboard.md): stats with daily trends and two charts.
8. [Test the shop](tests.md): complete the supporting features, then run the boot check, smoke tests, action tests and schema snapshots.
9. [Ship it](ship.md): the doctor, a release build and the production environment.

## Next

Start with [Set up the shop](set-up.md).
