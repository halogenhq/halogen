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

Read Shop to follow the documentation's store examples. Read The Forge to see Halogen features used together in a magazine's staff and contributors' panels. Both applications live in the repository, with declarations and tests beside their domain code.

![Shop's dashboard with revenue, orders, customer totals and charts](../../art/dashboard-light.webp)

## Shop's store and team

[`examples/shop`](https://github.com/halogenhq/halogen/tree/main/examples/shop) is the application behind the documentation's samples. The [Tutorial](../tutorial/index.md) builds its catalog, orders, shipping actions and dashboard.

| Model | Purpose |
|---|---|
| `User` | A team member with `Role::Admin` or `Role::Staff` |
| `Customer` | A buyer and their contact details, addresses and preferences |
| `Category` | A branch of the catalog tree |
| `Product` | An item with a price, stock, status, category and media |
| `Order` | A customer's order, its status, total and shipment details |
| `OrderItem` | A product, quantity and unit price within an order |
| `Tag` | A label shared by products |

The sidebar groups Orders and Customers under **Sales**, and Products, Categories and Tags under **Catalog**. Categories and tags edit in modals. Orders have status tabs, row and bulk **Mark as shipped** actions, and a View page with their items. Products also have a View page.

Staff can read the catalog and work with orders and customers. Admins can change the catalog and delete orders and customers. Shipping is permitted for pending and processing orders. The dashboard compares the last 30 days with the preceding period and charts weekly revenue and orders by status.

Additional models support the documentation's storage, tenancy and billing examples. Shop's running panel has no tenant configured. Each Rust sample compiles against Shop, though an individual sample can declare a smaller resource than the running application's resource.

## Running Shop

Clone the repository and configure the application:

```shell
git clone https://github.com/halogenhq/halogen
cd halogen/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Open `http://localhost:8080/admin`. The environment file selects PostgreSQL and includes MySQL, MariaDB and SQLite presets. Use the preset for your database and build with its driver feature. For example, SQLite uses `cargo run --no-default-features --features sqlite -- serve`.

The deterministic seed creates eight categories, eighteen products, sixty customers and 320 orders distributed over six months. Both team members use the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

With a test database configured, `cargo test -p halogen-shop` runs the boot check, resource smoke tests, shipping-action tests and schema snapshots. Smoke tests cover admin operations and staff denials where the policy restricts staff.

## The Forge's magazine and community

[`examples/demo`](https://github.com/halogenhq/halogen/tree/main/examples/demo) is The Forge, a software magazine with a sister title, The Anvil. Its staff panel manages each title's articles, sections, tags, issues and readers under separate tenants. Writers use the Vietnamese contributors' portal at `/write`.

| Role | Work in the magazine |
|---|---|
| `Admin` | Publication management and writer payments |
| `Editor` | Publishing, featuring articles and assigning reviewers |
| `Author` | Writing and editing their own articles |
| `Contributor` | Freelance work through the portal |
| `Moderator` | Comments, meetups, venues and subscribers |
| `Viewer` | Reading reports and records without changing them |

The [coverage map](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#coverage-map) identifies each feature's domain use and tests. HTTP feature tests live under `examples/demo/tests`, browser scenarios under `examples/demo/e2e`, and benchmarks exercise lists at 10,000 and 1,000,000 rows. The database checks run across PostgreSQL, MySQL, MariaDB and SQLite.

[demo.halogenhq.dev](https://demo.halogenhq.dev) is the public instance. For a local instance, follow the demo README's setup and login instructions. Seeded personas use `password`; admins and editors also need the authenticator code configured by the seed.

## Finding a feature's implementation

Start with the documentation page for the feature. A sample's file title names its application location, and Shop's corresponding file shows the surrounding declarations. Samples can omit unrelated fields or define a focused variant, so they aren't always copies of the complete file.

For interactions between features, search The Forge's coverage map for a builder or option. Follow its resource or page into the source, then read the associated domain test. Tests show which roles can reach the feature, which requests are refused and what a successful operation writes.

## Why it works this way

A tutorial needs a store the reader can understand while learning an API. Shop keeps that domain small enough to follow, and adds the data the documentation needs.

Framework tests need roles, tenants and workflows that exercise interactions and denial cases. The Forge gives those features a domain purpose. Keeping the applications separate lets the documentation teach a small example while the reference app tests broader behavior.

## See also

- Tutorial: [Quickstart](quickstart.md)
- Overview: [Testing](../testing/index.md)
- Overview: [Introduction](index.md)
