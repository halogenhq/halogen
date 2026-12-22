# What to fix, cut and prove, 2026-12-22

Earlier rounds asked what other panels have that Halogen lacks. This one asks what must be right, what should go, and what a team needs before it trusts Halogen. Four readings of `d7d7ff0145`: the public surface, a developer's first week, production and the 1.0 gate, and what panel users ask for. Nothing was built or measured.

**In short.** Halogen covers nearly every request that panel users make. It lacks outside users, and it goes quiet where people get stuck. So this round adds two small things, fixes what fails quietly, and deletes more rows than it opens.

**The limit.** No issue or pull request on a `halogenhq` repository comes from an outsider, bots aside. The order below rests on code, docs and other projects' trackers.

## Fix

| # | What | Evidence | When |
|---|---|---|---|
| 1 | `/ready` fails on problems alone, not on advice | It answers 503 for any doctor finding, and a searched table's 100,000th row is one (`go/doctor.go`, `go/internal/inspection/inspection.go`, `rust/halogen/src/console/doctor.rs`). Every replica would leave the load balancer together | 0.5.1 |
| 2 | An error boundary around host components and the page | The renderer has none, so by React's rules a component that throws unmounts the panel. A lazy chunk that fails to load does the same | 0.6 |
| 3 | The log says why a login was refused | A wrong password and a user that the panel denies write the same line. The page goes on saying nothing | 0.6 |
| 4 | A delete that a foreign key refuses answers with a message | A `500` by the Backlog's row. Both frameworks classify the error, and Halogen doesn't read it | 0.6 |
| 5 | Forms ask before unsaved changes are lost, by default | Off by default. A reload loses the work | 0.6 |
| 6 | The first production administrator | No page explains it, and Go's `make:halogen-user` leaves a `role` column empty | Docs in 0.5.x, the command in 0.6 |

## Cut

| # | What | Why |
|---|---|---|
| 1 | The typed `Catalog`, for Laravel's `lang` files (T35.14) | A host's word has four sources. 1,323 lines. The doctor reports what isn't translated |
| 2 | Twelve roadmap rows: ten of the Backlog, T50.6's rest and T53.7 | Two are done, and most of the others say themselves that nobody needs them |
| 3 | D55's review of each revision of Filament's specification | It opens tasks on another project's schedule. Read it for ideas |
| 4 | About 39 setters in Rust and 38 in Go: duplicates, a select's five messages, looks that neither Forge uses, four account slugs | One batch in 0.6, so that hosts upgrade once |
| 5 | `ssr.js` in a panel that doesn't render on the server | 2.2 MB of the 9.6 MB in each binary |
| 6 | T21.2's and T21.3's size limits, budgets and screenshot baselines | D87 dropped them |

Freeze, and wait for users: more AI surface, more collaborative text, more official plugins.

## Add

| # | What | Evidence |
|---|---|---|
| 1 | A row group that starts folded | Filament's most upvoted idea, 41 votes. `Group` has `collapsible` alone |
| 2 | Go's labels, colors and icons of an enum for columns and buttons | Every reader of the tutorial copies 40 lines. Rust derives them |

## Write

- A guide to a panel beside a Laravel PHP application: the shared database, who owns the migrations, password hashes, sign-in, and Nova's names beside Halogen's. A team with more than 200 Nova classes calls the admin its biggest blocker ([laravel/rust#160](https://github.com/laravel/rust/issues/160)). Prove it on a real PHP database first.
- The tutorial from the generator's output, showing what changes. It has the reader paste 1,772 lines of Rust or 1,280 of Go.
- The deployment page: what a CDN may cache, two versions behind one address, one name for the binary.
- What lists already do and no table page says: a range with Shift, pinned columns.
- How long an edit takes to show in Shop, in each language, measured.
- A phone field from `tel` and an existing package. An order with its items on one form. What can't be replaced in a built-in page, and what to use for it.

## Prove, before 1.0

- Advisories for the security fixes that reached a released version, on GitHub and in RustSec, and a release step that publishes them. 0.5.0 lists 21 security entries and has no advisory.
- `cargo-semver-checks` and `gorelease` on the release branches.
- `1.0.0-rc.1`, held four weeks, with one application by someone else in each language.
- Support terms that one maintainer can keep: 60 days of security fixes for the last minor on the previous Laravel minor, and a time to answer a report.
- Five outside users: a pinned discussion that the installer and the docs link to.

## Refused

A PWA, chunked uploads, camera capture, a page builder, SQL Server, an HTML source button and replacing the layout's markup, whatever their votes elsewhere. Codemods, an LTS line, a metrics API and an eject command. Cargo features for AI, the API and collaboration, which save 21 of 564 crates at most.
