# P74: Performance

- **Status:** in progress
- **Effort:** 24 tasks in five waves: seven large, eleven medium and six small.
- **Source:** the maintainer's request of 2026-12-16 to measure Halogen against similar panels and make it as light and fast as it can be, with any depth of change allowed (D74). Two analyses of `main` at `fe96eb6b8` hold the evidence: the [browser](../research/performance-browser-2026-12-16.md) and the [server and the build](../research/performance-server-and-build-2026-12-16.md).
- **Milestone:** M6, waves E1 to E5. released as 0.4.0
- **Depends on:** P73 merged. E5 follows P75's L2 (D75), and Y4 waits for it. It takes P38 T38.12 and T38.13, and finishes P73 T73.1.
- **Upstream:** none. A session that a request leaves unchanged (U61), a stored `tsvector` (U65) and the order of nulls (U22, LG8) are Halogen's own (D38).
- **Priority:** must-v1
- **Goal:** a panel loads what its page shows and nothing else, renders what changed and nothing else, reads lists from indexes, and compiles its engine once. The look, the behaviour, accessibility, plugins and the way a resource is declared stay.

## Rules

- **Measure, change, measure.** Each task names its number. It is read before the change and after it, in the same harness, and both go into the task's outcome. A task whose first number shows no cost is closed with that number.
- **Counts and bytes are gates, milliseconds are reports.** Hosted runners are too noisy to fail a build on time.
- **Standard over custom.** Each design is the documented one of the tool it uses: React's context guidance, TanStack Table's atoms, Rolldown's `codeSplitting`, Inertia's layouts and once props, each database's own index and null order rules.
- **No compiler flags, caches or limits in place of a fix.**
- **Both editions move together,** with an HTTP case or a parity case where the wire or the behaviour is shared.
- **Each step ships alone.** No branch holds a rewrite for longer than its wave.
- **The contract is the wire** (D31). T74.8 and T74.9 change it, with the corpus and both copies in the same commit.

## Tasks

| Task | Scope | Size | Wave | Status |
|---|---|---|---|---|
| T74.1 | **A trace in the browser suite.** Request depth, requests, bytes, long tasks, event durations and React commits on The Forge's dashboard, posts list and post edit, cold and repeated. `size-limit` per page over the manifest's static closure, layout included (T38.13) | M | E1 | done |
| T74.2 | **Plans and gaps in the benches.** MySQL's plans, for its 166 s filter and 93.6 s dashboard. Go's deep page, last page, edit, save and dashboard. A CPU and allocation profile of the list and the bell in both editions | M | E1 | done |
| T74.3 | **Work that the response names starts at once.** The layout is a static import of its page, `resolve` starts the controls and charts that the props name, a modal's chunk and its data load together | M | E1 | done |
| T74.4 | **Stable contexts.** The locale and the panel in their own contexts, a row's selection read from the table's atoms, the shell in memoized parts, and a lint that keeps `usePage()` out of cells | M | E1 | done |
| T74.5 | **The draft and autosave timers in core's form session.** A draft is remembered when typing pauses, before a visit and when the page is hidden | S | E1 | done |
| T74.6 | **The bundle cut by page family.** Rolldown groups, the table, relation managers, dashboard filters, wizard and conflict dialog lazy, files compressed once at build, one `cn` engine, the text font preloaded if the trace supports it | M | E1 | done |
| T74.7 | **Requests that only read the session.** See the notes | L | E2 | done |
| T74.8 | **Icons as data.** The props that carry an icon's name carry its drawing, and the shell paints it (D13) | M | E2 | done |
| T74.9 | **The catalog as an asset.** One hashed module per locale in place of the `translations` prop | M | E2 | done |
| T74.10 | **Navigation asks once.** A key for the navigation that every process agrees on, and links that carry the list's remembered query | S | E2 | done |
| T74.22 | **Nothing large travels raw or uncached.** A host's compiled theme (The Forge's is 261 kB) goes out compressed and immutable under its hashed `?id=` in both editions, and Go compresses its documents and JSON as Rust does | S | E2 | done |
| T74.11 | **Fields bind to their own state.** The session publishes per field and per item; a keystroke renders its field and what depends on it | L | E3 | done |
| T74.12 | **One tooltip, menu and shortcut registry per table** | M | E3 | done |
| T74.23 | **The list's main thread.** A profile of The Forge's posts list by component, as it opens, as a row is selected and as a badge arrives, then the fix of what leads each | M | E3 | done |
| T74.13 | **Server rendering as an opt-in.** See the notes | L | E3 | done |
| T74.14 | **A search is a union of key sets,** one per index, ranking only the full-text matches (T38.12). The stored vector is the second half of T38.12 | M | E4 | done |
| T74.15 | **Each engine's own nulls order,** by the analysis's table (R2), with the indexes that serve The Forge's lists and a `doctor` check of a list's whole default order | M | E4 | done |
| T74.16 | **Counts and pages in Go as in Rust:** the contract's `total` reused, the count beside the page, the far half read from its end. Tab badges in one query in both editions. Counts stay exact (D74) | S | E4 | done |
| T74.17 | **Summaries:** one query for a page's groups, and the summary of all matches as a deferred prop | S | E4 | done |
| T74.18 | **One answer per request to what a user may see.** The schema's key hashes that and a boot revision, so the schema is built only when the browser lacks it (T47.1) | L | E4 | done |
| T74.19 | **A row encodes the columns it shows,** its version read from its column, its abilities resolved once, related sorts in Go as a join, global search ordered | L | E4 | done |
| T74.24 | **A trigger's count badge loads after the page.** Rust's comments list takes 117 ms at a million rows where Go's takes 3.5 ms: its "Pending" header action counts inside the page's own response. Go counts in the same place, and its Forge only lacked the action. The navigation's badges and `tabCounts` load after the page already. The counts move to a deferred prop, `actionBadges` | S | E4 | done |
| T74.20 | **Go's engine compiled once.** See the notes | L | E5 | done |
| T74.21 | **Rust's engine compiled once,** with the rest of P73 T73.1. See the notes | L | E5 | done |

