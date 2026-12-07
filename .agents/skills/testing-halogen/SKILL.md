---
name: testing-halogen
description: Tests Halogen changes — unit and compile-fail (trybuild) tests, the renderer contract with the fixture renderer and assert_renderer_conforms, the generated schema types, the schema corpus and the element cases that @halogenhq/conformance runs through each renderer, the docs' compiled samples, each a crate of its own, feature tests with the typed halogen::testing helpers in The Forge (examples/demo) on PostgreSQL, MySQL, MariaDB and SQLite, a list's groups, sort levels, tabs, column searches, custom filters, query builder, paging, selection of every match but some and saved views, uploads in forms and in list items, exports and imports in those tests, the root npm workspace's checks with the neutrality gate, and headless-browser E2E on a private port, with a project per renderer, screenshot baselines whose dates are masked or hidden, and the selector lint — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

How a test is written follows from three sources:

- the vendored `testing-laravel-rust-apps` skill, for the framework's test API: `#[laravel::test]`, `acting_as`, factories, fakes and `freeze_time`;
- `crates/halogen/docs/testing.md`, for what Halogen adds in `halogen::testing`;
- the Code style section of `AGENTS.md`, for what earns a test and where it lives.

## Which test, where

| Level | Where it lives | How to run it |
|---|---|---|
| Unit | `#[cfg(test)]` modules in `crates/*/src/**` | `cargo test -p <crate> --lib <name>` |
| Compile-fail | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs`, run by `trybuild` | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | `crates/halogen/tests/renderer.rs`, `custom_page_actions.rs` (under the default `custom-components` feature) and `dashboards.rs`, which boot panels with the fixture renderer of `crates/halogen/tests/support/renderer/` (a static bundle that no host is offered) and the element modules of `support/elements/`; `crates/halogen-react/tests/conforms.rs`, which runs `assert_renderer_conforms::<React>()` on the real bundle | `cargo test -p halogen --test renderer`, `cargo test -p halogen-react --test conforms` |
| Schema types | `crates/halogen-schema/src/typescript.rs`, which writes `packages/core/src/schema.gen.ts`: the schema's types, `PageComponent` and every page's props | `cargo test -p halogen-schema` |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` writes `packages/conformance/corpus/v{VERSION}` from the real builders, `crates/halogen-schema/src/corpus.rs` checks the frozen versions against their `v{n}.sha256`, and every renderer draws every version through `runCorpus` | `cargo test -p halogen --test corpus`, `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | `runElements` of `@halogenhq/conformance`, which mounts the framework-free fixtures of `packages/conformance/elements/`, one custom element per kind, wherever a renderer hosts one | `npm test --workspace @halogenhq/react -- corpus` |
| Docs | `crates/halogen/tests/docs.rs` checks that `examples/demo/src/docs.rs` lists every page, that no Rust sample is ignored, that every Rust sample is a crate of its own (`every_rust_sample_is_its_own_crate`), the links and anchors of the guide and the READMEs, and that every row of the coverage map links its page; `examples/demo/src/docs.rs` compiles the samples of the guide, the READMEs and the bundled agent skill as doctests of The Forge | `cargo test -p halogen --test docs`, `cargo test -p halogen-demo --doc` |
| Feature | `examples/demo/tests/<area>/`, in the domain area that owns the feature | `cargo test -p halogen-demo`, or one area with `--test posts` |
| Other databases | The whole feature suite on MySQL, MariaDB or SQLite; CI's `databases` job runs it, with an E2E smoke, on the oldest and the newest supported release of each engine | `cargo test -p halogen-demo --no-default-features --features mysql` with a `mysql://` or `mariadb://` `DATABASE_URL`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | Vitest in `packages/core`, whose resolution holds no UI framework and whose tests measure the tokens' contrast, and in `packages/react`; `tsc` in every workspace, `packages/react/src/lib/pages.test-d.ts` included, which proves that React's page map holds every `PageComponent` | `npm test`, `npm run types:check` |
| Checks | The neutrality gate, then each workspace's `check` | `npm run check` |
| E2E | `examples/demo/e2e`: headless Chromium against the served demo, a project per renderer, and screenshot baselines from Playwright's Linux image | see [E2E](#e2e) |

## The npm workspace

