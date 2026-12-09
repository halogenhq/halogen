---
name: testing-halogen
description: Tests Halogen changes — unit and compile-fail (trybuild) tests, the renderer contract with the fixture renderer and assert_renderer_conforms, the generated schema types, the schema corpus and the element cases that @halogenhq/conformance runs through each renderer, the docs' compiled samples, each a crate of its own, feature tests with the typed halogen::testing helpers in The Forge (examples/demo) on PostgreSQL, MySQL, MariaDB and SQLite, under its titles (tenants) and in its contributors' portal (a second panel), with scope for the test's own code, queued work that runs under its request's tenant, the tenant isolation kit, smoke tests under the default tenant and one action run in two panels, tenant domains and billing hooks in the crate's own fixtures, a list's groups, sort levels, tabs, column searches, custom filters, query builder, paging, selection of every match but some and saved views, uploads in forms and in list items, exports and imports in those tests, the root npm workspace's checks with the neutrality gate, and headless-browser E2E on a private port, with a project per renderer, screenshot baselines whose dates are masked or hidden, and the selector lint — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

How a test is written follows from three sources:

- the vendored `testing-laravel-rust-apps` skill, for the framework's test API: `#[laravel::test]`, `acting_as`, factories, fakes, `app.job`, `app.callback` and `freeze_time`;
- `crates/halogen/docs/testing.md`, for what Halogen adds in `halogen::testing`;
- the Code style section of `AGENTS.md`, for what earns a test and where it lives.

## Which test, where

