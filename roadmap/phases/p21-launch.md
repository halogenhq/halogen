# P21: Launch

- **Status:** in progress: T21.4 and T21.5 are done; T21.1 to T21.3 and T21.6 to T21.9 wait for the gate
- **Effort:** about 12 lane-days (estimate) beside the fixes, which land in the phases that own them: the gate's ledger 0.5, the release candidate on CI 2, the audits 4, the Rust docs 1, 0.3.0 0.5, the changelog and guides 1.5, 1.0 0.5, the website and the demo 1.5, the announcements 0.5
- **Source:** D8, D16, D38, D60, D62, D63; the parity research's sections 5 and 6, whose addition for P21 is that 1.0 is published only after the gate; the roadmap's Releases section; `.craft.yml` and `.github/workflows/release.yml`
- **Milestone:** Halogen 1.0, step 6 of [the roadmap](../README.md#6-halogen-10). D91 sets when it comes: on Laravel 1.0 or later, after a candidate held for four weeks and outside use.
- **Depends on:** the gate: each phase of [the list](README.md) done but this one and P70, with P18 T18.6's freeze of the contract last, on a commit whose night is green on every engine and under each renderer.
- **Upstream:** none of its own. T55.1 waits on modelcontextprotocol/conformance#453. T45.3's SQLite folding has no open ask, since U23 was closed on 2026-12-18 without a change, and T42.1 and T73.21 have none filed: T21.1 records the maintainer's decision on each under D38. Only Go's provider layer of P56 waits on an AI SDK, under D60's exception (P70 T70.60).
- **Priority:** the launch (D8, D16)
- **Goal:** Halogen 1.0 is published once v1 is complete and verified: every must-v1 phase done, the release candidate green on CI across every engine, audited for security, performance and accessibility with every finding fixed, documented whole in each language, released through the release workflow with its changelog and upgrade guide, served by the website at 1.0, and announced by the maintainer.

**Binding rules.**
- **Published only after the gate** (the parity research, sections 5 and 6; D8). No crate or npm package carries 1.0 until T21.1 to T21.4 hold on one commit of `main`. The 0.x releases continue until then (D8).
- **Verified by CI and audits, not by local runs.** The gate's evidence is CI on the release candidate's commit (T36.8 makes CI the gate) and the audits' reports; the orchestrator's local runs are a supplement and prove nothing here.
- **Fixes land where they belong.** A failure or finding becomes a task of the phase that owns the code, with its demo place, fixed through that phase's pull request; this phase records it and waits for it. A fix never lands as a workaround in a release branch.
- **Go is in every release since 0.5.0** (D8, P70 T70.44): 1.0 tags the Go module `go/v1.0.0` on the commit of `v1.0.0`, beside the crates and the npm packages.
- **Whole pages.** Every docs page, README, `SECURITY.md` and skill that a task changes is rewritten whole (AGENTS.md).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T21.1 | **The gate's ledger.** See the notes below. | `roadmap/README.md` (the phase table, the milestones, the Backlog), the status lines of the phase specs | todo |
| T21.2 | **The release candidate on CI.** See the notes below. | `roadmap/phases/p21-launch.md` (the runs), the fixes in the phases that own them | todo: one green full round on the candidate. The night compares each language and the contract with the last release, and refuses a break from `1.0.0-rc.1` on |
| T21.3 | **Security, performance and accessibility audits.** See the notes below. | `roadmap/release-audit-<date>.md` (created), the fixes in the phases that own them | todo: security and accessibility gate, and performance is measured and reported (D87) |
| T21.4 | **The docs, complete.** See the notes below. | `docs/**`, `README.md`, the crates' and packages' READMEs, `rust/examples/shop/**` | done: P80 wrote the docs, and the API docs and the READMEs were read against the code and 0.10.1's packages on 2027-01-01. T21.2's candidate runs their checks again |
| T21.5 | **0.3.0 through the release workflow.** See the notes below. | `CHANGELOG.md`, the 0.3 upgrade guide, `roadmap/README.md` (Releases) | done: `v0.3.0` |
| T21.6 | **The changelog, the upgrade guide and the support terms for 1.0.** See the notes below. | `CHANGELOG.md`, `docs/prologue/upgrade/{index,1-0}.md` and their `meta.json`, `docs/prologue/support-policy.md`, `SECURITY.md` | todo |
| T21.7 | **The 1.0 release.** See the notes below. | the release workflow's run, `roadmap/README.md` (Releases, P21's row) | todo: `1.0.0-rc.1` first, held for four weeks |
| T21.8 | **The website and the demo at 1.0.** See the notes below. | `halogenhq/website` (its own repository), the demo's deploy in `rust/examples/demo/deploy/cloudflare` | todo |
| T21.9 | **The launch announcements, as drafts.** See the notes below. | none in this repository: the drafts go to the maintainer | todo |