A single npm workspace at the root of the repository spans `packages/*` (`@halogenhq/core`, `@halogenhq/conformance` and `@halogenhq/react`), `examples/demo` and `examples/demo/e2e`. `npm ci` at the root installs them all from the one lock file, and a root script runs the script of the same name in every workspace that has one:

- `npm run check` runs the neutrality gate (`neutrality:check`) before every workspace's `check`. The React renderer's `check` also lints its strings against the `en` catalog, keeps `data-agent-` attributes out of the bundle and refuses the names of the libraries that UI SDK replaced, and the E2E's `check` is the selector lint;
- `npm run types:check`, `npm test` and `npm run build` run `tsc`, Vitest and the builds;
- `--workspace <name>` keeps a script to one workspace, as in `npm test --workspace @halogenhq/core`.

## Generated files and committed builds

- **Schema types, corpus and schema snapshots.** When `schema.gen.ts`, the corpus or one of the demo's `tests/snapshots/<slug>.<role>.json` is stale, its test writes it again and fails that run, so the next run passes. Read the diff, then commit what the test wrote. A frozen corpus file never rewrites itself, and its failure means the change broke a released schema (`crates/halogen-schema/src/corpus.rs`). Cases that a frozen version gains go in a file of their own, with its checksum line added to `v1.sha256`, as `chart-widgets.json`, `file-upload-handling.json`, `filter-forms.json`, `filter-layouts.json`, `list-items.json`, `list-modes.json`, `saved-views.json`, `table-pagination.json` and `table-query.json` do in `v1`.
- **Compile-fail snapshots** keep the compiler's and laravel-rust's wording. Bless them with `TRYBUILD=overwrite` on the toolchain that the `minimum` leg of `.github/workflows/tests.yml` pins, on the committed `Cargo.lock`. CI compares them on that leg alone; the other legs set `HALOGEN_SKIP_COMPILE_FAIL=1` and skip them.
- **Token contrast.** `packages/core/src/tokens.test.ts` reads Precision's tokens from `packages/core/css/tokens.css` and measures each pair with culori's `wcagContrast`, in light and in dark: 4.5:1 for text, 3:1 for boundaries, focus rings and chart marks. A failure is fixed by giving the token a value that passes, never by loosening the test.
- **The renderer's bundle and the demo's theme.** After a change to `packages/core` or `packages/react`, rebuild `crates/halogen-react/dist` with `npm run build` and the demo's theme with `npm --prefix examples/demo run build:theme`, and commit both. CI fails when either drifts, and the demo's tests and E2E load them as committed.

## The guide's samples

Every Rust sample in `crates/halogen/docs`, the two READMEs and the bundled skill (`crates/halogen/resources/agents/halogen/SKILL.md`) compiles as a doctest of The Forge, whose library is `app`, and each is a crate of its own:

- **A sample of the reader's code** opens its fence with `rust,standalone_crate`. It is written as code of the reader's crate, with paths such as `use crate::models::{Post, User};`, which a hidden `# use app::*;` on its first line resolves. A sample that only declares items ends with a hidden `# fn main() {}`, which keeps rustdoc from wrapping it in a `main`, where `crate::` paths can't reach the glob import.
- **A sample that is a test** opens its fence with `rust,no_run,test_harness`, and imports from `app::` as a file under `tests/` does.

Rust 2024's rustdoc compiles every doctest it may merge as one crate first and falls back to one crate per doctest only when that fails. The samples' `crate::` paths can't resolve once merged, so the merge fails every time, and after expanding the resource macros it took rustc over an hour to give up. `every_rust_sample_is_its_own_crate` refuses a Rust fence that has neither `standalone_crate` nor `test_harness`, and `no_rust_sample_is_ignored` refuses `ignore`. Prose that shows a fence's attributes writes them in inline code, since every fenced Rust block in those files is compiled.

`cargo test -p halogen --test docs` is quick and checks the marking, the links and the coverage map. `cargo test -p halogen-demo --doc` compiles every sample against The Forge and takes far longer, so run it once a sample changes.

## The renderer contract and the conformance suite