## Notes

**T74.7, requests that only read the session.** A session's requests run one at a time, since both frameworks write the whole session back after each one. A deferred prop, a partial reload that only reads, a poll and a JSON read load the session, and neither age its flash, save it nor lock it.
- Both editions publish the store's interface (`SessionStore`, `session.Store`), so the lane first checks whether a store that skips a reading request's write is enough. If it isn't, the panel's stack carries a middleware of its own (D38). No internals.
- What counts as reading is decided by the route and the method, never by what the handler happened to do. A handler that flashes is a writer, and a test proves that a reading request can't write.
- The session then expires on time under a live table, a poll or the bell. The renderer sends the user to the login as it does for any expired session.
- The client's own queue goes (`packages/core/src/writes.ts`): no background request can take a save's toast.
- Each widget keeps its deferred group, so a slow one holds back none. Badges and counts share one.
- A broadcast channel's authorization only reads, so a page's channels are authorized side by side. They run one after another today, about half of a cold load's round trips (T74.1's reading).
- **Done when:** the dashboard's last widget arrives in about the time of the slowest, two overlapping writes still keep both, and an idle session with a live table ends at its lifetime.

**T74.13, server rendering as an opt-in.** Off by default: a panel stays one binary with no Node process. `Panel::ssr()` in Rust and `Panel.SSR()` in Go turn on the edition's documented Inertia SSR.
- Every component renders without a DOM. A plugin's component or a custom element that can't is drawn in the browser.
- The painted shell stays for a panel without it, and for a page whose render fails.
- The trace reports first rows and first usable input, with it and without it, and the docs state both.

**T74.19, a Go row goes through the json package.** Go's writer marshals the record into its buffer, then one `jsontext.Decoder` pass reads the named members and skips the rest. An encoder compiled at boot from the model's fields was built and taken out: it resolves fields, tags and embedding a second time beside `encoding/json/v2`, and what a page may show depends on it. About 0.1 ms a page isn't worth a second set of field rules. Rust keeps serde's own rules, with a `Serializer` that skips the other fields.

