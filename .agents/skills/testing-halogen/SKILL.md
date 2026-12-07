---
name: testing-halogen
description: Tests Halogen changes — unit and compile-fail (trybuild) tests, the renderer contract with the fixture renderer and assert_renderer_conforms, the generated schema types, the schema corpus and the element cases that @halogenhq/conformance runs through each renderer, the docs' compiled samples, feature tests with the typed halogen::testing helpers in The Forge (examples/demo) on PostgreSQL, MySQL, MariaDB and SQLite, the root npm workspace's checks with the neutrality gate, and headless-browser E2E on a private port, with a project per renderer, screenshot baselines whose dates are masked or hidden, and the selector lint — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

A test draws on three sources:

- `testing-laravel-rust-apps` for the framework's test API: `#[laravel::test]`, `acting_as`, factories, fakes and `freeze_time`;
- `crates/halogen/docs/testing.md` for Halogen's own helpers in `halogen::testing`;
- `AGENTS.md`, under Code style, for what to test and where the test goes.

## The npm workspace

The repository's root is one npm workspace over `packages/*` (`@halogenhq/core`, `@halogenhq/conformance`, `@halogenhq/react`), `examples/demo` and `examples/demo/e2e`. One `npm ci` at the root installs all of them from the root lock file, and the root scripts run every workspace's script of the same name:

- `npm run check` runs the neutrality gate (`neutrality:check`) first, then each workspace's `check`, the E2E's selector lint among them;
- `npm run types:check`, `npm test` and `npm run build` run `tsc`, Vitest and the builds;
- `--workspace <name>` narrows any of them to one workspace, such as `npm test --workspace @halogenhq/core`.

## Levels

| Level | Where | Command |
|---|---|---|
| Unit | `#[cfg(test)]` in `crates/*/src/**` | `cargo test -p <crate> --lib <name>` |
| Compile-fail | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs`, through `trybuild` | `cargo test -p halogen -p halogen-macros --test ui` |
| Renderer contract | `crates/halogen/tests/renderer.rs` and `custom_page_actions.rs` boot panels with the fixture renderer of `crates/halogen/tests/support/renderer/`, a static bundle that is never offered to hosts, and with the element modules of `support/elements/`; `crates/halogen-react/tests/conforms.rs` runs `assert_renderer_conforms::<React>()` on the real bundle | `cargo test -p halogen --test renderer`, `cargo test -p halogen-react --test conforms` |
| Schema types | `crates/halogen-schema/src/typescript.rs` writes `packages/core/src/schema.gen.ts`: the schema's types, `PageComponent` and the props of each page | `cargo test -p halogen-schema` |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` writes `packages/conformance/corpus/v{VERSION}` from the builders, `crates/halogen-schema/src/corpus.rs` checks the frozen versions against their `v{n}.sha256`, and each renderer renders every version through `runCorpus` | `cargo test -p halogen --test corpus`, `npm test --workspace @halogenhq/react -- corpus` |
| Element cases | `runElements` of `@halogenhq/conformance` mounts the framework-free fixtures of `packages/conformance/elements/`, one custom element per kind, in each place where a renderer hosts one | `npm test --workspace @halogenhq/react -- corpus` |
| Docs | `crates/halogen/tests/docs.rs` checks the guide's links and anchors, that no Rust sample is ignored, and that each row of the coverage map links its page; `examples/demo/src/docs.rs` compiles the samples of the guide, the READMEs and the bundled agent skill as doctests | `cargo test -p halogen --test docs`, `cargo test -p halogen-demo --doc` |
| Feature | `examples/demo/tests/<area>/`, in the domain area of the feature | `cargo test -p halogen-demo`, or one area with `--test posts` |
| Other databases | The whole feature suite on MySQL, MariaDB or SQLite. CI's `databases` job runs it, with an E2E smoke, on the oldest and the newest supported release of each engine | `cargo test -p halogen-demo --no-default-features --features mysql` with a `mysql://` or `mariadb://` `DATABASE_URL`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | Vitest in `packages/core`, whose resolution holds no UI framework and whose tests include the tokens' contrast, and in `packages/react`; `tsc` in every workspace, which also checks `packages/react/src/lib/pages.test-d.ts`, the proof that React's page map has every `PageComponent` | `npm test`, `npm run types:check` |
| Checks | The neutrality gate, then each workspace's `check` | `npm run check` |
| E2E | `examples/demo/e2e`: headless Chromium against the served demo, with a project per renderer and screenshot baselines from Playwright's Linux image | see [E2E](#e2e) |