**T21.1 notes**
- **Every must-v1 phase is `done`** in its spec and in the roadmap's table: every phase but P21 and P70, Go parity (D16). A task left open is done, superseded with its reason, or decided below.
- **Provider support (D60).** Count T56.17 as decided while U41 is open. The ledger records both MCP servers as stable (D68).
- **Blocked tasks (D38).** For each task still waiting on an upstream ask, the maintainer decides whether 1.0 waits for it or ships it as a documented limitation; a limitation is stated on the docs page of its feature, and the task stays `blocked` in its phase, which the ledger then counts as decided.
- **The Backlog.** Each row is taken by a phase and done, or kept for after 1.0 by the maintainer's decision, written on its row.
- **The schema.** P18 T18.6 has re-frozen schema v1: the corpus matches its checksums, and builder parity and the contract's suites pass in Rust and in whatever Go builds.
- **The demo's coverage.** P43 T43.10 is done: every feature in the coverage map has its place, and each "Not placed" row says why.

**T21.2 notes**
- **The candidate** is one commit of `main` after T21.1, on which `gh workflow run nightly.yml -f full=true` is green: the three languages on every engine, the browser suite under each renderer with WebKit, the first installs, the upgrade from the last release and the comparison with it.
- **This run is the batched verify.** Each failure becomes a fix in its phase (a `fix/` branch through a pull request), and the run repeats on the commit that holds the fixes, until one commit is green throughout. The notes record each run's ID and what it found.

**T21.3 notes**
- **Three read-only Codex audits** of the green candidate, each with its checklist, its evidence (file and line, or the request and response) and a severity for each finding:
  - **Security:** T36.9's and T36.11's checklists on everything that landed after those reviews (wave Z and T21.2's fixes), and an adversarial pass over every route of every panel and tenant, the contributors' portal, guest access, uploads and private files, exports and imports, the CSP, plugins' routes and hooks, the official plugins, the session lock, the maintenance bypass, the MCP server with its OAuth and tokens, the HTTP API, and the assistant's tools and generative UI.
  - **Performance:** the bench's numbers on the candidate (P38 T38.5 and T38.8); queries per page and per partial reload of The Forge's lists, forms and dashboards; the size of each renderer's bundle; and the export and import paths at a million rows.
  - **Accessibility:** WCAG 2.2 AA (D37) beyond what axe finds, under each renderer: keyboard paths through every page kind, focus order and its return after a modal or a sheet, names and live announcements, target sizes under a mouse and a coarse pointer, contrast in both themes and densities, reduced motion and right-to-left layouts.
- **Each finding** of medium severity or above becomes a task in its phase, fixed and verified by CI on the candidate before T21.7; a lower one is fixed or recorded with the maintainer's decision. `roadmap/release-audit-<date>.md` records the checklists, the findings and where each went.

**T21.4 notes**
- **The checks pass on the candidate:** `npm run test:docs`, each Shop's samples and the previews.
- **The API docs:** `cargo doc` with `-D warnings` passes for the six crates in `rust/`, and docs.rs builds each crate, the plugins' among them, from its metadata. Each exported name of the Go module has a comment. PHP has types alone, by the repository's rule on comment blocks.
- **The READMEs** of the root, the packages and the plugins name only what the released packages have: their samples compile against 0.10.1 in the three languages.

**T21.5 notes**
- **The setup, the maintainer's:** the GitHub App whose token may push to `main` and `release/**` (`RELEASE_APP_CLIENT_ID`, `RELEASE_APP_PRIVATE_KEY`), the `release` environment that only the maintainer approves, and trusted publishing for `@halogenhq/core` and `@halogenhq/react` on npm and for `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` on crates.io, each naming `release.yml` and the `release` environment (the roadmap's Releases section).
- **The release:** `CHANGELOG.md`'s Unreleased becomes `[0.3.0]` and `upgrade/0-3.md` covers every breaking change; the workflow's `prepare` stage cuts `release/0.3.0`, whose CI passes, and its `publish` stage publishes and tags.
- **Checked after it:** crates.io lists the four crates at 0.3.0, npm lists both packages at 0.3.0 with a provenance statement from trusted publishing, `v0.3.0` tags the release commit, the GitHub release is marked a prerelease with the changelog's section as its notes, `release/0.3.0` is merged into `main`, and the website's release line serves 0.3.0. Anything the run needed by hand becomes a fix of the workflow before T21.7.

