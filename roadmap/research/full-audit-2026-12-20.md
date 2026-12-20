# Full audit, 2026-12-20

Three read-only reports of 2026-12-20, synthesized: an audit of every task's status against the code, a review of what competing admin panels have that Halogen lacks, and a review of Halogen's readiness for 1.0 with the frameworks' latest changes. They read `origin/main` at `cc8f0992ee`, laravel-rust `0.x` at `93222d0` and `go.laravel.com` `0.x` at `acdf46e`, both the heads of their branches. Nothing was built or run; upstream states come from `gh` and were checked again before the roadmap changed.

## The status audit

It checked the 83 phase specs and their 776 task rows, the README's milestones, releases, order, Backlog and both upstream registers, and the pull requests merged from #663 to #941. Open, blocked and caveated tasks were read in depth, and every other done task on its one or two load-bearing claims.

| Verdict | Rows |
|---|---|
| Done, but something is missing | 11 |
| Open, but done | 2 |
| Blocked on an ask that upstream closed | 2 |
| Blocked, with the wrong reason or ask | 5 |
| Phases whose status disagrees with their rows | 13 |
| Backlog rows already fixed | 5, and one that belongs to P15 |

- **Done, but something is missing:** P12 T12.5 (b9e11fc3d8 deleted the only test of the parent denial), P15 T15.5 (Rust answers a third email code with a redirect where the acceptance and Go answer `429`), P50 T50.6 (a page registered twice with a configuration), P54 T54.5 (the MCP conformance suite's authorization-server job left CI with `tests.yml` in #194), P56 T56.15 (three pages keep `roadmap: [P56]`), P59 T59.7 (Rust Shop compiles none of the HTTP API guide's samples), P66 T66.5 (Translatable has no release or listing, as its siblings), P69 T69.13 (LG2, LG4 and LG17 unfiled), P70 T70.47 (Go's `describe-resource` has no JSON Schemas, excused "until T70.64", a task that never existed), P73 T73.24 and T73.39 (two `http::handlers` imports from domain modules, and a module with both a file and a directory, both after their waves).
- **Open, but done:** P65 T65.32 (the directory's pages are live, halogenhq/website#19, and the index's first site is deleted, halogenhq/plugins#8) and P71 T71.12 (#853 draws the charts with Chart.js).
- **Blocked on a closed ask:** P45 T45.3 (U23, laravel/rust-framework#1233) and P51 T51.6 (U20, #1237) were closed on 2026-12-18 without a change, so waiting can't lift them.
- **Blocked, wrong reason:** T45.7 waits on U31 (#1223, open), not on a batched verify; T42.1 has no ask filed against Inertia; T55.1's suite is at 0.2.0, whose ask is modelcontextprotocol/conformance#453; T73.21 waits on LG22, which was never filed and which Halogen does without; T66.9 waits on community authors, which is `blocked`.
- **CI:** the nightly full round failed on 2026-12-17, 12-18, 12-19 and 12-20. #936 fixed the causes and its branch run passed every job, so the next nightly on `main` is T36.10's evidence.

## The competitor review

It read Filament 5.12.7 and 6.x, Filament's specification of 2026-12-18 and its plugin directory, Nova 5.12.3, React-Admin 5.15.9, shadcn-admin-kit 2.0.0, Refine and Laravel's React starter kit. About 60 gaps came out, each with its value, its effort and the phase that owns its area; paid-only items and the Vue and Svelte renderers were left out.

The fifteen it ranks first, by value over effort with demand breaking ties:

| Rank | Gap | Value | Effort | Task |
|---|---|---|---|---|
| 1 | Previous and next record | medium | S | P42 T42.12 |
| 2 | Time zone, country, currency and language selects | medium | S | P28 T28.7 |
| 3 | An environment indicator | medium | S | P23 T23.8 |
| 4 | Progress column, entry and stat | medium | S | P24 T24.6 |
| 5 | A stat's range picker | medium | S | P11 T11.8 |
| 6 | A record's files deleted with it | medium | S | P30 T30.7 |
| 7 | Delete your own account | medium | S | P14 T14.11 |
| 8 | Passkey sign-in | high | M | P15 T15.10 |
| 9 | Managers over has-many-through, morph-many and morph-to-many | high | M | P9 T9.8 |
| 10 | Restore an earlier value from the activity log | high | M | P53 T53.6 |
| 11 | A calendar layout | high | L | P48 T48.7 |
| 12 | A kanban layout | high | L | P48 T48.8 |
| 13 | Sparkline column and entry | medium | M | P24 T24.7 |
| 14 | An icon picker | medium | M | P28 T28.8 |
| 15 | Peek a related record | medium | M | P33 T33.7 |

- **Most demand:** ranks 8 to 12. Filament's calendar and kanban plugins pass 1.5M and 0.4M downloads, Nova ships passkey sign-in since 5.9.0, and Filament's core has the relation kinds.
- **After these:** discussions that resolve, follow and link, and the collaboration center (P60); the work inbox and approval rounds, once the specification's matrix is redone (Backlog); code editor languages (P31), workbook styling (P17) and Edit and Create in a modal for any resource (P50); phone input and maps through community authors (P66 T66.9).
- **Where Halogen is ahead:** compile-time types and policies, one contract and conformance corpus for two backends, a real SPA, collaboration and AI in core for free, operability, security defaults, a deploy without Node, free official plugins, and English and Vietnamese checked at boot.

## The readiness review

| Area | Grade |
|---|---|
| Security | B- |
| Performance | B+ |
| Accessibility | B |
| Docs | B+ |
| Developer experience | B |
| CI health | C+ |
| Release machinery | B |
| Scope and the gate's ledger | C |
| Databases | B |
| Design system | B+ |
| Locales | A- |

Grades: A ready, B ready with listed gaps, C real work left, D blocked.

- **The gate** is held by work and decisions, not by quality: Y8 (T36.10 to T36.12), wave Z (T43.10, T18.6) and P21 are open, P66's plugins wait for their release, and P71 is on hold by the maintainer.
- **Concrete gaps:**
  - six account throttles in each edition key by the exact address where login keys by the IPv6 `/64` (laravel/rust-framework#1294, laravel/go-framework#736);
  - `docs/rust/integrations/providers.md` says the AI SDK defaults to Anthropic, where #1337 made it `laravel-cloud`;
  - twelve pages carry `roadmap` front matter, and four samples under `rust/examples/shop/samples/roadmap/` compile in no target;
  - T59.7's HTTP API samples;
  - no green nightly full round on `main` yet;
  - Go's `describe-resource` without JSON Schemas (T70.59).
- **The frameworks:** both pins are the heads of `0.x`, and neither framework has tagged 0.5 or named a date. Laravel for Go takes issues and no outside pull request since 2026-12-18 (laravel/go-framework#757). Halogen's open asks are laravel/rust-framework#1223, #1224, #1227, #1235, #1304, #1320 and #1339, and laravel/go-framework#719; #1225, #1233 and #1237 closed without a change, and go#511 and #486 closed unmerged.

## What changed in the roadmap

- **Statuses:** every row of the audit's first three verdicts outside P71, and the five wrong blocks, corrected, with T15.9 (from the Backlog's row on the third email code), T70.59 (`describe-resource`'s JSON Schemas) and T70.60 (Go's assistant on laravel/go-framework#741, the owner that the "After 1.0" milestone lacked, renamed "Go's AI SDK"). T45.3, T51.6, T42.1 and T73.21 wait for the maintainer's call under D38. P71's spec was left as it stands, so T71.12 keeps its row there.
- **Phases:** P26 and P40 go to review, P49 and P67 to done, P21 to in progress; P12, P15 and P54 reopen, and P9 and P19, which had no open row, take T9.8 and T19.7. The README's milestones, the 0.4.1 release row, the release paragraph and line 7 (D72) follow.
- **The competitor gaps:** the fifteen are tasks in their phases, each in both editions with its contract change, its place in The Forge and its effort, and they run first as waves F1 to F3 (D84). Their phases reopen: P9, P11, P14, P15, P23, P24, P28, P30, P33, P42, P48 and P53.
- **The readiness gaps:** P46 T46.10 (the throttles), P56 T56.18 (the providers page), P19 T19.7 (the twelve pages), T59.7 reopened, T36.10's evidence, and T70.59.
- **The release:** the maintainer decided on 2026-12-20 that 0.5.0 ships on Laravel 0.4 from `release/0.5`, with Rust's assistant on Halogen's own AI clients, and that 0.6.0 moves to Laravel 0.5 (D83, which amends D75).
- **Upstream:** the laravel-rust register counts the open asks again, closes U2, U7's #547, U20, U23 and U60, and adds #1142 and #1339. The Laravel for Go register and D38 follow #757: LG2, LG4, LG5 and LG17 are to file as issues, and nothing was filed.
- **Backlog:** the rows that #759, #777 and #798 fixed and the Precognition row that P75 T75.3 settled are gone; the stale-pages row keeps its two pages; the chart labels row keeps the horizontal bar's case; the action group's row asks only for its test.

## Left out

- **Findings with no row yet,** each for its phase when it next opens: T40.2's scope test in Engine mode; T26.1's select column, whose export writes the raw value; UX-016's kept input (P51) and UX-048 (P38); per-place action icons (P72); a saved screen that expands its answer again and an answer's cards with no sort on a phone (P77 T77.5); a Rust MCP test of a stale `update-record` (P55); #1339 cited in `rust/halogen/src/assistant/providers/tests.rs` (T56.17); T73.37's two lint gaps; the drift of P67's "about 20 methods" per trait.
- **Stale notes in done rows,** mostly paths and names that later phases moved (`crates/` for `rust/`, ts-rs, `tests.yml`, renamed setters), which the audit lists per phase. They change no status.
- **`conformance/dev-mcp/cases.json`'s note** that names T70.64, which T70.59 replaces when it removes the Go exception.
