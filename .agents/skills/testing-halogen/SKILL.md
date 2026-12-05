---
name: testing-halogen
description: Tests Halogen changes — unit tests, compile-fail (trybuild) tests, the schema's generated types and corpus, feature tests in the examples/demo host app against PostgreSQL, MySQL, MariaDB and SQLite, and headless-browser E2E on a private port — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

The framework's test API (`#[laravel::test]`, `acting_as`, factories, fakes, `freeze_time`) is in `testing-laravel-rust-apps`. Halogen's own helpers, `halogen::testing`, are documented in `crates/halogen/docs/testing.md`. What to test, and where, follows `AGENTS.md` (Code style).

## Levels

| Level | Where | Command |
|---|---|---|
| Unit | `#[cfg(test)]` in `crates/*/src/**` | `cargo test --workspace` |
| Compile-fail | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs` (`trybuild`) | `cargo test -p halogen -p halogen-macros --test ui` |
| Schema types | `crates/halogen-schema/src/typescript.rs` writes `packages/react/src/types/schema.gen.ts` | `cargo test -p halogen-schema` |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` writes `crates/halogen-schema/fixtures/components/v{VERSION}` from the builders; `packages/react/src/corpus.test.tsx` renders every version with axe | `cargo test -p halogen --test corpus`, `npm --prefix packages/react test -- corpus` |
| Docs | `crates/halogen/tests/docs.rs` checks the guide's links and anchors, and that each row of the demo's coverage map links its page; `examples/demo/src/docs.rs` compiles the samples of the guide, the READMEs and the bundled agent skill as doctests | `cargo test -p halogen --test docs`, `cargo test -p halogen-demo --doc` |
| Feature | `examples/demo/tests/<area>/`, in the feature's domain area | `cargo test -p halogen-demo`, or one area with `--test posts` |
| Other databases | The whole feature suite on MySQL, MariaDB or SQLite, which CI's `databases` job runs on each engine's oldest and newest supported release, with an E2E smoke | `cargo test -p halogen-demo --no-default-features --features mysql` with a `mysql://` or `mariadb://` `DATABASE_URL`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | `packages/react`, with the tokens' contrast in `src/tests/tokens.test.ts` | `npm --prefix packages/react run types:check` and `npm --prefix packages/react test` (Vitest) |
| E2E | `examples/demo/e2e`, headless Chromium against the served demo, and screenshot baselines from Playwright's Linux image | below |

- The generated files rewrite themselves when stale and fail the test, so a second run passes; commit what they wrote. A frozen corpus file only fails: the change broke a released schema (`crates/halogen-schema/src/corpus.rs`).
- Compile-fail snapshots carry the compiler's and laravel-rust's wording. Bless them with `TRYBUILD=overwrite` on the toolchain that `.github/workflows/tests.yml` pins for its `minimum` leg and the committed `Cargo.lock`. CI compares them on that leg only; `HALOGEN_SKIP_COMPILE_FAIL=1` skips them elsewhere.
- `tokens.test.ts` reads the Precision tokens from `src/css/app.css` and measures each pair with culori's `wcagContrast`: 4.5:1 for text, 3:1 for boundaries, focus rings and chart marks, in light and dark. Give a token a value that passes rather than loosening the test.

## Feature tests in the reference app

The demo is The Forge, the reference app (`AGENTS.md`, Demo). `examples/demo/README.md` has its domain, its seeded logins, its layout and the coverage map.

- **Layout:** each domain area (`posts`, `comments`, `taxonomy`, `events`, `audience`, `staff`, `pages`, `panel`) is a test crate of its own: a directory with a `main.rs` and a file per topic, sharing `tests/support`. `tests/install.rs` runs `halogen:install` and the generators on the skeleton in `tests/fixtures`.
- **Placement:** test a feature on the record where the coverage map places it, in that area's crate. `halogen-components` says how to find or add the place.
- **Databases:** the feature tests need `DATABASE_URL`, PostgreSQL's unless a Cargo feature picks another driver. `refresh_database` gives each test its own database (`<name>_1`, `<name>_2`, …), so they run in parallel and never touch the database they were pointed at; on SQLite each test builds an in-memory database instead, since the file copies lock each other in parallel (U31).
- **Engines:** a test that compares an order or a search result must hold on every engine. NULLs sort last everywhere, but MySQL and MariaDB compare text through an accent- and case-insensitive collation, and SQLite folds ASCII case only (D41).
- **Denials** come from a role (`User::factory().contributor()`) or a rule on the record.
- **Fixtures:** a resource defined in a test only covers misuse that must fail at boot, a hostile configuration, a race or a security opt-out. Anything else belongs in the domain.
- **Requests:** use `halogen::testing`, never the framework's `assert_inertia().component("Halogen/…")`, which looks for the page in the host's `resources/js/pages`. Name the table's state by the model, as `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)` and `.filter_relationship(Post::category, id)`; text names only what no column names, a query filter or a renamed one (`.filter_named("mine", true)`) and a computed column (`.sort_computed("name", ..)`). A live field's hook runs through `.form_state::<MeetupResource>(data).set(Meetup::venue_id, id)`, with `.record(key)` for an edit page, and its answer through `assert_set` and `assert_not_set`. A form submission that should redirect back with the error bag needs `.submitted_from(page)`; without it, validation answers 422 JSON. The session is in memory, so carry it across requests with `.with_cookies_from(&response)`.
- **Assertions:** assert with the typed helpers of `AssertableHalogenPage` rather than `equals` on a prop's path, wherever one exists: `.resource::<PostResource>()` and then `.assert_table_column_exists(Post::title)` or `.assert_has_form_errors([Post::title])`, the action assertions typed by the action (`assert_record_action_disabled::<MarkAsSpam>(id, Some(..))`, `assert_action_halted()`), the widget assertions typed by the widget (`widget_data::<PostsPerWeek>().await`), and `import_row` and `export_rows` for what an import or an export does with its rows. `equals` stays for what no helper covers, such as a component's own props. A failed assertion prints the page's status, message, component and URL first, so read its first lines before its props.
- **Time:** a test that counts within a window, such as a per-minute throttle, freezes the clock with `app.freeze_time()` first, so that a slow run can't cross into the next minute: `a_writer_uploads_at_most_sixty_files_a_minute` sends its 61 uploads that way. A test of dates in the panel's zone sets the zone, or the staff member's, rather than relying on the machine's.
- **Search:** factory emails are random and can match a search term, so a search test sets its records' emails.

