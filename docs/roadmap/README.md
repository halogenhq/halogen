# Halogen roadmap

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

**Release gate (D8, D16):**
- Nothing is published to crates.io or npm until every must-v1 phase below is complete and verified.
- The repository stays private until launch, and all work lands through pull requests. Should-v1 phases ship in 1.x minors. The local `v0.1.0` tag marks milestone M1 and is not a release.

Two research documents shape the roadmap:
- The parity research against the latest Filament (5.x stable, 6.x in development) and the wider ecosystem is in [`docs/research/filament-parity-2026-12-02.md`](../research/filament-parity-2026-12-02.md). It defines the must-v1 set, the redo phases (R1–R4), the new phases (P22–P38), and the scope additions for P6–P21.
- The Rust-first research (D23) is in [`docs/research/rust-first-differentiators-2026-12-02.md`](../research/rust-first-differentiators-2026-12-02.md). It amends the parity set with what Halogen's stack does better: the S5 typed-relations spike, stale-write protection and typed write events (P22), typed actions (P8), typed plugins and a schema corpus (P18), and the 1.x phases P39–P42. Decisions D24–D35 record it.

Specs not yet written (P12, P15, P16, P20, P21) must include their additions from section 5 of the parity research.

## Milestones

| Milestone | Scope | Phases | Status |
|---|---|---|---|
| **M1** | Typed schema, builders, `#[halogen::resource]`, core fields, table, generator, installer, docs | P0–P5 | done (2026-12-02) |
| **M2** | Redo: security defaults, schema contract, Filament 6.x vocabulary, controlled form state, typed-relations spike | R1–R4, S5, plus merging P6/P7/P10 | in progress |
| **M3** | Parity core: resource scoping and View page, fields, layouts, actions, relation managers, table breadth, files, rich text, repeaters, infolists, custom pages, i18n and a11y, navigation | P6–P10, P22–P25, P27–P35 | todo |
| **M4** | Platform and release: widgets, notifications, auth pages, import/export, hardening, plugin API and schema v1 freeze, docs | P11, P13, P14, P17, P18, P19, P36 | todo |
| **Launch** | Publish after the gate | P21 | todo |
| **1.x** | Should-v1 | P12, P15, P16, P20, P26, P37, P38, P39, P40, P41, P42 | todo |

## Order

```
R0  merge P6/P7/P10 with the condition-resolution fixes (done)
R1 security defaults ─▶ R5 clean-tree sweep ─▶ R2 schema contract ─┬─▶ R3 table and testing vocabulary
                                                                   ├─▶ R4 form state and P6 vocabulary
                                                                   └─▶ S5 typed-relations spike (decides D21)
B   P22 resource scoping, View page, stale writes, write events ‖ P35 i18n and a11y ‖ P6 rest
C   P8 typed actions ‖ P24 table columns ‖ P27 field behaviour ‖ P7 T7.3
D   P9 relation managers ‖ P25 filters and pagination ‖ P28 relationship inputs ‖ P29 layouts
E   P30 file upload ‖ P33 infolists ‖ P23 navigation and shell ‖ P10 additions
F   P31 rich text ‖ P32 repeater and builder ‖ P34 custom pages and extensions
M4  P11 widgets ‖ P13 notifications ‖ P14 auth pages ─▶ P17 import/export ‖ P36 hardening
    ─▶ P18 plugin API, schema freeze ─▶ P19 docs and agent skill
    ══ gate ══ ─▶ P21 launch
1.x P38 realtime ‖ P42 SPA UX ─▶ P40 search and counts ‖ P26 inline editing ─▶ P39 durable work ‖ P20 eject
    ─▶ P41 operability ‖ P12 ‖ P15 ‖ P16 ‖ P37
```

Phases in one row own disjoint files and run together in one workflow call.

