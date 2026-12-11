# P21: Launch

- **Status:** todo
- **Effort:** about 11 lane-days (estimate) beside the fixes, which land in the phases that own them: the gate's ledger 0.5, the release candidate on CI 2, the audits 3, the Rust edition's docs 1, 0.3.0 0.5, the changelog and guides 1.5, 1.0 0.5, the website and the demo 1.5, the announcements 0.5
- **Source:** D8, D16, D38, D60, D62, D63; the parity research's sections 5 and 6 (`roadmap/research/filament-parity-2026-12-02.md`), whose addition for P21 is that 1.0 is published only after the gate; the roadmap's Releases section; `.craft.yml` and `.github/workflows/release.yml`
- **Milestone:** Launch
- **Depends on:** the gate: every must-v1 phase of the roadmap's table complete and verified, wave Z last (P43 T43.10's coverage, P19 T19.3's docs, P18 T18.6's re-freeze of schema v1), on wave Y2's hardening (P36 T36.8, CI as the gate, and T36.9, the security review; P38 T38.5 and T38.8, the bench on the release candidate). T21.5, the 0.3.0 release, depends only on the maintainer's setup of the release workflow and runs first.
- **Upstream:** none of its own. The tasks that wait on an upstream ask when the gate is reached (at the time of writing T14.8 on U14, T45.3's SQLite folding on U23, T51.6 on U20 and T42.1 on an Inertia option) are decided by T21.1 under D38.
- **Priority:** the launch (D8, D16)
- **Goal:** Halogen 1.0 is published once v1 is complete and verified: every must-v1 phase done, the release candidate green on CI across every engine and every laravel-rust version CI tests, audited for security, performance and accessibility with every finding fixed, documented whole in the Rust edition, released through the release workflow with its changelog and upgrade guide, served by the website at 1.0, and announced by the maintainer.

**Binding rules.**
- **Published only after the gate** (the parity research, sections 5 and 6; D8). No crate or npm package carries 1.0 until T21.1 to T21.4 hold on one commit of `main`. The 0.x releases continue until then (D8).
- **Verified by CI and audits, not by local runs.** The gate's evidence is CI on the release candidate's commit (T36.8 makes CI the gate) and the audits' reports; the orchestrator's local runs are a supplement and prove nothing here.
- **Fixes land where they belong.** A failure or finding becomes a task of the phase that owns the code, with its demo place, fixed through that phase's pull request; this phase records it and waits for it. A fix never lands as a workaround in a release branch.
- **Go follows Go parity.** 1.0 publishes the crates and the npm packages. The Go module is tagged `go/v1.0.0` beside `v1.0.0` only if P70 is done by then (P70 T70.44); otherwise it stays untagged, and the release that completes P70 tags it (D8, D62).
- **Whole pages.** Every docs page, README, `SECURITY.md` and skill that a task changes is rewritten whole (AGENTS.md).

| Task | Scope | Owns | Status |
|---|---|---|---|
| T21.1 | **The gate's ledger.** See the notes below. | `roadmap/README.md` (the phase table, the milestones, the Backlog), the status lines of the phase specs | todo |
| T21.2 | **The release candidate on CI.** See the notes below. | `roadmap/phases/p21-launch.md` (the runs), the fixes in the phases that own them | todo |
| T21.3 | **Security, performance and accessibility audits.** See the notes below. | `roadmap/research/release-audit-<date>.md` (created), the fixes in the phases that own them | todo |
| T21.4 | **The Rust edition's docs, complete.** See the notes below. | `docs/rust/**`, `docs/shared/**`, `README.md`, the crates' and packages' READMEs, `rust/examples/shop/**` | todo |
| T21.5 | **0.3.0 through the release workflow.** See the notes below. | `CHANGELOG.md`, `docs/rust/upgrade/0-3.md`, `roadmap/README.md` (Releases) | todo |
| T21.6 | **The changelog, the upgrade guide and the support terms for 1.0.** See the notes below. | `CHANGELOG.md`, `docs/rust/upgrade/{index,1-0}.md` and their `meta.json`, the docs skill's `outline.md`, `docs/shared/support-policy.md`, `SECURITY.md` | todo |
| T21.7 | **The 1.0 release.** See the notes below. | the release workflow's run, `.craft.yml` (the Go target when P70 is done), `roadmap/README.md` (Releases, the milestones, P21's row) | todo |
| T21.8 | **The website and the demo at 1.0.** See the notes below. | `halogenhq/website` (its own repository), the demo's deploy in `rust/examples/demo/deploy/cloudflare` | todo |
| T21.9 | **The launch announcements, as drafts.** See the notes below. | none in this repository: the drafts go to the maintainer | todo |