## E2E

`examples/demo/e2e` is a `@playwright/test` package. The E2E section of `examples/demo/README.md` says how to build the demo, give it an `APP_KEY` and run the scenarios, and lists them. Without an `APP_KEY` every request gets 400.

- Run them against a database you created for the run, never one another agent or the maintainer uses, and on a free port from 8001 up with `E2E_PORT`. `DATABASE_URL` must be in the environment: the config refuses to start the demo without it, so a run never empties the database of `.env`. Build the demo with the engine's feature first. The config runs `migrate:fresh --seed --force`, serves the demo with `QUEUE_CONNECTION=sync`, and writes its stderr, where the `log` mailer writes links, to `SERVER_LOG`.
- The config has two projects. `visual` (`visual.spec.ts`) compares Precision's pages with the baselines in `__screenshots__/` through `toHaveScreenshot`, in a browser that Playwright's Linux image serves from Docker with `run-server`, on the port 1000 above `E2E_PORT`; the config starts the container and stops it with the run, so Docker must be running. The baselines are the image's arm64 build's, which an Apple silicon Mac and CI's arm64 runner render alike. `chromium` runs every other scenario in the local headless Chromium. Pass a project as `--project=chromium`, since a bare `--project` takes the file filters after it for project names.
- The screenshots run first, on the seed as it is. The seed dates its records from the day of the run, so the visual scenarios mask every `<time>`, a chart's dates and what follows the calendar, hold each `<time>` at one width, compare a modal alone, pin the zone to UTC and the locale to US English, and draw the charts without motion. A change that is meant to change the look writes the baselines again with `npx playwright test --project=visual --update-snapshots`; look at each one before committing it.
- The demo loads its compiled theme in place of Halogen's stylesheet, so a scenario sees a change to `packages/react`'s classes only once `npm --prefix examples/demo run build:theme` has run.
- The scenarios share one seed and run one at a time. A scenario reads the seed's records, creates what it changes under names unique to the run (the `run` fixture of `support.ts`), counts relative to what it read and saves a seeded record only unchanged, so the set passes in any order. Data a scenario needs goes into the deterministic seed, where the domain explains it.
- Each scenario says at its top what it covers and what it changes. `support.ts` holds `test` with its `errors` and `run` fixtures, `expect`, `logIn` and `audit`. The `errors` fixture fails a test on any console error, uncaught exception or request to a Vite port; a test allows the ones it causes on purpose with `errors.allow(/…/)`. `audit` runs axe against WCAG 2.2 A and AA, its target-size rule included, and fails on serious or critical findings; axe opens a page of its own, so audit pages of a `browser.newContext()`, never `browser.newPage()`. axe has no rule for non-text contrast, so `accessibility.spec.ts` measures every field's boundary and every focus ring at 3:1 itself, and every control's target at 24 px, or 44 px on a coarse pointer.
- A Vietnamese user's panel is in Vietnamese, so a scenario that logs one in reads its labels from `examples/demo/resources/lang/halogen/vi.json`.
- A failed scenario keeps its trace in `test-results/` (`npx playwright show-trace`), and a failed screenshot keeps the expected, actual and diff images beside it.

## Safety

The maintainer works in parallel on the same machine (`AGENTS.md`, Working on the repo).

- Stop only the processes you started. `~/Workspaces/laravel-rust` may be running `npm run dev` on port 8000 under `concurrently --kill-others`, so killing one of its processes kills them all.
- Write only to databases you created, such as `halogen_demo` or the one `HALOGEN_DATABASE_URL` names, never to `laravel`.

## Lane checklist

1. Unit tests for pure logic, and a compile-fail case for each type bound the lane adds.
2. A feature test in the demo's domain area for each behaviour, with its denials and its invalid input.
3. An async feature ships its assertion in `halogen::testing`, built on the framework's fakes (D35), and a feature that a page shows ships the typed assertion that a host's test needs to check it.
4. An E2E scenario, or a step in one, for behaviour the browser decides, and baselines written again for a change of look.
5. The generated schema types, the corpus, `dist`, the demo's theme and the doctests are current, and the whole suite passes: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `npm --prefix packages/react run check`, `types:check`, `test` and `build`.
6. Docs: rewrite the user docs page(s) the feature belongs to, whole, per AGENTS.md (User docs and skills).
