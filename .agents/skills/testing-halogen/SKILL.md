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
| Feature | `examples/demo/tests/<area>/`, in the domain area of the feature | `DATABASE_URL=postgres://ngoquocdat@127.0.0.1/halogen_demo cargo test -p halogen-demo` (one area: `--test posts`) |
| Frontend | `packages/react` | `npm --prefix packages/react run types:check` (plus Vitest for pure logic such as `lib/expr.ts`) |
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
- **Data:** E2E scenarios run on `migrate:fresh --seed` alone. A scenario reads the seed's records and creates what it changes under names unique to the run (`run` from `e2e/support.mjs`), so the set passes in any order on one seed. It counts relative to what it read rather than the seed's totals, which other scenarios grow, and saves a seeded record only unchanged. Data a scenario needs goes into the deterministic seed, where the domain explains it, never into a SQL file.

## Feature-test gotchas

- `assert_inertia().component("Halogen/…")` fails: it looks for the page file in the host's `resources/js/pages`. Use `halogen::testing` instead: `response.assert_halogen().component(…)`, and the request helpers such as `app.halogen().index::<PostResource>()` (see `docs/testing.md`).
- An Inertia form submission in a test needs `.header("x-inertia", "true")`, `.header("accept", "text/html, application/xhtml+xml")` and `.from("/admin/…")`. Without these the framework answers with 422 JSON instead of redirecting back with the error bag. `.submitted_from(page)` from `halogen::testing` sets all three.
- Factory emails are random and can match search terms. Set explicit emails when testing search.
- The session driver is in-memory in tests. To carry a session across requests, use `.with_cookies_from(&response)`.

## E2E (headless Chromium)

1. Set up `examples/demo/.env` once (it is gitignored): copy `.env.example`, add `DATABASE_URL=…/halogen_demo`, then run `halogen-demo key:generate` and `migrate:fresh --seed --force`. Without an `APP_KEY`, every request gets 400.
2. Build the demo and start it on a **free port >= 8001**, with Node removed from `PATH` to prove the host needs none: `env -i HOME=$HOME PATH=/usr/bin:/bin ./target/debug/halogen-demo serve --port 8001`.
3. Use the Playwright Chromium in `~/Library/Caches/ms-playwright/chromium-*/`. Install `playwright-core` into a scratch directory, not into the repo. Write the script outside the repo too.
4. Cover: login, validation errors, the CRUD flow, toasts, policy denial, dark mode, logout. Assert there are no console errors other than intentional 404s, and no requests to Vite ports.
5. Committed scenarios live in `examples/demo/e2e/`, and each says at its top what it covers and what it changes. `support.mjs` holds what they share: `launch`, `check`, `watch` and `checkNoErrors`, `logIn` as a seeded staff member, `audit` (axe-core against WCAG 2.2 A and AA, from `packages/react/node_modules` or `AXE_CORE`, failing on serious or critical findings) and `run`. The seeded logins are `test@example.com` (Admin, English), `editor@` (Editor, Vietnamese), `author@` (Author), `contributor@` (Contributor, Vietnamese), `moderator@` (Moderator, Vietnamese), `viewer@` (Viewer) and the unverified `invited@example.com`, all with `password`; a Vietnamese user's panel is in Vietnamese, so a scenario that logs them in reads its labels from `resources/lang/halogen/vi.json`.
   - `posts-table.mjs`: the posts table, the login page's first load under the 150 KB gzip budget with the asset module, pagination, search, sort, filters, selection, a viewer's row and syndicated post, and a bulk delete of its own drafts.
   - `reactivity.mjs`: the post form's conditions.
   - `dependent-options.mjs`: the post form's subcategory, whose options follow the category, on the create and edit pages.
   - `responsive-grid.mjs`: the post form's grid on both sides of `md`.
   - `field-behaviour.mjs`: a category's slug that follows its name until edited, and a syndicated post's disabled canonical URL with its hint.
   - `list-visits.mjs`: the icon chunks, the posts list's partial reloads with its header widget, and cache-tag invalidation.
   - `action-modals.mjs`: a draft's row actions, Change author with its relationship select, Publish's confirming modal and the focus after each.
   - `relation-managers.mjs`: Staff → Posts and Reviews and Post → Tags: tables that load as they scroll into view, a search under `posts[search]`, create, edit, delete, associate, dissociate, attach, detach and a link that opens a tab.
   - `rich-editor.mjs`: a post's content: the toolbar without Heading 1, a link, and an image that uploads before the save and shows again through its signed URL.
   - `markdown-editor.mjs`: a comment's body: the toolbar and its shortcut, undo, the preview, and the Markdown saved as written.
   - `custom-components.mjs`: the asset module's Calendar page in the persistent layout, and the venue's map picker, column and entry.
   - `passwords.mjs`: the Staff form's password and its confirmation across a server error and saves, and the new staff member's login, which waits on verification.
   - `conflict-merge.mjs`: two sessions saving one staff member: the silent merge and the conflict dialog.
   - `tabs-and-wizard.mjs`: the Staff form's vertical tabs, kept in the URL and marked by a failed save, and the Issue wizard, whose steps the server validates over Precognition.
   - `list-states.mjs`: the comments queue: tabs and badges, the list query remembered across an edit, spam that a moderator approves, the post filter with its chip, and a poll that keeps the selection.
   - `table-defaults.mjs`: create another on Comments and its absence on Issues, the default sort, row prefetch and its invalidation, and a guest's prefetch.
   - `locale.mjs`: a Vietnamese browser and the editor's Vietnamese, the `vi` toast override, and the profile's language switch.
   - `panel-shell.mjs`: the dark first paint from the `appearance` cookie with JavaScript off, the theme choice, the prompt before leaving a dirty form, and an expired CSRF token's toast, which keeps the form.
   - `accessibility.mjs`: axe in light and dark mode on the login page, the posts' list, create, edit and View pages, Comments, a venue's and a subscriber's View page, Settings, the Calendar and each step of the Issue wizard; the skip link, focus after visits, failed saves, dialogs and deletes.
   - `auth-pages.mjs`: a new staff member's password reset, verification prompt and link, and profile, with axe on each auth page. The server runs with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL and its stderr in `SERVER_LOG`, where the `log` mailer writes the links.
   - `dashboard.mjs`: the dashboard's widgets and skeletons, the new subscribers' chart and its table, the From and To filters and an invalid range, the pending comments' table under its own query, the next meetup, who sees the writer fees, the posts' weekly chart that follows "My posts", and axe in light and dark mode.
   - `database-notifications.mjs`: a contributor's drafts that an editor publishes: the bell's poll on Playwright's clock, the drawer's read, unread, mark all, remove and clear with a reload after each, a failed change that rolls back, Open the post, the `Publish` toast that stays until closed, and axe in light and dark mode.

   Run one with `PLAYWRIGHT_CORE=<scratch>/node_modules/playwright-core BASE_URL=http://127.0.0.1:<port> node examples/demo/e2e/<name>.mjs`, and all of them, shuffled, on one seed with `node examples/demo/e2e/run.mjs`, which prints the order to replay a failure.
6. Stop only the server you started.

## Safety (the maintainer works in parallel)

- Never kill a process you did not start. `~/Workspaces/laravel-rust` may be running `npm run dev` on port 8000 (`concurrently --kill-others`, so killing one process kills them all).
- Never write to the `laravel` database or any database you did not create. Use `halogen_demo` (or `HALOGEN_DATABASE_URL`).
