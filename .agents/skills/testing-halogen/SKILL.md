---
name: testing-halogen
description: Tests Halogen changes — unit tests, compile-fail (trybuild) tests, the renderer contract with the fixture renderer and assert_renderer_conforms, the schema's generated types, the schema corpus and the element cases that @halogenhq/conformance runs through each renderer's mount, the docs' compiled samples, feature tests with the typed halogen::testing helpers in the examples/demo host app against PostgreSQL, MySQL, MariaDB and SQLite, and headless-browser E2E by renderer project with screenshot baselines and the selector lint on a private port — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

Three sources cover the APIs a test uses:

- `testing-laravel-rust-apps`: the framework's test API (`#[laravel::test]`, `acting_as`, factories, fakes, `freeze_time`);
- `crates/halogen/docs/testing.md`: Halogen's own helpers in `halogen::testing`;
- `AGENTS.md` (Code style): what to test, and where.

## Levels

The npm commands run from the repository's root, whose workspaces are `packages/*`, `examples/demo` and `examples/demo/e2e`, installed with one `npm ci` from the root lock file.

| Level | Where | Command |
|---|---|---|
| Unit | `#[cfg(test)]` in `crates/*/src/**` | `cargo test -p <crate> --lib <name>` |
| Compile-fail | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs` (`trybuild`) | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | `crates/halogen/tests/renderer.rs` and `custom_page_actions.rs` boot panels with the fixture renderer of `crates/halogen/tests/support/renderer/` (a static bundle, never offered to hosts) and the element modules of `support/elements/`; `crates/halogen-react/tests/conforms.rs` runs `assert_renderer_conforms::<React>()` on the real bundle | `cargo test -p halogen --test renderer`, `cargo test -p halogen-react --test conforms` |
| Schema types | `crates/halogen-schema/src/typescript.rs` writes `packages/core/src/schema.gen.ts`: the schema's types, `PageComponent` and each page's props | `cargo test -p halogen-schema` |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` writes `packages/conformance/corpus/v{VERSION}` from the builders, and `crates/halogen-schema/src/corpus.rs` checks the frozen versions against `v{n}.sha256`; each renderer renders every version through `runCorpus` | `cargo test -p halogen --test corpus`, `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | `@halogenhq/conformance`'s `runElements` mounts the framework-free fixtures of `packages/conformance/elements/`, one custom element per kind, in the places each renderer hosts them | `npm test --workspace @halogenhq/react -- corpus` |
| Docs | `crates/halogen/tests/docs.rs` checks the guide's links and anchors, that no Rust sample is ignored, and that each coverage-map row links its page; `examples/demo/src/docs.rs` compiles the samples of the guide, the READMEs and the bundled agent skill as doctests | `cargo test -p halogen --test docs`, `cargo test -p halogen-demo --doc` |
| Feature | `examples/demo/tests/<area>/`, in the feature's domain area | `cargo test -p halogen-demo`, or one area with `--test posts` |
| Other databases | The whole feature suite on MySQL, MariaDB or SQLite; CI's `databases` job runs it on each engine's oldest and newest supported release, with an E2E smoke | `cargo test -p halogen-demo --no-default-features --features mysql` with a `mysql://` or `mariadb://` `DATABASE_URL`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | Vitest in `packages/core` (with no UI framework in its resolution, the tokens' contrast included) and `packages/react`; `tsc` in every workspace, which also runs `packages/react/src/lib/pages.test-d.ts`, the proof that the React page map has every `PageComponent` | `npm test`, `npm run types:check`, or one workspace with `--workspace @halogenhq/core` |
| Checks | `npm run check`: the neutrality gate (`neutrality:check`), then each workspace's `check`, the E2E's selector lint among them | `npm run check` |
| E2E | `examples/demo/e2e`: headless Chromium against the served demo, a project per renderer, plus screenshot baselines from Playwright's Linux image | see E2E below |

## The renderer contract and the conformance suite