**T21.1 notes**
- **Every must-v1 phase is `done`** in its spec and in the roadmap's table: every phase that isn't P21 and isn't marked "After 1.0" or "Go parity" (D16). A task left open is done, superseded with its reason, or decided below.
- **Blocked tasks (D38).** For each task still waiting on an upstream ask, the maintainer decides whether 1.0 waits for it or ships it as a documented limitation; a limitation is stated on the docs page of its feature, and the task stays `blocked` in its phase, which the ledger then counts as decided.
- **The Backlog.** Each row is taken by a phase and done, or kept for after 1.0 by the maintainer's decision, written on its row.
- **The schema.** P18 T18.6 has re-frozen schema v1: `conformance/corpus/v1.sha256` matches the corpus, and builder parity and the contract's suites pass in Rust and in whatever Go builds.
- **The demo's coverage.** P43 T43.10 is done: every feature in the coverage map has its place, and each "Not placed" row says why.

**T21.2 notes**
- **The candidate** is one commit of `main` after T21.1. On it, every workflow is green and required (T36.8): `tests` (Rust on laravel-rust's minimum, its latest release and its `0.x` branch; the demo on PostgreSQL, MySQL, MariaDB and SQLite at the oldest and latest release of each that the matrix names; the `skeleton` job; the E2E on all four engines with the committed baselines; the contract's copies and the build output against their sources; the `go` job on its three Laravel for Go legs), `assets` with its size limits, the bench's regression check, `cargo deny` and `npm audit`.
- **This run is the batched verify.** Each failure becomes a fix in its phase (a `fix/` branch through a pull request), and the run repeats on the commit that holds the fixes, until one commit is green throughout. The notes record each run's ID and what it found.

**T21.3 notes**
- **Three read-only Codex audits** of the green candidate, each with its checklist, its evidence (file and line, or the request and response) and a severity for each finding:
  - **Security:** T36.9's checklist on everything that landed after that review (wave Z and T21.2's fixes), and an adversarial pass over every route of every panel and tenant, the contributors' portal, guest access, uploads and private files, exports and imports, the CSP, plugins' routes and hooks, the session lock and the maintenance bypass.
  - **Performance:** the bench's numbers on the candidate (P38 T38.5 and T38.8) against the budgets that the performance guide publishes; queries per page and per partial reload of The Forge's lists, forms and dashboards; the bundle against its size limits; and the export and import paths at a million rows.
  - **Accessibility:** WCAG 2.2 AA (D37) beyond what axe finds: keyboard paths through every page kind, focus order and its return after a modal or a sheet, names and live announcements, target sizes under a mouse and a coarse pointer, contrast in both themes and densities, reduced motion and right-to-left layouts.
- **Each finding** of medium severity or above becomes a task in its phase, fixed and verified by CI on the candidate before T21.7; a lower one is fixed or recorded with the maintainer's decision. `roadmap/research/release-audit-<date>.md` records the checklists, the findings and where each went.

