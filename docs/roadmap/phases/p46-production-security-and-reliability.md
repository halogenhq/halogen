# P46: Production security and reliability

- **Status:** todo
- **Effort:** about 9 d (estimate)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (sections 6.3 and 6.4, SEC-01–SEC-11, REL-01)

- **Milestone:** M5
- **Depends on:** P17, P30, P14, P36, P18
- **Priority:** must-v1
- **Goal:** the CRUD core is well authorized; this phase closes the edges the security audit broke: unbounded input, missing throttles, writes started by a GET, uploads by users who can only view, files on a public disk, no security trail, unversioned host assets and the remaining `'unsafe-inline'`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T46.1 | **Input caps (SEC-01).** Related keys de-duplicated with a set; a default `max_items_for_processing` (500, as repeaters) on `belongs_to_many` and multiple selects, `CheckboxList` and `TagsInput`, answering 422 above it before any work; existence checked with one `in (..)` query. A unit test at 100k keys within a time budget, a demo feature test that gets the 422, and the cap in `docs/security.md`. Demo: Post `tags`. | `crates/halogen/src/form/fields/{relation,select,checkbox_list,tags_input}.rs`, `crates/halogen/src/form/input.rs`, `docs/security.md` | done |
| T46.2 | **Throttles and authorization at the edges (SEC-02–SEC-04).** A second login bucket per IP for every attempt (about 5 a minute, `Panel::login_rate_limit(..)`), and TrustProxies documented; starting an export becomes `POST {panel}/{resource}/exports` with the query in the body, GET serving only finished files or a signed one-time stream; per-user throttles on export and import starts; uploads require `create`, or `update` on a record named in the request, with a default per-user throttle (60 a minute) and an optional pending-bytes quota. P17 T17.6 adds the export and import abilities. Demo: the login; the Posts and Subscribers exports; the Post cover and rich-editor attachments as Viewer. | `crates/halogen/src/http/handlers/{auth,exports,imports,uploads}.rs`, `crates/halogen/src/routes.rs`, `crates/halogen/src/panel.rs`, `packages/react/src/components/data-table.tsx` (the export trigger) | done |
| T46.3 | **Files (SEC-05, REL-01).** `Panel::files_disk(..)`, `ExportAction::file_disk(..)` and `ImportAction::file_disk(..)`, private by default; the boot refuses a public disk for them without an explicit opt-in; a scheduled `halogen:prune` deletes stale temporary uploads, and the export and import files past P17 T17.8's retention, reporting errors without failing a user's request; the stale-upload lottery leaves the upload path. Demo: the Subscribers export and the Post cover; `halogen:prune` in the demo's schedule. | `crates/halogen/src/{panel,boot}.rs`, `crates/halogen/src/console/prune.rs` (new), `crates/halogen/src/form/fields/file_upload.rs`, `crates/halogen/src/{export,import}/**` (the disk) | todo |
| T46.4 | **Security events (SEC-06).** Typed events `LoginFailed`, `Lockout`, `LoggedIn`, `LoggedOut`, `PasswordResetRequested`, `PasswordReset`, `AuthorizationDenied`, `ExportDownloaded` and `ImportStarted`, each with its fake assertion in `halogen::testing` (D35) and logged at a documented level without record values; an upstream ask for framework auth events, which Halogen then reuses. Demo: the panel's feature tests assert each one; P53 records them in the activity log. | `crates/halogen/src/events.rs`, `crates/halogen/src/http/handlers/{auth,password_resets,exports,imports}.rs`, `crates/halogen/src/testing/events.rs` | todo |
| T46.5 | **Versioned assets (SEC-07, SEC-08).** Every asset module carries a content hash (from `laravel::url::vendor_asset` for a plugin that embeds its bundle, or from a manifest file for the host's build), its URL gets `?id=`, and every hash folds into the Inertia version, which becomes the content hashes alone, with no origin. A feature test: a changed module hash changes the version and an old client gets a 409. Demo: `public/build/halogen-extensions.js` and the Redirects plugin. | `crates/halogen/src/{panel,plugin,custom}.rs`, `crates/halogen/src/http/middleware/handle_inertia_requests.rs` | todo |
| T46.6 | **CSP (SEC-09–SEC-11).** `ContentSecurityPolicy::report_to(..)`, an optional throttled report route that logs, and a report-only rollout guide; a strict `style-src-elem 'self' 'nonce-…'` with sonner's CSS bundled into `app.css` and the nonce passed to the chart's `<style>` and TipTap (the Backlog row), `style-src-attr` keeping `'unsafe-inline'`; with `APP_DEBUG`, the framework's debug page gets the nonce or is exempt (an upstream ask if it can't take one). Demo: every page of the panel, with no violation in E2E. | `crates/halogen/src/csp.rs`, `crates/halogen/src/routes.rs`, `packages/react/src/{app.tsx,css/app.css}`, `packages/react/src/components/ui/chart.tsx`, `packages/react/src/components/fields/rich-editor/**` | todo |

**Design notes**
- **Why caps by default:** Filament leaves list sizes to validation rules the developer writes. A Halogen form that accepts a list is safe without configuration, as repeaters already are (D12).
- **Why the login's address bucket counts failures only:** Filament's `rateLimit(5)` counts every attempt from an address. Halogen checks the address bucket on every attempt but counts only failures, so a password sprayed over many accounts still stops after the fifth, while staff behind one office address (and the E2E run's 40 logins) don't lock each other out.
- **Why POST for exports:** `PreventRequestForgery` lets every GET through (`REG/laravel-rust-http-0.2.0/src/session/forgery.rs:150-156`), so any write must be a POST, PATCH or DELETE. Filament's ExportAction is a POSTed action.
- **Interim for U19:** until session blocking lands upstream, `lib/writes` also cancels in-flight polls and optional reloads before logout and before writes (SEC-12), with an E2E test of logout during a poll.

**Acceptance**
- 100k related keys get a 422 within a second, and the worker isn't blocked (unit and feature tests).
- 30 failed logins for 30 emails from one IP are throttled after the fifth (feature test).
- A cross-site GET to the export URL queues nothing, and a POST without a token gets 419 (feature test).
- Viewer's upload gets 403, and the 61st upload in a minute gets 429 (feature test).
- A public files disk fails at boot without its opt-in.
- Each security event is asserted with its fake in the demo's tests.
- The CSP has no `'unsafe-inline'` in `style-src-elem`, and E2E sees no violation.
