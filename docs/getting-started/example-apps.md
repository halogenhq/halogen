---
title: Shop and The Forge
description: Shop, the small store that every sample and the tutorial are written over, and The Forge, the reference app that uses every feature of Halogen.
type: concept
related:
  - tutorial/index
  - getting-started/quickstart
  - testing/index
  - getting-started/index
---

Halogen's repository holds two apps, built for two jobs. Shop is small: a store's admin panel that every sample in these docs names and the tutorial builds, so the code you read here is code that runs. The Forge is large: a software magazine whose two panels use every feature Halogen has, where its feature tests, browser scenarios and benchmark run. Read Shop to learn a feature's plain use; read The Forge to see it in a real domain, beside everything else.

![Shop's dashboard, with the last 30 days' revenue, orders, new customers and average order, a chart of revenue per week and a doughnut of the orders by status](../../art/dashboard-light.webp)

## Shop, the store these docs are written over

[`examples/shop`](https://github.com/halogenhq/halogen/tree/main/examples/shop) is a small online store's admin panel. Its team takes and ships the orders, looks after the customers and keeps a catalog of products in categories.

| Model | Holds |
|---|---|
| `User` | A member of the team, who logs in. Their `role` is `Admin`, who runs the whole shop, or `Staff`, who ship the orders, look after the customers and read the catalog. |
| `Customer` | Someone who buys from the shop, with the country their orders ship to. |
| `Category` | A shelf of the catalog, in a tree: Audio, with Headphones and Speakers under it. |
| `Product` | Something the shop sells: its name and slug, a rich-text description, a price as an exact `Decimal`, its stock, its status (`Draft`, `Active` or `Archived`), its category and its photos. |
| `Order` | A customer's order, found by its number: its status (`Pending`, `Processing`, `Shipped`, `Delivered` or `Cancelled`), its total, the country it ships to, and when it was placed and shipped. |
| `OrderItem` | A line of an order: a product, how many, and the price paid for each. |

The panel's sidebar has two groups. **Sales** holds Orders, with a tab per status, **Mark as shipped** on each open order and for a selection, and a View page with the order's items; and Customers. **Catalog** holds Products, whose form puts the details, the pricing and the photos beside an aside for the status and the category, and Categories, which the list edits in a modal. The dashboard shows the last 30 days against the 30 before. Only an admin changes the catalog or deletes an order or a customer, and an order ships only while it's pending or processing.

Every Rust sample of these docs compiles as a doctest of Shop's crate, so a sample names Shop's real models, columns and enums. The [tutorial](../tutorial/index.md) builds Shop from a new app, and its last chapter's code is Shop's code. Run it:

```shell
git clone https://github.com/halogenhq/halogen
cd halogen/examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Then open `http://localhost:8080/admin`. `.env.example` uses PostgreSQL and holds a preset for MySQL, MariaDB and SQLite each; build with the matching feature, as `cargo run --no-default-features --features sqlite -- serve`. The seed is deterministic, with no fake data: two members of the team, eight categories two levels deep, eighteen products, sixty customers and 320 orders over six months. Both logins take the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

`cargo test -p halogen-shop` runs Shop's tests: the boot check, a smoke test per resource for an admin and a member of the staff, the tests of Mark as shipped, and a schema snapshot per role.

## The Forge, the reference app

[`examples/demo`](https://github.com/halogenhq/halogen/tree/main/examples/demo) is The Forge: an independent software magazine and the community around it, run from two panels. Editors commission, review and publish articles; moderators look after the comments, the meetups and the newsletter's readers; admins pay the writers. The publisher runs a sister title, The Anvil, so the staff's panel serves two tenants, each with its own posts, sections, tags, issues and readers. The writers work in a second panel, the contributors' portal at `/write`, which speaks Vietnamese.

Each member of staff has a role, one of the magazine's personas:

| Role | Who |
|---|---|
| `Admin` | The editor-in-chief and the publisher, to whom nothing is closed |
| `Editor` | Section editors, who publish, feature and assign reviewers |
| `Author` | Staff writers, who edit their own posts |
| `Contributor` | Freelance writers, who work through the portal |
| `Moderator` | Community managers: comments, meetups, venues and subscribers |
| `Viewer` | Board members and analysts, who read and don't write |

Every builder, option, page, widget and test helper of Halogen sits in The Forge where the magazine needs it, never as a field that exists only to show it. Its README's [coverage map](https://github.com/halogenhq/halogen/blob/main/examples/demo/README.md#coverage-map) names each feature's place and why it belongs there, and links the page of these docs that covers it. Its tests are Halogen's own: HTTP feature tests by domain area under `examples/demo/tests`, run on PostgreSQL, MySQL, MariaDB and SQLite, browser scenarios under `examples/demo/e2e`, and the benchmark at a million rows.

[demo.halogenhq.dev](https://demo.halogenhq.dev) runs The Forge with a login filled in, so you can try a feature in the browser before reading its code. To run it on your machine, follow its README: it serves on a port of your choice, logs in each persona with the password `password`, and asks the admin and the editor for a second factor, which its seed sets up.

## Find a feature in place

To see how a feature is used, start from its reference page, whose samples come from Shop. Then:

- **In Shop**, the samples' files are real: `src/admin/resources/orders.rs` is the file that a sample titled `src/admin/resources/orders.rs` comes from, minus what the page leaves out. Shop is short enough to read whole in an hour.
- **In The Forge**, search the coverage map for the builder's name, such as `Select::relationship` or `optimistic`. Its row names the resource or page that uses it, the reason, and the test that covers it. Then open that file, and its test under `tests/<area>/`.
- **In the tests**, a feature's test shows what it guarantees: what a role sees, what the server refuses, what a run writes. `halogen::testing`'s helpers read the same in Shop's tests and The Forge's.

## Why two apps

One app can't do both jobs. A sample in a tutorial needs a domain the reader takes in at a glance, where products have prices and orders ship; it can't stop to explain tenants and editorial workflows. A test bed needs the opposite: a domain big enough that every feature has an honest place, with the roles, tenants and edge cases that real panels meet. Shop stays small and plain, and grows only when a page needs something it lacks. The Forge grows with every feature Halogen ships.

## See also

- Tutorial: [Introduction](../tutorial/index.md), which builds Shop
- Tutorial: [Quickstart](quickstart.md)
- Overview: [Testing](../testing/index.md)