**T21.6 notes**
- **`CHANGELOG.md`'s `[1.0.0]`** describes every package that 1.0 publishes, the Go module among them.
- **`upgrade/1-0`** takes a host from the last 0.x release to 1.0 in each language, with its row in `docs/prologue/upgrade/meta.json`, and `upgrade/index` lists it.
- **The support terms** that `docs/prologue/support-policy.md` gives from 1.0 on (features on the latest major, bug fixes for it and its predecessor, security fixes for the predecessor for a year after its successor ships) are confirmed by the maintainer and the page is rewritten whole for 1.0; `SECURITY.md`'s supported versions follow.
- **Compatibility (D60, D68).** AI access, the panel's MCP server, the assistant, dev-time MCP and the HTTP API are stable at 1.0 in both languages. Only Go's assistant provider layer is experimental, until Laravel Go's AI SDK replaces it (P70 T70.60). Its API may change in a minor release until then.

**T21.7 notes**
- **The release:** with T21.1 to T21.6 done on the candidate, the workflow releases 1.0.0 as [Releasing](../README.md#releasing) says: the crates, the npm packages, the Go module, the Composer package and the official plugins at one version, with a GitHub release that isn't a prerelease.
- **Checked after it:** each registry lists 1.0.0, a fresh application installs it as the installation page says , and `roadmap/README.md` records the release.

**T21.8 notes**
- **The website** (`halogenhq/website`): its release line points at `v1.0.0`; the docs' version selector serves 1.0 as the latest release under `1.x`, keeps `0.x` at the last 0.x release and `main` as the development line, which D63's URLs take as a third value; the changelog page shows 1.0.0; `llms.txt`, `llms-full.txt` and each page's Markdown are served per language at `1.x`; the `go-import` tag is unchanged. It is built and deployed by hand: the website's repository is private, so GitHub Actions bills its minutes, and Workers Builds' image can't run the Chromium that draws the previews.
- **The demo:** demo.halogenhq.dev runs main's latest commit, which the `demo` workflow deploys after each change to what The Forge is built from, so at the release it runs `v1.0.0`'s.

**T21.9 notes**
- **Drafts only; the maintainer edits and posts them** from their own accounts: a thread for X in English with the link in a reply, a post for the website's blog, a submission to Laravel News Links, an entry for This Week in Rust's updates, and the awesome-laravel-rust entry's text for 1.0.
- Each draft states what 1.0 is in plain words, with facts checked against the released packages and the docs (versions, what ships, what is experimental, the state of Halogen for Laravel Go), friendly to Filament and naming nothing that hasn't shipped as shipped. No draft is committed to this repository.

**Acceptance**
- Every must-v1 phase is `done`, each blocked task and Backlog row is decided, and schema v1 is frozen (T21.1).
- One commit of `main` is green on a full night, with its run recorded (T21.2).
- The three audits are recorded, and every finding of medium severity or above is fixed and verified on the candidate (T21.3).
- The docs pass every docs check in each language, and nothing remains unwritten in them (T21.4).
- 0.3.0 was published through the release workflow with trusted publishing, before 1.0 (T21.5).
- `CHANGELOG.md`, `upgrade/1-0` and the support policy describe 1.0 and the scope of its compatibility promise (T21.6).
- Every package is at 1.0.0, tagged and released from the release workflow (T21.7).
- halogenhq.dev serves the 1.0 docs as the latest release, and demo.halogenhq.dev runs 1.0 (T21.8).
- The maintainer has the announcements' drafts (T21.9).

**Order.** T21.1 ─▶ T21.2 ─▶ T21.3, whose fixes send T21.2 round again on the commit that holds them ─▶ T21.6 ─▶ T21.7 ─▶ T21.8 ‖ T21.9. P70 T70.60 runs beside this phase.