**Scheduling notes:**
- `crates/halogen-macros/src/resource.rs` is shared by P22, P24, P25 and P28, so those run in different rows. In 1.x, P38, P39, P40 and P41 also touch it, each from a different row; P26 shares P40's row and P37 shares P41's, so give that file to one lane in those runs.
- S5 runs alongside R3 and R4, because it touches only `docs/spike/**`. It must finish before wave C, where P24 is the first relation-typed consumer.
- P22 is the longest phase on the critical path (11.5 d). If wave B is too large for one run, run T22.1–T22.3 in one call and T22.4–T22.5 in a second, still before wave C.
- In M4, P13 and P14 both add to `crates/halogen/src/panel.rs` (a builder each), `crates/halogen/src/routes.rs` (a route group each), `crates/halogen/resources/lang/en.json` (`notifications.*` and `auth.*`) and the demo's `src/admin/mod.rs`. Their specs scope each file to its part; give each of those files to one lane in that run.
- P17's streamed export (T17.1) doesn't need P13 or P30, so it can move up to wave E if lanes are free. The queued path keeps its M4 slot.
- **Contract freeze:** P18 can't start until stale-write protection (T22.4), write events (T22.5), typed actions (P8), S5 with the relation-typed overloads, typed row projection (R2.4) and the reserved schema keys (R2.1) are merged, because they fix wire keys or API shapes.

**Must-v1 set:**
- R1–R4 and S5;
- P6, P7, P8, P9, P10, P11, P13, P14, P17, P18, P19;
- P22, P23, P24, P25, P27, P28, P29, P30, P31, P32, P33, P34, P35, P36.

If the gate slips, these cheap must-v1 differentiators may move to should-v1: boot-time panel validation (T36.4), the agent skill (T19.2), cache tags (R2.3), the strict CSP (T36.3), a11y requirements in builder types (T35.3) and the cookie theme (T23.3). The freeze-critical items listed above can't move.

## Phases