- **The fixture renderer** proves that `halogen` assumes nothing of React. `halogen`'s tests boot a panel with it and serve its bundle at `/vendor/halogen-fixture/`. They check the root view and an import map that holds Halogen's neutral specifiers and the fixture's alone, and a boot that fails and names its cause without a renderer, with a renderer of another schema version, and with a bundle that lacks a contract file. A custom page's header actions are tested there as well, on an element's page and on a renderer's page, and so is a home other than a dashboard (`tests/dashboards.rs`). The fixture's bundle changes only when the contract does.
- **`@halogenhq/conformance`** is framework-free, after Refine's `@refinedev/ui-tests`. A renderer binds it in one Vitest file, `packages/react/src/corpus.test.tsx` for React, which hands `runCorpus` and `runElements` its `mount`: the components that its pages draw a scene with, whether a form, an infolist, a list page, a dashboard's widgets, a render hook or a custom page. Both suites click through `@testing-library/dom`'s `fireEvent`, and fail on a console error or on an axe violation at WCAG 2.2 A or AA.
- **What a case queries.** A case finds what the page shows by role, by label or by text. Where a hook of the renderer contract is itself what the case checks, it queries the `data-halogen-*` attribute together with the element's whole text, as `chart-widgets.json` finds each label of a chart's category axis by `data-halogen-chart-labels`. `crates/halogen-schema/src/corpus.rs` refuses any other kind of query.
- **`runCorpus`** registers a test for every case of every corpus version, so that a renderer keeps drawing schema N-1, and checks that the renderer pins its lucide package to the schema's icon release (`LUCIDE_VERSION`).
- **`runElements`** checks every kind against the element contract of `packages/core/src/elements.ts`. A field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value, and leaving the element (`focusout`) sends a live field's state. A column's and an entry's value show, and a widget's and a render hook's props arrive. A page's `halogen-layout` sets its title, and its header shows the actions of its props, whose modal opens and runs.
- **A renderer's own tests.** Vitest in `packages/react` covers what the renderer adds beyond the corpus. A component that loads from a chunk of its own, such as a lazy control, layout, entry, form action or part of a list, is awaited with a `findBy*` query before the test reads it, so the test passes alone and after another test has already loaded the chunk.
- **The neutrality gate** fails on the words `react`, `tsx`, `jsx`, `vue` or `svelte` in `halogen`'s sources, tests, views, messages and `Cargo.toml`, in `halogen-schema`, `halogen-macros`, `packages/core` and `packages/conformance`, and on a UI framework among the dependencies of core or of the conformance package, where oxlint's `no-restricted-imports` also refuses a framework import. Test data in those places picks other words.

## Feature tests in The Forge

The demo is The Forge, the reference app (`AGENTS.md`, Demo). `examples/demo/README.md` describes its domain, seeded logins, layout and coverage map, whose "Test helpers" table names the area whose tests use each `halogen::testing` helper.

### Where a test goes

- Each domain area, `posts`, `comments`, `taxonomy`, `events`, `audience`, `staff`, `pages` and `panel`, is a test crate: a directory with a `main.rs` and a file per topic, all sharing `tests/support` (`staff(Role::Editor)`, `draft`, `pending_comment`, `new_post`, …). Where some topics live:
  - uploads: the post's cover and content images in `tests/posts/uploads.rs`, the meetups' slides in `tests/events/slides.rs`, and the files inside list items, a speaker's headshot in the meetup's repeater and an issue's sponsor logo in its builder, in `tests/events/speakers.rs` and `tests/audience/issues.rs`;
  - the posts list in `tests/posts/table.rs`: the weekly plan's groups by stage, its sort levels, the editors' tabs, the reading-time custom filter and the `has_comments` ternary filter with its own query;
  - the comment queue in `tests/comments/queue.rs`: its groups by the day each comment arrived, in the moderator's zone, and its infinite scroll by cursor;
  - the readers in `tests/audience/subscribers.rs`: the column searches, the query builder's segments, the page links and every bounced reader but two unsubscribed at once;
  - the sections in `tests/taxonomy/categories.rs`, whose client-side list sends every section for the browser to sort and search;
  - the saved views in `saved_views.rs` of `tests/posts`, for the views that editors share, and of `tests/comments`, for a moderator's private and default views;
  - the exports and imports in `export.rs` and `import.rs` of `tests/posts` and `tests/audience`, and the dashboards in `tests/pages/dashboard.rs`;
  - what the boot refuses, such as a cursor-paginated table sorted or grouped by a column that holds NULL, in `tests/panel/boot_check.rs`.
