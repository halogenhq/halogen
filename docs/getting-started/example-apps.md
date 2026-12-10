---
title: Shop and The Forge
description: Explore Shop’s documentation examples and The Forge’s feature coverage, with their domains, logins, source files and tests.
type: concept
related:
  - tutorial/index
  - getting-started/quickstart
  - testing/index
  - getting-started/index
---

Read Shop to follow the documentation's store examples. Read The Forge to see Halogen's features used together in a magazine's staff and contributors' panels. Both applications live in the repository's Rust workspace under `rust/examples`, with their declarations and tests beside their domain code.

![Shop's dashboard with revenue, orders, customer totals and charts](../../art/dashboard-light.webp)

## Shop's store and team

[`rust/examples/shop`](https://github.com/halogenhq/halogen/tree/main/rust/examples/shop) is the application behind the documentation's samples. The [Tutorial](../tutorial/index.md) builds its catalog, orders, shipping actions and dashboard.

| Model | Purpose |
|---|---|
| `User` | A team member with `Role::Admin` or `Role::Staff` |
| `Customer` | A buyer and their contact details, addresses and preferences |
| `Category` | A branch of the catalog tree |
| `Product` | An item with a price, stock, status, category and media |
| `Order` | A customer's order, its status, total and shipment details |
| `OrderItem` | A product, quantity and unit price within an order |
| `Tag` | A label shared by products |

The sidebar groups Orders and Customers under **Sales**, and Products, Categories and Tags under **Catalog**. Categories and tags edit in modals. Orders have status tabs, row and bulk **Mark as shipped** actions, and a View page with their items. Products have a View page too.

Staff read the catalog and work with orders and customers. Admins change the catalog and delete orders and customers. Only pending and processing orders ship. The dashboard compares the last 30 days with the 30 before and charts weekly revenue and orders by status.

Further models back the documentation's storage, tenancy and billing examples, though Shop's running panel configures no tenant. Each Rust sample compiles against Shop, and a sample can declare a smaller resource than the running application's.

## Running Shop

Clone the repository and configure the application:

```shell
git clone https://github.com/halogenhq/halogen
cd halogen/rust/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Open `http://localhost:8080/admin`. The environment file selects PostgreSQL and carries MySQL, MariaDB and SQLite presets. Use the preset for your database and build with its driver feature; SQLite, for example, runs with `cargo run --no-default-features --features sqlite -- serve`.

The deterministic seed creates eight categories, eighteen products, sixty customers and 320 orders spread over six months. Both team members use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

With a test database configured, `cargo test -p halogen-shop` runs the boot check, the resource smoke tests, the shipping-action tests and the schema snapshots. The smoke tests cover the admin's operations and the staff's refusals where the policy restricts staff.

## The Forge's magazine and community

[`rust/examples/demo`](https://github.com/halogenhq/halogen/tree/main/rust/examples/demo) is The Forge, a software magazine with a sister title, The Anvil. Its staff panel manages each title's articles, sections, tags, issues and readers under separate tenants. Writers use the Vietnamese contributors' portal at `/write`.

| Role | Work in the magazine |
|---|---|
| `Admin` | Publication management and writer payments |
| `Editor` | Publishing, featuring articles and assigning reviewers |
| `Author` | Writing and editing their own articles |
| `Contributor` | Freelance work through the portal |
| `Moderator` | Comments, meetups, venues and subscribers |
| `Viewer` | Reading reports and records without changing them |

The [coverage map](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/README.md#coverage-map) names each feature's use in the domain and its tests. HTTP feature tests live under `rust/examples/demo/tests` and browser scenarios under `rust/examples/demo/e2e`, and the benchmarks exercise lists at 10,000 and 1,000,000 rows. The database checks run on PostgreSQL, MySQL, MariaDB and SQLite.

[demo.halogenhq.dev](https://demo.halogenhq.dev) is the public instance. For a local instance, follow the demo README's setup and login instructions. Seeded personas use `password`, and admins and editors also need the authenticator code that the seed configures.

## Finding a feature's implementation

Start with the documentation page for the feature. A sample's file title names its place in the application, and Shop's file at that path shows the surrounding declarations. Samples can leave out unrelated fields or define a focused variant, so they aren't always copies of the complete file.

For interactions between features, search The Forge's coverage map for a builder or option. Follow its resource or page into the source, then read the domain test beside it. The tests show which roles reach the feature, which requests are refused and what a successful operation writes.

## Why it works this way

A tutorial needs a store the reader understands while learning an API. Shop keeps that domain small enough to follow and adds the data the documentation needs.

Framework tests need roles, tenants and workflows that exercise interactions and refusals. The Forge gives those features a purpose in its domain. Two separate applications let the documentation teach a small example while the reference app tests broader behavior.

## See also

- Tutorial: [Quickstart](quickstart.md)
- Overview: [Testing](../testing/index.md)
- Overview: [Introduction](index.md)
