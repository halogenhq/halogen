# Go Shop

Go Shop is the Go edition of Shop, the small store that Halogen's guide is built on, written with Laravel for Go and Halogen's Go module. It has the same team, catalog, customers and orders as Rust Shop, seeded in the same order, and an admin panel at `/admin` with six resources: orders, customers, products, categories, order items and tags.

It is a nested module that uses the module in this repository (`replace halogenhq.dev/halogen => ../..`), so it never ships in the module's zip.

## What it holds

| Path | Contents |
|---|---|
| `bootstrap/app.go` | The application: SQLite or PostgreSQL, the migrations, the seed, Halogen's console commands for its users, and the packages, the React renderer and the admin panel |
| `admin` | The admin panel, whose date and time pickers leave out the seconds, its navigation, its resources, their actions, the orders' export, the customers' import and the order's relation manager. The sidebar holds two groups, Sales with a shopping cart (orders, then customers) and Catalog with a storefront (products, categories, then tags), each resource with its own icon; order items have their pages but no item in the navigation. Orders have a list of the number, the customer with the shipping country under it, the status as a badge with its icon, the count of items, the total and the day placed, newest first, searched by number or customer as its placeholder says, filtered by the day placed, with a tab for each status, the pending and processing tabs counting their orders. The list's header exports the orders it matches, in its order, as a CSV file of the columns the team sees. A row ships its order with **Mark as shipped**, which the order policy allows on a pending or processing order alone, and views, edits or deletes it from its menu; the toolbar ships or deletes the selected orders. The order's form holds the number, the customer, the total, the shipping country with a button that fills in the customer's country, the moment placed, never in the future, the courier's slot from 8 am to 8 pm on the half hour and the notes, beside the status as buttons and the moment shipped. Its View page reads the same order beside its status and the time since it shipped, with its items below, which the items' relation manager lists by product, quantity and unit price, and which the team adds, changes or removes on the edit page. Customers have a list that searches them by name, with each one's email under it, sorts them by name, country, count of orders and the day they joined, and filters them by whether they have ordered, and a form that writes the name, email, phone and country, the discount on a slider from 0 to 30 percent, the newsletters as a checkbox list, and up to five tags of one word each, suggesting wholesale, vip and press. The list's header imports a CSV sheet of customers, as Rust Shop's does: the name, the email, which also reads a column headed "E-mail" or "Email address", and the country are required, a row updates the customer of its email and adds the others, a blank phone keeps the one on file, and the failed rows' file leaves the phone numbers out. Products have a list of up to three of each one's photos as a square stack, then the name with the SKU under it, the price, the stock and the status, searched by name, sorted, and filtered by status, by category and to the low stock, below 10 units. Their form is a wide column beside a narrow one: the name, the slug derived from it, the description in a rich editor with headings, lists and links, and the specifications as rows of keys and values; the price with its money mask, the SKU and the stock; up to eight photos in the order the team drags them into, and the manual, one PDF on the public disk that keeps its original name for its download link; the sale's price and the days it runs, picked to the quarter hour; and the JSON-LD for search engines in a code editor; and beside them the status as buttons, the home page's featured flag, the category from the category tree and the tags. Order items have a list of the order, the product, the quantity and the unit price, and a form that picks the order and the product. Categories are a tree: a simple resource, created and edited in the list's modal, with a name, a slug derived from it and a parent from the tree, which leaves out the category and the ones under it, and a list of each category's parent, "Top level" for none, and its count of products. Tags are a simple resource with a name and a slug derived from it |
| `models` | The team (`User` with its `Role`, and the language and time zone each member may set), `Customer` with its `Newsletter`s, its tags, its count of orders and what it has spent over them in all and on average, `Category`, which belongs to its parent, has its products and their count, and keeps a color and a banner for the store's pages, `Product`, which belongs to a category, links its tags, has its photos, its description, a sale's price and the days the sale runs, a manual with its original name, and the order lines that hold it, whether any does, and which its URLs name by slug, `Tag`, `Order`, which belongs to a customer, has its items, their count and the units they hold, its `OrderStatus`, open while pending or processing, and its `ShippingMethod`, and which its URLs name by number, and `OrderItem` |
| `policies` | The whole team enters the panel, reads the catalog, looks after and imports the customers, and takes, ships and exports the orders; an admin alone creates, changes and deletes the catalog's products, categories and tags, and deletes a customer or an order |
| `database` | The migrations, named as Rust Shop's migrations of the same tables and columns, and the queue's jobs and batches tables, which the import runs on, under the name that Laravel for Go gives their migration; the seed: Olivia Martin (`admin@example.com`, an admin) and Sam Rivera (`staff@example.com`, staff), both with the password `password`, eight categories, eighteen products with their descriptions and no photos, sixty customers who joined over the last thirteen months, and 320 orders over the last six, each with one to three items and a status that follows its age; and the factories of the tests: a member of the team, an admin unless the `Staff` state makes them staff, a customer, and a pending order for a customer of its own, numbered from 20000 up, above the seed's numbers |
| `docs` | The docs' samples that aren't Shop's own code, one package per sample under the page's path, and their tests |
| `tests` | The test client on the seed, the smoke runner over `conformance/http/smoke/`, and the scene test, which holds what each previewed Go sample builds to that part of the Rust scene of the same ID |

