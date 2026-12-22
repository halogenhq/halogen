# P21: Launch

- **Status:** in progress: T21.5 is done (v0.3.0); T21.1 to T21.4 and T21.6 to T21.9 wait for the gate
- **Effort:** about 12 lane-days (estimate) beside the fixes, which land in the phases that own them: the gate's ledger 0.5, the release candidate on CI 2, the audits 4, the Rust docs 1, 0.3.0 0.5, the changelog and guides 1.5, 1.0 0.5, the website and the demo 1.5, the announcements 0.5
- **Source:** D8, D16, D38, D60, D62, D63; the parity research's sections 5 and 6 (`roadmap/research/filament-parity-2026-12-02.md`), whose addition for P21 is that 1.0 is published only after the gate; the roadmap's Releases section; `.craft.yml` and `.github/workflows/release.yml`
- **Milestone:** Halogen 1.0, step 4 of [the roadmap](../README.md#4-halogen-10). D91 sets when it comes: on Laravel 1.0 or later, after a candidate held for four weeks and outside use.
- **Depends on:** the gate: every must-v1 phase of the roadmap's table complete and verified, wave Z last (P43 T43.10's coverage, P19 T19.7's pages, P18 T18.6's re-freeze of schema v1), on wave Y2's hardening (P36 T36.8, CI as the gate, and T36.9, the security review; P38 T38.5 and T38.8, the bench on the release candidate) and wave Y8's verification of what waves Y4 to Y7 added (P36 T36.10 to T36.12: CI as the gate for it, its security review, and accessibility and visual baselines per renderer). T21.5, the 0.3.0 release, depends only on the maintainer's setup of the release workflow and runs first.
- **Upstream:** none of its own. T14.8 waits on U14 (laravel/rust-framework#1227, open), T45.7 on U31 (#1223, open), T55.1 on modelcontextprotocol/conformance#453 and P66 T66.8's retry on U10 (#1235, open). T45.3's SQLite folding and T51.6's invitation have no open ask, since U23 and U20 were closed on 2026-12-18 without a change, and T42.1 and T73.21 have none filed: T21.1 records the maintainer's decision on each under D38. Only Go's provider layer of P56 waits on an AI SDK, under D60's exception (U41, laravel/go-framework#741).
- **Priority:** the launch (D8, D16)
- **Goal:** Halogen 1.0 is published once v1 is complete and verified: every must-v1 phase done, the release candidate green on CI across every engine and every laravel-rust version CI tests, audited for security, performance and accessibility with every finding fixed, documented whole in the Rust docs, released through the release workflow with its changelog and upgrade guide, served by the website at 1.0, and announced by the maintainer.

**Binding rules.**
- **Published only after the gate** (the parity research, sections 5 and 6; D8). No crate or npm package carries 1.0 until T21.1 to T21.4 hold on one commit of `main`. The 0.x releases continue until then (D8).
- **Verified by CI and audits, not by local runs.** The gate's evidence is CI on the release candidate's commit (T36.8 makes CI the gate) and the audits' reports; the orchestrator's local runs are a supplement and prove nothing here.
- **Fixes land where they belong.** A failure or finding becomes a task of the phase that owns the code, with its demo place, fixed through that phase's pull request; this phase records it and waits for it. A fix never lands as a workaround in a release branch.
- **Go is in every release since 0.5.0** (D8, P70 T70.44): 1.0 tags the Go module `go/v1.0.0` on the commit of `v1.0.0`, beside the crates and the npm packages.
- **Whole pages.** Every docs page, README, `SECURITY.md` and skill that a task changes is rewritten whole (AGENTS.md).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T21.1 | **The gate's ledger.** See the notes below. | `roadmap/README.md` (the phase table, the milestones, the Backlog), the status lines of the phase specs | todo |
| T21.2 | **The release candidate on CI.** See the notes below. | `roadmap/phases/p21-launch.md` (the runs), the fixes in the phases that own them | todo: one green full round on the candidate, `cargo-semver-checks` and `gorelease` on release branches. D73, D75, D87 and D88 replace the engines, versions, sizes and baselines that its notes name |
| T21.3 | **Security, performance and accessibility audits.** See the notes below. | `roadmap/research/release-audit-<date>.md` (created), the fixes in the phases that own them | todo: security and accessibility gate, and performance is measured and reported (D87) |
| T21.4 | **The Rust docs, complete.** See the notes below. | `docs/rust/**`, `docs/shared/**`, `README.md`, the crates' and packages' READMEs, `rust/examples/shop/**` | todo: P80 wrote the docs. Left: the API docs and the READMEs, in both languages |
| T21.5 | **0.3.0 through the release workflow.** See the notes below. | `CHANGELOG.md`, `docs/rust/upgrade/0-3.md`, `roadmap/README.md` (Releases) | done: `v0.3.0` |
| T21.6 | **The changelog, the upgrade guide and the support terms for 1.0.** See the notes below. | `CHANGELOG.md`, `docs/rust/upgrade/{index,1-0}.md` and their `meta.json`, the docs skill's `outline.md`, `docs/shared/support-policy.md`, `SECURITY.md` | todo |
| T21.7 | **The 1.0 release.** See the notes below. | the release workflow's run, `.craft.yml` (the Go target when P70 is done), `roadmap/README.md` (Releases, the milestones, P21's row) | todo: `1.0.0-rc.1` first, held for four weeks |
| T21.8 | **The website and the demo at 1.0.** See the notes below. | `halogenhq/website` (its own repository), the demo's deploy in `rust/examples/demo/deploy/cloudflare` | todo |
| T21.9 | **The launch announcements, as drafts.** See the notes below. | none in this repository: the drafts go to the maintainer | todo |