| 25 rows of a 25-field post, 10 shown | Hidden columns projected out | A 20 KB body loaded |
|---|---|---|
| The whole record into a map | 120 µs, 950 allocations | 658 µs, 1.17 MB |
| One pass of `jsontext.Decoder` | 73 µs, 1,583 allocations | 423 µs, 164 kB |
| The compiled encoder | 20 µs, 113 allocations | 20 µs, 37 kB |

**T74.20, Go's engine compiled once.** Every package that names a panel compiled Halogen's generic code again. The engine is one type without type parameters, under `Panel[U]` and `Resource[M, U]`, whose typed setters stay generic so that a resource of another user type doesn't compile. `halogen.For[U]()` writes the user type once (D77).

| Go Shop, on one hosted runner | Before | Pages | Writes, reads, transfers and stores | After |
|---|---|---|---|---|
| `go build ./...` | 641 s | 302 s | 252 s | 250 s |
| Its processor time | 2,436 s | | | 942 s |
| Functions | 1,462,878 | | | 768,751 |
| Machine code | 463.7 MB | | | 180.2 MB |
| `shop/admin` alone | 12.1 s | | | 4.9 s |

- The panel's benches answer with the same queries, policy calls and bytes in all 23 cases, and no case is slower.
- The builder packages (`form`, `table`, `entries`, `action`) stay generic: they're the typed surface, and the steps above took the cost that a panel pays.
- Samples return `*halogen.Panel`, not `laravel.Package`: once the engine compiled once, the narrower type saved nothing.

**T74.21, Rust's engine compiled once.** T73.1's target stands, with one rule added: a function generic over `R: ModelResource` is a shim whose body calls a function that isn't. Otherwise each body still compiles once per resource in the host. E5 built it in #343, #349, #361, #396 and #399, and T73.1's notes say what each moved.

`bench.yml`'s build suite (`rust/examples/demo/benches/build-cost/measure.sh`) measured The Forge's library before E5's last three steps, at #349's `e418161dc`, and after them, at `main`'s `2b0c3f035`, on one hosted runner (run 50517489626). A check is the macros' expansion and the type and borrow checks of what they emit, the cost of the macro's checks; a build adds LLVM. Each time is the median of three, in CI's profile. The minimal resource is a copy of the tags', the full one `benches/build-cost/full.rs`: the posts with a form, an infolist, a table with filters, an export, an import and the built-in actions.

| The Forge's library | Before | After |
|---|--:|--:|
| LLVM lines | 7,401,772 | 7,974,033 |
| Check | 19.2 s, 1,614 MB | 14.6 s, 1,469 MB |
| Build | 54.6 s, 3,950 MB | 54.1 s, 4,045 MB |
| One more minimal resource, check and build | 0.19 s, 1.83 s | 0.27 s, 1.15 s |
| One more full resource, check and build | 0.53 s, 2.57 s | 0.65 s, 3.22 s |
| One more full resource, LLVM lines | 157,890 | 81,362 |
| Of those, Halogen's functions | 29,907 | 6,025 |

- No engine body compiles per resource. Halogen's 6,025 lines of a full resource are its typed builders over the model (`Select::choices`, `Section::new`, `Table::columns`, `Infolist::components`), the built-in actions over the resource, and wrappers generic over a closure (`Trace::query`, `Decisions::reading_at`, `macro_support::enqueue`), none over 275 lines. Before, they held the writes, the deletes, the actions and the imports.
- The other 75,000 lines are the macro's own: the typed shims, the boot checks in the resource's `new` (2,685 lines), and laravel-rust's discovery of the resource's six job and workflow types (about 12,800).
- The library grew between the two commits with the features that landed meanwhile, so its own totals don't compare. One more resource does.
- The times of one more resource are differences of builds a minute long, and the runner's noise is as large: #349 read 1.09 s and 1.61 s at the same commit. The LLVM lines are the count that compares.
- **Done when:** T73.1's own criteria hold, `cargo llvm-lines` on The Forge shows no engine body per resource, and the cost of one more resource in a crate is recorded before and after.