**T21.4 notes**
- **The checks pass on the candidate:** `cargo test -p halogen --test docs` (the outline, the pages, the sidebars, the links, the Go edition's list and headings, the shared pages), Shop's doctests and docs previews, and the renderer's `previews` test.
- **Only the phases after 1.0 are unbuilt in the docs:** every `roadmap` front matter and every `rust,ignore` sample names only P54, P55, P56, P57, P59 or P66, which `only_samples_of_phases_not_done_are_ignored` enforces once every v1 phase is `done`.
- **The API docs:** `cargo doc` with `-D warnings` and the driver feature passes for `halogen`, `halogen-schema` and `halogen-macros`, and docs.rs builds the four crates from their metadata.
- **The READMEs** (the root's, the crates' and the npm packages') describe 1.0 and link the pages that the outline gives each subject.

**T21.5 notes**
- **The setup, the maintainer's:** the GitHub App whose token may push to `main` and `release/**` (`RELEASE_APP_CLIENT_ID`, `RELEASE_APP_PRIVATE_KEY`), the `release` environment that only the maintainer approves, and trusted publishing for `@halogenhq/core` and `@halogenhq/react` on npm and for `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` on crates.io, each naming `release.yml` and the `release` environment (the roadmap's Releases section).
- **The release:** `CHANGELOG.md`'s Unreleased becomes `[0.3.0]` and `upgrade/0-3.md` covers every breaking change; the workflow's `prepare` stage cuts `release/0.3.0`, whose CI passes, and its `publish` stage publishes and tags.
- **Checked after it:** crates.io lists the four crates at 0.3.0, npm lists both packages at 0.3.0 with a provenance statement from trusted publishing, `v0.3.0` tags the release commit, the GitHub release is marked a prerelease with the changelog's section as its notes, `release/0.3.0` is merged into `main`, and the website's release line serves 0.3.0. Anything the run needed by hand becomes a fix of the workflow before T21.7.

**T21.6 notes**
- **`CHANGELOG.md`'s `[1.0.0]`** describes every package that 1.0 publishes, and the Go module's state: its first tag if P70 is done, otherwise the release that will tag it.
- **`upgrade/1-0`** takes a host from the last 0.x release to 1.0, with its row in the outline and the Upgrade guides' `meta.json`, and `upgrade/index` is rewritten whole to list it. It is the Rust edition's: the Go edition gets a guide only for a release with a Go migration (D63).
- **The support terms** that `docs/shared/support-policy.md` gives from 1.0 on (features on the latest major, bug fixes for it and its predecessor, security fixes for the predecessor for a year after its successor ships) are confirmed by the maintainer and the page is rewritten whole for 1.0; `SECURITY.md`'s supported versions follow.

**T21.7 notes**
- **The release:** with T21.1 to T21.6 done on the candidate, the workflow's `prepare` stage cuts `release/1.0.0`, its CI passes, and `publish` publishes `halogen`, `halogen-schema`, `halogen-macros` and `halogen-react` on crates.io and `@halogenhq/core`, `@halogenhq/react` and `@halogenhq/conformance` (public since P65 T65.4, with trusted publishing set up for it as for the other two) on npm, tags `v1.0.0`, writes a GitHub release that isn't a prerelease, and merges the branch into `main`.
- **Go:** if P70 is done, `.craft.yml`'s Go target (P70 T70.44) tags `go/v1.0.0` on the same commit, and proxy.golang.org resolves `halogenhq.dev/halogen@v1.0.0`; otherwise nothing is tagged for Go.
- **Checked after it:** each registry lists 1.0.0, a fresh application installs it as the installation page says (`cargo add` and the renderer, or `go get` when tagged), and `roadmap/README.md` records the release, P21 `done` and the Launch milestone done.

**T21.8 notes**
- **The website** (`halogenhq/website`): its release line points at `v1.0.0`; the docs' version selector serves 1.0 as the latest release under `1.x`, keeps `0.x` at the last 0.x release and `main` as the development line, which D63's URLs take as a third value; the changelog page shows 1.0.0; `llms.txt`, `llms-full.txt` and each page's Markdown are served per edition at `1.x`; the `go-import` tag is unchanged. It is built and deployed by hand, as the site is.
- **The demo:** demo.halogenhq.dev runs The Forge built from `v1.0.0`.

**T21.9 notes**
- **Drafts only; the maintainer edits and posts them** from their own accounts: a thread for X in English with the link in a reply, a post for the website's blog, a submission to Laravel News Links, an entry for This Week in Rust's updates, and the awesome-laravel-rust entry's text for 1.0.
- Each draft states what 1.0 is in plain words, with facts checked against the released packages and the docs (versions, what ships, what comes after 1.0, the Go edition's state), friendly to Filament and naming nothing that hasn't shipped as shipped. No draft is committed to this repository.

**Acceptance**
- Every must-v1 phase is `done`, each blocked task and Backlog row is decided, and schema v1 is frozen (T21.1).
- One commit of `main` is green on every workflow, every engine and every laravel-rust and Laravel for Go leg that CI tests, with each run recorded (T21.2).
- The three audits are recorded, and every finding of medium severity or above is fixed and verified on the candidate (T21.3).
- The Rust edition's docs and the shared section pass every docs check, and only the phases after 1.0 remain unbuilt in them (T21.4).
- 0.3.0 was published through the release workflow with trusted publishing, before 1.0 (T21.5).
- `CHANGELOG.md`, `upgrade/1-0` and the support policy describe 1.0 (T21.6).
- The crates and npm packages are at 1.0.0, tagged and released from the release workflow, and the Go module is tagged `go/v1.0.0` exactly when P70 is done (T21.7).
- halogenhq.dev serves the 1.0 docs as the latest release, and demo.halogenhq.dev runs 1.0 (T21.8).
- The maintainer has the announcements' drafts (T21.9).

**Order.** T21.5 first, as soon as the maintainer's setup is done, independent of the gate. Then, once wave Z has merged: T21.1 ─▶ T21.2 ─▶ T21.3, whose fixes send T21.2 round again on the commit that holds them ─▶ T21.4 ‖ T21.6 ─▶ T21.7 ─▶ T21.8 ‖ T21.9. P70 runs beside this phase; if it finishes before T21.7, 1.0 tags Go too.
