---
name: testing-halogen
description: Tests Halogen changes — unit tests, compile-fail (trybuild) tests, feature tests in the examples/demo host app against Postgres, and headless-browser E2E on a private port — plus the safety rules around the maintainer's own dev app and database. Use before committing any lane or phase, and when a test fails mysteriously.
---

# Testing Halogen

> Vendored skill `testing-laravel-rust-apps` covers the framework's test API (`#[laravel::test]`, `acting_as`, `assert_inertia`, factories, fakes).

## Levels

| Level | Where | Command |
|---|---|---|
| Unit | `crates/*/src/**` `#[cfg(test)]` | `cargo test --workspace` |
| Compile-fail | `crates/halogen/tests/ui/*.rs`, `crates/halogen-macros/tests/ui/*.rs` (`trybuild`) | `cargo test -p halogen -p halogen-macros --test ui`. Bless with `TRYBUILD=overwrite` on the toolchain that `tests.yml` pins and the committed `Cargo.lock`; CI compares the snapshots on that leg only (`HALOGEN_SKIP_COMPILE_FAIL` skips them elsewhere) |
| Feature | `examples/demo/tests/<area>/`, in the domain area of the feature | `DATABASE_URL=postgres://ngoquocdat@127.0.0.1/halogen_demo cargo test -p halogen-demo` (one area: `--test posts`). Other engines: `--no-default-features --features mysql` with `mysql://` or `mariadb://`, or `--features sqlite` with `sqlite::memory:` (`examples/demo/README.md`) |
| Frontend | `packages/react` | `npm --prefix packages/react run types:check` (plus Vitest for pure logic such as `lib/expr.ts`) |
| Schema corpus (D31) | `crates/halogen/tests/corpus.rs` generates `crates/halogen-schema/fixtures/components/v{VERSION}` from the builders; `packages/react/src/corpus.test.tsx` renders every version with axe; `crates/halogen-schema/src/corpus.rs` holds the rules and the frozen checksums | `cargo test -p halogen --test corpus` (rewrites a stale file and fails; a frozen file only fails), `npm --prefix packages/react test -- corpus` |
| E2E | demo server plus headless Chromium | see below |

`refresh_database` gives each test its own database (`<name>_1`, `<name>_2`, …), so feature tests are safe to run in parallel and never touch the dev database.

## Tests in the reference demo

The demo is the reference app, The Forge (P43, `AGENTS.md`): its newsroom, events and audience use every feature. `examples/demo/README.md` has the domain, the seeded logins and the coverage map.

- **Layout:** each domain area is a test crate of its own, a directory with a `main.rs` and a file per topic, sharing `tests/support`:
  - `posts`: the post form, table, View page, actions, scoping by role, uploads, conflicts, write events, notifications, widgets and relation managers;
  - `comments`: the moderation queue, its form and actions;
  - `taxonomy`: categories and tags;
  - `events`: meetups, their agenda, speakers and description, and venues;
  - `audience`: subscribers and issues;
  - `staff`: the Staff form, list, actions, conflicts and relation managers;
  - `pages`: the dashboard, Settings and the Calendar;
  - `panel`: login, the auth pages, the shell, navigation, notifications, i18n, history, routes and the boot check.

  `tests/install.rs` runs `halogen:install` on the skeleton in `tests/fixtures`.
- **Placement:** test a feature on the record where the coverage map places it, in the tests of that domain area. The `halogen-components` skill says how to find or add the place; update the map's row in the same commit.
- **Denials** come from a role (`User::factory().contributor()`) or a rule on the record, never from an email suffix.
- **Fixtures:** a resource defined in a test only covers misuse that must fail at boot, a hostile configuration, a race or a security opt-out. Anything else belongs in the domain.
- **Data:** E2E scenarios run on `migrate:fresh --seed` alone. A scenario reads the seed's records and creates what it changes under names unique to the run (the `run` fixture of `e2e/support.ts`), so the set passes in any order on one seed. It counts relative to what it read rather than the seed's totals, which other scenarios grow, and saves a seeded record only unchanged. Data a scenario needs goes into the deterministic seed, where the domain explains it, never into a SQL file.

## Feature-test gotchas

- `assert_inertia().component("Halogen/…")` fails: it looks for the page file in the host's `resources/js/pages`. Use `halogen::testing` instead: `response.assert_halogen().component(…)`, and the request helpers such as `app.halogen().index::<PostResource>()` (see `crates/halogen/docs/testing.md`).
- An Inertia form submission in a test needs `.header("x-inertia", "true")`, `.header("accept", "text/html, application/xhtml+xml")` and `.from("/admin/…")`. Without these the framework answers with 422 JSON instead of redirecting back with the error bag. `.submitted_from(page)` from `halogen::testing` sets all three.
- Factory emails are random and can match search terms. Set explicit emails when testing search.
- The session driver is in-memory in tests. To carry a session across requests, use `.with_cookies_from(&response)`.

## E2E (headless Chromium)

`examples/demo/e2e` is a `@playwright/test` package (`npm ci` there, then `npx playwright install chromium`), which CI's `e2e` job runs against Postgres.

