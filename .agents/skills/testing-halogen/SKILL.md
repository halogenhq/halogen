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
| Feature | `examples/demo/tests/`, in the domain area of the feature | `DATABASE_URL=postgres://ngoquocdat@127.0.0.1/halogen_demo cargo test -p halogen-demo` |
| Frontend | `packages/react` | `npm --prefix packages/react run types:check` (plus Vitest for pure logic such as `lib/expr.ts`) |
| E2E | demo server plus headless Chromium | see below |

`refresh_database` gives each test its own database (`<name>_1`, `<name>_2`, …), so feature tests are safe to run in parallel and never touch the dev database.

## Tests in the reference demo

The demo is the reference app, The Forge (P43, `AGENTS.md`): its newsroom, events and audience use every feature.

- **Placement:** test a feature on the record where the coverage map in `examples/demo/README.md` places it (until P43 lands, the map in its spec), in the tests of that domain area. The `halogen-components` skill says how to find or add the place; update the map's row in the same commit.
- **Denials** come from a role (`User::factory().contributor()`) or a rule on the record, never from an email suffix.
- **Fixtures:** a resource defined in a test only covers misuse that must fail at boot, a hostile configuration, a race or a security opt-out. Anything else belongs in the domain.
- **Data:** E2E scenarios run on `migrate:fresh --seed` alone. A scenario reads the seed's records and creates what it changes under names unique to the run, so the set passes in any order on one seed. Data a scenario needs goes into the deterministic seed, where the domain explains it, never into a SQL file.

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
5. Committed scenarios live in `examples/demo/e2e/`, and each says at its top which data it expects:
   - `posts-table.mjs` covers the Posts table, on a fresh database seeded with `examples/demo/e2e/seed.sql` after `migrate:fresh --seed`. It deletes records, so reseed before running it again.
   - `reactivity.mjs` covers the field conditions of the Post form, after `migrate:fresh --seed`.
   - `dependent-options.mjs` covers the Post form's subcategory, whose options follow the chosen category, on the create and edit pages, after `migrate:fresh --seed`.
   - `list-visits.mjs` covers the icon chunks, the table's partial reloads and cache-tag invalidation, after `migrate:fresh --seed`.
   - `passwords.mjs` covers the User form's password input across a server error and saves, after `migrate:fresh --seed`.
   - `responsive-grid.mjs` covers the Post form's responsive grid at widths on both sides of `md`, after `migrate:fresh --seed`.
   - `conflict-merge.mjs` covers stale saves of the User form from two sessions: the silent merge and the conflict dialog, after `migrate:fresh --seed`.
   - `accessibility.mjs` runs axe-core (from `packages/react/node_modules`) on the login, list, create, edit and View pages in light and dark mode, and covers the skip link, focus after visits, failed saves, dialogs and deletes, after `migrate:fresh --seed`.
   - `field-behaviour.mjs` covers a category's slug following its name until edited, on the create and edit pages, and the Post form's disabled canonical URL with its hint, after `migrate:fresh --seed`.
   - `action-modals.mjs` covers the posts' record actions: the row menu, the Change author modal with its relationship select, Publish's confirming modal and the focus after each, after `migrate:fresh --seed`.
   - `tabs-and-wizard.mjs` covers the User form's tabs, kept in the URL and marked by a failed save, and the comment wizard, whose steps the server validates over Precognition before the next opens, after `migrate:fresh --seed`.
   - `locale.mjs` covers a Vietnamese browser: `<html lang dir>`, the Vietnamese pages and the demo's `vi` toast override, and a visit after switching to English, after `migrate:fresh --seed`. It creates an announcement, so run it after `table-defaults.mjs`.
   - `list-states.mjs` covers the Announcements tabs with their badge, the list query that the browser remembers across an edit, the Comments empty states, its post filter that searches the server with its chip, and a poll that keeps the selection, after `migrate:fresh --seed` and `examples/demo/e2e/list-states.sql`. It renames an announcement.
   - `relation-managers.mjs` covers the user edit page's Posts and Reviews tabs and the post edit page's Tags tab: tables that load as their tab shows or scrolls into view, a search under `posts[search]`, the create and edit modals, delete, associate, dissociate, attach and detach, and a link that opens a tab, after `migrate:fresh --seed`. It creates and deletes a post of the seeded user.
   - `panel-shell.mjs` covers the dark first paint from the `appearance` cookie with JavaScript off and no inline script, the user menu's theme choice, the prompt before leaving a dirty form, and the toast of a save whose CSRF token expired, which keeps the form, after `migrate:fresh --seed`. It saves nothing.
   - `markdown-editor.mjs` covers the meetup form's Markdown editor: the toolbar and its shortcut, undo, a heading, a preview that renders the Markdown without its event handlers, and the Markdown saved as written, after `migrate:fresh --seed`. It creates a meetup.
   - `rich-editor.mjs` covers the meetup form's rich editor: toolbar formatting and its arrow keys, a link, an image that uploads before the save and shows again through its signed URL, after `migrate:fresh --seed`. It creates a meetup.
   - `custom-components.mjs` covers the host registry: the Reports page of the demo's asset module, which renders inside the persistent layout with no document swap and the sidebar left mounted, and the meetup form's map picker, which gets its typed props and round-trips its value, after `migrate:fresh --seed`. It creates a meetup.
   - `auth-pages.mjs` covers the auth pages: the reset link, which works once, the verification prompt and its link back to the page the user asked for, the profile's password form, and a new email that waits on the prompt, with axe on each auth page, after `migrate:fresh --seed`. The server runs with `QUEUE_CONNECTION=sync`, `APP_URL` set to its own URL and its stderr in `SERVER_LOG`, where the `log` mailer writes the links. It creates a user.
   - `dashboard.mjs` covers the dashboard: its widgets loading after the page, the activity chart with its table of values, the latest posts' table, an invalid filter and Reset, the tag list's widget that follows its search, and axe in light and dark mode, after `migrate:fresh --seed`. It saves nothing.
   - `database-notifications.mjs` covers the bell and its drawer: a poll on Playwright's clock that raises the count with no visit and waits out a write in flight, mark as read and unread, mark all as read, remove and clear with a reload after each, a failed change that rolls back, an action that marks its notification as read as it opens, the `Publish` toast that stays until it is closed, and axe in light and dark mode, after `migrate:fresh --seed`. It publishes the seeded user's three drafts, so reseed before running it again.

   Run one with `PLAYWRIGHT_CORE=<scratch>/node_modules/playwright-core BASE_URL=http://127.0.0.1:<port> node examples/demo/e2e/<name>.mjs`.
6. Stop only the server you started.

## Safety (the maintainer works in parallel)

- Never kill a process you did not start. `~/Workspaces/laravel-rust` may be running `npm run dev` on port 8000 (`concurrently --kill-others`, so killing one process kills them all).
- Never write to the `laravel` database or any database you did not create. Use `halogen_demo` (or `HALOGEN_DATABASE_URL`).