## The renderer contract and the conformance suite

- **The fixture renderer** proves that `halogen` assumes nothing of React. `halogen`'s tests boot a panel with it and serve its bundle at `/vendor/halogen-fixture/`. They check the root view and an import map that holds Halogen's neutral specifiers and the fixture's alone, and they check that the boot fails, naming its cause, without a renderer, with a renderer of another schema version, and with a bundle that lacks a contract file. A custom page's header actions are tested there as well, on an element's page and on a renderer's page. The fixture's bundle changes only when the contract does.
- **`@halogenhq/conformance`** is framework-free, after Refine's `@refinedev/ui-tests`. A renderer binds it in one Vitest file, `packages/react/src/corpus.test.tsx` for React, which hands its `mount`, the components that its pages render a scene with, to `runCorpus` and `runElements`. Both click through `@testing-library/dom`'s `fireEvent`, query by role, label and text, or by a `data-halogen-*` hook where the hook is what a case checks, as the chart widgets' `data-halogen-chart-labels` is, and fail on a console error or on an axe violation at WCAG 2.2 A or AA.
- **`runCorpus`** registers a test for every case of every corpus version, so a renderer keeps rendering schema N-1, and checks that the renderer pins its lucide package at the schema's icon release (`LUCIDE_VERSION`).
- **`runElements`** checks the element contract of `packages/core/src/elements.ts` on every kind. A field's label names the element's control, its value arrives as a property, `halogen-change` writes the form's value, and leaving the element (`focusout`) sends a live field's state. A column's and an entry's value show. A widget's and a render hook's props arrive. A page's `halogen-layout` sets its title, and its header shows the actions of its props, whose modal opens and runs.
- **The neutrality gate** fails on the words `react`, `tsx`, `jsx`, `vue` or `svelte` in `halogen`'s sources, tests, views, messages and `Cargo.toml`, in `halogen-schema`, `halogen-macros`, `packages/core` and `packages/conformance`, and on a UI framework among the dependencies of core or conformance. There, oxlint's `no-restricted-imports` also refuses a framework import. Test data in those places uses other words.

## Generated files and snapshots

- **Generated types, corpus and schema snapshots.** `schema.gen.ts`, the corpus and the demo's `tests/snapshots/<slug>.<role>.json` rewrite themselves when stale and fail the test, so the second run passes. Review the diff and commit what they wrote. A frozen corpus file never rewrites itself: when one fails, the change broke a released schema (`crates/halogen-schema/src/corpus.rs`).
- **Compile-fail snapshots** hold the wording of the compiler and of laravel-rust. Bless them with `TRYBUILD=overwrite` on the toolchain that `.github/workflows/tests.yml` pins for its `minimum` leg, with the committed `Cargo.lock`. CI compares them on that leg alone, and `HALOGEN_SKIP_COMPILE_FAIL=1` skips them on the others.
- **Token contrast.** `packages/core/src/tokens.test.ts` reads the Precision tokens of `packages/core/css/tokens.css` and measures each pair with culori's `wcagContrast`, in light and dark: 4.5:1 for text, and 3:1 for boundaries, focus rings and chart marks. When it fails, give the token a value that passes, and never loosen the test.
- **The renderer's bundle and the demo's theme.** A change to `packages/core` or `packages/react` rebuilds `crates/halogen-react/dist` with `npm run build` and the demo's theme with `npm --prefix examples/demo run build:theme`, and commits both. CI fails when either drifts, and the demo's tests and E2E load them.

## Feature tests in the reference app