- **The fixture renderer** proves that `halogen` assumes nothing of React: `halogen`'s tests boot a panel with it, serve its bundle at `/vendor/halogen-fixture/`, check the root view and an import map with Halogen's neutral specifiers and the fixture's alone, and fail the boot, naming the cause, without a renderer, with another schema version, and with a bundle that lacks a contract file. A custom page's header actions are tested there too, for an element's page and a renderer's page alike. Change the fixture's bundle only when the contract changes.
- **`@halogenhq/conformance`** is framework-free, after Refine's `@refinedev/ui-tests`. A renderer binds it in one Vitest file, `packages/react/src/corpus.test.tsx` for React, which passes its `mount` (the components its pages render a scene with) to `runCorpus` and `runElements`. Both click with `@testing-library/dom`'s `fireEvent`, query by role, label and text, and fail on a console error or an axe violation at WCAG 2.2 A or AA.
- **`runCorpus`** registers one test per case of every corpus version, so a renderer keeps rendering schema N-1, and checks that the renderer pins its lucide package at the schema's icon release (`LUCIDE_VERSION`).
- **`runElements`** checks the element contract of `packages/core/src/elements.ts` on each kind: a field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value, and leaving it (`focusout`) sends a live field's state; a column's and an entry's value show; a widget's and a render hook's props arrive; a page's `halogen-layout` sets its title, and its header shows the actions from its props, whose modal opens and runs.
- **The neutrality gate** fails on the words `react`, `tsx`, `jsx`, `vue` or `svelte` in `halogen`'s sources, tests, views and messages, `halogen-schema`, `halogen-macros`, `packages/core` and `packages/conformance`, and on a UI framework in core's or conformance's dependencies; oxlint's `no-restricted-imports` refuses a framework import there. Test data in those places takes other words.

## Generated files and snapshots

- **Generated types, corpus and schema snapshots.** `schema.gen.ts`, the corpus and the demo's `tests/snapshots/<slug>.<role>.json` rewrite themselves when stale and fail the test, so a second run passes. Review the diff and commit what they wrote. A frozen corpus file never rewrites itself: when it fails, the change broke a released schema (`crates/halogen-schema/src/corpus.rs`).
- **Compile-fail snapshots** carry the compiler's and laravel-rust's wording. Bless them with `TRYBUILD=overwrite` on the toolchain that `.github/workflows/tests.yml` pins for its `minimum` leg, with the committed `Cargo.lock`. CI compares them on that leg only; `HALOGEN_SKIP_COMPILE_FAIL=1` skips them elsewhere.
- **Token contrast.** `packages/core/src/tokens.test.ts` reads the Precision tokens from `packages/core/css/tokens.css` and measures each pair with culori's `wcagContrast`: 4.5:1 for text, 3:1 for boundaries, focus rings and chart marks, in light and dark. When it fails, give the token a value that passes; never loosen the test.
- **The renderer's bundle and the demo's theme.** A change to `packages/core` or `packages/react` rebuilds `crates/halogen-react/dist` with `npm run build` and the demo's theme with `npm --prefix examples/demo run build:theme`, and commits both: CI fails when either drifts, and the demo's tests and E2E load them.

## Feature tests in the reference app

The demo is The Forge, the reference app (`AGENTS.md`, Demo). `examples/demo/README.md` describes its domain, its seeded logins, its layout and its coverage map, whose "Test helpers" table names the area that uses each `halogen::testing` helper.

### Where a test goes

- Each domain area (`posts`, `comments`, `taxonomy`, `events`, `audience`, `staff`, `pages`, `panel`) is its own test crate: a directory with a `main.rs` and a file per topic, sharing `tests/support` (`staff(Role::Editor)`, `draft`, `new_post`, …).
- `tests/smoke` walks every resource the staff run with `assert_resource_smoke`: each resource as the `Role` that runs it, and refused to the roles its policy keeps out. Add a resource there when the demo gains one.
- `tests/install.rs` runs `halogen:install` and the generators on `halogen-react`, `make:halogen-theme` included, on the skeleton in `tests/fixtures`.
- `tests/panel/plugins.rs` runs `assert_plugin_conforms` on the Redirects plugin with `React`; its notice is a custom element, so it conforms with every renderer.
- Test a feature on the record where the coverage map places it, in that area's crate. `halogen-components` explains how to find or add the place. A test that uses a `halogen::testing` helper for the first time adds the helper to the "Test helpers" table.
- A resource defined in a test is only a fixture of misuse that must fail at boot, a hostile configuration, a race or a security opt-out. Everything else belongs in the domain; what the demo has no honest place for is tested in `halogen`'s own tests, as a custom page's header actions are.

### Databases and engines

- The feature tests need `DATABASE_URL`: PostgreSQL's, unless a Cargo feature picks another driver.
- `refresh_database` gives each test its own database (`<name>_1`, `<name>_2`, …), so tests run in parallel and never touch the database `DATABASE_URL` names. On SQLite each test builds an in-memory database instead, because the file copies lock each other in parallel (U31).
- A test that checks an order or a search result must hold on every engine. NULLs sort last everywhere, but MySQL and MariaDB compare text through an accent- and case-insensitive collation, and SQLite folds ASCII case only (D41).

### Requests