| Level | Where it lives | How to run it |
|---|---|---|
| Unit | `#[cfg(test)]` modules in `crates/*/src/**` | `cargo test -p <crate> --lib <name>` |
| Compile-fail | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs`, run by `trybuild` | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | `crates/halogen/tests/renderer.rs`, `custom_page_actions.rs` (under the default `custom-components` feature) and `dashboards.rs`, which boot panels with the fixture renderer of `crates/halogen/tests/support/renderer/` (a static bundle that no host is offered) and the element modules of `support/elements/`; `crates/halogen-react/tests/conforms.rs`, which runs `assert_renderer_conforms::<React>()` on the real bundle | `cargo test -p halogen --test renderer`, `cargo test -p halogen-react --test conforms` |
| Crate fixtures | `crates/halogen/tests/*.rs` beside those: panels and tenants (see [Panels and tenants in the crate's own tests](#panels-and-tenants-in-the-crates-own-tests)), and what The Forge has no honest place for, such as guest access (`guest_access.rs`), sign-ups and a misused social login (`accounts.rs`), a schema page's table of a `TableSource` (`schema_pages.rs`) and a resource over in-memory record stores (`store_resources.rs`) | `cargo test -p halogen --test <file>` |
| Schema types | `crates/halogen-schema/src/typescript.rs`, which writes `packages/core/src/schema.gen.ts`: the schema's types, `PageComponent` and every page's props | `cargo test -p halogen-schema` |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` writes `packages/conformance/corpus/v{VERSION}` from the real builders, `crates/halogen-schema/src/corpus.rs` checks the frozen versions against their `v{n}.sha256`, and every renderer draws every version through `runCorpus` | `cargo test -p halogen --test corpus`, `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | `runElements` of `@halogenhq/conformance`, which mounts the framework-free fixtures of `packages/conformance/elements/`, one custom element per kind, wherever a renderer hosts one | `npm test --workspace @halogenhq/react -- corpus` |
| Docs | `crates/halogen/tests/docs.rs` checks that `examples/demo/src/docs.rs` lists every page, that no Rust sample is ignored, that every Rust sample is a crate of its own (`every_rust_sample_is_its_own_crate`), the links and anchors of the guide and the READMEs, and that every row of the coverage map links its page; `examples/demo/src/docs.rs` compiles the samples of the guide, the READMEs and the bundled agent skill as doctests of The Forge | `cargo test -p halogen --test docs`, `cargo test -p halogen-demo --doc`, or one page's with `--doc Testing` |
| Feature | `examples/demo/tests/<area>/`, in the domain area that owns the feature | `cargo test -p halogen-demo`, or one area with `--test posts` |
| Other databases | The whole feature suite on MySQL, MariaDB or SQLite; CI's `databases` job runs it, with an E2E smoke, on the oldest and the newest supported release of each engine | `cargo test -p halogen-demo --no-default-features --features mysql` with a `mysql://` or `mariadb://` `DATABASE_URL`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | Vitest in `packages/core`, whose resolution holds no UI framework and whose tests measure the tokens' contrast, and in `packages/react`; `tsc` in every workspace, `packages/react/src/lib/pages.test-d.ts` included, which proves that React's page map holds every `PageComponent` | `npm test`, `npm run types:check` |
| Checks | The neutrality gate, then each workspace's `check` | `npm run check` |
| E2E | `examples/demo/e2e`: headless Chromium against the served demo, a project per renderer, and screenshot baselines from Playwright's Linux image | see [E2E](#e2e) |

## The workspace and the demo's submodule

The Forge lives in its own repository, `halogenhq/demo`, and Halogen checks it out as the git submodule `examples/demo`, which both the Cargo workspace (`halogen-demo`) and the npm workspace list. A clone takes it with `git clone --recurse-submodules`. A plain clone, and every fresh git worktree of Halogen, which starts without the submodule's files, runs `git submodule update --init` first: `cargo test --workspace`, `npm ci`, the docs' tests, the feature tests and the E2E all need the demo. The demo depends on `halogen` and `halogen-react` by path and on `@halogenhq/react` as a workspace package, so it builds only inside a Halogen checkout, against that checkout's crates and packages.

A single npm workspace at the root of the repository spans `packages/*` (`@halogenhq/core`, `@halogenhq/conformance` and `@halogenhq/react`), `examples/demo` and `examples/demo/e2e`. `npm ci` at the root installs them all from the one lock file, and a root script runs the script of the same name in every workspace that has one:

- `npm run check` runs the neutrality gate (`neutrality:check`) before every workspace's `check`. The React renderer's `check` also lints its strings against the `en` catalog, keeps `data-agent-` attributes out of the bundle and refuses the names of the libraries that UI SDK replaced, and the E2E's `check` is the selector lint;
- `npm run types:check`, `npm test` and `npm run build` run `tsc`, Vitest and the builds;
- `--workspace <name>` keeps a script to one workspace, as in `npm test --workspace @halogenhq/core`.

### Committing in the demo

- The demo's code, seed, feature tests, schema snapshots, E2E scenarios and baselines, coverage map, theme and asset module are files of the demo's repository. A change to any of them is committed inside `examples/demo`, on a branch of the demo named as the Halogen branch is (`git -C examples/demo switch -c <branch>`), never on the submodule's detached `HEAD`.
- The Halogen commit that goes with it records the submodule's new commit with `git add examples/demo`. Until then, `git status` at Halogen's root lists `examples/demo` with new commits, and `git -C examples/demo status` shows what the demo still has uncommitted.
- A change that needs both lands as two pull requests: the demo's on `halogenhq/demo` first, then Halogen's, whose submodule pointer names the demo's merged commit (`AGENTS.md`, Working on the repo).

## Generated files and committed builds

- **Schema types, corpus and schema snapshots.** When `schema.gen.ts`, the corpus or one of the demo's `tests/snapshots/<slug>.<role>.json` is stale, its test writes it again and fails that run, so the next run passes. Read the diff, then commit what the test wrote, a snapshot inside the demo's submodule. A frozen corpus file never rewrites itself, and its failure means the change broke a released schema (`crates/halogen-schema/src/corpus.rs`). Cases that a frozen version gains go in a file of their own, with its checksum line added to `v1.sha256`, as `chart-widgets.json`, `file-upload-handling.json`, `filter-forms.json`, `filter-layouts.json`, `list-items.json`, `list-modes.json`, `saved-views.json`, `table-pagination.json` and `table-query.json` do in `v1`.
- **Compile-fail snapshots** keep the compiler's and laravel-rust's wording. Bless them with `TRYBUILD=overwrite` on the toolchain that the `minimum` leg of `.github/workflows/tests.yml` pins, on the committed `Cargo.lock`. CI compares them on that leg alone; the other legs set `HALOGEN_SKIP_COMPILE_FAIL=1` and skip them.
- **The design tokens.** `packages/core/src/tokens.test.ts` reads D45's tokens from `packages/core/css/tokens.css`, `:root` and `.dark` with each density's overrides and the coarse-pointer block, and checks them in plain Node:
  - contrast, with culori's `wcagContrast`, in light and dark at both densities: 4.5:1 for text on every surface, the sidebar's and each colour's text on its fills and surfaces included; 3:1 for control boundaries (`--input`), focus rings, `--border-strong`, selected fills and chart marks. A colour that the registry draws at an opacity, such as an inactive tab's `text-foreground/60`, the focus ring at half opacity or an unchecked switch's track in dark mode, is blended over its surface first. `--border` is a decorative hairline and has no minimum;
  - the density: the comfortable and compact overrides set the same sizes and nothing else, compact sets each smaller, controls and hit areas keep 24 px with a mouse in either density, and the coarse-pointer block grows each to 44 px;
  - the layout: the page's padding of 16, 24 and 32 px at its breakpoints, the 14 rem column floor, the 320 px aside, the 1280 px content width, the top bar's height, and the layers in their order.

  A failure is fixed by giving the token a value that passes, never by loosening the test.
- **The renderer's bundle and the demo's theme.** After a change to `packages/core` or `packages/react`, rebuild `crates/halogen-react/dist` with `npm run build` and the demo's theme with `npm --prefix examples/demo run build:theme`. Commit the bundle in Halogen and the theme inside the demo's submodule, then record the submodule's commit. CI fails when either drifts, the theme through `git -C examples/demo status`, and the demo's tests and E2E load them as committed.

## The guide's samples

Every Rust sample in `crates/halogen/docs`, the two READMEs and the bundled skill (`crates/halogen/resources/agents/halogen/SKILL.md`) compiles as a doctest of The Forge, whose library is `app`, and each is a crate of its own:

- **A sample of the reader's code** opens its fence with `rust,standalone_crate`. It is written as code of the reader's crate, with paths such as `use crate::models::{Post, User};`, which a hidden `# use app::*;` on its first line resolves. A sample that only declares items ends with a hidden `# fn main() {}`, which keeps rustdoc from wrapping it in a `main`, where `crate::` paths can't reach the glob import. A sample about something that The Forge doesn't model, such as a subscription table, declares its own `#[model]` structs and their `halogen::columns!` lines in the sample.
- **A sample that is a test** opens its fence with `rust,no_run,test_harness`, and imports from `app::` as a file under `tests/` does. A test sample needs The Forge to have what it names, so a section about a feature that The Forge has no place for says it in prose and inline code instead.
- **A test sample of The Forge's staff panel** makes what its requests need, since a sample can't reach the demo's `tests/support`: a title (`Publication::factory()`), staff who work for it (`User::factory().editor().has(User::publications, &forge)`; an admin runs every title without one), records under it (`publication: &forge` in a `create!`, or `recycle(&forge)`), requests under it (`app.halogen().tenant(&forge)`, kept as `let panel = ..` when several requests share it) and past each staff member's second factor (`with_multi_factor_challenge_passed`). The portal's requests (`panel::<Write>().tenant(&forge)`) need no challenge. `testing.md`'s Setting up says so once, for every sample after it.

Rust 2024's rustdoc compiles every doctest it may merge as one crate first and falls back to one crate per doctest only when that fails. The samples' `crate::` paths can't resolve once merged, so the merge fails every time, and after expanding the resource macros it took rustc over an hour to give up. `every_rust_sample_is_its_own_crate` refuses a Rust fence that has neither `standalone_crate` nor `test_harness`, and `no_rust_sample_is_ignored` refuses `ignore`. Prose that shows a fence's attributes writes them in inline code, since every fenced Rust block in those files is compiled.

`cargo test -p halogen --test docs` is quick and checks the marking, the links and the coverage map. `cargo test -p halogen-demo --doc` compiles every sample against The Forge and takes far longer; a filter, as `--doc Testing`, compiles the samples of one page, named by its item in `examples/demo/src/docs.rs`. Run it once a sample changes, and once The Forge changes what a sample names.

## The renderer contract and the conformance suite

- **The fixture renderer** proves that `halogen` assumes nothing of React. `halogen`'s tests boot a panel with it and serve its bundle at `/vendor/halogen-fixture/`. They check the root view and an import map that holds Halogen's neutral specifiers and the fixture's alone, and a boot that fails and names its cause without a renderer, with a renderer of another schema version, and with a bundle that lacks a contract file. A custom page's header actions are tested there as well, on an element's page and on a renderer's page, and so is a home other than a dashboard (`tests/dashboards.rs`). The fixture's bundle changes only when the contract does.
- **`@halogenhq/conformance`** is framework-free, after Refine's `@refinedev/ui-tests`. A renderer binds it in one Vitest file, `packages/react/src/corpus.test.tsx` for React, which hands `runCorpus` and `runElements` its `mount`: the components that its pages draw a scene with, whether a form, an infolist, a list page, a dashboard's widgets, a render hook or a custom page. Both suites click through `@testing-library/dom`'s `fireEvent`, and fail on a console error or on an axe violation at WCAG 2.2 A or AA.
- **What a case queries.** A case finds what the page shows by role, by label or by text. Where a hook of the renderer contract is itself what the case checks, it queries the `data-halogen-*` attribute together with the element's whole text, as `chart-widgets.json` finds each label of a chart's category axis by `data-halogen-chart-labels`. `crates/halogen-schema/src/corpus.rs` refuses any other kind of query.
- **`runCorpus`** registers one test per case of every corpus version, which keeps a renderer drawing schema N-1, and checks that the renderer's lucide package is pinned to the icon release that the schema names (`LUCIDE_VERSION`).
- **`runElements`** holds every kind to the element contract of `packages/core/src/elements.ts`. For a field: its label names the element's control, its value arrives as a property, `halogen-change` writes the form's value, and `focusout` sends a live field's state. For a column and an entry, the value shows; for a widget and a render hook, the props arrive. For a page, `halogen-layout` sets the title, and the header shows the actions of its props, whose modal opens and runs.
- **A renderer's own tests.** Vitest in `packages/react` covers what the renderer adds beyond the corpus. A component that loads from a chunk of its own, such as a lazy control, layout, entry, form action or part of a list, is awaited with a `findBy*` query before the test reads it, so the test passes alone and after another test has already loaded the chunk.
- **The neutrality gate** fails on the words `react`, `tsx`, `jsx`, `vue` or `svelte` in `halogen`'s sources, tests, views, messages and `Cargo.toml`, in `halogen-schema`, `halogen-macros`, `packages/core` and `packages/conformance`, and on a UI framework among the dependencies of core or of the conformance package, where oxlint's `no-restricted-imports` also refuses a framework import. Test data in those places picks other words.

## Panels and tenants in the crate's own tests

A fixture of `crates/halogen/tests` declares a `User` that implements `Authenticatable`, a `UserProvider` that finds nobody, since each request goes `acting_as` its user, and the tenants as plain structs that implement `RouteModel`, `RouteParam`, `HasKey` and `halogen::Tenant` over constants, such as `FORGE` and `ANVIL`. A resource in such a fixture stands on a record store (`#[halogen::resource(store = ..)]`) kept in the container, since `halogen` has no database. Each file states one rule more plainly than The Forge does, or covers what The Forge has no place for:

- `panels.rs`: two panels of one user type, each a `PanelId` type of the test file, that boot side by side, route their own handlers, link into themselves with `url_in`, and register one page type at a slug, label and place of their own; `app.halogen().panel::<Write>()` reaches the second;
- `actions_in_panels.rs`: one action type in two panels, shown where each chooses, a `404` in a panel that didn't add it, and one test that runs it in each through the panel-typed kit;
- `tenancy.rs`: a tenant that doesn't exist and one that the user doesn't belong to are both a `404`, the panel's own path leads to the default tenant, and a user without one goes to the registration page, or gets a `403` without it;
- `tenant_domain.rs`: a tenant domain's hosts, reached with a URL that names its host, as `http://anvil.example.com/admin/masthead`, which the test client routes by; `assert_redirect_to` compares absolute URLs as they are, and the panel's own pages on a tenant domain are on `APP_URL`'s host, `http://localhost` in a test;
- `billing.rs`: a provider fixture whose The Forge is subscribed and The Anvil isn't;
- `discussions_in_panels.rs` and `activity_log_tenants.rs`: a page's discussion keyed under its tenant, each panel's deliveries under its own access rule and tenant, and the log's tenant and panel;
- `tenant_isolation.rs`: the isolation kit (`assert_tenant_isolation`, `assert_tenant_owns`) against a store that keeps to the request's tenant through `halogen::tenancy::key`, and with `#[should_panic]` against one that forgets it. The kit reads the stored records through `StoredRecords`, which `halogen::columns!` implements for a model and a fixture's row type implements by hand from its store.

A tenant is reached with `app.halogen().tenant(&FORGE)`, or with a URL that names it, as `/admin/anvil/masthead`. An Inertia visit that a test needs, as a redirect to a billing page, sends `x-inertia` with the panel's `x-inertia-version`, read from a page first with `page().version`; without the version, the panel's Inertia middleware answers `409`. A form's write goes `submitted_from(..)`, and a request that sets `accept: application/json` expects JSON. A toast that a redirect flashed shows on the next Halogen page that the response's cookies reach, through `with_cookies_from(&response)` and `assert_notified`.

## Feature tests in The Forge

The demo is The Forge, the reference app (`AGENTS.md`, Demo), whose tests and E2E live in its own repository, checked out at `examples/demo`. `examples/demo/README.md` describes its domain, seeded logins, layout and coverage map, whose "Test helpers" table names the area whose tests use each `halogen::testing` helper.

### Where a test goes

- Each domain area, `posts`, `comments`, `taxonomy`, `events`, `audience`, `media`, `staff`, `activity`, `pages`, `panel`, `tenancy` and `portal`, is a test crate: a directory with a `main.rs` and a file per topic, all sharing `tests/support`. Where some topics live:
  - the publisher's two titles in `tests/tenancy`: `isolation.rs` runs the isolation kit for each resource that a title owns, `membership.rs` keeps a writer of The Forge out of every page of The Anvil while the section editor switches between both and an admin runs every title, and `ownership.rs` checks a forged `publication_id`, a reader per title, a section of the other title refused on a post, and the reindex job that knows its title;
  - the contributors' portal, the second panel, in `tests/portal`: the magazine's login that leads into it (`login.rs`), a writer's own drafts (`drafts.rs`), the sign-up of a freelance writer who waits for an editor (`sign_up.rs`), the titles a staff member switches between (`publications.rs`), and `SubmitForReview` run in both panels (`submit_for_review.rs`);
  - uploads: the post's cover and content images in `tests/posts/uploads.rs`, the meetups' slides in `tests/events/slides.rs`, and the files inside list items, a speaker's headshot in the meetup's repeater and an issue's sponsor logo in its builder, in `tests/events/speakers.rs` and `tests/audience/issues.rs`;
  - the posts list in `tests/posts/table.rs`: the weekly plan's groups by stage, its sort levels, the editors' tabs, the reading-time custom filter and the `has_comments` ternary filter with its own query;
  - the comment queue in `tests/comments/queue.rs`: its groups by the day each comment arrived, in the moderator's zone, and its infinite scroll by cursor;
  - the readers in `tests/audience/subscribers.rs`: the column searches, the query builder's segments, the page links, every bounced reader but two unsubscribed at once, and the queued unsubscribe whose jobs the test runs one at a time;
  - the sections in `tests/taxonomy/categories.rs`, whose client-side list sends every section for the browser to sort and search;
  - the saved views in `saved_views.rs` of `tests/posts`, for the views that editors share and that The Anvil's list doesn't offer, and of `tests/comments`, for a moderator's private and default views;
  - the exports and imports in `export.rs` and `import.rs` of `tests/posts` and `tests/audience`, and the dashboards in `tests/pages/dashboard.rs`;
  - the Calendar in `tests/pages/calendar.rs`, in both panels with a handler of each;
  - what the boot refuses, such as a cursor-paginated table sorted or grouped by a column that holds NULL, in `tests/panel/boot_check.rs`, and what `halogen:doctor` asks of the indexes in `tests/panel/doctor.rs`.
- `tests/smoke` runs `assert_resource_smoke` over every resource that the staff work with, as the `Role` that works with it, and checks that the roles its policy keeps out are refused. Each resource that the demo gains is added to it.
- `tests/install.rs` runs `halogen:install` and the generators of `halogen-react`, `make:halogen-theme` and `make:halogen-panel` included, against the skeleton in `tests/fixtures`.
- `tests/panel/plugins.rs` holds the Redirects plugin to `assert_plugin_conforms` with `React`. Its notice is a custom element, which makes it conform under any renderer.
- A feature's test sits on the record where the coverage map places the feature, in that area's crate, and `halogen-components` explains how to find a place or add one. The first test to use a `halogen::testing` helper adds it to the "Test helpers" table.
- A resource defined in a test is only ever a fixture of misuse that must fail at boot, a hostile configuration, a race or a security opt-out; everything else belongs in the domain. What the demo has no honest place for yet is tested in `halogen` itself (see [Panels and tenants in the crate's own tests](#panels-and-tenants-in-the-crates-own-tests)), and a `TableSource`, whose page waits for tables on custom pages, in the unit tests of `src/table/source.rs`.

### The support module

`tests/support/mod.rs`, which every area includes with `#[path = "../support/mod.rs"] mod support;`:

- `forge()` and `anvil()` find or make the publisher's two titles, The Forge (`/admin/forge`) and its sister title The Anvil;
- `staff(Role::Editor)` hires a verified staff member with that role who works for The Forge, with their authenticator app set up; `Masthead::hire()` hires one of each role, and `members()` lists them for the tests that walk the role matrix;
- `acting_as_staff(&user)`, from `ActingAsStaff` on `TestRequest`, `TestFormAction` and `TestFormState`, is `acting_as` with the multi-factor challenge passed, which every request to `/admin` needs; `CHALLENGE` and `pass_challenge` log in through the challenge itself;
- `draft(&writer, title)` is a draft of The Forge's, `pending_comment(&post)` a comment awaiting moderation, and `new_post(&writer, title)` the post form's required input;
- `Queries::matching(..)` counts the queries whose SQL matches, through `laravel::db::listen`, and `fail_notifications_store()` drops the bell's table.

### Tenants and panels

The staff's panel has tenants, so a feature test of it works under a title:

- **Requests** go `app.halogen().tenant(&forge)`, which builds every URL under `/admin/forge`; a test of The Anvil adds the staff member to it with `anvil.users().attach(&user)`, and an admin runs every title without one. The login, its challenge, the confirm page and the end of an impersonation stay on `/admin`.
- **Records** of a resource that a title owns are made under it: `create!(Post::factory() { publication: &forge, .. })`, `.recycle(&forge)` on a factory or a `create!`, which reaches the factories that the record's own make, or `draft(..)`. A factory left alone makes a title of its own, which a request under The Forge never reaches, so a list that misses a record usually means a missing `recycle`.
- **Code that the test runs itself**, outside a request, has no tenant and reaches none of a tenant-owned resource's records: a resource's own methods (`run_bulk_action`, `route_key_of`), the URLs that a resource or a page builds (`create_url_with`, `action_url`, `url_in`, a custom page's handler's `url`, a `NotificationAction`'s run) and a `QueuedImport::store`. Run it inside `app.halogen::<User>().tenant(&forge).scope(async || ..)`, which enters the panel and the tenant as a request does. The row helpers `import_row`, `export_rows` and `export_rows_with` run under their `TestPanel`'s tenant by themselves.
- **Queued work** keeps the panel and the tenant of the request that queued it (`crate::origin::Origin`) and enters them as each job, callback or workflow step starts, so `app.job(..)`, `app.callback(..)` and `app.run_import_workflow::<R>(..)` need nothing more, and `deliver_discussion_notification(&user)` delivers under the tenant that the message was posted under. A host job dispatched from a request inherits its hidden context, so `halogen::tenancy::key` reads the title there, as The Forge's `ReindexPost` does.
- **`assert_resource_smoke`** runs in the panel `Admin` under the user's default tenant, so its factory makes records there (`.recycle(&forge)`), and it panics for a user of no tenant.
- **The isolation kit**: each resource that a title owns gets `assert_tenant_isolation::<R, _>(&app, &editor, &forge, &record_of_the_anvil)` and `assert_tenant_owns::<R, _>(..)` with a create that forges the ownership column and creates that name another title's related records, in `tests/tenancy/isolation.rs`. `assert_tenant_owns` counts the list with its filters cleared, on one of its tabs at least, so a record that the default view hides, such as a new reader, counts too. A resource that is `without_tenant_scope` (staff, meetups, venues, agenda items, redirects) gets neither.
- **The portal** is `app.halogen().panel::<Write>().tenant(&forge)`, in Vietnamese, without a second factor, so its requests go `acting_as` alone. One action in both panels is one test that runs it through each `TestPanel` and asserts on each outcome, and a run posted to a panel that lists nothing of it is a `404`.
- **Saved views and caches** are kept per tenant: a view saved under The Forge is missing from The Anvil's list, and a widget's cached data is each title's own.

### Databases and engines

- `DATABASE_URL` must be set for the feature tests, to a PostgreSQL URL unless a Cargo feature chooses another driver.
- `refresh_database` gives each test a database of its own (`<name>_1`, `<name>_2`, …), so the tests run in parallel and never touch the database that `DATABASE_URL` names. On SQLite, each test builds an in-memory database instead, because file copies lock each other in parallel (U31).
- A test that checks an order or a search result holds on every engine. NULLs sort last everywhere, MySQL and MariaDB compare text under a collation that ignores accents and case, and SQLite folds ASCII case alone (D41). The dashboard's chart trends are tested on every engine, since each buckets its dates in SQL of its own, and a list's grouping, cursor paging and saved views hold on all four.

### Requests

- Panel requests go through `halogen::testing`: `app.halogen().tenant(&forge).index::<PostResource>()`, `.store::<PostResource>(FormData::new().set(Post::title, ..))`, `.call_page_action::<SettingsPage, PurgeCache>(())`, and so on. `panel::<Write>()` sends them to another panel, and `tenant(&publication)` under a tenant. The framework's `assert_inertia().component("Halogen/…")` looks for the page in the host's `resources/js/pages`, so it is never used on a panel page.
- **A list's state is named by the model**: `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, `.filter_relationship(Post::category, id)`. Text names only what no column does: a query filter or a renamed filter (`.filter_named("mine", true)`), or a computed column (`.sort_computed("name", ..)`).
- **One value each** — a group (`group=stage`, or `group=-stage` for descending), sort levels (`sort=-stage,title`), a tab (`tab=spam`), a column's own search (`search_columns[email]=..`) and a cursor (`cursor=..`) — is set with `.query([..])`.
- **A custom filter's form and a query builder's rules** go through `filter_named` as JSON, which it sends as nested keys: `json!({ "min": 5 })` for a form, or the rules, each `{ "constraint", "operator", "value" }`, which a list of objects sends by position as `filter[builder][0]`. An "or" block holds groups that are lists of rules, and a list of lists would send `[]`, so key them by position: `"or": { "0": { "0": rule } }`. An inverse operator ends in `.inverse`, such as `starts_with.inverse`.
- **Paging and selection.** An infinite scroll is read from the page's Inertia metadata: `page().metadata.merge_props` lists the props that merge, and `scroll_props["records"]` gives the `cursor` page name and the next page's cursor, which the next request sends. A client-side table answers with every record and `resource.table.clientSide`, whatever the search. "Select all" then deselecting some is `call_bulk_action_on_matching_except::<R, A>(except_keys, input)`, beside `call_bulk_action_on_matching`.
- **The Views menu's requests** are `save_view::<R>(SavedViewChoice::new(name)..)` (`.as_default()`, `.shared()`, `.layout(..)`), which saves the query that the helpers before it build, `update_view::<R>(&id, SavedViewChanges { .. })` and `delete_view::<R>(&id)`. Each is sent from the list and answered with a redirect back, and another user's view is a `404`. A visit without a query redirects to the user's default view, while the list's own reloads don't. A test of that sends every Inertia header, `X-Inertia`, `X-Inertia-Version` from a page's `page().version`, `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data`, since a partial header alone isn't an Inertia request.
- **Options that the server searches** have their own helpers: `options` for a resource form's select, `filter_options::<R>(filter)` for a relationship filter, and `page_options::<P>(field)` for a relationship select on a page, such as a dashboard's filter. Each offers the tenant's records alone.
- **A live field's hook** is tested with `.form_state::<MeetupResource>(data).set(Meetup::venue_id, id)`, plus `.record(key)` for an edit page, and its answer with `assert_set` and `assert_not_set`.
- **A file uploads as the browser sends it**: a `POST /admin/forge/uploads` with `acting_as_staff`, an `accept: application/json` header, the form fields that name its target (`resource` and `field`, with `record` for an edit page and `action` for an action's modal, or `page`) and the file attached through `laravel::http::client::Attachment`, such as `Attachment::fake_image(name, 640, 360)`. A field in a list's items is named by its path, `speakers.headshot`, and one in a builder's blocks with the block's type, `sections.sponsor.logo`. The answer's `token` then takes the file's place in the save, the submit or the run, inside the item for an item's field, with the upload's cookies (`with_cookies_from`). Fake the disk first with `storage::fake("local")` or `storage::fake("public")`; the uploads that wait for a save are under `halogen-tmp`.
- **An export** starts with `export::<R>()`, or with `export_with::<R>(ExportChoice::new()..)` for what the dialog picks: `columns`, `format` and `keys`. **An import** sends its file with `import::<R>(file, ImportMapping::new().column(..))`, where the file is CSV text, CSV bytes in another encoding, or a workbook's bytes. `export_rows`, `export_rows_with` and `import_row` check what an export or an import does with its rows, without a file or a queue.
- **A form submission** that should redirect back with the error bag needs `.submitted_from(page)`; without it, a validation error answers 422 JSON. The session lives in memory, so `.with_cookies_from(&response)` carries it to the next request.
- **A denial** comes from a role (`User::factory().role(Role::Viewer)`, `staff(Role::Contributor)`), from a title that the user doesn't work for, or from a rule on the record, never from an email address.

### Assertions

- `assert_halogen()` on one of Halogen's own pages reads its props as the props type of its `PageComponent` and denies unknown keys, so a prop renamed on either side fails the test that reads the page. A custom page's own props go unchecked.
- A typed helper of `AssertableHalogenPage`, where one exists, is preferred to `equals` on a prop path:
  - `.resource::<PostResource>()` types the page by its resource, for `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])`;
  - an action's assertions are typed by the action: `assert_record_action_disabled::<MarkAsSpam>(id, Some(..))`, `assert_page_action_visible::<PurgeCache>()` on a schema page, a custom page or a dashboard, `assert_action_has_label::<SubmitForReview>(..)` in the page's locale, and `assert_action_halted()`;
  - a widget's are typed by the widget, on whichever page places it: `assert_widget_visible`, `assert_widget_hidden`, and `widget_data::<PostsPerWeek>().await`, its data typed by its content;
  - a list's saved views read as the schema's types: `saved_views()` gives the menu's `SavedViews` (its `views` and `can_share`), `saved_view(name)` one `SavedView` with its `id`, `state`, `shared`, `is_default` and `is_own`, and `assert_saved_view_missing(name)` checks that the user may not apply it.
- `equals`, `has_count` and `missing` cover what no helper does, such as a component's own props, `panel.timezone`, `panel.locale`, `panel.path`, `panel.tenant`, a list's `groups`, `query.group`, `query.sort` and `query.searchColumns`, a custom filter's `filterIndicators`, and `resource.table.infiniteScroll` or `resource.table.clientSide`.
- `assert_schema_snapshot::<PostResource>(&user, role)` pins a resource's form and table as one role sees them.
- An async feature, such as write events, broadcasts or queued work, is checked through its fake-based helper:
  - events: `assert_write_event`, `assert_security_event`;
  - notifications: `assert_database_notification_sent`, and with the broadcast fake `assert_notification_broadcast(&user, title)`;
  - realtime: `assert_record_broadcast::<R, U>(key)` on the broadcast fake;
  - queued actions: `assert_action_queued::<A>()` and `assert_bulk_batch(jobs)` on the queue fake;
  - exports: `assert_export_queued`;
  - imports: the workflow fake's `assert_started::<<R as DurableImport>::Workflow>()`, or `app.run_import_workflow::<R>(user, import)` to advance the workflow step by step;
  - discussions: `assert_discussion_notified`, `deliver_discussion_notification`, `assert_discussion_mailed`;
  - the activity log: `assert_activity_logged::<R>(&key, matches)` and `assert_activity_not_logged::<R>(&key)`, on the log of the `TestPanel`'s panel.
- `queued_export::<R, _>()` and `queued_run::<R, _>()` hand back a queued export's or a queued action's jobs and callback, which `app.job(..)` and `app.callback(..)` run one at a time when a test changes the records or the user's access between them.
- `global_search(search)` asks the panel's global search, and its `assert_global_search()` checks the groups and results each role finds.
- A user with a second factor needs `with_multi_factor_challenge_passed(&user)` after `acting_as`, since the framework's login skips the panel's challenge. A test of the challenge itself answers it with `app_authentication_code(&user)` or the mail fake's `email_authentication_code(&user)`, with the clock frozen.
- A failed assertion prints the page's status, message, component and URL first; read those lines before the props. A `404` on a page that should open usually means a tenant the user doesn't belong to, or a record made under another title.

### Time and data

- A test that counts within a window, such as a per-minute throttle, freezes the clock first with `app.freeze_time()`, so that a slow run can't cross into the next minute. `a_writer_uploads_at_most_sixty_files_a_minute` sends its 61 uploads that way.
- A test of dates sets the panel's zone or the staff member's own (`timezone` on the user), and never depends on the machine's. The demo's panel is on `Asia/Ho_Chi_Minh`, and a date group's days follow the viewer's zone, as the comment queue's test shows for a moderator in Hanoi and one in Berlin.
- A factory's emails are random and may match a search term, so a search test sets the emails of its records.

## E2E

`examples/demo/e2e` is the `@playwright/test` workspace, and Playwright runs from that directory. The E2E section of `examples/demo/README.md` explains how to build the demo, give it an `APP_KEY` (without one, every request answers 400) and run the scenarios, and lists every scenario.

### Running

- Use a database created for the run, never one that the maintainer or another agent works in, and a free port from 8001 up, set through `E2E_PORT`.
- `DATABASE_URL` must be in the environment: the config refuses to start the demo without it, so a run never empties the database of `.env`. Build the demo with the engine's feature first.
- The config runs `migrate:fresh --seed --force`, serves the demo with `QUEUE_CONNECTION=sync` and no Node on its `PATH`, and writes the server's stderr, where the `log` mailer leaves its links, to `SERVER_LOG`. `BASE_URL` points the scenarios at a demo that already serves instead, which needs a fresh seed and its stderr in `SERVER_LOG`.
- The demo serves the bundle embedded in `halogen-react` from `crates/halogen-react/dist`, and its own compiled theme instead of the renderer's stylesheet. A change to `packages/core` or `packages/react` reaches a scenario only after `npm run build`, `npm --prefix examples/demo run build:theme` and a rebuild of the demo.

### A project per renderer

`playwright.config.ts` builds its projects from its list of renderers, `['react']`. Each renderer gets a server of its own, the first on `E2E_PORT` and each next one on the following port, and two projects named after it:

- one runs `visual.spec.ts`, comparing the pages with their baselines through `toHaveScreenshot`. Its browser is Playwright's Linux image, which `run-server` serves from Docker 1000 ports above `E2E_PORT`; the config starts and stops the container, so Docker must be running. The baselines come from the image's arm64 build, which an Apple silicon Mac and CI's arm64 runner render alike;
- the other runs the remaining scenarios in the local headless Chromium.

Each renderer keeps its baselines under `__screenshots__/{projectName}/`, React's in `__screenshots__/react/`. `--project=react` runs both of a renderer's projects; write it with `=`, since a bare `--project` takes the file filters after it as project names. A file filter picks the project too, so `npx playwright test visual.spec.ts` runs the screenshots alone.

- A scenario about one renderer's internals carries that renderer's ID as a tag, `{ tag: '@react' }`, and the other renderers' projects leave it out through `grepInvert`. Every other scenario runs in every renderer's project, the axe checks and the scenarios of the `data-halogen-*` hooks included, and so does the Redirects notice, a custom element.
- `support.ts`'s `renderer` fixture gives a scenario the renderer ID of its project, for paths such as `/vendor/halogen-${renderer}/`.

### Screenshots

The screenshots come first in a run, on the untouched seed. In light and dark mode, at 390 and 768 px with touch and at 1024, 1280, 1440 and 1920 px with a mouse, and at 1440 px in the compact density as well, they show every kind of page and overlay: the login and forgot-password pages; the dashboard and the top bar; the posts list, as cards on a phone, and with no match; the subscribers list; the comments' filters popover, a bottom sheet on a phone, and their selection bar; the post's create and edit forms with the aside and the action bar; post 1's View page; the issue wizard; the meetup's speakers repeater; a writer's relation managers; the Publish modal, a bottom sheet on a phone; the delete confirmation; the command palette; a toast; the error page; and the collapsed sidebar. A page is shot whole in a window as tall as the page, so what sticks to the window, the top bar and a form's action bar, stays in its place, and each of those is shot on its own besides. The compact shots set the density on the shell's root, as `Panel::density(Density::Compact)` has the shell do.

Before each comparison, `settle` waits for the page's deferred props, scrolls every part that still shows a skeleton into view, since a chart and a relation manager load once they are shown, and scrolls back to the top once none is left. The seed dates its records from the day of the run, so whatever shows a date or follows the calendar would change the images from one day to the next:

- each `<time>` is masked, and `visual.css` holds it at one width, so the mask covers the same box and the layout around it keeps still, and it makes a date field's text transparent, so the field keeps its box;
- the audience's monthly growth and the month's writer fees are masked;
- a chart's axis labels are hidden instead of masked, since a mask's box would take their width and with it the day of the run: `visual.css` gives `visibility: hidden` to the renderer contract's `data-halogen-chart-labels` hook, which every renderer sets on each label of a chart's category axis, so the labels keep their room. The daily and weekly charts count back from the day of the run, which keeps their marks in the images;
- the comments list is grouped by the day each comment came in, so `visual.css` hides its group titles' text and keeps their rows, through the React renderer's `data-group-row` attribute, since the renderer contract has no hook for a list's group rows.

An overlay, such as a modal, a sheet, the command palette or a toast, is compared on its own, without the page behind it. The browser runs in UTC, in US English and with reduced motion, which makes the charts draw at once, and the context bypasses the CSP, which would otherwise refuse the style element that applies `visual.css` (the policy has `csp.spec.ts`).

A change meant to alter the look takes the baselines again with `npx playwright test visual.spec.ts --update-snapshots`, or React's alone with `--project=react`, and every image is looked at before it is committed. A move of code that changes nothing visible leaves every baseline as it was.

### Selectors and the lint

- Elements are found by role, label and text (`getByRole`, `getByLabel`, `getByText`), the way a user and assistive technology find them. A `data-halogen-*` hook serves as a selector only where the scenario checks the hook itself. `data-slot`, lucide classes, element names and every other CSS selector are off limits, since each belongs to one renderer's markup.
- `eslint-plugin-playwright`'s `playwright/no-raw-locators` enforces this through oxlint's JS plugins (`jsPlugins` in `examples/demo/e2e/.oxlintrc.json`), in the E2E workspace's `check`, and so in the root `npm run check` and in CI. The hooks it allows are listed beside the rule; a hook that a scenario needs joins that list, and the rule is never disabled in a file.
- `support.ts` shares the finders by role that several scenarios use: `navigation(page)` for the sidebar's navigation, `toast(page, text)` for a toast in the toasts' region, `records(table)` for a table's record rows, `columnHeaders(table)` for the headers under a table's column groups, and `cards(page, name)` for the cards of a list that shows its records as cards.

### Writing a scenario

- All scenarios share one seed and run in sequence. Each reads the seed's records, creates whatever it changes under names unique to the run (the `run` fixture), counts from what it read, and leaves every seeded record as it found it, so the set passes in any order. Data that a scenario depends on goes in the deterministic seed, where the domain accounts for it.
- The staff's pages are under The Forge, `/admin/forge`, where `logIn` lands a member of staff; `tenancy.spec.ts` switches to The Anvil in the publication menu, and `contributor-portal.spec.ts` logs a writer in at the magazine's `/login` and lands them on `/write/forge/drafts`, in Vietnamese.
- A scenario starts with a comment that says what it covers and what it changes.
- `support.ts` exports `test`, with its `errors`, `run` and `renderer` fixtures, as well as `expect`, `logIn`, the finders above and `audit`:
  - the `errors` fixture fails a test on any console error, uncaught exception or request to a Vite dev server, and a test allows the errors that it causes on purpose with `errors.allow(/…/)`;
  - `audit` runs axe against WCAG 2.2 A and AA, the target-size rule among them, and fails on serious or critical findings. axe opens a page of its own, so audit the pages of a `browser.newContext()` and never those of `browser.newPage()`.
- Charts, relation managers and a View page's lazy entries load only once they scroll into view, so a scenario brings the widget's region into view (`scrollIntoViewIfNeeded`) before waiting for it to draw, as `dashboard.spec.ts` does.
- Since axe has no rule for non-text contrast, `accessibility.spec.ts` measures each field's boundary and each focus ring at 3:1, and each control's target at 24 px, or 44 px under a coarse pointer.
- A Vietnamese user sees the panel in Vietnamese, and the portal speaks Vietnamese to everyone, so a scenario that logs one in or opens the portal takes its labels from `examples/demo/resources/lang/halogen/vi.json` and the portal's own catalog, `examples/demo/resources/lang/portal/`.
- A failing scenario leaves a trace in `test-results/` (open it with `npx playwright show-trace`), and a failing screenshot leaves the expected, actual and diff images next to it.

## Safety

The maintainer works on the same machine as the agents (`AGENTS.md`, Working on the repo).

- Stop only processes that you started. `~/Workspaces/laravel-rust` may be running `npm run dev` on port 8000 under `concurrently --kill-others`, where killing any one process kills them all.
- Write only to databases that you created, such as a `halogen_demo` of your own or one named for your E2E run, and never to `laravel`.

## Lane checklist

1. Unit tests for the pure logic, and a compile-fail case for each type bound that the lane introduces.
2. For each behaviour, a feature test in the demo's domain area, under the title and in the panel where the feature lives, denials and invalid input included. A behaviour of the renderer contract, or of a panel or a tenant that the demo has no place for, is tested with the fixtures, among `halogen`'s own tests.
3. A resource that a title owns gets the isolation kit in `tests/tenancy/isolation.rs` and its smoke test in `tests/smoke`; a resource that `without_tenant_scope` shares says why in the coverage map.
4. Each async feature ships with its fake-based assertion in `halogen::testing` (D35), and queued work carries its request's panel and tenant; each feature that a page shows ships with the typed assertion that a host's test will need for it.
5. Every component or page that a renderer draws passes the corpus or the element cases of `@halogenhq/conformance`, and Vitest covers what the renderer adds.
6. For behaviour that the browser decides, an E2E scenario or a step in one, finding its elements by role, label and text, and the baselines taken again after a change of look.
7. The generated schema types, the corpus, the schema snapshots, `crates/halogen-react/dist`, the demo's theme and the doctests are up to date, every Rust sample is marked as its own crate, what changed in the demo is committed inside its submodule with the submodule's commit recorded in Halogen, and the whole suite passes: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, then `npm run check`, `npm run types:check`, `npm test` and `npm run build` from the root.
8. The user docs page that owns the feature is rewritten as a whole (`AGENTS.md`, User docs and skills), and the demo's coverage map records where the feature lives.