- `tests/smoke` walks every resource that the staff run through `assert_resource_smoke`, as the `Role` that runs it, and refused to the roles that its policy keeps out. A resource that the demo gains joins it.
- `tests/install.rs` runs `halogen:install` and the generators of `halogen-react`, `make:halogen-theme` among them, on the skeleton in `tests/fixtures`.
- `tests/panel/plugins.rs` runs `assert_plugin_conforms` on the Redirects plugin with `React`. The plugin's notice is a custom element, so it conforms under every renderer.
- A feature's test sits on the record where the coverage map places the feature, in that area's crate, and `halogen-components` explains how to find a place or add one. The first test to use a `halogen::testing` helper adds it to the "Test helpers" table.
- A resource defined in a test is only ever a fixture of misuse that must fail at boot, a hostile configuration, a race or a security opt-out; everything else belongs in the domain. What the demo has no honest place for yet is tested in `halogen` itself: a custom page's header actions in `tests/custom_page_actions.rs`, and a `TableSource`, whose page waits for tables on custom pages, in the unit tests of `src/table/source.rs`.

### Databases and engines

- The feature tests need `DATABASE_URL`, a PostgreSQL URL unless a Cargo feature picks another driver.
- `refresh_database` gives each test a database of its own (`<name>_1`, `<name>_2`, …), so the tests run in parallel and never touch the database that `DATABASE_URL` names. On SQLite, each test builds an in-memory database instead, because file copies lock each other in parallel (U31).
- A test that checks an order or a search result holds on every engine. NULLs sort last everywhere, MySQL and MariaDB compare text under a collation that ignores accents and case, and SQLite folds ASCII case alone (D41). The dashboard's chart trends are tested on every engine, since each buckets its dates in SQL of its own, and a list's grouping, cursor paging and saved views hold on all four.

### Requests

