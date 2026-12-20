# P41: Operability and developer kit

- **Status:** in progress
- **Effort:** 9.5 d (+6 d for the v1 audit additions)
- **Source:** `roadmap/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M5
- **Depends on:** P36, P18
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** catch the panel that works at 10k rows and times out at 5M, let operators explain latency and 403s, and give every resource test coverage from day one.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T41.1 | **`halogen:doctor`.** Checks the database, policies and unsafe defaults against each resource. See the notes below. | `rust/halogen/src/console/doctor.rs` (new), `rust/halogen-macros/src/resource/**` (generated `doctor` fn) | done |
| T41.2 | **Tracing child spans.** Spans `halogen.authorize`, `halogen.validate`, `halogen.write` and `halogen.query`, with the attributes `halogen.resource` and `halogen.action`. Record values are never attached. The span attribute gives per-resource observability, so routes stay generic rather than static per resource. | `rust/halogen-macros/src/resource/**`, `rust/halogen/src/http/handlers/**` | done |
| T41.3 | **Compressed embedded assets.** Measured first: a `CompressionLayer` in the panel's middleware stack doesn't reach the embedded bundle, which the framework serves from the router's fallback, outside every route group. So the panel serves its bundle from its own asset route, behind a `CompressionLayer` that negotiates Brotli and gzip and sends `Vary: Accept-Encoding`, with `?id=` versioning kept; the build writes a `.br` copy of each script and stylesheet, which both backends serve. See the notes below. | `rust/halogen/src/http/routes/**`, `rust/halogen/src/http/handlers/assets.rs` (new), `rust/halogen/src/http/middleware/mod.rs` | done |
| T41.4 | **Schema snapshot per role.** `assert_schema_snapshot::<PostResource>(&user)` writes `tests/snapshots/<slug>.<role>.json`. It rewrites the file and fails on a mismatch. The redaction rules are documented: CSRF, timestamps, host URLs and secrets. | `rust/halogen/src/testing/snapshot.rs` (new) | done |
| T41.5 | **Smoke tests and `make:halogen-resource --all`.** See the notes below. | `rust/halogen/src/console/{make_resource,make_importer,model}.rs`, `rust/halogen/src/testing/smoke.rs` (new), `rust/halogen/src/console/stub/**` | done |
| T41.6 | **Asset delivery (PF-02–PF-04).** The panel's asset route (T41.3) serves the files in `assets/`, which Vite names by their content hash, `immutable` at any URL, and the entry, the stylesheet and the runtime modules `immutable` at the `?id=` that `vendor_asset` gives them, with `no-cache` otherwise (upstream ask U27); the icon chunks are hashed (P47 T47.4); the panel's middleware stack compresses its pages and visits with the default size threshold, excluding the streamed CSV. Demo: every page; each script and stylesheet arrives compressed and `immutable` (`conformance/browser/asset-delivery.spec.ts`). | `rust/halogen/src/http/routes/**`, `rust/halogen/src/http/handlers/assets.rs`, `rust/halogen/src/http/middleware/**`, `packages/react/vite.config.ts` | done |
| T41.7 | **Generators and the installer (DX-29–DX-32, DX-34–DX-38).** The installed panel policy allows `local` and `testing`; `make:halogen-action` (`--resource`, `--bulk`, `--page`, `--input`, with a test); `make:halogen-plugin [--crate]`; `halogen:stubs`; `--generate` maps numbers, lists and times; models found through the module tree or `--path`; edits inserted in sorted position and rustfmt-clean, checked by a generator test; one flag set (`-G`, `-F`, `--model`) for every `make:halogen-*`; `make:halogen-user` with laravel-rust's email rule and the panel's password minimum. Demo: none (generator tests). | `rust/halogen/src/console/**` | done |
| T41.8 | **Schema-driven `--generate` (DX-34).** `--generate` and `--all` read each model's table with `schema().columns(..)` and `indexes(..)` (`LR/docs/schema.md`, "Inspecting the schema"): `max_length(n)` from a `varchar(n)` or `char(n)` (PostgreSQL's `character varying(n)` and `character(n)`; SQLite's `varchar` has none), `unique()` on a text or number input from a unique index on its column alone, and a `Textarea` for `text`, `mediumtext` and `longtext`, which the list leaves out. As built: the command runs in the host's binary, whose driver completes the `database` feature that `halogen` enables, so `console/model.rs` reads the table through `laravel::db::connection` or `default_connection` as the rest of the crate queries, with no host-side code; the table and connection come from the model's `#[model(table, connection)]` or the table that `#[model]` names after the struct, since a model with no resource yet has no macro-generated inspection to call. A table that is missing or unreadable is a warning, and the fields go without what it would give. Demo: none (generator tests against the demo's migrated `venues`, `meetups` and `users`, `rust/examples/demo/tests/generate.rs`). | `rust/halogen/src/console/stub/**`, `rust/halogen/src/console/model.rs`, `rust/halogen/src/console/make_resource.rs` | done |
| T41.9 | **Fields for list and JSON columns in the scaffolder.** `--generate` and `--all` give a `Json<Vec<E>>` of a `HasOptions` enum a `CheckboxList` of the enum's options (a multiple `Select` past six), a `Value` column named for prose (`body`, `content`, `description`, `intro`, `summary`, `bio`) a `RichEditor`, and a `Json<BTreeMap<String, String>>` a `KeyValue`, none of them in the list; the command names each column it leaves out with what to do (a `Repeater` for a list of structs, `HasOptions` for a list of enums without it, a field by hand for other JSON). As built: `RichEditor` binds `Value` and `Option<Value>` (`RichContent`), not `Json<Value>`, so the prose `Value` columns are the ones it takes. Demo: `Venue::amenities`, `Meetup::audiences`, `Meetup::description`, `Venue::details` and `Meetup::slide_names`, with `Venue::location` and `Meetup::speakers` named (generator tests on the demo's models, `rust/examples/demo/tests/generate.rs`). | `rust/halogen/src/console/stub/**`, `rust/halogen/src/console/model.rs`, `rust/halogen/src/console/make_resource.rs` | done |
| T41.10 | **Maintenance mode (U26, the v1 audit's OPS-04).** laravel-rust has no maintenance mode (#629 was closed), so the panel has its own (D38): `halogen:down` (`--secret`, `--retry`, `--refresh`) writes a marker to the cache store, and `halogen:up` removes it; while it is set, a panel request answers 503 with `Retry-After` and the panel's maintenance page, an Inertia request gets the same page as an Inertia response, and a request with the bypass secret gets a signed cookie that lets it through, as Laravel's `down --secret` does. The readiness route reports it. Demo: The Forge's deploy, with a feature test of the 503, the page, the bypass and the readiness answer. | `rust/halogen/src/console/{mod,down,up}.rs` (`down` and `up` new), `rust/halogen/src/http/middleware/maintenance.rs` (new), `rust/halogen/src/panel/**`, `rust/halogen/src/http/routes/**`, `packages/react/src/pages/Errors/**`, `docs/rust/deployment/**` | done |
| T41.11 | **The table behind a generated relation manager.** `make:halogen-relation-manager --generate` writes the related model's fields without reading its table (`Body::new(.., None)` in `stub.rs`), so they get none of T41.8's lengths, unique checks and textareas, and `make:halogen-resource --all` writes its managers the same way. The command reads the related model's table as `read_tables` does for a resource, with the same warning when it's missing. Demo: none (generator tests against the demo's migrated `agenda_items` through `Meetup::agenda_items`, `rust/examples/demo/tests/generate.rs`). | `rust/halogen/src/console/make_relation_manager.rs`, `rust/halogen/src/console/make_resource.rs`, `rust/halogen/src/console/stub/**` | done: `make:halogen-relation-manager --generate` reads the related model's table through `read_tables`, with its warning, and `make:halogen-resource --generate` (and `--all`) reads the tables of its managers' related models once beside the resources' own; `rust/examples/demo/tests/generate.rs` checks the agenda manager's `TextInput::new(AgendaItem::title).required().max_length(255)` |
| T41.12 | **Go's spans for exports, imports, reorders and the global search.** Rust runs each in the spans of T41.2 (`engine/export.rs`, the reordering and global search macros), and Go's `trace` is called for lists, records, saves, cell writes and actions alone: an export, a reorder and a global search open no span, and an imported row opens `halogen.validate` without a write. `docs/go/deployment/observability.md` names each when it has one. Demo: the posts' export and the subscribers' import. | `go/{trace,exports,queued,queued_import,reorderings,globalsearch}.go`, `go/examples/demo/tests/posts/trace_test.go`, `docs/go/deployment/observability.md` | done: the write path opens `halogen.write` where it stores the record, so the API's, an AI client's, an undo's and a relation manager's saves have it as a page's do, and `listRecords` opens `halogen.query` for whoever lists. An export, an import, a reorder and the global search take Rust's action names. |
| T41.13 | **Go's `--generate` infers what Rust's does.** `go/console/generate.go` skips an enum, a list, a map and a rich document with "no field of Halogen's edits its type", while Go has `Select`, `CheckboxList`, `KeyValue` and `RichEditor`, and it writes no filters; the relation manager's stub gives its title `MaxLength(255)` without reading the related table, and the command has no `--generate` (T41.9 and T41.11 in Rust). P70 records only the password column as a difference. Demo: none (generator tests). | `go/console/{generate,make_relation_manager}.go`, `go/console/stubs/relation_manager.go.stub`, `go/examples/demo/tests/console/generate_test.go`, `docs/go/reference/commands.md` | todo |

**T41.1 notes**
- **Database checks** use `schema().columns/indexes/foreign_keys` (`LR/docs/schema.md:504`, "Inspecting the schema") and report:
  - missing columns;
  - nullability mismatches;
  - `.unique()` with no unique index;
  - unindexed foreign keys, sort columns and search columns.
- **Policy inventory:** a matrix of ability to policy function, for each resource.
- **Unsafe-default lints:**
  - `any_user` or an allow-all `view_panel` outside `local`;
  - `without_projection`;
  - history encryption turned off.
- **Advisory by default,** with a non-zero exit only under `--strict`.
- **Scope of comparison:** presence, nullability and indexes only, because type names differ per engine.
- **Driver-free:** the database code lives in host-generated code.
- **As built:**
  - `Resource::doctor` returns an `Inspection` (the table's columns, indexes, foreign keys and row count, the model's columns and relation keys, the pagination mode, the projection and the policy matrix), which the resource macro generates and the driver-free `console/doctor.rs` compares; a relation manager has none.
  - The notifications table is checked through `DatabaseNotificationStore::has_table`, which `#[halogen::database_notification]` generates.
  - A `.unique()` field needs a unique index on its column alone, since a composite one, such as `(tenant_id, slug)`, allows a value once per tenant; one with a `unique_where` is left to its partial or composite index, and a searched column is flagged only on a table of 100,000 rows or more, since a contains search reads every row whatever its B-tree index.
  - `local` and `testing` count as development for the `any_user` and `sync` queue lints. An allow-all `view_panel` other than `any_user` can't be told from the code without a user to ask, so only `any_user` is flagged.
  - The readiness route is `Panel::readiness_route()`, `GET {panel}/ready`: `204` or `503`, without the problems, throttled to 6 requests a minute, since each request counts every resource's rows.
  - Not built: aggregate, filter, manager and cascade keys of other tables. The doctor checks each resource's own table, whose relation keys cover a manager's and a filter's lookups on the owner side; the related table's keys are checked when its own resource is.

**T41.3 notes**
- **Measured on laravel-rust 0.2.0.** `routing().assets()` serves a package's embedded files from the router's fallback (`REG/laravel-rust-http-0.2.0/src/routing/table.rs:771-775`), which no route group's middleware reaches, and with no `Content-Encoding` negotiation. A host's global `layer(CompressionLayer::new())` (`LR/docs/middleware.md`, "Tower layers") would cover it, but the panel can't rely on the host's stack.
- **A Halogen asset route.** `GET /vendor/halogen-{id}/{*path}` for the panel's renderer (P63), registered with `routing().routes()`, takes precedence over the fallback and serves the same embedded files, behind tower-http's `CompressionLayer`, which compresses on the fly (Brotli at its default quality, or gzip). The panel still registers its files with `routing().assets()`, so that `vendor_asset` gives each its `?id=`.
- **Precompressed files.** The renderer's build writes the `.br` copies (`vite-plugin-compression2`), and the asset route serves them.

**T41.5 notes**
- **`assert_resource_smoke::<PostResource>(&admin, PostFactory::new())`:**
  - visits index, create and edit;
  - stores and updates;
  - sorts by every sortable column and applies every filter;
  - deletes;
  - repeats each ability with a denied user and expects 403.
- **`make:halogen-resource --all`** scaffolds every `#[model]` that has no resource yet.
- **Inference with syn:**
  - enums become `Select` and badges;
  - `#[belongs_to]` becomes a relationship select;
  - `has_many` becomes a relation-manager stub;
  - `PasswordHash` becomes `password().revealable()`.
- **A form built outside `fn form`:** `make:halogen-importer` (P17 T17.4) finds the import columns in `fn form`'s source, as `Component::new(Model::col)` and `Select::relationship(Model::col, Related::title)`, since nothing lists a resource's form columns at generator time without compiling the host. A form that helper functions assemble gets no import columns: follow the helpers that `fn form` calls with the same syn inference.
- **Generated tests:** each scaffolded resource gets a smoke test and a snapshot test.
- **Slugs:** a generator can't see a page's slug without compiling the host, so a resource that `--all` writes for a model whose slug a page already takes, such as `SettingResource` beside the demo's `SettingsPage`, is caught by the panel's boot check, which names both.

**T41.10 notes**
- **Laravel's shape** (`Illuminate/Foundation/Http/Middleware/PreventRequestsDuringMaintenance.php`, `Console/DownCommand.php`): `halogen:down --secret --retry --refresh` writes the marker `halogen.maintenance` to the default cache store, as Laravel's `cache` maintenance driver does (`CacheBasedMaintenanceMode.php:47`), for a year, since laravel-rust's cache has no `forever`, with the secret's SHA-256 alone; `halogen:up` forgets it. The command refuses the `memory` and `discard` stores, which no web server reads. The bypass is Laravel's: `GET {panel}/{secret}` sets the `halogen_maintenance` cookie for 12 hours, encrypted by the panel's `EncryptCookies`, holding its expiry and the secret's hash, so a `halogen:down` with another secret stops it, then redirects to the panel's root.
- **Where it runs:** laravel-rust's Inertia middleware runs `share` before the middleware inside it (`laravel-rust-http-0.3.0/src/inertia/mod.rs:705`), and `share` and the locale's resolvers load the user, so a guard inside Inertia let a migration of the users' table fail a logged-in request before its `503`. The check is two middleware: `PreventRequestsDuringMaintenance` reads the marker ahead of the session lock and the session, answers the bypass link, and marks any other request held; a held request reads no user (`request_user`), so `share` and the resolvers run as for a guest; `RenderMaintenance` sits inside Inertia's middleware, which draws the page, and before `PageExpired`, so a save gets the page rather than a `419`. The page is the panel's own `Halogen/Error` with status `503` and the catalog's `errors.service_unavailable` wording, so `pages/Errors/**` needed no new component and the contract no change. A visit from an open page keeps the page with the refusal toast of a `503`. `ReportMaintenance` answers the readiness route, the MCP endpoint and the OAuth server's endpoints with a bare `503`, so a release behind a readiness probe waits for `halogen:up`; `/up` stays live.
- **The docs** are `docs/rust/deployment/deployment.md` ("Hold the panels in maintenance") and `reference/commands.md`; the task row's `docs/rust/deployment/**` moved there with D63.

**Acceptance**
- **doctor** flags the demo's unindexed `posts.user_id` on a fixture migration.
- **Spans** appear in a `tracing` test subscriber with `halogen.resource = "posts"`.
- **Snapshots:** adding a field visible to admins changes only that role's snapshot (Shop's `orders.admin.json`).
- **`--all`** scaffolds each model without a resource, and the smoke and snapshot tests that `make:halogen-resource User --generate` writes pass on both skeletons (`full.yml`).

**v1 audit notes**
- **T41.1 (OPS-02, PF-12, PF-13):** `halogen:doctor` also flags a `sync` queue outside local, a public or unwritable files disk, a missing notifications table and unindexed relationship keys used by aggregates, filters, managers and cascades; it recommends cursor or simple pagination for large tables; an opt-in readiness route runs the same checks.
- **T41.2 (OPS-01):** spans also wrap exports, imports and the records a bulk action skips.
- **T41.5 (DX-33)** covers the enum and relation mapping the audit found missing.

**Acceptance of the v1 audit additions**
- Each script and stylesheet is served `immutable` with a `Content-Encoding` (E2E).
- Every `make:halogen-*` accepts the same flags, and its output passes `cargo fmt --check` (generator test).
- The installed panel lets a test user in under `APP_ENV=testing`.
