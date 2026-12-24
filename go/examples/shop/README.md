# Go Shop

Shop is the store in Halogen's Go guide. Its team, catalog, customers and orders match Rust Shop's seed, so you can try the examples in either language with the same records. This directory is a separate Go module. Its `replace halogenhq.dev/halogen => ../..` points at the local framework and keeps Shop out of the published module.

## Run the store

From this directory, choose an empty database for Shop. The following commands recreate the tables, load the seed and start the application.

```sh
export DATABASE_URL=sqlite:storage/database.sqlite
laravel migrate:fresh --seed
laravel serve
```

You can also set `DATABASE_URL` in `.env`. The drivers registered in `bootstrap/app.go` support SQLite, PostgreSQL, MySQL and MariaDB. On PostgreSQL the migrations install `unaccent` for searches that fold accents.

Sign in at `/admin/login`. Both accounts use the password `password`.

| Team member | Email | Role |
|---|---|---|
| Olivia Martin | `admin@example.com` | Admin |
| Sam Rivera | `staff@example.com` | Staff |

The seed gives the team eight categories, eighteen products, sixty customers and 320 orders. Each order has one to three items. The orders span six months, so the dashboard has sales to compare across weeks and months.

Run `laravel queue:work` beside the server for password reset emails, sign-in codes, customer imports and exports above 50,000 orders. The database queue keeps jobs in the `jobs` table. The default `log` mailer writes the reset links and the codes to the application log.

Use `laravel halogen:doctor` to check the models, indexes, policies and panel settings. Pass `--strict` to fail the command on findings. Run `laravel schedule:work` for hourly cleanup or `laravel halogen:prune` for a single pass. The panel removes abandoned uploads and clears export and import files older than a week.

## Explore the panel

`admin/panel.go` registers the dashboard, resources, account pages, notifications, the Store cluster and the Stock alerts plugin. The logos for the two color schemes and the favicon, in `public`, link to [`examples/shop/public`](../../../examples/shop/public), which every Shop shares.

At `/admin`, the overview compares revenue, orders, customers and average order value over the last 30 days with the 30 before them. The charts show weekly revenue and orders by status. The dashboard and its widgets live in `admin/dashboard.go` and `admin/widgets`. The bell in the top bar holds the team's notifications, kept in the `notifications` table.

### Account

The profile in the user menu lets team members change their name and password and read their sign-in address. Below them, each member can turn on a second factor: an authenticator app, with recovery codes for a lost device, codes sent by email, or passkeys. A member who has one answers its challenge after the password at login. **AI access** lists the access tokens and the AI clients that act as the member, who creates and revokes them there.

### Sales

- **Orders** opens with the most recent orders first. Search by number or customer, choose a status tab, or build a segment from shipping details, dates and items. Group by status or day placed to see how many orders each group holds. Save a view for your own use, or sign in as Olivia to share it with Sam. The list exports the matching orders as CSV in list order. Use **Mark as shipped** on an order to ship it.
- **Order items** appear under their order. The quantity column shows the sum and the average units per line. The resource stays out of the sidebar.
- **Customers** keeps addresses, tags and contact preferences. Import customers by email with a name and country. A matching email updates the customer, and a blank phone keeps the number on file.

### Catalog

- **Products** can be grouped by category. Filter to low stock to find products with fewer than ten units. An admin can change stock, select a status and toggle a product's place on the home page directly in the list. The form validates those writes. Only admins see the shop's cost.
- **Categories** lists each category's parent and product count in the order of the store's menu, and an admin drags the list into that order. Moving a category keeps its parent. The menu opens with a top-level category, so an order that puts a subcategory first is refused, and after a reorder a toast names the category the menu opens with. The two hooks live in `admin/category_menu.go`. Use the tree select in the form to change the parent.
- **Tags** lets the team browse the labels that organize the catalog.

Both roles can read the catalog, manage customers and handle orders. The policies in `policies` reserve catalog writes, shared order views and the deletion of customers and orders for admins, and give admins alone the restore and permanent delete of a customer, which the guide's trash example uses.

### Stock alerts

The plugin in `admin/plugins` shows the admins, at the end of the sidebar, how many active products run low on stock, and downloads their list as CSV, fewest units first, at `/admin/stock-alerts/low-stock`. The rest of the team sees no notice and gets a `403` from the download. A product runs low below its own reorder point, or else below 10 units unless `STOCK_ALERTS_THRESHOLD` sets another number, and the application refuses to start with `0`. An admin sets the point in the product's form and reads it in the list and on the View page. The plugin keeps it in its own `stock_alert_reorder_points` table, so `products` has no column for it. The notice and the point's input are custom elements, embedded from `admin/plugins/stock_alerts/dist`.

### Store

Open **Store** to reach **Settings** at `/admin/store/settings`. The schema page in `admin/settings.go` shows the store name, the support email and the threshold for free shipping. Both team members can read the settings. Only Olivia can save them.

## Test Shop and the guide

```sh
export DATABASE_URL='sqlite::memory:'
go vet ./...
go test ./...
```

For a server database, set `DATABASE_URL` to a dedicated test database. Laravel Go runs the tests in isolated databases on Shop's seed and processes queued work synchronously. The factories in `database/factories` supply extra records. A user factory creates an admin unless the test selects the staff state.

The guide's Go source sits between `//#region <id>` and `//#endregion <id>` markers. The examples that Shop uses directly are in the application, and the variations in `docs/<section>/<page>`. They compile as part of this module, and their tests run the declarations and the requests that the guide describes.

- `tests/scenes` builds the previewed examples and compares each with its part of the scene under `conformance/previews`, which both Shops use.
- `tests/samples` runs the examples' tests that no page shows, one file for each page, in one package.
- The smoke runner in `tests` sends the requests in `conformance/http/smoke` as the seeded member with the case's role and checks the responses against the shared cases.
- `tests/samplecases` does the same with `conformance/http/samples`, the cases of the guide's examples that need a database, such as the reorder point's.
- The list tests in `admin` check permissions, saved views, group counts, totals, cell validation, category positions and both of the menu's reorder hooks.
- The settings test follows the Store cluster to its page and checks both roles.
- The second factors' test turns on email codes from the profile and logs in with one.
- The plugin's tests in `admin/plugins` check it against the plugin contract, its notice's props against `resources/js/halogen/stock-alerts-notice.schema.json`, the download for both roles and the threshold that stops the start.

## Limits of this example

The Go catalog leaves out tag creation inside the product select, the product list's category column and product counts on tags. Products and customers keep a deletion time for the guide's trash examples, but their lists offer no trash or restore action. Foreign keys prevent the deletion of records that orders or order items still reference. Customers also lack a region.

The order form leaves item editing to the relation manager. Shipping waits for the server to update the row. The profile leaves out email changes with verification.
