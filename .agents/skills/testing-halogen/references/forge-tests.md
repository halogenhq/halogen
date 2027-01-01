# Feature tests in The Forge

Rust, Go and PHP keep their feature tests beside the magazine, by area.

Each Forge has a test crate or package per area of the magazine. The [coverage map](../../../../examples/forge/coverage-map.md) says where the magazine uses each feature, with its shared cases and browser scenarios. Search the Forge's tests for a method or a test helper to see it used. A change that adds, moves or removes a feature updates the map.

| Rust areas in `rust/examples/demo/tests/` | What they hold |
|---|---|
| `posts`, `comments`, `taxonomy`, `media` | The newsroom: forms, lists, actions, bulk runs, saved views, uploads, exports, imports, discussions, collaboration, the trash |
| `events`, `audience` | Meetups with their agenda, slides and venues; subscribers and issues |
| `staff`, `portal`, `activity` | People and their access, the contributors' panel, the log |
| `assistant` | The assistant's runs, approvals and guards, over a scripted provider |
| `tenancy` | The two titles: membership, isolation, ownership |
| `panel`, `pages` | The shell, security, localisation, plugins, the settings, the dashboards |
| `keys` | A publisher of its own whose models have UUID keys and no `updated_at`, with its cache, workflows and batches in the database |
| `generate.rs`, `conformance.rs` | `make:halogen-resource` on real tables, and the HTTP cases |

Most areas have an `api.rs` and an `mcp.rs` for what the HTTP API and the MCP server reach of them. Each includes `tests/support/mod.rs`, with `forge()`, `anvil()`, `staff(role)`, the `Masthead` of every role, `draft`, `new_post` and the query counter `Queries`.

The Go Forge's areas are packages under `go/examples/demo/tests/`: `posts`, `comments`, `events`, `audience`, `staff`, `tenancy`, `panel`, `plugins`, `keys` and `console`, beside `conformance`. The package `tests` starts The Forge on its seed with `tests.New(t)`, and gives `tests.Forge`, `tests.Staff(t, ctx, role)`, the browsers `tests.As(t, client, role)` and `tests.AsUser`, which act past the second factor, and `tests.Hire`.

## The context

- **Tenants.** Staff reach `/admin/forge`, so a request starts with `app.halogen().tenant(&forge)`. The login, the second factor and the profile stay under `/admin`.
- **The other panel** is `panel::<Write>()`, before the tenant.
- **Who acts.** `acting_as_past_challenge(&user)` signs a user in with a passed second factor, which the admin panel asks of admins and editors. `acting_as` alone has no session of its own.
- **Outside a request,** `app.halogen::<User>().tenant(&forge).scope(async || ..)` gives resource methods and URLs their panel and tenant. The row helpers and the workflow runner enter it themselves.
- **Records.** An owned record gets its publication explicitly, or recycles it through the factory: a factory that makes another title leaves the list empty.
- **Time.** Freeze it for a throttle, a window or a code, and set the panel's and the viewer's zones.
- **The seed** is deterministic and serves the HTTP cases and the browser. A feature test makes its own records and searches for names that chance can't match.

## The database

`DATABASE_URL` names a server on which each test gets a database of its own, or a SQLite file. In Rust, MySQL and MariaDB take `--no-default-features --features mysql`, and SQLite `--no-default-features --features sqlite` and a URL that ends in `?mode=rwc`. The Go Forge's tests run on SQLite in memory unless `DATABASE_URL` names a server. The Forges' READMEs have the commands.

- The posts' full-text search tests skip MySQL and MariaDB, whose index reads committed rows alone (U49). An HTTP case finds a post that it wrote by its place in the list, as with `sort=-id`.
- MySQL and MariaDB commit the test's transaction as a table changes, and what the application then saves in a transaction fails. In Go, `tests.Alter` changes a table and skips the test there. In Rust, the test takes `cfg_attr(feature = "mysql", ignore = "..")`.
- Engines differ in `NULL`'s order, accents and case (D41). Test a list's order on each kind that the query branches on.

## Requests and assertions

Start from typed requests, and name a field by its column:

```rust
app.halogen()
    .tenant(&forge)
    .store::<PostResource>(FormData::new().set(Post::title, "Hello"))
    .acting_as_past_challenge(&admin)
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Success, "Post created");
```