The demo is The Forge, the reference app (`AGENTS.md`, Demo). `examples/demo/README.md` describes its domain, its seeded logins, its layout and its coverage map, whose "Test helpers" table names the area that uses each `halogen::testing` helper.

### Where a test goes

- Each domain area, `posts`, `comments`, `taxonomy`, `events`, `audience`, `staff`, `pages` and `panel`, is a test crate of its own: a directory with a `main.rs` and a file per topic, sharing `tests/support` (`staff(Role::Editor)`, `draft`, `new_post`, …).
- `tests/smoke` takes every resource that the staff run through `assert_resource_smoke`, each as the `Role` that runs it and refused to the roles that its policy keeps out. A resource added to the demo joins it.
- `tests/install.rs` runs `halogen:install` and the generators for `halogen-react`, `make:halogen-theme` included, on the skeleton in `tests/fixtures`.
- `tests/panel/plugins.rs` runs `assert_plugin_conforms` on the Redirects plugin with `React`. The plugin's notice is a custom element, so it conforms with every renderer.
- A feature is tested on the record where the coverage map places it, in that area's crate; `halogen-components` explains how to find or add the place. A test that uses a `halogen::testing` helper for the first time adds the helper to the "Test helpers" table.
- A resource defined in a test is only a fixture of misuse that must fail at boot, a hostile configuration, a race or a security opt-out. Everything else belongs in the domain. What the demo has no honest place for is tested in `halogen`'s own tests, as a custom page's header actions are.

### Databases and engines

- The feature tests need `DATABASE_URL`, PostgreSQL's unless a Cargo feature picks another driver.
- `refresh_database` gives each test a database of its own (`<name>_1`, `<name>_2`, …), so the tests run in parallel and never touch the database that `DATABASE_URL` names. On SQLite, each test builds an in-memory database instead, because file copies lock each other in parallel (U31).
- A test that checks an order or a search result must hold on every engine. NULLs sort last everywhere, but MySQL and MariaDB compare text through a collation that ignores accents and case, and SQLite folds ASCII case only (D41).

### Requests

- Send panel requests through `halogen::testing`: `app.halogen().index::<PostResource>()`, `.store::<PostResource>(FormData::new().set(Post::title, ..))`, `.call_page_action::<SettingsPage, PurgeCache>(())`, and so on. Never use the framework's `assert_inertia().component("Halogen/…")`, which looks for the page in the host's `resources/js/pages`.
- Name a table's state by the model: `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, `.filter_relationship(Post::category, id)`. Text is only for what no column names: a query filter or a renamed filter (`.filter_named("mine", true)`), or a computed column (`.sort_computed("name", ..)`).
- Test a live field's hook with `.form_state::<MeetupResource>(data).set(Meetup::venue_id, id)`, plus `.record(key)` for an edit page, and check its answer with `assert_set` and `assert_not_set`.
- A form submission that should redirect back with the error bag needs `.submitted_from(page)`; without it, a validation error answers 422 JSON. The session lives in memory, so carry it to the next request with `.with_cookies_from(&response)`.
- A denial comes from a role (`User::factory().role(Role::Viewer)`, `staff(Role::Contributor)`) or from a rule on the record, never from an email address.

### Assertions

- `assert_halogen()` on one of Halogen's own pages reads its props as its `PageComponent`'s props type, with unknown keys denied, so a prop renamed on either side fails the test that reads the page. A custom page's own props aren't checked.
- Wherever `AssertableHalogenPage` has a typed helper, prefer it to `equals` on a prop path:
  - `.resource::<PostResource>()` types the page by the resource, for `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])`;
  - action assertions are typed by the action: `assert_record_action_disabled::<MarkAsSpam>(id, Some(..))`, `assert_page_action_visible::<PurgeCache>()` on a schema or custom page, `assert_action_halted()`;
  - widget assertions are typed by the widget: `widget_data::<PostsPerWeek>().await`;
  - `import_row` and `export_rows` check what an import or an export does with its rows.
