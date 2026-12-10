# P42: SPA speed and power-user UX

- **Status:** in progress
- **Effort:** 8 d (+7 d for the v1 audit additions)
- **Source:** `roadmap/research/rust-first-differentiators-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** R4, P22, P23, P8, P24, P35
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** fast navigation, no lost drafts, and keyboard-first triage, built on Inertia 3 primitives (D33). The phase is React-only apart from `key_binding.rs`.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T42.1 | **Draft recovery.** Forms remember unsaved input across reloads and network failures, never for secrets. See the notes below. | `packages/react/src/components/resource-form.tsx`, `packages/core/src/remember.ts` (new) | blocked: a draft comes back through the history but not after a reload, which waits on an Inertia option that keeps remembered state across one (see the notes) |
| T42.2 | **Instant Create.** The Create button is `<Link component="Halogen/Resources/Create" pageProps={(p) => ({ resource: p.resource })}>`, rendered from the `once` schema prop (R2.2; `IN/packages/core/src/router.ts:345-363,658-670`). Seeding the Edit page from row data is later work, because the inputs could be replaced while the user types. | `packages/react/src/pages/Resources/Index.tsx`, `packages/react/src/components/data-table.tsx` | done |
| T42.3 | **Typed key bindings.** See the notes below. | `crates/halogen/src/action/key_binding.rs` (new), `crates/halogen-schema/src/components/key_binding.rs` (new), `packages/react/src/hooks/use-key-bindings.ts` (new), `packages/react/src/components/shortcut-sheet.tsx` (new) | done |
| T42.4 | **Navigation command palette.** See the notes below. | `packages/react/src/components/command-palette.tsx` (new), `packages/react/src/layouts/app-layout.tsx` | done |
| T42.5 | **Column manager.** Column order, pinning, sizing and density, using TanStack v9 features (`TT/packages/table-core/src/features/{column-ordering,column-pinning,column-sizing}`). The state is stored in `localStorage` per panel and resource (D22, wrapped in try/catch), and unknown keys are dropped on load. P49 T49.6's saved views keep this layout with the query. | `packages/react/src/components/{data-table,column-manager}.tsx` (manager new) | done |
| T42.6 | **First paint and visits (UX-01–UX-03, PF-06, PF-23, PF-24, TBL-63).** A static shell skeleton in `app.html` from the props the server has; `modulepreload` for the visited component's chunks from the Vite manifest; the clicked link or row marked at once and the target page type's skeleton after about 300 ms; prefetch on mousedown or after an intent delay with a concurrency cap; memoized column definitions and deferred off-screen rows; `Table::lazy_loaded()` (Filament 6's name) with deferred records and rows kept dimmed rather than swapped for skeletons; labelled editor fallbacks. Demo: a cold load of the posts list on a throttled network. | `crates/halogen/resources/views/app.html`, `crates/halogen/src/http/middleware/handle_inertia_requests.rs` (`root_view`), `packages/react/src/{app.tsx,components/data-table.tsx,components/form-renderer.tsx}` | todo: `modulepreload` of the visited page's chunks, `Table::lazy_loaded()` and the page-type skeleton are still to build (see the notes) |
| T42.7 | **Network failures (UX-04, UX-05).** A persistent offline banner from `online` and `offline` events, and a Retry toast on a failed visit; T42.1's offline save shows and announces "Not saved, you're offline" with Retry. Demo: the post form offline. | `packages/react/src/components/network-status.tsx` (new), `packages/react/src/components/resource-form.tsx` | done |
| T42.8 | **Sticky actions and autosave (UX-06, UX-07).** `Resource::sticky_form_actions()`, on by default: a bottom bar with the dirty state, Save and Cancel, and mod+S through T42.3; `Resource::autosave(Duration)` on edit: a debounced, version-guarded save with a saving, saved or failed indicator, conflicts routed to the merge dialog and write events coalesced. Demo: the Post form; Post `content` autosaves. Notes: `autosave = Duration` and `without_sticky_form_actions` are `#[halogen::resource]` arguments, as `max_content_width` is, and the schema carries `formActionsAreSticky` and `autosave` (ms); an autosave is a whole-form save with `_autosave=1`, which shows no toast and stays on the edit page; it coalesces writes by debouncing, one save and one `RecordUpdated` per pause, none when nothing changed, and keeps what the user types while it runs; the boot reserves mod+S on the create and edit pages, whose forms bind it, so that no header action there takes it (P8 T8.13's notes). | `packages/react/src/components/resource-form.tsx`, `crates/halogen/src/resource.rs`, `crates/halogen-macros/src/resource.rs` | done |
| T42.9 | **Per-user list state and keyboard rows (TBL-60–TBL-62).** The list query and column layout keyed by user and tenant, `halogen:*` cleared on logout, and `Table::without_query_persistence()`; the column manager hidden when there is nothing to toggle, with Reset, Apply, a modal layout, columns and a developer `Table::density(..)` default (extends T42.5); a roving tab index across rows (arrows, Enter, Space, `x`) listed in the shortcut sheet. Demo: Subscribers; Categories; the Comments queue by keyboard. | `packages/react/src/components/{data-table,column-manager}.tsx`, `packages/react/src/hooks/use-row-navigation.ts` (new) | done |
| T42.10 | **Follow-ups of T42.1–T42.9.** Found while building them:<br>- a palette-wide "Create {Model}" for every resource the user may create, from a can-create flag per resource in the shared navigation props; the palette offers it only on a list page now, from that page's `canCreate`. Demo: "Create post" from the Comments queue;<br>- `crates/halogen/docs/panel.md` rewritten whole: the command palette, the shortcut sheet and the single-key switch, drafts and their reliance on history encryption (`without_history_encryption` turns them off), the offline banner, the Retry toast and the offline save, and the first-paint frame. | `packages/react/src/components/command-palette.tsx`, `crates/halogen/src/http/middleware/handle_inertia_requests.rs`, `crates/halogen/docs/panel.md` | todo |
| T42.11 | **The Columns dialog leaves the page once Apply closes it.** In MySQL's first full run of wave T2, `posts-table.spec.ts:240` found the posts list's Columns dialog still in the accessibility tree five seconds after Apply had hidden it; it passed in every later run on all four engines. Reproduce it under load (a throttled CPU in Playwright), find whether the dialog's exit animation or its `open` state keeps it mounted, and fix it in the renderer with a test. Demo: the posts list's Columns. | `packages/react/src/components/column-manager.tsx`, `packages/react/src/components/patterns/responsive-dialog.tsx` | todo |