- Make panel requests with `halogen::testing` (`app.halogen().index::<PostResource>()`, `.store::<PostResource>(FormData::new().set(Post::title, ..))`, `.call_page_action::<SettingsPage, PurgeCache>(())`, …). Never use the framework's `assert_inertia().component("Halogen/…")`, which looks for the page in the host's `resources/js/pages`.
- Name a table's state by the model: `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, `.filter_relationship(Post::category, id)`. Use text only where no column names the thing: a query filter or a renamed filter (`.filter_named("mine", true)`), or a computed column (`.sort_computed("name", ..)`).
- Test a live field's hook with `.form_state::<MeetupResource>(data).set(Meetup::venue_id, id)`, adding `.record(key)` for an edit page, then check its answer with `assert_set` and `assert_not_set`.
- A form submission that should redirect back with the error bag needs `.submitted_from(page)`; without it, a validation error answers 422 JSON. The session is in memory, so carry it to the next request with `.with_cookies_from(&response)`.
- Denials come from a role (`User::factory().role(Role::Viewer)`, `staff(Role::Contributor)`) or from a rule on the record, never from an email address.

### Assertions

- Reading one of Halogen's own pages with `assert_halogen()` deserializes its props into its `PageComponent`'s props type with unknown keys denied, so a prop renamed on either side fails the test that reads the page. A custom page's own props aren't checked.
- Prefer the typed helpers of `AssertableHalogenPage` over `equals` on a prop path wherever one exists:
  - `.resource::<PostResource>()` types the page by the resource, then `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])`;
  - action assertions are typed by the action: `assert_record_action_disabled::<MarkAsSpam>(id, Some(..))`, `assert_page_action_visible::<PurgeCache>()` on a schema or custom page, `assert_action_halted()`;
  - widget assertions are typed by the widget: `widget_data::<PostsPerWeek>().await`;
  - `import_row` and `export_rows` check what an import or an export does with its rows.
- Keep `equals` for what no helper covers, such as a component's own props or `panel.timezone`.
- `assert_schema_snapshot::<PostResource>(&user, role)` pins what one role may see of a resource's form and table.
- An async feature (write events, broadcasts, queued work) is asserted through its fake-based helper: `assert_write_event`, `assert_security_event`, `assert_database_notification_sent`, `assert_export_queued`, `assert_import_queued`.
- A failed assertion prints the page's status, message, component and URL first. Read those lines before the props.

### Time and data

- A test that counts within a window, such as a per-minute throttle, freezes the clock with `app.freeze_time()` first, so a slow run can't cross into the next minute. `a_writer_uploads_at_most_sixty_files_a_minute` sends its 61 uploads that way.
- A test of dates sets the panel's zone or the staff member's own (`timezone` on the user) and never relies on the machine's. The demo's panel is on `Asia/Ho_Chi_Minh`.
- Factory emails are random and can match a search term, so a search test sets its records' emails.

## E2E

`examples/demo/e2e` is a `@playwright/test` workspace. The E2E section of `examples/demo/README.md` explains how to build the demo, give it an `APP_KEY` and run the scenarios, and lists them. Without an `APP_KEY` every request answers 400. Run Playwright from `examples/demo/e2e`.

### Running

- Run against a database you created for the run, never one that another agent or the maintainer uses, on a free port from 8001 up set with `E2E_PORT`.
- `DATABASE_URL` must be in the environment: the config refuses to start the demo without it, so a run never empties the database of `.env`. Build the demo with the engine's feature first.
- The config runs `migrate:fresh --seed --force`, serves the demo with `QUEUE_CONNECTION=sync` and without Node on its `PATH`, and writes the server's stderr, where the `log` mailer writes links, to `SERVER_LOG`.
- The demo serves the renderer's bundle that `halogen-react` embeds from `crates/halogen-react/dist`, and its own compiled theme in place of the renderer's stylesheet, so a scenario sees a change to `packages/core` or `packages/react` only after `npm run build`, `npm --prefix examples/demo run build:theme` and a build of the demo.

### Projects by renderer

`playwright.config.ts` builds its projects from its list of renderers, `['react']`, each with its own server (the first on `E2E_PORT`, the next on the port after) and two projects named by the renderer's ID:

- one runs `visual.spec.ts`, comparing Precision's pages with the baselines through `toHaveScreenshot`. Its browser is Playwright's Linux image, served from Docker by `run-server` on the port 1000 above `E2E_PORT`; the config starts and stops the container, so Docker must be running. The baselines are the image's arm64 build's, which an Apple silicon Mac and CI's arm64 runner render alike;
- the other runs every other scenario in the local headless Chromium.

Baselines live under `__screenshots__/{projectName}/`, `__screenshots__/react/` for React, so each renderer keeps its own. `--project=react` runs both of a renderer's projects; pass it with `=`, since a bare `--project` takes the file filters after it as project names. A file filter picks the project too: `npx playwright test visual.spec.ts` runs only the screenshots.