- `equals` stays for what no helper covers, such as a component's own props or `panel.timezone`.
- `assert_schema_snapshot::<PostResource>(&user, role)` pins what one role sees of a resource's form and table.
- An async feature, such as write events, broadcasts or queued work, is asserted through its fake-based helper: `assert_write_event`, `assert_security_event`, `assert_database_notification_sent`, `assert_export_queued`, `assert_import_queued`.
- A failed assertion prints the page's status, message, component and URL first; read those lines before the props.

### Time and data

- A test that counts within a window, such as a per-minute throttle, first freezes the clock with `app.freeze_time()`, so a slow run can't cross into the next minute. `a_writer_uploads_at_most_sixty_files_a_minute` sends its 61 uploads that way.
- A test of dates sets the panel's zone or the staff member's own (`timezone` on the user), and never depends on the machine's. The demo's panel is on `Asia/Ho_Chi_Minh`.
- Factory emails are random and can match a search term, so a search test sets its records' emails.

## E2E

`examples/demo/e2e` is the `@playwright/test` workspace. The E2E section of `examples/demo/README.md` explains how to build the demo, give it an `APP_KEY` and run the scenarios, and lists them. Without an `APP_KEY`, every request answers 400. Run Playwright from `examples/demo/e2e`.

### Running

- Run against a database created for the run, never one that another agent or the maintainer uses, on a free port from 8001 up, set with `E2E_PORT`.
- `DATABASE_URL` must be in the environment: the config refuses to start the demo without it, so a run never empties the database of `.env`. Build the demo with the engine's feature first.
- The config runs `migrate:fresh --seed --force`, serves the demo with `QUEUE_CONNECTION=sync` and no Node on its `PATH`, and writes the server's stderr, where the `log` mailer writes its links, to `SERVER_LOG`.
- The demo serves the renderer's bundle that `halogen-react` embeds from `crates/halogen-react/dist`, and its own compiled theme in place of the renderer's stylesheet. A scenario sees a change to `packages/core` or `packages/react` only after `npm run build`, `npm --prefix examples/demo run build:theme` and a build of the demo.

### A project per renderer

`playwright.config.ts` builds its projects from its list of renderers, `['react']`. Each renderer has a server of its own, the first on `E2E_PORT` and each next one on the port after, and two projects named by its ID:

- one runs `visual.spec.ts` and compares the pages with the baselines through `toHaveScreenshot`. Its browser is Playwright's Linux image, which `run-server` serves from Docker on the port 1000 above `E2E_PORT`; the config starts and stops the container, so Docker must be running. The baselines come from the image's arm64 build, which an Apple silicon Mac and CI's arm64 runner render alike;
- the other runs every other scenario in the local headless Chromium.

Each renderer keeps its own baselines, under `__screenshots__/{projectName}/`, so React's are in `__screenshots__/react/`. `--project=react` runs both of a renderer's projects. Write it with `=`, since a bare `--project` takes the file filters after it as project names. A file filter picks the project too: `npx playwright test visual.spec.ts` runs the screenshots alone.

- A scenario about one renderer's internals carries the renderer's ID as a tag, `{ tag: '@react' }`, and the other renderers' projects leave it out through `grepInvert`. Everything else runs in every renderer's project, the axe checks and the scenarios of the `data-halogen-*` hooks included. The Redirects notice, a custom element, is checked in every project.
- The `renderer` fixture of `support.ts` gives a scenario its project's renderer ID, for paths such as `/vendor/halogen-${renderer}/`.

### Screenshots

The screenshots run first in the run, on the seed as it is. The seed dates its records from the day of the run, so what shows a date or follows the calendar would change the images from one day to the next:

- every `<time>` is masked, and `visual.css` holds it at one width, so the mask covers the same box and the layout around it stays;
- the audience's monthly growth and this month's writer fees are masked;
- a chart's axis dates are hidden rather than masked: `visual.css` gives them `visibility: hidden` through the renderer contract's `data-halogen-chart-labels` hook, which every renderer puts on them, and which keeps their place, because a mask's box would follow their width and so the day of the run. The daily and weekly charts count back from the day of the run, so their marks stay in the images.