**T42.1 notes**
- **Remembered form:** ``useForm(`halogen:${slug}:${key ?? 'new'}`, ..)`` with a `rememberKey` (`IN/packages/react/src/useForm.ts:108-131`).
- **Excluded fields:** `dontRemember` is derived from the schema for password, file and secret fields.
- **Clearing:** a draft is discarded after a save and when the record's version changes (T22.4).
- **Network failures:** `onNetworkError` keeps the form, and the save retries once on the `online` event. This is safe because writes are version-guarded.
- **Restored drafts** show a "Restored unsaved changes · Discard" bar.
- **Safety:** drafts live in encrypted history (D12).
- **Reload (open):** Inertia 3 drops every page's remembered state on a reload by design (inertiajs/inertia#2591, `InitialVisit.clearRememberedStateOnReload`, covered by its `remember.spec.ts`), so a draft comes back through the history (Back, Forward, a return from another site) and not after a reload. Restoring the post form's draft after a reload waits on an upstream Inertia option that keeps remembered state across one; until then the acceptance's "reload" is met by history navigation only.
- **Implementation:** the draft is `router.remember({ version, values }, key)` rather than `useForm(key, ..)`, because the form's remembered data can't carry the record's version or be forgotten when a save starts.
- **Same-page visits (open upstream):** Inertia 3.11 overwrites remembered state written while a same-page visit (the sidebar badges' partial reload, a tab's `router.replace`) resolves its component, with the copy the visit took before (inertiajs/inertia#3413, filed 2026-12-06 with a verified repro). The form therefore remembers its draft again after each page update (`usePage()` among the draft effect's dependencies, `resource-form.tsx`); when #3413 is fixed in a release, the dependency goes and `drafts-and-network.spec.ts` under `--repeat-each=10` proves it.

**T42.2 and T42.6 notes**
- **Instant Create:** `CreateLink`'s page props are the shared props, the `once` `resource` prop, and empty `formActions`, `headerActions` and `actionStates`, so the header and the form render before the server says what the user may run; the response fills them in, and the form keeps what the user typed.
- **Instant Create beside a reload (open upstream, to file):** in Inertia 3.11, an async reload of the list that answers while the instant visit resolves the Create page's component takes the page over, and the instant page never shows: `performInstantSwap`'s `page.set` waits on `resolve`, the reload's `Response.shouldSetPage` still finds the list's component current and calls `page.set`, whose new `componentId` makes the swap return without rendering, and the visit's request goes out anyway, so the form shows only once the server answers (`IN/packages/core/src/page.ts` `set`, `IN/packages/core/src/response.ts` `shouldSetPage`, unchanged on `3.x` on 2026-12-09). A visit that the server answers cancels the async requests of the page it leaves once it lands (`response.ts`'s `leavePage`), and the instant swap doesn't. The list's own reloads (`tabCounts`, `navigationBadges`, `renderHookProps`, a widget's data) run as its first paint settles, so `CreateLink` cancels the async requests in flight with `router.cancelAll({ sync: false, prefetch: false })` as its visit starts, unless a write is in flight, which those reloads wait for anyway; `first-paint.spec.ts`'s "New post paints the empty form" holds the list's reloads and the Create page's chunk, and lets the reloads answer while the instant page waits for its component, which fails on every run without the cancel. Its kin, inertiajs/inertia#3413, is the remembered state of the same window. The ask: an instant swap supersedes the async reloads of the page it leaves, as a sync visit's response does. Once a release fixes it, `CreateLink`'s cancel goes and the scenario passes under `--repeat-each=10`.
- **First paint (partial):** the static app and auth shell in `app.html`, the clicked row or link marked at once with Inertia's progress bar at its default delay, mousedown prefetch on every list, memoized column definitions, deferred off-screen rows, rows kept dimmed during a list visit, and labelled editor fallbacks are built.
- **Still to build:** `Table::lazy_loaded()` with deferred records on Subscribers (an `isLazyLoaded` schema field, `inertia::defer` on the list's record props, a `<Deferred>` fallback in `Index.tsx`, and `halogen::testing`'s `index()` loading the deferred props, which about 16 Subscribers feature tests read); and the page-type skeleton after about 300 ms, for which Inertia knows the target component only on an instant visit, so another visit would have to guess the page type from its URL.
- **`modulepreload` from the renderer's manifest (U45, D38):** the renderer's build writes Vite's manifest (`build.manifest`) into its `dist/`, which the renderer crate embeds, and the root view reads the visited page's entry and its imported chunks from it and emits a `<link rel="modulepreload">` for each, with the request's CSP nonce, as Vite's backend-integration guide documents. laravel-rust's `view::vite` reads only the application's own manifest, and upstream takes no such feature, so the reading is Halogen's own. Demo: a cold load of the posts list (`HandleInertiaRequests::root_view`).

**T42.3 notes**
- **API:** `Action::key_bindings([KeyBinding::primary(Key::S)])`, serialized as the `keyBindings` key reserved in R2.1.
- **Boot check:** conflicting bindings on one page fail at boot (T36.4), naming both actions.
- **Shortcut sheet** opens on `?`, rendered with the shadcn `Kbd` component.
- **WCAG 2.1.4:** single-key shortcuts can be turned off per user.
- **Implementation:** an in-house hook, not `@tanstack/react-hotkeys`, which is pre-1.0.

**T42.4 notes**
- **Opens on** cmd+K or ctrl+K, using shadcn `Command` (cmdk 1.1.1).
- **Contents:**
  - navigation items, already filtered by policy;
  - "Create {Model}" wherever `canCreate` holds;
  - header actions that declare key bindings;
  - recently visited records, as titles and keys only, in `localStorage` and cleared on logout.
- **Record search** stays in P12.

**Acceptance**
- **Drafts:** a reload while writing a demo post restores the draft, and a reload of the Staff form never restores the password (E2E).
- **Instant Create:** the empty form paints before the response arrives (E2E with a throttled network).
- **Key bindings:** the demo's `Publish` on posts and `Approve` on comments declare bindings, and a conflicting binding fails at boot.
- **Palette:** it hides resources the user can't list.
- **Column manager:** on the demo's posts table, the layout survives a reload, and a removed column doesn't crash it.

**v1 audit notes**
- **T42.5 and P48:** P48 T48.1 pins the selection, title and actions columns by default; T42.5's pinning is the viewer's own preference on top of it.

**Acceptance of the v1 audit additions**
- After a logout, the next user of the browser sees none of the last user's searches (E2E).
- Offline, a sidebar click shows the offline banner and a save shows the not-saved state (E2E).
- A cold load paints the shell before the bundle runs on a throttled network (E2E).