- **Names.** A field in a list, a block or a relationship is a `FieldPath`, an entry that isn't a column an `EntryName`. Filters, computed columns, saved views and toast actions go by the name that declares them.
- **The prelude** brings the traits that the tests call and `FormData`. Every other type comes from `halogen::testing`.
- **An edit** starts from the page's `submitted()`, which carries the record's version, with the fields that the test changes.
- **Check in this order:** the status, the component, the URL, then the props. A missing prop can mean an error page, and a `404` another title's record.
- **`assert_halogen`** reads a full visit, `assert_halogen_partial_reload` a partial one. `load_table()` fetches a `lazy_loaded` list, and `reload_only` any prop.
- **JSON endpoints.** `action_modal` and `footer_action_modal` answer JSON, which `assert_action_modal()` reads. So do the options, the uploads and the form states.
- **An Inertia request by hand** sends `app.halogen::<User>().asset_version().await`, or earns a 409.
- **Precognition.** `precognitive()` and `precognitive_only(columns)` validate without a write. Read them with `assert_successful_precognition()` and `assert_precognition_invalid([Post::title])`.
- **Uploads.** `upload`, `edit_upload`, `action_upload`, `page_upload` and `record_page_upload` send a fake image to faked storage. `assert_upload_token()` gives the token, which belongs to that session's cookies.
- **Refusals.** Test the role that may and the role that may not. `assert_halogen_invalid([..])` reads a `422`, and an Inertia submission takes `submitted_from(page)`.
- **Contract checks.** The kit validates every page, flash and JSON response that a test reads against the contract.

Go's counterparts start at `halogentest.ResourceAt(url)`, whose `Store` and `Update` send a form and whose `SubmittedFrom` carries the asset version of a page and `AtVersion` the record's, and at the readers: `ReadFormPage`, `ReadList`, `ReadRelationManager`, `ReadInfolist` and `ReadPage[P]`. `ReadList` and `ReadRelationManager` share their assertions on records, cells and row actions.

## Tenants and stores

- `assert_tenant_isolation` walks a resource with another title's record: its pages, its writes, its options, its exports and its search. `assert_tenant_owns` creates with a forged owner and foreign relations. A resource with a tenant column has both. Go's are `AssertTenantIsolation` and its kin.
- A shared resource's opt-out is a row of the coverage map.
- `assert_store_conforms` with `StoreFixtures`, and Go's `AssertStoreConforms`, check a record store's contract.

## Queued work and fakes

Run the job as the worker would, rather than the code inside it:

- **An export** queues its plan first. Run it with `app.job(queue.queued_export_plan::<R, _>())`, then read the batch with `assert_export_queued`, its jobs and callback with `queued_export`, and the job that the callback queues with `queued_export_finish`.
- **A queued action** gives its jobs and its callback from `queued_run`, `queued_page_run` or `queued_relation_manager_run`, and the job that the callback queues from `queued_run_finish`, over the panel's notification model, whose derive writes them.
- **An import** runs with `app.run_import_workflow::<R>(user, import)`.
- **Access that changes** between the dispatch and the run is the case worth testing: change the role or the membership between the two steps. A plan that loses its access sends **Export failed** and deletes its frozen keys.
- **The fakes' assertions** are verb-phrase traits, such as `AssertsQueuedActions`, `AssertsQueuedExports`, `AssertsHalogenBroadcasts` and `AssertsDatabaseNotifications`. Add to them by the same pattern.
- **Events and the log** have `assert_write_event`, `assert_security_event`, and `assert_activity_logged` on the test panel.
- **Parties with keys.** `FakeAuthenticator` answers passkeys and `FakeIdentityProvider` signs identity assertions, behind the `testing` feature.
- **A plugin's own tests** show the test kit's `FixtureNotification`, or Go's `FixtureNotifications()`, which keep any user's notifications. They queue no run: a test of the run derives `halogen::DatabaseNotificationStore` over a model of its users, and Go's gives its user an `ID` field.

## The stack of a debug build

A test and a server's worker thread each have 2 MiB of stack, and a panel's request nests the framework's and the panel's middlewares on it. A debug build keeps room in each of them for every future it awaits, so:

- **A middleware, a handler and the generated code** hold a large future by pointer, with `halogen::macro_support::boxed`: the user that a middleware reads, the page that a handler builds, a write, an event.
- **A dispatch** goes through `halogen::macro_support::enqueue`, which gives a job that the `sync` queue runs inline a task of its own.
- **To measure an overflow,** lower `RUST_MIN_STACK`. Raising it hides one.