- A scenario about one renderer's internals carries its ID as a tag, `{ tag: '@react' }`, and the other renderers' projects leave it out (`grepInvert`). Everything else, the axe checks and the `data-halogen-*` hook scenarios included, runs in every renderer's project. The Redirects notice, a custom element, is checked in every project.
- The `renderer` fixture of `support.ts` gives a scenario its project's renderer ID, for paths such as `/vendor/halogen-${renderer}/`.
- The screenshots run first, on the untouched seed. The seed dates its records from the day of the run, so the visual scenarios mask every `<time>`, a chart's dates and what follows the calendar; hold each `<time>` at one width (`visual.css`); compare a modal alone; pin the zone to UTC and the locale to US English; and reduce motion.
- A change meant to alter the look writes the baselines again with `npx playwright test visual.spec.ts --update-snapshots`. Inspect each image before committing it. A move of the code that changes nothing visible leaves every baseline as it was.

### Selectors and the lint

- Find elements by role, label and text (`getByRole`, `getByLabel`, `getByText`), as a user and assistive technology do. A `data-halogen-*` hook is a selector only where the hook itself is what the scenario checks. No `data-slot`, lucide class, element name or other CSS selector: they belong to one renderer's markup.
- `eslint-plugin-playwright`'s `playwright/no-raw-locators` holds this. It runs through oxlint's JS plugins (`jsPlugins` in `examples/demo/e2e/.oxlintrc.json`) in the e2e workspace's `check`, and so in the root `npm run check` and CI, with the allowed hooks listed beside it. A hook that a scenario needs joins that list; never disable the rule in a file.
- `support.ts` holds the shared finders by role: `navigation(page)`, the sidebar's navigation; `toast(page, text)`, a toast in the region of toasts; `records(table)`, the rows of a table's records.

### Writing a scenario

- The scenarios share one seed and run one at a time. A scenario reads the seed's records, creates what it changes under names unique to the run (the `run` fixture), counts relative to what it read, and saves a seeded record only unchanged, so the set passes in any order. Data a scenario needs goes into the deterministic seed, where the domain explains it.
- Each scenario states at its top what it covers and what it changes.
- `support.ts` holds `test` with its `errors`, `run` and `renderer` fixtures, `expect`, `logIn`, the finders above and `audit`.
  - The `errors` fixture fails a test on any console error, uncaught exception or request to a Vite dev server. A test allows the errors it causes on purpose with `errors.allow(/…/)`.
  - `audit` runs axe against WCAG 2.2 A and AA, the target-size rule included, and fails on serious or critical findings. axe opens a page of its own, so audit pages of a `browser.newContext()`, never `browser.newPage()`.
- axe has no rule for non-text contrast, so `accessibility.spec.ts` measures every field's boundary and every focus ring at 3:1, and every control's target at 24 px, or 44 px on a coarse pointer.
- A Vietnamese user's panel is in Vietnamese, so a scenario that logs one in reads its labels from `examples/demo/resources/lang/halogen/vi.json`.
- A failed scenario keeps its trace in `test-results/` (`npx playwright show-trace`); a failed screenshot keeps the expected, actual and diff images beside it.

## Safety

The maintainer works on the same machine in parallel (`AGENTS.md`, Working on the repo).

- Stop only the processes you started. `~/Workspaces/laravel-rust` may run `npm run dev` on port 8000 under `concurrently --kill-others`, so killing one of its processes kills them all.
- Write only to databases you created, such as `halogen_demo` or the one `HALOGEN_DATABASE_URL` names. Never write to `laravel`.

## Lane checklist

1. Unit tests for pure logic, and a compile-fail case for each type bound the lane adds.
2. A feature test in the demo's domain area for each behaviour, with its denials and its invalid input; behaviour of the renderer contract that the demo has no place for gets a test with the fixture renderer in `halogen`'s tests.
3. An async feature ships its fake-based assertion in `halogen::testing` (D35). A feature that a page shows ships the typed assertion that a host's test needs to check it.
4. A component or page that a renderer draws passes the corpus or the element cases through `@halogenhq/conformance`, with Vitest for what the renderer adds.
5. An E2E scenario, or a step in one, for behaviour the browser decides, found by role, label and text; baselines written again for a change of look.
6. The generated schema types, the corpus, the schema snapshots, `crates/halogen-react/dist`, the demo's theme and the doctests are current, and the whole suite passes: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and from the root `npm run check`, `types:check`, `test` and `build`.
7. The user docs page the feature belongs to is rewritten whole (`AGENTS.md`, User docs and skills), and the demo's coverage map names the feature's place.