1. Build the demo (`cargo build -p halogen-demo`) and give `examples/demo/.env` (gitignored) an `APP_KEY`: copy `.env.example`, then run `halogen-demo key:generate` in `examples/demo`. Without one, every request gets 400.
2. Point `DATABASE_URL` at a database you created for the run, never one another agent or the maintainer uses, and run `npx playwright test [name]` in `examples/demo/e2e`. The config runs `migrate:fresh --seed --force` and serves the demo on port 8001, or on `E2E_PORT` (a **free port >= 8001**), with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL and its stderr in `SERVER_LOG`. It refuses a port that is already taken. `BASE_URL` targets a demo you started yourself instead, which must be freshly seeded and write its stderr to `SERVER_LOG`.
3. Scenarios run one at a time on the one seed. A failed scenario leaves its trace in `test-results/` (`npx playwright show-trace`).
4. Cover: login, validation errors, the CRUD flow, toasts, policy denial, dark mode, logout. The `errors` fixture fails a test on any console error, uncaught exception or request to a Vite port in any of its contexts; a test allows the ones it causes on purpose with `errors.allow(/…/)`.
5. Each scenario says at its top what it covers and what it changes. `support.ts` holds what they share: `test` with the `errors` and `run` fixtures, `expect`, `logIn` as a seeded staff member and `audit` (`@axe-core/playwright` against WCAG 2.2 A and AA, failing on serious or critical findings; axe opens a page of its own, so audit pages from `browser.newContext()`, never `browser.newPage()`). The seeded logins are `test@example.com` (Admin, English), `editor@` (Editor, Vietnamese), `author@` (Author), `contributor@` (Contributor, Vietnamese), `moderator@` (Moderator, Vietnamese), `viewer@` (Viewer) and the unverified `invited@example.com`, all with `password`; a Vietnamese user's panel is in Vietnamese, so a scenario that logs them in reads its labels from `resources/lang/halogen/vi.json`.
   - `posts-table.spec.ts`: the posts table, the login page's first load under the 150 KB gzip budget with the asset module, pagination, search, sort, filters, selection, a viewer's row and syndicated post, and a bulk delete of its own drafts.
   - `reactivity.spec.ts`: the post form's conditions.
   - `dependent-options.spec.ts`: the post form's subcategory, whose options follow the category, on the create and edit pages.
   - `responsive-grid.spec.ts`: the post form's grid on both sides of `md`.
   - `field-behaviour.spec.ts`: a category's slug that follows its name until edited, and a syndicated post's disabled canonical URL with its hint.
   - `list-visits.spec.ts`: the icon chunks, the posts list's partial reloads with its header widget, and cache-tag invalidation.
   - `action-modals.spec.ts`: a draft's row actions, Change author with its relationship select, Publish's confirming modal and the focus after each.
   - `relation-managers.spec.ts`: Staff → Posts and Reviews and Post → Tags: tables that load as they scroll into view, a search under `posts[search]`, create, edit, delete, associate, dissociate, attach, detach and a link that opens a tab.
   - `rich-editor.spec.ts`: a post's content: the toolbar without Heading 1, a link, and an image that uploads before the save and shows again through its signed URL.
   - `markdown-editor.spec.ts`: a comment's body: the toolbar and its shortcut, undo, the preview, and the Markdown saved as written.
   - `custom-components.spec.ts`: the asset module's Calendar page in the persistent layout, and the venue's map picker, column and entry.
   - `passwords.spec.ts`: the Staff form's password and its confirmation across a server error and saves, and the new staff member's login, which waits on verification.
   - `conflict-merge.spec.ts`: two sessions saving one staff member: the silent merge and the conflict dialog.
   - `tabs-and-wizard.spec.ts`: the Staff form's vertical tabs, kept in the URL and marked by a failed save, and the Issue wizard, whose steps the server validates over Precognition.
   - `list-states.spec.ts`: the comments queue: tabs and badges, the list query remembered across an edit, spam that a moderator approves, the post filter with its chip, and a poll that keeps the selection.
   - `table-defaults.spec.ts`: create another on Comments and its absence on Issues, the default sort, row prefetch and its invalidation, and a guest's prefetch.
   - `locale.spec.ts`: a Vietnamese browser and the editor's Vietnamese, the `vi` toast override, and the profile's language switch.
   - `panel-shell.spec.ts`: the dark first paint from the `appearance` cookie with JavaScript off, the theme choice, the prompt before leaving a dirty form, and an expired CSRF token's toast, which keeps the form.
   - `shell-navigation.spec.ts`: the sidebar's toggle and current page for assistive technology, a collapsed sidebar and a folded group that survive a reload, the collapsed groups' menus, and a viewer's 403 inside the layout with axe gating `region`.
   - `accessibility.spec.ts`: axe in light and dark mode on the login page, the posts' list, create, edit and View pages, Comments, a venue's and a subscriber's View page, Settings, the Calendar and each step of the Issue wizard; the skip link, focus after visits, failed saves, dialogs and deletes.
   - `auth-pages.spec.ts`: a new staff member's password reset, verification prompt and link, and profile, with axe on each auth page. The server runs with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL and its stderr in `SERVER_LOG`, where the `log` mailer writes the links.
   - `dashboard.spec.ts`: the dashboard's widgets and skeletons, the new subscribers' chart and its table, the From and To filters and an invalid range, the pending comments' table under its own query, the next meetup, who sees the writer fees, the posts' weekly chart that follows "My posts", and axe in light and dark mode.
   - `database-notifications.spec.ts`: a contributor's drafts that an editor publishes: the bell's poll on Playwright's clock, the drawer's read, unread, mark all, remove and clear with a reload after each, a failed change that rolls back, Open the post, the `Publish` toast that stays until closed, and axe in light and dark mode.
   - `import-export.spec.ts`: a partner's feed imported as syndicated posts through the dialog, which guesses a column by its label and asks for the others, with axe on it in light and dark mode, and the subscribers' queued workbook, whose notification links to the file in a new tab.
6. Stop only the server you started.

## Safety (the maintainer works in parallel)

- Never kill a process you did not start. `~/Workspaces/laravel-rust` may be running `npm run dev` on port 8000 (`concurrently --kill-others`, so killing one process kills them all).
- Never write to the `laravel` database or any database you did not create. Use `halogen_demo` (or `HALOGEN_DATABASE_URL`).