**T21.1 notes**
- **Every must-v1 phase is `done`** in its spec and in the roadmap's table: every phase but P21 and P70, Go parity (D16). A task left open is done, superseded with its reason, or decided below.
- **Provider support (D60).** Count T56.17 as decided while U41 is open. The ledger records both MCP servers as stable (D68).
- **Blocked tasks (D38).** For each task still waiting on an upstream ask, the maintainer decides whether 1.0 waits for it or ships it as a documented limitation; a limitation is stated on the docs page of its feature, and the task stays `blocked` in its phase, which the ledger then counts as decided.
- **The Backlog.** Each row is taken by a phase and done, or kept for after 1.0 by the maintainer's decision, written on its row.
- **The schema.** P18 T18.6 has re-frozen schema v1: `conformance/corpus/v1.sha256` matches the corpus, and builder parity and the contract's suites pass in Rust and in whatever Go builds.
- **The demo's coverage.** P43 T43.10 is done: every feature in the coverage map has its place, and each "Not placed" row says why.

**T21.2 notes**
- **The candidate** is one commit of `main` after T21.1. On it, every workflow is green and required (T36.8): `tests` (Rust on laravel-rust's minimum, its latest release and its `0.x` branch; the demo on PostgreSQL, MySQL, MariaDB and SQLite at the oldest and latest release of each that the matrix names; the `skeleton` job; the E2E on all four engines under each renderer, React, Vue and Svelte, with its committed baselines; the contract's copies and the build output against their sources; the `go` job on its three Laravel Go legs), `assets` with its size limits, the bench's regression check, `cargo deny` and `npm audit`.
- **This run is the batched verify.** Each failure becomes a fix in its phase (a `fix/` branch through a pull request), and the run repeats on the commit that holds the fixes, until one commit is green throughout. The notes record each run's ID and what it found.

