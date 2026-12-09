# Shop, the app of Halogen's guide

Shop is a small online store's admin panel: its team takes and ships the orders, looks after the customers, and keeps the catalog of products in its categories. Halogen's documentation is written over it. Every Rust sample in the guide names Shop's models and compiles against this crate, each component's preview is drawn from its page's own sample, the website's screenshots are taken from it, and the tutorial builds this same app chapter by chapter, so the code here is the tutorial's finished app.

The app is built on [Laravel for Rust](https://laravel.com/rust), in the skeleton's layout, without the skeleton's Vite frontend. It mounts one `halogen::Panel` at `/admin`, which the React renderer of the `halogen-react` crate draws, and takes `halogen` and `halogen-react` by path, so the guide's samples always compile against the Halogen of the same commit.

## What belongs here

Shop holds only what the guide and the tutorial need: its models and migrations, its resources, its panel with its dashboard, widgets and actions, a small deterministic seed, a test that the panel boots, a smoke test of each resource, and the guide's compile harness. It grows when a page of the guide needs a model, a column or a component that it doesn't have yet, and it stays the plain, idiomatic code that a newcomer reads to learn Halogen.

Everything else lives in The Forge (`examples/demo`), Halogen's reference app and test bed, which uses every feature: the feature tests, the browser scenarios, the benchmark and the public demo.

## The domain

| Model | Holds |
|---|---|
| `User` | A member of the team, who logs in to the panel. Their `role` is `Admin`, who runs the whole shop, or `Staff`, who ship the orders and look after the customers. |
| `Customer` | Someone who buys from the shop, with the country their orders ship to. |
| `Category` | A shelf of the catalog, such as Audio, with Headphones and Speakers under it. |
| `Product` | Something the shop sells: its name and slug, a rich-text description, a price as an exact `Decimal`, its stock, its status (`Draft`, `Active` or `Archived`), its category and its photos. |
| `Order` | A customer's order, found by its number: its status (`Pending`, `Processing`, `Shipped`, `Delivered` or `Cancelled`, each with its color and icon), its total, the country it ships to, and when it was placed and shipped. |
| `OrderItem` | A line of an order: a product, how many, and the price paid for each. |

Each model keeps its policy in its own file. The staff read the catalog, while only an admin changes it, and only an admin deletes an order or a customer. An order ships only while it is pending or processing.

The panel's sidebar has two groups. **Sales** holds Orders, with a tab for each status, the pending and processing orders counted, "Mark as shipped" on each open order's row and for a selection, and Customers. **Catalog** holds Products, whose form sets a wide column of details, pricing and photos beside an aside for the status and the category, and Categories, which the list edits in a modal. The dashboard shows the last 30 days' revenue, orders, new customers and average order against the 30 days before, each with its daily trend, the revenue of each of the last 16 weeks, and the last 30 days' orders by status.

## Running the shop

`.env.example` names the app in `APP_NAME` and holds a preset `DB_CONNECTION` and `DATABASE_URL` for each database engine. Keep the preset of the driver that you build with, and pass that driver's feature to `cargo run`, as in `cargo run --no-default-features --features sqlite -- serve`. PostgreSQL, the default, needs no flag:

```shell
cd examples/shop
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate:fresh --seed --force
cargo run -- serve --port 8080
```

Then open `http://localhost:8080/admin`.

## Logins

The seed gives each role one member of the team, who both log in with the password `password`:

| Email | Name | Role |
|---|---|---|
| `admin@example.com` | Olivia Martin | Admin |
| `staff@example.com` | Sam Rivera | Staff |

The seed is deterministic, with no fake data and no SQL file. Each run writes the same rows from the tables in `database/seeders`, and dates them at fixed distances from the moment it runs: eight categories two levels deep, eighteen products, sixty customers who joined over the last year and a few more each month, and 320 orders over the last six months, more of them each week. The last two days' orders are pending, the two days before them processing, the rest of the week's shipped and the older ones delivered, with one in seventeen cancelled. It runs in well under a second.

## Tests

```shell
cargo test -p halogen-shop
```

`DATABASE_URL` names a PostgreSQL server unless a feature chooses another driver, as `--no-default-features --features sqlite` with `DATABASE_URL=sqlite::memory:` does. `refresh_database` gives each test a database of its own, so the database user needs the right to create databases.

- `tests/panel_boots.rs` runs the panel's boot check.
- `tests/smoke.rs` walks each resource through its list, pages and writes as an admin, and checks that the panel refuses the staff what each policy keeps from them.

Shop has no feature tests: what each field, column and action does is tested in The Forge.

## The guide's samples

The guide lives in `docs/` at the repository's root, and every page of it compiles its Rust samples as doctests of this crate, whose library is `app`. `src/docs.rs` holds the harness, and each section of the guide has its module in `src/docs/`, such as `src/docs/forms.rs` for `docs/forms/`, so that writers of different sections never edit the same file. A page joins its section's `pages!` with a line such as `TextInput = "docs/forms/text-input.md",`, and each of its samples is then a crate of its own:

- a sample of the reader's code opens its fence with `rust,standalone_crate` and starts with a hidden `# use app::*;`, so that a path such as `crate::models::Product` resolves; a sample that only declares items ends with a hidden `# fn main() {}`;
- a sample that is a test opens its fence with `rust,no_run,test_harness` and imports from `app::`, as a file under `tests/` does;
- a sample of an API that Halogen doesn't build yet opens its fence with `rust,ignore`, and its page's front matter names the roadmap phases it waits on.

A fence names its file in rustdoc's attribute block, as `rust,standalone_crate {title="src/admin/resources/products.rs"}`. `cargo test -p halogen-shop --doc` compiles every page's samples, a filter such as `--doc forms::` one section's, and `--doc forms::TextInput` one page's. `cargo test -p halogen --test docs` checks that every page is attached and that only samples of unbuilt phases are ignored.

## Layout

- `src/models/`: the models, each with its enums, its policy and its factory.
- `src/policies/`: `AdminPolicy`, who may enter the panel.
- `src/admin/`: the panel (`mod.rs`), its dashboard, and its `resources/`, `actions/` and `widgets/`.
- `database/migrations/` and `database/seeders/`: the schema and the seed.
- `public/`: the brand's logo, in light and dark, and its favicon.
- `src/testing.rs`: the tests' setup.
- `src/docs.rs` and `src/docs/`: the guide's compile harness, one module per section of `docs/`.