| ID | Phase | Milestone | Depends on | Status |
|---|---|---|---|---|
| [P0](phases/p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | none | done |
| [P1](phases/p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | P0 | done |
| [P2](phases/p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | P1 | done |
| [P3](phases/p3-core-fields.md) | Core field types | M1 | P2 | done |
| [P4](phases/p4-table.md) | Table: columns, filters, bulk delete, pagination, code splitting | M1 | P2 | done |
| [P5](phases/p5-release.md) | Generator, installer, docs, release preparation | M1 | P3, P4 | done |
| [R1](phases/r1-security-defaults.md) | Security defaults: payload projection, authorized options, per-record abilities, history encryption, fail-closed install | M2 | R0 | done |
| [R2](phases/r2-schema-contract.md) | Schema contract: navigation, typed icons, 6.x action keys, notifications, `once` schema props, reserved keys, cache tags, typed row projection | M2 | R5 | done |
| [R3](phases/r3-table-and-testing-vocabulary.md) | `TextColumn::badge`/dates, `IconColumn::boolean`, Filament test assertion names | M2 | R2 | done |
| [R4](phases/r4-form-state-and-vocabulary.md) | Controlled form store, `TextInput` on numeric columns, `TextEntry`, page defaults | M2 | R2 | done |
| [R5](phases/r5-clean-tree-sweep.md) | Clean-tree sweep: dead, redundant, incorrect or superseded code, deps and docs (D36) | M2 | R1 | done |
| [S5](phases/s5-typed-relations-spike.md) | Typed relations spike: decides the relationship form (D21) | M2 | R2 | done |
| [P6](phases/p6-more-fields.md) | Remaining fields and layout | M3 | P5, R4 | done |
| [P7](phases/p7-reactivity.md) | Field conditions, dependent options | M3 | P5, R4 (T7.3) | done |
| [P8](phases/p8-actions.md) | Typed actions, modals, bulk actions, built-in actions | M3 | P7, R2, P22 | done |
| [P9](phases/p9-relation-managers.md) | Relation managers, attach/detach | M3 | P8, P22 | done |
| [P10](phases/p10-test-helpers.md) | Test helpers | M3 | P5, R3 | in progress |
| [P22](phases/p22-resource-scoping-and-view-page.md) | Query scope, View page, transactions and hooks, table defaults, stale-write protection, write events | M3 | R1, R2, R4 | done |
| [P23](phases/p23-navigation-and-panel-shell.md) | Navigation groups and badges, branding, shell behaviour | M3 | R2, R4 | done |
| [P24](phases/p24-table-columns-and-search.md) | Table columns and search | M3 | R3, P22, S5 | done |
| [P25](phases/p25-table-filters-and-pagination.md) | Table filters, pagination and list states | M3 | R3 | done |
| [P27](phases/p27-field-behaviour-and-authorization.md) | Field behaviour, field authorization and validation | M3 | R4 | done |
| [P28](phases/p28-relationship-and-choice-inputs.md) | Relationship and choice inputs | M3 | R4, P22 | done |
| [P29](phases/p29-tabs-wizard-and-groups.md) | Tabs, Wizard over Precognition, Fieldset, Group | M3 | R4, P27 | done |
| [P30](phases/p30-file-upload.md) | FileUpload | M3 | R4, P22 | done |
| [P31](phases/p31-rich-and-markdown-editors.md) | RichEditor and MarkdownEditor | M3 | R4 | done |
| [P32](phases/p32-repeater-and-builder.md) | Repeater and Builder | M3 | R4, P22, S5 | done |
| [P33](phases/p33-infolists.md) | Infolists and View entries | M3 | P22, R4 | done |
| [P34](phases/p34-custom-pages-and-extensions.md) | Custom pages and host React extensions | M3 | R2, R4 | done |
| [P35](phases/p35-localization-and-accessibility.md) | Localization and accessibility | M3 | R2 | done |
| [P11](phases/p11-dashboard-widgets.md) | Dashboard widgets with typed aggregates | M4 | M3 | todo |
| [P13](phases/p13-database-notifications.md) | Database notifications | M4 | M3 | todo |
| [P14](phases/p14-auth-pages.md) | Auth pages: password reset, email verification, profile | M4 | M3 | todo |
| [P17](phases/p17-import-export.md) | Import/export: streamed CSV export by default; queued XLSX export and import over batches | M4 | P22, P24 (T17.1); P13, P30 (T17.2–T17.3) | todo |
| [P36](phases/p36-release-hardening.md) | Release hardening: docs, CI gates, frontend tests, generators, strict CSP, boot validation | M4 | M3 | todo |
| [P18](phases/p18-plugin-api-and-schema-freeze.md) | Typed plugin API, schema corpus and v1 freeze | M4 | P34, P35, P36 | todo |
| [P19](phases/p19-docs-and-agent-skill.md) | Docs and bundled agent skill | M4 | P18 | todo |
| P21 | Launch | Launch | gate | todo |
| P12 | Global search | 1.x | P22 | todo |
| P15 | MFA (TOTP, recovery codes) | 1.x | P14 | todo |
| P16 | Multiple panels and tenancy | 1.x | P22 | todo |
| P20 | shadcn eject registry | 1.x | P34 | todo |
| [P26](phases/p26-inline-editing-and-reordering.md) | Inline-editable columns, reordering, summaries | 1.x | P24, P8, P22 | todo |
| [P37](phases/p37-soft-deletes.md) | Soft deletes | 1.x | P22 | todo |
| [P38](phases/p38-realtime-and-performance.md) | Realtime, collaboration and performance evidence | 1.x | P25, P13, P22 | todo |
| [P39](phases/p39-durable-background-work.md) | Durable background work: queued actions, workflow imports | 1.x | P8, P13, P17 | todo |
| [P40](phases/p40-large-table-search-and-counts.md) | Large-table search and counts | 1.x | P24, P25, P22 | todo |
| [P41](phases/p41-operability-and-developer-kit.md) | Operability and developer kit: doctor, spans, snapshots, smoke tests | 1.x | P36, P18 | todo |
| [P42](phases/p42-spa-speed-and-power-user-ux.md) | SPA speed and power-user UX: drafts, instant create, key bindings, command palette, column manager | 1.x | R4, P22, P23, P8, P24, P35 | todo |

## Upstream (laravel-rust)

Issues and pull requests for the framework. Each one removes a workaround in Halogen. Before opening one, check that it doesn't already exist, then follow the repository's templates.

None of U9–U15 blocks a must-v1 item. Package channel registration is already supported (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:77-84`, where `REG` is the local cargo registry `~/.cargo/registry/src/index.crates.io-*`), and no planned work needs a programmatic command runner or pausing queues, so those aren't asked for.

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U1 | Public typed create/fill by column | P2 write path | won't do (S4 uses generated per-field setters) |
| U2 | Rules introspection (laravel/rust-framework#369) | Client-side validation hints | open upstream |
| U3 | Column type and relation metadata in `Model::META` | Generator, schema drift checks | todo |
| U4 | Public `auth::unauthenticated()`, and a way for packages to query the app's login page | Handlers that reject a guest as `Authenticate` does | optional (P14 doesn't need it: the panel's own `Authenticate` and login page cover its guests) |
| U5 | Writable request extensions in middleware | P16 | todo |
| U6 | Model-level soft deletes | P37 | todo |
| U7 | Translation module: catalogs, a per-request locale and validation messages in it. Still absent in 0.1.2 to 0.1.4 (the latest on crates.io) and on `0.x` on 2026-12-02. | P35 (T35.1 ships Halogen's own catalog meanwhile), translated validation messages | tracked upstream: [#485](https://github.com/laravel/rust-framework/issues/485), with the JSON translations prototype [#309](https://github.com/laravel/rust-framework/pull/309) (packages register catalogs with `app.translations(embed!("lang"))`) and validation messages in [#547](https://github.com/laravel/rust-framework/pull/547) |
| U8 | Precognition support | Live validation | optional (Halogen speaks Precognition itself, D29) |
| U9 | Public `workflow::list(Filter)` and `workflow::retry(id)`. Today retry needs the hidden `advance::schedule` (`REG/laravel-rust-workflow-0.1.4/src/workflow/commands.rs:297`). | Retrying P39 T39.2 from the panel; an operations console | todo |
| U10 | A public failed-jobs API (list, retry, forget). `queue::models` is `#[doc(hidden)]` (`REG/laravel-rust-queue-0.1.4/src/queue.rs:23-24`). | An operations console; retrying queued actions | todo |
| U11 | List batches, not only `find_batch(id)` | An operations console; P39 progress | todo |
| U12 | Precompressed `.br` and `.gz` serving for `embed!` assets | P41 T41.3 without a Halogen asset route | todo |
| U13 | A typed client config section for Reverb (key, host, port, scheme). Whether one exists today is unverified. | P38 without reading `REVERB_*` env vars | todo |
| U14 | `EmailVerification::url_to(handler, &user)`: a verification link to a route the caller names, which `verify()` already accepts, and a `MustVerifyEmail` startup check that such a route satisfies. Today `url` targets only the page marked `verify_email`, and the link's `{hash}` is private (`REG/laravel-rust-0.1.2/src/auth/verification.rs:144,230`); unchanged on `0.x` on 2026-12-03. | P14: a panel-owned verify route, so a panel-only app needs no verify page of its own | todo |
| U15 | A timebox for `Passwords::send_reset_link_with`, or a public `Timebox`, so a reset request for an existing account takes as long as one for an unknown email. Laravel's `Timebox` does this, and Filament wraps the request in it (`F6/packages/panels/src/Auth/Pages/PasswordReset/RequestPasswordReset.php:76`); laravel-rust 0.1.2 to 0.1.4 and `0.x` on 2026-12-03 have none. | P14 T14.1: reset requests that are equal in timing as well as content | todo |

## Running a phase

Run the workflow by path: `.claude/workflows/halogen-phase.js` with args `{ "phase": "R1" }`, or with one row of the order above, such as `{ "phase": ["P22", "P35"] }`. The listed phases share one integration branch, `phase/p22-p35`.

1. **Plan:**
   - read the specs and skip tasks already done;
   - order tasks into waves, then pack small related tasks into balanced lanes (3–5 per wave, at most 6);
   - warm the shared build seed `.claude/target-seed`.
2. **Implement:**
   - one agent per lane, each in its own worktree, starting from an APFS copy-on-write clone of the seed;
   - lanes run only the checks that cover their change.
3. **Integrate:** merge the lanes, then run the full checks once. Run E2E only when the UI or HTTP layer changed.
4. **Review:** Codex runs a standard review and an adversarial review, both read-only, through codex-plugin-cc. If either review fails, the run stops.
5. **Fix:** one agent verifies and fixes the findings, closes lane gaps, runs the full checks and records the status.

After the run, the orchestrator verifies the branch with the full checks, pushes it, opens a PR against `main` on `halogenhq/halogen`, merges it straight away and pulls `main`. Lane agents never push, publish or merge.

The commercial roadmap is in `commercial.md`, which is gitignored.