**T21.3 notes**
- **Three read-only Codex audits** of the green candidate, each with its checklist, its evidence (file and line, or the request and response) and a severity for each finding:
  - **Security:** T36.9's and T36.11's checklists on everything that landed after those reviews (wave Z and T21.2's fixes), and an adversarial pass over every route of every panel and tenant, the contributors' portal, guest access, uploads and private files, exports and imports, the CSP, plugins' routes and hooks, the official plugins, the session lock, the maintenance bypass, the MCP server with its OAuth and tokens, the HTTP API, and the assistant's tools and generative UI.
  - **Performance:** the bench's numbers on the candidate (P38 T38.5 and T38.8) against the budgets that the performance guide publishes; queries per page and per partial reload of The Forge's lists, forms and dashboards; each renderer's bundle against its size limits; and the export and import paths at a million rows.
  - **Accessibility:** WCAG 2.2 AA (D37) beyond what axe finds, under each renderer: keyboard paths through every page kind, focus order and its return after a modal or a sheet, names and live announcements, target sizes under a mouse and a coarse pointer, contrast in both themes and densities, reduced motion and right-to-left layouts.
- **Each finding** of medium severity or above becomes a task in its phase, fixed and verified by CI on the candidate before T21.7; a lower one is fixed or recorded with the maintainer's decision. `roadmap/research/release-audit-<date>.md` records the checklists, the findings and where each went.

**T21.4 notes**
- **The checks pass on the candidate:** `cargo test -p halogen --test docs` (the outline, the pages, the sidebars, the links, the Go pages' list and headings, the shared pages), Shop's doctests and docs previews, and the renderer's `previews` test.
- **Nothing is unbuilt in the docs:** no page keeps `roadmap` front matter and no sample is `rust,ignore`, which `only_samples_of_phases_not_done_are_ignored` enforces once every v1 phase is `done`. The chat guide states the provider exception if U41 is open.
- **The API docs:** `cargo doc` with `-D warnings` and the driver feature passes for `halogen`, `halogen-schema` and `halogen-macros`, and docs.rs builds the four crates from their metadata.
- **The READMEs** (the root's, the crates' and the npm packages') describe 1.0 and link the pages that the outline gives each subject.

**T21.5 notes**
- **The setup, the maintainer's:** the GitHub App whose token may push to `main` and `release/**` (`RELEASE_APP_CLIENT_ID`, `RELEASE_APP_PRIVATE_KEY`), the `release` environment that only the maintainer approves, and trusted publishing for `@halogenhq/core` and `@halogenhq/react` on npm and for `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` on crates.io, each naming `release.yml` and the `release` environment (the roadmap's Releases section).
- **The release:** `CHANGELOG.md`'s Unreleased becomes `[0.3.0]` and `upgrade/0-3.md` covers every breaking change; the workflow's `prepare` stage cuts `release/0.3.0`, whose CI passes, and its `publish` stage publishes and tags.
- **Checked after it:** crates.io lists the four crates at 0.3.0, npm lists both packages at 0.3.0 with a provenance statement from trusted publishing, `v0.3.0` tags the release commit, the GitHub release is marked a prerelease with the changelog's section as its notes, `release/0.3.0` is merged into `main`, and the website's release line serves 0.3.0. Anything the run needed by hand becomes a fix of the workflow before T21.7.

**T21.6 notes**
- **`CHANGELOG.md`'s `[1.0.0]`** describes every package that 1.0 publishes, the Go module among them.
- **`upgrade/1-0`** takes a host from the last 0.x release to 1.0, with its row in the outline and the Upgrade guides' `meta.json`, and `upgrade/index` is rewritten whole to list it. It belongs to the Rust docs: the Go docs get a guide only for a release with a Go migration (D63).
- **The support terms** that `docs/shared/support-policy.md` gives from 1.0 on (features on the latest major, bug fixes for it and its predecessor, security fixes for the predecessor for a year after its successor ships) are confirmed by the maintainer and the page is rewritten whole for 1.0; `SECURITY.md`'s supported versions follow.
- **Compatibility (D60, D68).** AI access, the panel's MCP server, the assistant, dev-time MCP and the HTTP API are stable at 1.0 in both languages. Only Go's assistant provider layer is experimental, until Laravel Go's AI SDK (laravel/go-framework#741) replaces it as Rust's did in P56 T56.17. Its API may change in a minor release until then.

**T21.7 notes**
- **The release:** with T21.1 to T21.6 done on the candidate, the workflow's `prepare` stage cuts `release/1.0.0`, its CI passes, and `publish` publishes `halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`, `halogen-vue` and `halogen-svelte` on crates.io and `@halogenhq/core`, `@halogenhq/react`, `@halogenhq/vue`, `@halogenhq/svelte` and `@halogenhq/conformance` (public since P65 T65.4) on npm, with trusted publishing set up for each package that 0.3.0 didn't publish, tags `v1.0.0`, writes a GitHub release that isn't a prerelease, and merges the branch into `main`.
- **Go:** `.craft.yml`'s Go target (P70 T70.44) tags `go/v1.0.0` on the same commit, and proxy.golang.org resolves `halogenhq.dev/halogen@v1.0.0`.
- **Checked after it:** each registry lists 1.0.0, a fresh application installs it as the installation page says (`cargo add` and a renderer, or `go get`), and `roadmap/README.md` records the release, P21 `done` and the Launch milestone done.

**T21.8 notes**
- **The website** (`halogenhq/website`): its release line points at `v1.0.0`; the docs' version selector serves 1.0 as the latest release under `1.x`, keeps `0.x` at the last 0.x release and `main` as the development line, which D63's URLs take as a third value; the changelog page shows 1.0.0; `llms.txt`, `llms-full.txt` and each page's Markdown are served per language at `1.x`; the `go-import` tag is unchanged. It is built and deployed by hand: the website's repository is private, so GitHub Actions bills its minutes, and Workers Builds' image can't run the Chromium that draws the previews.
- **The demo:** demo.halogenhq.dev runs main's latest commit, which the `demo` workflow deploys after each change to what The Forge is built from, so at the release it runs `v1.0.0`'s.

**T21.9 notes**
- **Drafts only; the maintainer edits and posts them** from their own accounts: a thread for X in English with the link in a reply, a post for the website's blog, a submission to Laravel News Links, an entry for This Week in Rust's updates, and the awesome-laravel-rust entry's text for 1.0.
- Each draft states what 1.0 is in plain words, with facts checked against the released packages and the docs (versions, what ships, what is experimental, the state of Halogen for Laravel Go), friendly to Filament and naming nothing that hasn't shipped as shipped. No draft is committed to this repository.

**Acceptance**
- Every must-v1 phase is `done`, each blocked task and Backlog row is decided, and schema v1 is frozen (T21.1).
- One commit of `main` is green on every workflow, every engine and every laravel-rust and Laravel Go leg that CI tests, with each run recorded (T21.2).
- The three audits are recorded, and every finding of medium severity or above is fixed and verified on the candidate (T21.3).
- The Rust docs and the shared section pass every docs check, and nothing remains unbuilt in them (T21.4).
- 0.3.0 was published through the release workflow with trusted publishing, before 1.0 (T21.5).
- `CHANGELOG.md`, `upgrade/1-0` and the support policy describe 1.0 and the scope of its compatibility promise (T21.6).
- The crates and npm packages are at 1.0.0, tagged and released from the release workflow, and the Go module is tagged `go/v1.0.0` exactly when P70 is done (T21.7).
- halogenhq.dev serves the 1.0 docs as the latest release, and demo.halogenhq.dev runs 1.0 (T21.8).
- The maintainer has the announcements' drafts (T21.9).

**Order.** T21.5 first, as soon as the maintainer's setup is done, independent of the gate. Then, once wave Z has merged: T21.1 ─▶ T21.2 ─▶ T21.3, whose fixes send T21.2 round again on the commit that holds them ─▶ T21.4 ‖ T21.6 ─▶ T21.7 ─▶ T21.8 ‖ T21.9. P70 runs beside this phase; if it finishes before T21.7, 1.0 tags Go too.
