# Go Shop

Go Shop is the Go edition of Shop, the small store that Halogen's guide is built on, written with Laravel for Go and Halogen's Go module. It has the same team, categories and products as Rust Shop, seeded in the same order, and an admin panel at `/admin` with the products resource: a list that searches and sorts the products, and a form that names them.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, and the packages, the React renderer and the admin panel |
| `admin` | The admin panel and its products resource |
| `models` | The team (`User` with its `Role`), `Category` and `Product`, which its URLs name by slug |
| `policies` | The whole team enters the panel and lists the products; an admin alone creates, changes and deletes them |
| `database` | The migrations and the seed: Olivia Martin (`admin@example.com`, an admin) and Sam Rivera (`staff@example.com`, staff), both with the password `password`, eight categories and eighteen products |
| `tests` | The test client on the seed, and the smoke runner over `conformance/http/smoke/` |

## The docs' samples

The Go edition's samples are code of this module, which `go build`, `go vet` and `go test` check, rather than code in the Markdown. Each sits between `//#region <id>` and `//#endregion <id>` markers, where `<id>` is the scene name of the Rust sample it translates: the Rust page's path in its edition and the sample's place among that page's fenced code blocks, from 1. A Go page includes the region with Fumadocs' `include`.

`admin/products.go` holds `getting-started/quickstart/6`, the products resource of the quickstart's sixth block. Its page joins the Go edition once Go's builders cover everything that block declares.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, in the environment or in `.env`: a SQLite file as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/shop`. Go Shop has no login pages, so the panel is reached through the tests, which sign in as a member of the team.

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database, each in a database of its own on Shop's seed. The smoke runner sends every case of `conformance/http/smoke/` as the seeded member who first took the case's persona, and compares each response with the case's. `tests/smoke/known-missing.json` lists the cases whose resources Go Shop doesn't have, each with the phase that brings them; the runner skips those and fails on any other case it doesn't pass.

## What it leaves out

Go Shop holds what Halogen's Go edition can draw. The product's category select, price and stock inputs, description editor and images, the category column, the filters and the login pages come with the phases that bring them to Go, as does the rest of Rust Shop's store (orders, customers, tags), so the create page renders but doesn't save a product. `roadmap/spike/s6-go-edition.md` lists each with its phase.