A modal is compared alone, without the page behind it. The zone is pinned to UTC, the locale to US English, and motion is reduced, so the charts draw at once.

A change meant to alter the look writes the baselines again with `npx playwright test visual.spec.ts --update-snapshots`, or React's alone with `--project=react`. Inspect every image before committing it. A move of code that changes nothing visible leaves every baseline as it was.

### Selectors and the lint

- Find elements by role, label and text (`getByRole`, `getByLabel`, `getByText`), as a user and assistive technology do. A `data-halogen-*` hook is a selector only where the hook itself is what the scenario checks. Never use `data-slot`, a lucide class, an element name or any other CSS selector: they belong to one renderer's markup.
- `eslint-plugin-playwright`'s `playwright/no-raw-locators` enforces this. It runs through oxlint's JS plugins (`jsPlugins` in `examples/demo/e2e/.oxlintrc.json`) in the e2e workspace's `check`, and so in the root `npm run check` and in CI, with the allowed hooks listed beside it. A hook that a scenario needs joins that list; never disable the rule in a file.
- `support.ts` holds the shared finders by role: `navigation(page)`, the sidebar's navigation; `toast(page, text)`, a toast in the region of toasts; `records(table)`, the rows of a table's records.

### Writing a scenario

- The scenarios share one seed and run one at a time. A scenario reads the seed's records, creates what it changes under names unique to the run (the `run` fixture), counts relative to what it read, and saves a seeded record only unchanged, so the set passes in any order. Data that a scenario needs goes into the deterministic seed, where the domain explains it.
- Each scenario states at its top what it covers and what it changes.
- `support.ts` holds `test` with its `errors`, `run` and `renderer` fixtures, `expect`, `logIn`, the finders above and `audit`.
  - The `errors` fixture fails a test on any console error, uncaught exception or request to a Vite dev server. A test allows the errors that it causes on purpose with `errors.allow(/…/)`.
  - `audit` runs axe against WCAG 2.2 A and AA, the target-size rule included, and fails on serious or critical findings. axe opens a page of its own, so audit the pages of a `browser.newContext()`, never `browser.newPage()`.
- axe has no rule for non-text contrast, so `accessibility.spec.ts` measures every field's boundary and every focus ring at 3:1, and every control's target at 24 px, or 44 px on a coarse pointer.
- A Vietnamese user's panel is in Vietnamese, so a scenario that logs one in reads its labels from `examples/demo/resources/lang/halogen/vi.json`.
- A failed scenario keeps its trace in `test-results/` (`npx playwright show-trace`), and a failed screenshot keeps the expected, actual and diff images beside it.

## Safety

The maintainer works on the same machine at the same time (`AGENTS.md`, Working on the repo).

- Stop only the processes you started. `~/Workspaces/laravel-rust` may run `npm run dev` on port 8000 under `concurrently --kill-others`, so killing one of its processes kills them all.
- Write only to databases you created, such as `halogen_demo` or the one that `HALOGEN_DATABASE_URL` names. Never write to `laravel`.

## Lane checklist

1. Unit tests for pure logic, and a compile-fail case for each type bound that the lane adds.
2. A feature test in the demo's domain area for each behaviour, with its denials and its invalid input. Behaviour of the renderer contract that the demo has no place for gets a test with the fixture renderer in `halogen`'s tests.
3. An async feature ships its fake-based assertion in `halogen::testing` (D35), and a feature that a page shows ships the typed assertion that a host's test needs to check it.
4. A component or page that a renderer draws passes the corpus or the element cases through `@halogenhq/conformance`, with Vitest for what the renderer adds.
5. An E2E scenario, or a step in one, for behaviour that the browser decides, found by role, label and text, and baselines written again for a change of look.
6. The generated schema types, the corpus, the schema snapshots, `crates/halogen-react/dist`, the demo's theme and the doctests are current, and the whole suite passes: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace`, then from the root `npm run check`, `npm run types:check`, `npm test` and `npm run build`.
7. The user docs page that the feature belongs to is rewritten whole (`AGENTS.md`, User docs and skills), and the demo's coverage map names the feature's place.
