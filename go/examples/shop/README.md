# Go Shop

Go Shop is the Go edition of Shop, the small store that Halogen's guide is built on, written with Laravel for Go and Halogen's Go module. It has the same team, catalog, customers and orders as Rust Shop, seeded in the same order, and an admin panel at `/admin` with four resources: customers, products, categories and tags.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, Halogen's console commands for its users, and the packages, the React renderer and the admin panel |
| `admin` | The admin panel and its resources. Customers have a list that searches them by name, with each one's email under it, and sorts them by name, country and the day they joined, and a form that writes the name, email, phone and country, the discount on a slider from 0 to 30 percent and the newsletters as a checkbox list. Products have a list that searches them by name, sorts them and filters them by status and by category, and a form in a wide column beside a narrow one: the name and the slug derived from it, the specifications as rows of keys and values, the price with its money mask, the SKU and the stock, and the JSON-LD for search engines in a code editor, and beside them the status as buttons, the home page's featured flag, the category from the category tree and the tags. Categories are a tree: a simple resource, created and edited in the list's modal, with a name, a slug derived from it and a parent from the tree, which leaves out the category and the ones under it, and a list of each category's parent, "Top level" for none, and its products' count. Tags are a simple resource with a name and a slug derived from it |
| `models` | The team (`User` with its `Role`, and the language and time zone each member may set), `Customer` with its `Newsletter`s, `Category`, which belongs to its parent and has its products, `Product`, which belongs to a category, links its tags and which its URLs name by slug, `Tag`, `Order`, which belongs to a customer, has its items, its `OrderStatus` and its `ShippingMethod`, and which its URLs name by number, and `OrderItem` |
| `policies` | The whole team enters the panel, reads the catalog and looks after the customers; an admin alone creates, changes and deletes the catalog's products, categories and tags, and deletes a customer |
| `database` | The migrations, named as Rust Shop's migrations of the same tables and columns, and the seed: Olivia Martin (`admin@example.com`, an admin) and Sam Rivera (`staff@example.com`, staff), both with the password `password`, eight categories, eighteen products, sixty customers who joined over the last thirteen months, and 320 orders over the last six, each with one to three items and a status that follows its age |
| `docs` | The docs' samples that aren't Shop's own code, one package per sample under the page's path, and their tests |
| `tests` | The test client on the seed, the smoke runner over `conformance/http/smoke/`, and the scene test, which holds each previewed Go sample's form to the Rust scene of the same ID |

## The docs' samples

The Go edition's samples are code of this module, which `go build`, `go vet` and `go test` check, rather than code in the Markdown. Each sits between `//#region <id>` and `//#endregion <id>` markers, where `<id>` is the scene name of the Rust sample it translates: the Rust page's path in its edition and the sample's place among that page's fenced code blocks, from 1. A Go page includes the region with Fumadocs' `include`.

A sample that is Shop's own code is a region of the file that holds it, such as `bootstrap/app.go`'s `getting-started/installation/2`, the options that list Halogen's commands. A sample that shows a variant Shop doesn't run, such as a form of one field or a panel on another time zone, is a package of its own under `docs/<section>/<page>/`, in the directory that the reader's application would hold it in, such as `docs/forms/slider/admin/customers.go`. A sample over an input struct, which an action's modal writes, declares the struct beside its fields. A sample's test runs against Shop's own panel, so Shop's forms hold every field that a test writes: the customer's discount and newsletters, and the product's specifications and structured data, which Rust Shop shows on the View page alone.

The Rust edition's previewed samples have a scene in `rust/examples/shop/previews`, which stands for the Go sample of the same ID. `tests/scenes` builds each previewed Go sample's form with Go's builders, on the resource of its model, and compares it with that scene's form, and fails on a region whose Rust sample has a scene that it doesn't build. A form of an order builds on a resource that the scene test declares, which any member of the team opens, since Go Shop has no orders resource.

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

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database, each in a database of its own on Shop's seed. The smoke runner sends every case of `conformance/http/smoke/` as the seeded member who first took the case's persona, and compares each response with the case's: the products' case creates a product as an admin and reads its defaults back, and the staff's create is refused. `tests/smoke/known-missing.json` lists the cases of the resources that Go Shop doesn't hold as Rust Shop does, the customers, orders and order items, each with the phase that brings them; the runner skips those and fails on any other case it doesn't pass.

## What it leaves out

Go Shop holds what Halogen's Go edition can draw, and leaves the rest of Rust Shop to the phases that bring it to Go:

- The product's description editor, its images, the option form that creates a tag from its select, its View page's infolist and its list's category column.
- The tags' product counts.
- The customers' import, soft deletes and restore, the View page's infolist with their orders and addresses, and the list's orders count, with the customer's region, tags, addresses and contact channels.
- The navigation's icons and groups.
- The orders' and order items' resources, whose tables and seed Go Shop holds, Rust Shop's dashboard and its account pages, which come with the phases that bring them.