- Panel requests go through `halogen::testing`: `app.halogen().index::<PostResource>()`, `.store::<PostResource>(FormData::new().set(Post::title, ..))`, `.call_page_action::<SettingsPage, PurgeCache>(())`, and so on. The framework's `assert_inertia().component("Halogen/…")` looks for the page in the host's `resources/js/pages`, so it is never used on a panel page.
- **A list's state is named by the model**: `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, `.filter_relationship(Post::category, id)`. Text names only what no column does: a query filter or a renamed filter (`.filter_named("mine", true)`), or a computed column (`.sort_computed("name", ..)`).
- **One value each** — a group (`group=stage`, or `group=-stage` for descending), sort levels (`sort=-stage,title`), a tab (`tab=spam`), a column's own search (`search_columns[email]=..`) and a cursor (`cursor=..`) — is set with `.query([..])`.
- **A custom filter's form and a query builder's rules** go through `filter_named` as JSON, which it sends as nested keys: `json!({ "min": 5 })` for a form, or the rules, each `{ "constraint", "operator", "value" }`, which a list of objects sends by position as `filter[builder][0]`. An "or" block holds groups that are lists of rules, and a list of lists would send `[]`, so key them by position: `"or": { "0": { "0": rule } }`. An inverse operator ends in `.inverse`, such as `starts_with.inverse`.
- **Paging and selection.** An infinite scroll is read from the page's Inertia metadata: `page().metadata.merge_props` lists the props that merge, and `scroll_props["records"]` gives the `cursor` page name and the next page's cursor, which the next request sends. A client-side table answers with every record and `resource.table.clientSide`, whatever the search. "Select all" then deselecting some is `call_bulk_action_on_matching_except::<R, A>(except_keys, input)`, beside `call_bulk_action_on_matching`.
- **The Views menu's requests** are `save_view::<R>(SavedViewChoice::new(name)..)` (`.as_default()`, `.shared()`, `.layout(..)`), which saves the query that the helpers before it build, `update_view::<R>(&id, SavedViewChanges { .. })` and `delete_view::<R>(&id)`. Each is sent from the list and answered with a redirect back, and another user's view is a `404`. A visit without a query redirects to the user's default view, while the list's own reloads don't. A test of that sends every Inertia header, `X-Inertia`, `X-Inertia-Version` from a page's `page().version`, `X-Inertia-Partial-Component` and `X-Inertia-Partial-Data`, since a partial header alone isn't an Inertia request.
- **Options that the server searches** have their own helpers: `options` for a resource form's select, `filter_options::<R>(filter)` for a relationship filter, and `page_options::<P>(field)` for a relationship select on a page, such as a dashboard's filter.
- **A live field's hook** is tested with `.form_state::<MeetupResource>(data).set(Meetup::venue_id, id)`, plus `.record(key)` for an edit page, and its answer with `assert_set` and `assert_not_set`.
- **A file uploads as the browser sends it**: a `POST /admin/uploads` with `acting_as`, an `accept: application/json` header, the form fields that name its target (`resource` and `field`, with `record` for an edit page and `action` for an action's modal, or `page`) and the file attached through `laravel::http::client::Attachment`, such as `Attachment::fake_image(name, 640, 360)`. A field in a list's items is named by its path, `speakers.headshot`, and one in a builder's blocks with the block's type, `sections.sponsor.logo`. The answer's `token` then takes the file's place in the save, the submit or the run, inside the item for an item's field, with the upload's cookies (`with_cookies_from`). Fake the disk first with `storage::fake("local")` or `storage::fake("public")`; the uploads that wait for a save are under `halogen-tmp`.
- **An export** starts with `export::<R>()`, or with `export_with::<R>(ExportChoice::new()..)` for what the dialog picks: `columns`, `format` and `keys`. **An import** sends its file with `import::<R>(file, ImportMapping::new().column(..))`, where the file is CSV text, CSV bytes in another encoding, or a workbook's bytes. `export_rows`, `export_rows_with` and `import_row` check what an export or an import does with its rows, without a file or a queue.
- **A form submission** that should redirect back with the error bag needs `.submitted_from(page)`; without it, a validation error answers 422 JSON. The session lives in memory, so `.with_cookies_from(&response)` carries it to the next request.
- **A denial** comes from a role (`User::factory().role(Role::Viewer)`, `staff(Role::Contributor)`) or from a rule on the record, never from an email address.

### Assertions

- `assert_halogen()` on one of Halogen's own pages reads its props as the props type of its `PageComponent` and denies unknown keys, so a prop renamed on either side fails the test that reads the page. A custom page's own props go unchecked.
- Where `AssertableHalogenPage` has a typed helper, it wins over `equals` on a prop path:
  - `.resource::<PostResource>()` types the page by its resource, for `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])`;
  - an action's assertions are typed by the action: `assert_record_action_disabled::<MarkAsSpam>(id, Some(..))`, `assert_page_action_visible::<PurgeCache>()` on a schema page, a custom page or a dashboard, and `assert_action_halted()`;
  - a widget's are typed by the widget, on whichever page places it: `assert_widget_visible`, `assert_widget_hidden`, and `widget_data::<PostsPerWeek>().await`, its data typed by its content;
  - a list's saved views read as the schema's types: `saved_views()` gives the menu's `SavedViews` (its `views` and `can_share`), `saved_view(name)` one `SavedView` with its `id`, `state`, `shared`, `is_default` and `is_own`, and `assert_saved_view_missing(name)` checks that the user may not apply it.
- `equals`, `has_count` and `missing` cover what no helper does, such as a component's own props, `panel.timezone`, a list's `groups`, `query.group`, `query.sort` and `query.searchColumns`, a custom filter's `filterIndicators`, and `resource.table.infiniteScroll` or `resource.table.clientSide`.
- `assert_schema_snapshot::<PostResource>(&user, role)` pins a resource's form and table as one role sees them.
- An async feature, such as write events, broadcasts or queued work, is asserted through its fake-based helper: `assert_write_event`, `assert_security_event`, `assert_database_notification_sent`, `assert_export_queued` and `assert_import_queued`.
- A failed assertion prints the page's status, message, component and URL first; read those lines before the props.

### Time and data

- A test that counts within a window, such as a per-minute throttle, freezes the clock first with `app.freeze_time()`, so that a slow run can't cross into the next minute. `a_writer_uploads_at_most_sixty_files_a_minute` sends its 61 uploads that way.
- A test of dates sets the panel's zone or the staff member's own (`timezone` on the user), and never depends on the machine's. The demo's panel is on `Asia/Ho_Chi_Minh`, and a date group's days follow the viewer's zone, as the comment queue's test shows for a moderator in Hanoi and one in Berlin.
- A factory's emails are random and may match a search term, so a search test sets the emails of its records.

## E2E

`examples/demo/e2e` is the `@playwright/test` workspace, and Playwright runs from that directory. The E2E section of `examples/demo/README.md` explains how to build the demo, give it an `APP_KEY` (without one, every request answers 400) and run the scenarios, and lists every scenario.

### Running

- Run against a database made for the run, never one that the maintainer or another agent uses, on a free port from 8001 up, which `E2E_PORT` sets.
- `DATABASE_URL` must be in the environment: the config refuses to start the demo without it, so a run never empties the database of `.env`. Build the demo with the engine's feature first.
- The config runs `migrate:fresh --seed --force`, serves the demo with `QUEUE_CONNECTION=sync` and no Node on its `PATH`, and writes the server's stderr, where the `log` mailer leaves its links, to `SERVER_LOG`. `BASE_URL` points the scenarios at a demo that already serves instead, which needs a fresh seed and its stderr in `SERVER_LOG`.
- The demo serves the bundle that `halogen-react` embeds from `crates/halogen-react/dist`, with its own compiled theme in place of the renderer's stylesheet. A scenario sees a change to `packages/core` or `packages/react` only after `npm run build`, `npm --prefix examples/demo run build:theme` and a build of the demo.

### A project per renderer

`playwright.config.ts` builds its projects from its list of renderers, `['react']`. Each renderer gets a server of its own, the first on `E2E_PORT` and each next one on the following port, and two projects named after it:

- one runs `visual.spec.ts`, comparing the pages with their baselines through `toHaveScreenshot`. Its browser is Playwright's Linux image, which `run-server` serves from Docker 1000 ports above `E2E_PORT`; the config starts and stops the container, so Docker must be running. The baselines come from the image's arm64 build, which an Apple silicon Mac and CI's arm64 runner render alike;
- the other runs the remaining scenarios in the local headless Chromium.

Each renderer keeps its baselines under `__screenshots__/{projectName}/`, React's in `__screenshots__/react/`. `--project=react` runs both of a renderer's projects; write it with `=`, since a bare `--project` takes the file filters after it as project names. A file filter picks the project too, so `npx playwright test visual.spec.ts` runs the screenshots alone.

- A scenario about one renderer's internals carries that renderer's ID as a tag, `{ tag: '@react' }`, and the other renderers' projects leave it out through `grepInvert`. Every other scenario runs in every renderer's project, the axe checks and the scenarios of the `data-halogen-*` hooks included, and so does the Redirects notice, a custom element.
- The `renderer` fixture of `support.ts` hands a scenario its project's renderer ID, for paths such as `/vendor/halogen-${renderer}/`.

### Screenshots

The screenshots run first, on the seed as it stands. They cover the login and forgot-password pages, the dashboard with its Days and Section filters, its stats with their comparisons and links and its pending comments' table, the posts list with its grid of filters and its stacked weekly chart, the post form with its rich editor's toolbar, post 1's View page with its Preview action, the subscribers list, the Publish modal and the delete confirmation, in light and dark mode, at 390 and 834 px with touch and at 1440 px.

Before each comparison, `settle` waits for the page's deferred props, scrolls every part that still shows a skeleton into view, since a chart and a relation manager load once they are shown, and scrolls back to the top once none is left. The seed dates its records from the day of the run, so whatever shows a date or follows the calendar would change the images from one day to the next:

- each `<time>` is masked, and `visual.css` holds it at one width, so the mask covers the same box and the layout around it keeps still;
- the audience's monthly growth and the month's writer fees are masked;
- a chart's axis labels are hidden rather than masked, because a mask's box would follow their width and so the day of the run: `visual.css` sets `visibility: hidden` on the renderer contract's `data-halogen-chart-labels` hook, which every renderer puts on each label of a chart's category axis, and which keeps their room. The daily and weekly charts count back from the day of the run, so their marks stay in the images.

A modal is compared alone, without the page behind it. The zone is UTC, the locale US English and motion reduced, so the charts draw at once, and the context bypasses the CSP, which would refuse the style element that applies `visual.css` (`csp.spec.ts` covers the policy).

A change meant to alter the look takes the baselines again with `npx playwright test visual.spec.ts --update-snapshots`, or React's alone with `--project=react`, and every image is looked at before it is committed. A move of code that changes nothing visible leaves every baseline as it was.

### Selectors and the lint

- Find elements by role, label and text (`getByRole`, `getByLabel`, `getByText`), as a user and assistive technology do. A `data-halogen-*` hook is a selector only where the hook itself is what the scenario checks. Never use `data-slot`, a lucide class, an element name or any other CSS selector: each belongs to one renderer's markup.
- `eslint-plugin-playwright`'s `playwright/no-raw-locators` enforces this through oxlint's JS plugins (`jsPlugins` in `examples/demo/e2e/.oxlintrc.json`), in the E2E workspace's `check`, and so in the root `npm run check` and in CI. The hooks it allows are listed beside the rule; a hook that a scenario needs joins that list, and the rule is never disabled in a file.
- `support.ts` holds the finders by role that several scenarios share: `navigation(page)`, the sidebar's navigation; `toast(page, text)`, a toast in the region of toasts; `records(table)`, the rows of a table's records; `columnHeaders(table)`, the headers under a table's column groups; and `cards(page, name)`, the cards of a list that shows its records as cards.

### Writing a scenario

- The scenarios share one seed and run one at a time. A scenario reads the seed's records, creates what it changes under names unique to the run (the `run` fixture), counts from what it read, and saves a seeded record only unchanged, so the set passes in any order. Data that a scenario needs belongs in the deterministic seed, where the domain explains it.
- Each scenario opens with a comment on what it covers and what it changes.
- `support.ts` holds `test` with its `errors`, `run` and `renderer` fixtures, `expect`, `logIn`, the finders above and `audit`:
  - the `errors` fixture fails a test on any console error, uncaught exception or request to a Vite dev server, and a test allows the errors that it causes on purpose with `errors.allow(/…/)`;
  - `audit` runs axe against WCAG 2.2 A and AA, the target-size rule among them, and fails on serious or critical findings. axe opens a page of its own, so audit the pages of a `browser.newContext()` and never those of `browser.newPage()`.
- A chart, a relation manager and a View page's lazy entries load once they scroll into view, so a scenario scrolls the widget's region into view (`scrollIntoViewIfNeeded`) before it waits for the drawing, as `dashboard.spec.ts` does.
- axe has no rule for non-text contrast, so `accessibility.spec.ts` measures every field's boundary and every focus ring at 3:1, and every control's target at 24 px, or 44 px under a coarse pointer.
- A Vietnamese user's panel speaks Vietnamese, so a scenario that logs one in reads its labels from `examples/demo/resources/lang/halogen/vi.json`.
- A failed scenario leaves its trace in `test-results/` (`npx playwright show-trace`), and a failed screenshot leaves the expected, actual and diff images beside it.

## Safety

The maintainer works on this machine alongside the agents (`AGENTS.md`, Working on the repo).

- Stop only what you started. `~/Workspaces/laravel-rust` may run `npm run dev` on port 8000 under `concurrently --kill-others`, where killing one process kills them all.
- Write only to databases that you created, such as a `halogen_demo` of your own or one named for your E2E run, and never to `laravel`.

## Lane checklist

1. Unit tests for the pure logic, and a compile-fail case for every type bound that the lane adds.
2. A feature test in the demo's domain area for each behaviour, with its denials and invalid input. A behaviour of the renderer contract that the demo has no place for gets a test with the fixture renderer among `halogen`'s tests.
3. An async feature ships with its fake-based assertion in `halogen::testing` (D35), and a feature that a page shows ships with the typed assertion that a host's test needs for it.
4. A component or a page that a renderer draws passes the corpus or the element cases through `@halogenhq/conformance`, with Vitest for what the renderer adds.
5. An E2E scenario, or a step in one, for behaviour that the browser decides, found by role, label and text, and the baselines taken again for a change of look.
6. The generated schema types, the corpus, the schema snapshots, `crates/halogen-react/dist`, the demo's theme and the doctests are up to date, every Rust sample is marked as its own crate, and the whole suite passes: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, then `npm run check`, `npm run types:check`, `npm test` and `npm run build` from the root.
7. The user docs page that owns the feature is rewritten whole (`AGENTS.md`, User docs and skills), and the demo's coverage map gives the feature's place.