## The docs' samples

The Go edition's samples are code of this module, which `go build`, `go vet` and `go test` check, rather than code in the Markdown. Each sits between `//#region <id>` and `//#endregion <id>` markers, where `<id>` is the scene name of the Rust sample it translates: the Rust page's path in its edition and the sample's place among that page's fenced code blocks, from 1. A Go page includes the region with Fumadocs' `include`.

A sample that is Shop's own code is a region of the file that holds it, such as `bootstrap/app.go`'s `getting-started/installation/2`, the options that list Halogen's commands. A sample that shows a variant Shop doesn't run, such as a form of one field, a panel on another time zone or an action that Shop's orders don't list, is a package of its own under `docs/<section>/<page>/`, in the directory that the reader's application would hold it in, such as `docs/forms/slider/admin/customers.go`, or under a word for the variant when a page shows several of one file, such as `docs/resources/view-page/header/orders.go`. A sample over an input struct, which an action's modal writes, declares the struct beside its fields.

A sample's test runs against Shop's own panel, so Shop's resources hold every field, column, filter and transfer that a test writes or reads, where Rust Shop shows it on a View page or not at all: the customer's discount, newsletters and tags and the filter of those who have ordered, the product's specifications, structured data and sale, its low stock filter, its photos in the list and its manual in the form, the orders' filter by the day placed, and the orders' export, which the export tests read.

The Rust edition's previewed samples have a scene in `rust/examples/shop/previews`, which stands for the Go sample of the same ID. `tests/scenes` builds each previewed Go sample with Go's builders, on a resource of its model under Shop's policies: the form of a sample of the forms and the layouts, the table of a sample of the tables, the row's actions of an orders resource for a sample of the actions, and the fields of a record action's modal for a sample over an input struct. A sample of a whole page, such as the View page's, is registered alone in Shop's panel on the seed, and the test reads the resource and the header actions of the page that it serves for the scene's record. The test compares what it builds with that part of the scene, and fails on a region whose Rust sample has a scene that it doesn't build.

## Running it

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

`DATABASE_URL` names the database, in the environment or in `.env`: a SQLite file as above, or a PostgreSQL URL such as `postgres://postgres@127.0.0.1/shop`. Sign in at `/admin/login` as either member of the team.

The customers' import, and an export past its cap of 50,000 orders, run on Laravel for Go's queue, which keeps its jobs in the database by default. Run a worker beside the server to process them:

```sh
laravel queue:work
```

## Testing it

```sh
go vet ./...
go test ./...
```

The tests run on SQLite in memory, or on PostgreSQL when `DATABASE_URL` names a database, each in a database of its own on Shop's seed. Laravel for Go runs a test's queued jobs and batches on its synchronous queue, so an import finishes within the request that starts it. The smoke runner sends every case of `conformance/http/smoke/` as the seeded member who first took the case's persona, and compares each response with the case's: each resource's list, its create and edit pages and the writes that its policy allows or refuses, such as the staff's refused product and the admin's deleted order. Go Shop passes every smoke case, and the runner fails on any case it doesn't pass.

## What it leaves out

Go Shop holds what Halogen's Go edition can draw, and leaves the rest of Rust Shop to the phases that bring it to Go:

- The product's View page, whose infolist shows its photos, cost, colors and keywords; the option form that creates a tag from its select; and the list's category column.
- The tags' counts of products.
- The customers' soft deletes and restore, the View page's infolist with their orders and addresses, and the customer's region, addresses and contact channels. Without soft deletes, deleting a customer who has placed orders fails on the orders' foreign key.
- The shipping action's optimistic patch of the row.
- The order's items as a repeater in its form, which needs a repeater over a relation's records.
- A settings page.
- Rust Shop's dashboard, its database notifications, which would tell the team when an import or a queued export ends, and its account pages.
