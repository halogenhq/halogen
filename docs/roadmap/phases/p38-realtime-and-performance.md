# P38: Realtime, collaboration and performance evidence

- **Status:** in progress
- **Effort:** 9 d (+2 d for the v1 audit additions, +4 d for T38.7, D55)
- **Source:** `docs/research/filament-parity-2026-12-02.md`; `docs/research/rust-first-differentiators-2026-12-02.md` (T38.1 transport, T38.3)

- **Milestone:** M5 (T38.2, T38.4–T38.6) and M6 (T38.1, T38.3, T38.7)
- **Depends on:** P25, P13, P22
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)
- **Goal:** realtime tables and records with no app code (D28), where every refresh re-runs each user's policy-scoped query, plus published performance numbers. Filament 6 can only poll (`F6/packages/tables/docs/01-overview.md:629-637`).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T38.1 | **Realtime foundation (D28)**, with broadcast toasts. See the notes below. | `crates/halogen/src/database_notifications/**`, `crates/halogen/src/table/mod.rs`, `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/broadcast.rs` (new), `crates/halogen/src/routes.rs`, `crates/halogen/src/testing/broadcast.rs` (new), `packages/react/src/lib/realtime.ts` (new), `packages/react/src/components/data-table.tsx`, `packages/react/package.json` | todo |
| T38.2 | A benchmark harness in `examples/demo`: p50/p99 latency and memory for the subscribers index at 10k and 1M rows (search, sort, filter), store and bulk delete, plus bundle size and payload per visit. Runs in CI as non-blocking. The numbers go in a benchmark section of `crates/halogen/docs/positioning.md`, which P19 left out until they exist. | `examples/demo/benches/**`, `.github/workflows/bench.yml`, `crates/halogen/docs/positioning.md` | done |
| T38.3 | **Presence and the "someone else saved" banner.** The presence channel `halogen.{panel}.{slug}.{key}` is authorized by `view`, and its member data is `{ id, name, avatarUrl }` from `PanelUser`. When `RecordsChanged` arrives for a dirty form, a banner reads "Bob saved this · Review changes" and opens the T22.4 merge dialog. Record locks are later work. | `crates/halogen/src/broadcast.rs`, `packages/react/src/components/{presence-avatars,record-changed-banner}.tsx` (new), `packages/react/src/components/resource-form.tsx` | todo |
| T38.4 | **A bundle budget gate (PF-01).** size-limit (`size-limit` with `@size-limit/file`, an established tool configured the documented way in `package.json`) checks the gzip size of the shell that every page loads (124 kB, budget 130 kB) and of the posts list's page and table chunks (23 kB, budget 25 kB), and `assets.yml` fails above them; no homegrown size script. The chunks that pages share are named by Rolldown after one of their modules, so they stay out of the budgets, and T4.5's E2E measures the whole first load in the browser. The action modal and the form renderer with its field registry stay out of the shell chunk and of the list's chunks, loaded with `import()` and `React.lazy` when a modal opens, so a list loads no field. Demo: the posts list is the reference page. | `.github/workflows/assets.yml`, `packages/react/vite.config.ts`, `packages/react/package.json`, `packages/react/src/components/{actions/action-trigger,form-renderer}.tsx` | done |
| T38.5 | **The benchmark after P47.** Run T38.2's bench again on every engine at 10k and 1M rows and rewrite `crates/halogen/docs/positioning.md` whole from its numbers: its benchmark section still describes the code before P47, where "a partial reload does the whole page's work" and the posts' bell reload runs the list's 8 queries, while it runs only the notifications count since T47.1, and the export pages by keyset since T47.3. Demo: the posts list's bell reload and its 10,000-row export. | `crates/halogen/docs/positioning.md`, `examples/demo/benches/**` | todo |
| T38.6 | **The posts list's first load under 150 KB.** The list's static closure (the shell, `Index`, the data table, the tooltip, the grid and the chunks they share) is about 276 KB of gzip, against the v1 audit's acceptance of T4.5's 150 KB; the action modal and the form renderer are lazy already. Split the shell and the list's chunks further with `import()` and `React.lazy` where a component isn't on screen at first, and hold the result in T38.4's size-limit budgets. Demo: the posts list. | `packages/react/src/components/**`, `packages/react/package.json` | todo |
| T38.7 | **Field focus and live record forms (S-CA-01, S-CA-03, S-CA-05, S-CA-06, D55).** See the notes below. | `crates/halogen/src/broadcast.rs`, `crates/halogen/src/widgets/{stats,widget}.rs`, `crates/halogen/src/navigation.rs`, `packages/react/src/hooks/{use-live-record,use-field-focus}.ts` (new), `packages/core/src/form-store.ts`, `packages/react/src/lib/form-store.ts`, `packages/react/src/components/{resource-form,conflict-dialog,nav-main}.tsx`, `packages/react/src/components/{fields,widgets}/**`, `crates/halogen/src/testing/**`, `crates/halogen/docs/panel.md`, `examples/demo/README.md` | todo |

