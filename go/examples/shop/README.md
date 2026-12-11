# Go Shop

Go Shop is the Go edition of Shop, the small store that Halogen's guide is built on, written with Laravel for Go and Halogen's Go module. It has the same team, catalog, customers and orders as Rust Shop, seeded in the same order, and an admin panel at `/admin` with the catalog's three resources: products, categories and tags.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, Halogen's console commands for its users, and the packages, the React renderer and the admin panel |
| `admin` | The admin panel and the catalog's resources. Products have a list that searches them by name, sorts them and filters them by status and by category, with each one's SKU, price, stock and status, and a form that writes the name, the slug derived from it, the price with its money mask, the SKU, the stock, the home page's featured flag and the category, chosen from the categories as the user types. Categories and tags are simple resources, created and edited in the list's modal, each with a name and a slug derived from it |
| `models` | The team (`User` with its `Role`, and the language and time zone each member may set), `Category`, `Product`, which belongs to a category and which its URLs name by slug, `Tag`, `Customer`, `Order`, which belongs to a customer, has its items and its `OrderStatus` and `ShippingMethod`, and which its URLs name by number, and `OrderItem` |
| `policies` | The whole team enters the panel and reads the catalog; an admin alone creates, changes and deletes its products, categories and tags, and the staff's writes are refused with "Only an admin changes the catalog." |
| `database` | The migrations, named as Rust Shop's migrations of the same tables, and the seed: Olivia Martin (`admin@example.com`, an admin) and Sam Rivera (`staff@example.com`, staff), both with the password `password`, eight categories, eighteen products, sixty customers who joined over the last thirteen months, and 320 orders over the last six, each with one to three items and a status that follows its age |
| `docs` | The docs' samples that aren't Shop's own code, one package per sample under the page's path |
| `tests` | The test client on the seed, and the smoke runner over `conformance/http/smoke/` |

## The docs' samples

The Go edition's samples are code of this module, which `go build`, `go vet` and `go test` check, rather than code in the Markdown. Each sits between `//#region <id>` and `//#endregion <id>` markers, where `<id>` is the scene name of the Rust sample it translates: the Rust page's path in its edition and the sample's place among that page's fenced code blocks, from 1. A Go page includes the region with Fumadocs' `include`.

A sample that is Shop's own code is a region of the file that holds it, such as `bootstrap/app.go`'s `getting-started/installation/2`, the options that list Halogen's commands. A sample that shows a variant Shop doesn't run, such as an admin-only access ability or a panel on another time zone, is a package of its own under `docs/<section>/<page>/`, in the directory that the reader's application would hold it in, such as `docs/getting-started/installation/policies/admin.go`.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, in the environment or in `.env`: a SQLite file as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/shop`. Sign in at `/admin/login` as either member of the team.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database, each in a database of its own on Shop's seed. The smoke runner sends every case of `conformance/http/smoke/` as the seeded member who first took the case's persona, and compares each response with the case's: the products' case creates a product as an admin and reads its defaults back, and the staff's create is refused. `tests/smoke/known-missing.json` lists the cases whose resources Go Shop doesn't have, the customers, orders and order items, each with the phase that brings them; the runner skips those and fails on any other case it doesn't pass.

## What it leaves out

Go Shop holds what Halogen's Go edition can draw, and leaves the rest of Rust Shop to the phases that bring it to Go. The product's status buttons, description editor, images and tags select, its form's sections, the infolist of its View page, the category column and the navigation's icons and groups wait for Go's builders, as do the category's parent select and color, and the categories' and tags' product counts. The customers, orders and order items have their tables and seed, and their resources, Rust Shop's dashboard and its account pages come with the phases that bring them.