## Order

1. **E1:** T74.1 and T74.2 first, since every other task reads its numbers there. Then T74.3 ‖ T74.4 ‖ T74.5 ‖ T74.6.
2. **E2:** T74.7 ‖ T74.8 ‖ T74.9 ‖ T74.10 ‖ T74.22. T74.8 and T74.9 share the contract and one lane.
3. **E3:** T74.11 ─▶ T74.12 ─▶ T74.23, beside T74.13.
4. **E4:** T74.14 ‖ T74.15 ‖ T74.16, T74.17 ‖ T74.18 ─▶ T74.19 ─▶ T74.24.
5. **E5:** T74.20 ‖ T74.21.

After E5 the traces and benches run again on the same machine, and `docs/*/concepts/performance.md` is rewritten from them.

## Outcomes

**E1** (#256 to #261). The trace read `main` before it at `24467ad4d` and after it at `2dc91ff34`, on The Forge in Rust. The milliseconds are on a processor four times slower than the runner's.

| Page, first visit | Requests | kB | Rounds until usable, in all | Usable |
|---|---|---|---|---|
| Dashboard | 216 to 95 | 1,275 to 1,117 | 3, 9 to 3, 8 | 1,632 to 1,487 ms |
| Posts list | 200 to 81 | 1,254 to 1,121 | 3, 9 to 3, 10 | 3,208 to 2,931 ms |
| Post edit | 273 to 92 | 1,406 to 1,190 | 5, 11 to 4, 10 | 3,654 to 3,476 ms |

| Main thread, each | Before | After |
|---|--:|--:|
| A letter typed in the post form | 155 ms | 85 ms |
| A row selected in the posts list | 447 ms | 265 ms |
| A badge response on the posts list | 473 ms | 245 ms |

- The JavaScript that a page loads before it shows, in Brotli: login 236.9 to 218.4 kB, dashboard 372.0 to 256.0, list 348.2 to 301.5, create 313.3 to 284.1, edit 394.4 to 284.5, view 404.4 to 284.6.
- A repeat visit asks as often as it did, in rounds that wait for the session one after another (T74.7). It is usable 1 to 10 % sooner.
- An icon is still a file of its own (T74.8).
- The posts list takes one round more in all on a first visit. The trace names each round's requests, so T74.7 reads which one waits and takes it out.
- The time until usable is the main thread's work: 4.3 s of long tasks on the posts list. That is E3's.
- T74.2's numbers at a million rows are below, after E4's.

**E2 and T74.11, T74.12** (#270 to #276). The trace read `main` at `bac79db8c`, beside E1's reading at `2dc91ff34`.

| Page | Requests | kB, Rust | kB, Go | Rounds in all | Usable, Rust | Usable, Go |
|---|---|---|---|---|---|---|
| Dashboard, first visit | 95 to 81 | 1,117 to 871 | 1,183 to 875 | 8 | 1,487 to 1,325 ms | 1,330 to 1,299 ms |
| Dashboard, again | 19 to 15 | 30 to 17 | 95 to 17 | 5 to 2 | 1,427 to 1,273 ms | 1,267 to 1,301 ms |
| Posts list, first visit | 81 to 69 | 1,121 to 878 | 1,202 to 882 | 10 to 7 | 2,931 to 2,834 ms | 3,659 to 2,652 ms |
| Posts list, again | 15 to 14 | 31 to 21 | 111 to 21 | 6 to 2 | 3,063 to 2,699 ms | 2,819 to 2,561 ms |
| Post edit, first visit | 92 to 77 | 1,190 to 946 | 1,265 to 950 | 10 to 6 | 3,476 to 3,070 ms | 3,342 to 2,861 ms |
| Post edit, again | 18 to 14 | 53 to 41 | 126 to 42 | 7 to 2 | 3,503 to 3,141 ms | 3,145 to 2,841 ms |

| Main thread, each | Rust | Go |
|---|---|---|
| A letter typed in the post form | 85 to 23 ms | 77 to 22 ms |
| A row selected in the posts list | 265 to 239 ms | 239 to 235 ms |
| A badge response on the posts list | 245 to 241 ms | 237 to 213 ms |

- Runners differ by more than these milliseconds do: the same trace at `aee5b9b48` had a faster one, and read the posts list usable after 1,449 ms. The counts are the same on each.
- The first visit asks for more than the 42 to 55 requests that T74.8 set out for, since the first page also prefetches the code of the others, about 15 files. The budgets hold what was read.
- A selected row and a badge cost what they did after E1, so one tooltip and one menu for a table took out no render of the rows. The posts list still keeps the main thread busy for 3.9 s of its first visit. T74.23 finds out with what.

- **T74.7:** the request says what it does: core's `visitOptions` sends `X-Halogen-Save-Session: true` with each write and each partial visit that the user starts, and a whole page saves without it. Each edition's panel stack decides it before the session starts (`go/internal/panelsession`, `read_session.rs`), and a request that reads writes to no store. A `423` has no second try, since nothing but a write waits for the lock.
- **T74.7, a session that ends:** a form that isn't saved keeps its page and its values under one toast that opens the login in another tab. Files uploaded before the session ended are chosen again.
- **T74.8:** the map sits beside the names, not once per page, since a once prop and a deferred one each bring their own. Lucide's map of every icon still loads for a name that no response draws: an option of a search, an activity entry's component and a preview of the docs.
- **T74.9:** a tab that an older deploy opened gets the current messages, which the browser doesn't keep.
- **T74.10:** the once keys are a hash of the contents, so no process has to agree with another.
- **T74.11:** the form is one stable store, and a list draws again when its items come, go or move.
- **T74.12:** one tooltip, one popover of reasons and one menu per group for a table, and each shortcut once.

**T74.13** (#288). `Panel::ssr()` and `Panel.SSR()`, off by default, with one Node process for every panel of an application.

- The renderer's build adds `ssr.js` to the bundle, and `halogen:ssr` writes it to `bootstrap/ssr` on each deploy, where both editions' Inertia look for it.
- Charts, editors and a host's or a plugin's components keep their place in the server's page and are drawn by the browser. The guest pages, the error page and a host's own pages stay the browser's, as does a page whose render fails.
- The page's content is `inert` until the browser has hydrated it, so nothing that a user types is lost.
- Left for the first trace: the milliseconds in the docs, the budgets of the server's page and the memory of the Node process.

**T74.23.** A profile of the demo's posts list at a processor four times slower, by what led each number:

- **A badge response:** 40 % was the page's chart drawn again, and 25 to 50 % the whole document styled again, since the renderer wrote `lang` and `dir` with every answer. Both are gone.
- **A selected row:** 47 % was Playwright finding the checkbox, which the trace's clicks leave out from here on. Of the rest, the row's colour transition leads, then the selection bar's measuring. A selection rendered its row alone already.
- **The first visit:** the first render is 28 %, the chart 16 %, `lang` and `dir` 9 %, the toolbars' measuring 8 % and the pinned columns' offsets 5 %. The list drew four times more than it had to, once for each late prop, and draws once.
- Recharts draws a chart in five commits, and the fonts that arrive late lay the page out again: both stay.

The same trace before the fix and after it (runs 49688361593 at `9bc7fbe6c` and 49696655232 at `ead82d30e`), main thread for each action:

| Action | Rust | Go |
|---|---|---|
| A badge response | 231 to 19 ms | 108 to 14 ms |
| A row selected | 217 to 81 ms | 118 to 72 ms |
| A letter typed | 26 to 22 ms | 13 to 19 ms |

Go's second runner was about 1.5 times slower, which is the letter's rise. The posts list's first visit is usable after 3,105 ms in Rust, from 3,671 ms, and after 2,950 ms with server rendering, from 3,445 ms.

**T74.14 to T74.17** (#280). The bench at a million rows, before them and after (run 49682111534 at `bac79db8c`):

| Case, median | Rust, PostgreSQL 18 | Go, PostgreSQL 18 | Go, SQLite |
|---|---|---|---|
| posts: list | 292 to 22 ms | 329 to 32 ms | 1,170 to 58 ms |
| posts: search | 1,330 to 290 ms | 2,800 to 259 ms | 444 to 301 ms |
| posts: search an author | 22,900 to 1,617 ms | 27,100 to 1,286 ms | 826 to 373 ms |
| posts: filter | 761 to 52 ms | 812 to 60 ms | 5,300 to 35 ms |
| subscribers: sort by name | 198 to 181 ms | 363 to 200 ms | 2,400 to 244 ms |
| subscribers: deep page | 245 to 239 ms | 257 to 99 ms | 128 to 103 ms |
| comments: list | 158 to 117 ms | 3.5 to 3.5 ms | 3,000 to 2.7 ms |
| dashboard | 158 to 125 ms | 170 to 131 ms | 3,100 to 686 ms |

The posts list's sums come in a request of their own, 215 ms, 172 ms and 284 ms.

- **T74.14:** the branches of a search are a union of keys, and the index's score joins only the records that it finds. The stored vector is an opt-in, `search_vector`, whose column the application's migration adds.
- **T74.15:** Rust has no name for a place of the nulls (U22), so an order that an engine's index can't give sorts by whether the value is missing first. `halogen:doctor` reads the default order of a list of 100,000 rows or more against its table's indexes, and names the one it lacks.
- **T74.16:** the badges are a `union all` of one count each rather than one conditional aggregate (R3), which would read every row that any tab holds. A count of pending comments still grows with them.
- **T74.17:** a page's groups join the value that one sampled record of each holds rather than a `where in` of their values (R7), so the engine compares them as it groups them. The sums of every match are a deferred prop in a group of their own.

**T74.2, MySQL 8.4 at a million rows, before T74.14 to T74.17** (run 49661892540, InnoDB's default buffer pool of 128 MB):

| Case | Median | What its plan reads |
|---|--:|---|
| subscribers: list | 21.7 s | 309,756 rows by key for a count that stops at 10,001 |
| subscribers: sort by name | 62.2 s | a million rows by key |
| subscribers: deep page | 44.4 s | a million rows by key, then a sort of half of them |
| posts: list | 2.6 s | a scan of the table |
| posts: search | 8.2 s | the full-text matches, then each row |
| posts: filter | 88.3 s | 499,542 rows by key, for the page and again for the count and the fees' sum |
| comments: list | 58.3 s | 299,951 pending comments and the post of each |
| dashboard | 61.3 s | the same pending comments |

The time is one thing in each: an index finds the rows, and InnoDB then reads each one by its key, 0.07 to 0.1 ms a row once the table is larger than the buffer pool. An order, a count or a sum that its index covers doesn't.

**T74.2, every engine at a million rows, after T74.14 to T74.17** (run 49718638212 at `f3b457617`, InnoDB's buffer pool at 8 GB). Medians in ms, Rust and then Go where both ran:

| Case | PostgreSQL 19 | SQLite | MySQL 9.7 | MariaDB 12.3 |
|---|--:|--:|--:|--:|
| posts: list | 22, 32 | 39, 51 | 77 | 291 |
| posts: filter | 45, 48 | 23, 34 | 1,297 | 1,023 |
| posts: summaries | 158, 140 | 254, 236 | 2,275 | 308 |
| posts: sort by author | 328, 209 | 361, 420 | 5,904 | 4,456 |
| posts: search an author | 1,476, 1,251 | 276, 375 | 884 | 1,070 |
| subscribers: list | 3.8, 4.7 | 3.1, 4.0 | 693 | 563 |
| subscribers: search | 30, 43 | 69, 100 | 1,270 | 1,206 |
| subscribers: deep page | 67, 308 | 81, 92 | 2,655 | 335 |
| comments: list | 117, 3.5 | 685, 2.4 | 1,825 | 906 |
| dashboard | 120, 137 | 704, 622 | 1,871 | 522 |

With a pool that holds the tables, MySQL's cases of 20 to 90 s are gone. The slow ones that were left ran again with The Forge's indexes changed and the bench's seed fixed, one engine at a time: MySQL (run 49724095806), MariaDB (49727186748) and Go on PostgreSQL (49727391825).

| Case, median in ms | MySQL 9.7 | MariaDB 12.3 | Go, PostgreSQL 19 |
|---|--:|--:|--:|
| posts: filter | 1,297 to 67 | 1,023 to 269 | 48 to 58 |
| posts: summaries | 2,275 to 1,274 | 308 to 256 | 140 to 164 |
| posts: sort by author | 5,904 to 5,652 | 4,456 to 2,903 | 209 to 276 |
| subscribers: list | 693 to 42 | 563 to 35 | 4.7 to 5.6 |
| subscribers: deep page | 2,655 to 2,440 | 335 to 168 | 308 to 102 |
| comments: list, with T74.24 | 1,825 to 4.4 | 906 to 3.0 | 3.5 to 4.3 |
| dashboard | 1,871 to 852 | 522 to 379 | 137 to 136 |

Each run has a runner of its own. A statement whose plan stayed the same took 0.95 to 1.12 times as long on MySQL, 0.49 to 1.00 on MariaDB and 1.04 to 1.27 on PostgreSQL. So MariaDB's deep page, sums, sort by author and dashboard are a faster runner: their plans and rows are the same. These runs also had an index on the subscribers' `(publication_id, status, id)`, which no plan read, so it isn't in the migrations.

What changed, in both editions:

- **The posts' filter.** InnoDB doubles its estimate of a range and caps it, MySQL at half of the table and MariaDB at all of it, so the half of the posts that is published looks like every post. On that tie MySQL takes the index with fewer columns and MariaDB the first one made, which was the stage's on both. The two order indexes hold the same columns, the filter's made first, and the page reads 10 rows. MySQL's count took `(published, published_at)`. That index and `(published_at)` are gone, since every query on them names the publication.
- **The pending comments on MySQL.** It costs an index by the lengths that its columns declare, so a status of 255 characters lost to reading a million comments by key. `comments.status` has 20.
- **The fees' sum on MySQL.** It reads every post through the first index on the publication, which is `(publication_id, id)`, in the table's own order.
- **The seed.** A reader's status and first name came from the same bits, so each name had one status and the index by address began with 300,000 readers who aren't subscribed. The subscribers' count on MySQL and MariaDB and the sort by name read past them, in T74.14 to T74.17's table too: Go's sort by name on PostgreSQL takes 5.7 ms, not 185.

What stays slow, and what a host can do:

- **posts: sort by author,** 5.7 s on MySQL and 2.9 to 4.5 s on MariaDB: an order over two tables' columns has no index, so both write every joined post to a temporary table. Filter the list first, or keep the name on the record with an index.
- **subscribers: deep page,** 2.4 s on MySQL: past its estimate of half of the table it costs an index in the list's order as a full scan, so it sorts 700,498 readers. Page by keyset.
- **posts: summaries,** 1.3 s on MySQL: the sum reads the fee of every post by its key. An index on the tenant and the summed column answers it alone.
- **dashboard,** 852 ms on MySQL, 0.6 to 0.7 s on SQLite: a comment has no publication, so the count looks up the post of each of 299,951 pending comments. The comments list no longer waits for it (T74.24). The dashboard does, since The Forge declares that widget eager, which fits a queue of its size. Leave `eager` out for a long one, or keep the tenant's key on the record.
- **subscribers: search,** 1.2 to 1.3 s on MySQL and MariaDB before the seed's fix: no B-tree index finds a part of a word, so the count read 531,607 readers on MySQL. Search by full text or through an engine.
- **posts: search an author,** 0.9 to 1.5 s but on SQLite: the order by relevance reads each of the author's 142,570 posts. A list whose author column isn't searchable looks for no author.

Go's deep page on PostgreSQL took 99 (on 18), 308 and 102 ms (on 19) in three runs, by its plan: the key's walk in the first and the last, a bitmap scan and a sort in the second. After five runs of a prepared statement PostgreSQL may keep one plan for any values, and here the two are close. What tips it wasn't measured.