**T38.1 notes**
- **Opt-in:** `Panel::broadcasting()`.
- **Channel auth** is a Halogen-owned `Channels` POST route at `{panel}/broadcasting/auth` under the panel middleware (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84`). `Routing::channels` is not used, because it mounts in `web` (`:463-477`). Channels:
  - `halogen.{panel}.{slug}`, authorized by `view_any`;
  - `halogen.{panel}.{slug}.{key}`, authorized by `view`, or by `update` when there is no View page.
- **Event:** panel writes broadcast the Halogen-owned `RecordsChanged { panel, resource, key }`. It carries IDs only, is sent after commit, and uses `to_others()`. Generated `Updated<M>` listeners can optionally cover writes made outside the panel.
- **Live records:** `records` becomes `.live(inertia::on_channel(..)).throttle(..)` (`REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:285,312`), so the per-user scope and projection still run on the server.
- **Default UI:** a "N updated · Refresh" pill, by cancelling Inertia's cancelable `live` event. `.auto()` opts into automatic refresh.
- **Transport:** Inertia's `pusher.ts` (`IN/packages/core/src/pusher.ts`) with lazily loaded `pusher-js` 8.6.0. Its chunk size is unverified and must stay inside the bundle budget. No `laravel-echo` or `@laravel/echo-react`.
- **Override:** `Table::live_on::<E>()` stays for host events.
- **Shared with P13:** P13's unread count reuses this transport, and a database notification can also broadcast to its recipient, as Filament's `broadcast($users)`, to show as a toast in each panel they have open. Its place in the demo is `Publish` of another writer's post: its author, whom the bell already tells, sees the "Published" toast with its "Open the post" action at once (`examples/demo/src/admin/actions/publish.rs`).
- **Fallback:** without Reverb, `usePoll` with `background: false`.
- **CSP:** `Panel::broadcasting()` adds the websocket origin to the panel's `connect-src` (`crates/halogen/src/csp.rs`, T36.3), which allows only the panel's own origin.
- **Test kit (D35):** `halogen::testing::assert_record_broadcast::<PostResource>(key)` over the framework's broadcast fake.

**T38.7 notes**
- **Live record forms (S-CA-01, S-CA-05, S-CA-06).** When `RecordsChanged` arrives for the record an open form edits, the form reloads its `record` prop alone, so the user's projection and policy still run on the server, and merges field by field against the values it loaded: an untouched field takes the saved value; a field the user changed keeps their value and shows who saved it, with T22.4's per-field choice; input typed while the reload is in flight is kept, because the merge compares with the snapshot taken when the reload began. The form adopts the new version only when no changed field conflicts, so a save before the user resolves a conflict still meets T22.4's `409`. T38.3's banner remains for a form whose record was deleted.
- **Field focus (S-CA-03).** On the record's presence channel (T38.3), a form sends a client event (Reverb's whisper over the Pusher protocol, `LR/docs/websockets.md`) with the focused field's path and never its value; the others see the user's avatar on that field until blur, leave or a timeout. A field behind `visible_to` or `visible_when` sends no event, so the indicator never tells a user about a field they can't see. Without client events allowed, focus indicators are off and the rest works.
- **Live stats and badges (S-CA-01).** A stats widget or a navigation badge over a resource that broadcasts reloads its own prop on `RecordsChanged` for that resource, throttled, keeping the widget's filters and the page's input, in place of polling; `.poll(..)` stays for data that doesn't come from a resource.
- **Test kit (D35).** `halogen::testing` asserts that a save broadcasts to the record's channel and that a focus payload carries no value.
- **Demo.** Two editors on one post: one saves the excerpt while the other edits the title, whose untouched excerpt updates and whose title stays; each sees the other's avatar on the field they're in. The Comments badge and the dashboard's pending comments follow new comments live.

**Acceptance:** a second browser sees a new post without polling, behind the "N updated" pill; a record outside the second user's `query` scope never appears after a live refresh (E2E); a contributor with the panel open sees a toast as an editor publishes their post (E2E); the comments moderation list is live; a dirty post form shows the banner when another user saves the post; the benchmark numbers are committed in a report artifact.

**v1 audit notes**
- **T38.2 is blocking in v1 (PF-25):** it runs on Postgres, MySQL, MariaDB and SQLite at 1M rows and covers list, search, sort, filter, count, export, bulk and global search, plus each page's bundle size and Web Vitals under mobile throttling. CI fails on a regression beyond a tolerance. The audit's baseline is in `docs/research/v1-audit-2026-12-04.md` section 6.1.

**Acceptance of the v1 audit additions**
- The posts list's initial JavaScript is under T4.5's 150 KB gzip budget, and a larger chunk fails CI.

**Acceptance of the D55 additions**
- When another editor saves a post, an untouched field shows the saved value, a field edited locally keeps it with the conflict marker, and text typed during the reload is not lost (E2E with two browsers and a delayed response).
- A focus event carries a field path and no value, and a `visible_to` field sends none (unit test of the payload, E2E).
- The Comments badge updates on a new comment without polling (E2E).
