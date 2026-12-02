# Halogen roadmap

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

**Release gate (D8, D16):**
- Nothing is published to crates.io or npm until every must-v1 phase below is complete and verified.
- The repository stays private until launch, and all work lands through pull requests. Should-v1 phases ship in 1.x minors. The local `v0.1.0` tag marks milestone M1 and is not a release.

The parity research against the latest Filament (5.x stable, 6.x in development) and the wider ecosystem is in [`docs/research/filament-parity-2026-12-02.md`](../research/filament-parity-2026-12-02.md). It defines the must-v1 set, the redo phases (R1–R4), the new phases (P22–P38), and the scope additions for P6–P21. Specs for P11–P21 must include their additions from section 5 of that document.

## Milestones

| Milestone | Scope | Phases | Status |
|---|---|---|---|
| **M1** | Typed schema, builders, `#[halogen::resource]`, core fields, table, generator, installer, docs | P0–P5 | done (2026-12-02) |
| **M2** | Redo: security defaults, schema contract, Filament 6.x vocabulary, controlled form state | R1–R4, plus merging P6/P7/P10 | in progress |
| **M3** | Parity core: resource scoping and View page, fields, layouts, actions, relation managers, table breadth, files, rich text, repeaters, infolists, custom pages, i18n and a11y, navigation | P6–P10, P22–P25, P27–P35 | todo |
| **M4** | Platform and release: widgets, notifications, auth pages, import/export, hardening, plugin API and schema v1 freeze, docs | P11, P13, P14, P17, P18, P19, P36 | todo |
| **Launch** | Publish after the gate | P21 | todo |
| **1.x** | Should-v1 | P12, P15, P16, P20, P26, P37, P38 | todo |

## Order

```
R0  merge P6/P7/P10 with the condition-resolution fixes (done)
R1 security defaults ─▶ R2 schema contract ─┬─▶ R3 table and testing vocabulary
                                             └─▶ R4 form state and P6 vocabulary
B   P22 resource scoping, View page ‖ P35 i18n and a11y ‖ P6 rest
C   P8 actions ‖ P24 table columns ‖ P27 field behaviour ‖ P7 T7.3
D   P9 relation managers ‖ P25 filters and pagination ‖ P28 relationship inputs ‖ P29 layouts
E   P30 file upload ‖ P33 infolists ‖ P23 navigation and shell ‖ P10 additions
F   P31 rich text ‖ P32 repeater and builder ‖ P34 custom pages and extensions
M4  P11 widgets ‖ P13 notifications ‖ P14 auth pages ─▶ P17 import/export ‖ P36 hardening ─▶ P18 plugin API, schema freeze ─▶ P19 docs
    ══ gate ══ ─▶ P21 launch
```

Phases in one row own disjoint files and run together in one workflow call. `crates/halogen-macros/src/resource.rs` is shared by P22, P24, P25 and P28, so those run in different rows.

**Must-v1 set:**
- R1–R4;
- P6, P7, P8, P9, P10, P11, P13, P14, P17, P18, P19;
- P22, P23, P24, P25, P27, P28, P29, P30, P31, P32, P33, P34, P35, P36.

## Phases

| ID | Phase | Milestone | Depends on | Status |
|---|---|---|---|---|
| [P0](phases/p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | none | done |
| [P1](phases/p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | P0 | done |
| [P2](phases/p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | P1 | done |
| [P3](phases/p3-core-fields.md) | Core field types | M1 | P2 | done |
| [P4](phases/p4-table.md) | Table: columns, filters, bulk delete, pagination, code splitting | M1 | P2 | done |
| [P5](phases/p5-release.md) | Generator, installer, docs, release preparation | M1 | P3, P4 | done |
| [R1](phases/r1-security-defaults.md) | Security defaults: payload projection, authorized options, per-record abilities, history encryption, fail-closed install | M2 | R0 | review |
| [R2](phases/r2-schema-contract.md) | Schema contract: navigation, typed icons, 6.x action keys, notifications, `once` schema props | M2 | R1 | todo |
| [R3](phases/r3-table-and-testing-vocabulary.md) | `TextColumn::badge`/dates, `IconColumn::boolean`, Filament test assertion names | M2 | R2 | todo |
| [R4](phases/r4-form-state-and-vocabulary.md) | Controlled form store, `TextInput` on numeric columns, `TextEntry`, page defaults | M2 | R2 | todo |
| [P6](phases/p6-more-fields.md) | Remaining fields and layout | M3 | P5, R4 | in progress |
| [P7](phases/p7-reactivity.md) | Field conditions, dependent options | M3 | P5, R4 (T7.3) | in progress |
| [P8](phases/p8-actions.md) | Actions, modals, bulk actions, built-in actions | M3 | P7, R2 | todo |
| [P9](phases/p9-relation-managers.md) | Relation managers, attach/detach | M3 | P8, P22 | todo |
| [P10](phases/p10-test-helpers.md) | Test helpers | M3 | P5, R3 | in progress |
| [P22](phases/p22-resource-scoping-and-view-page.md) | Query scope, View page, transactions and hooks, table defaults | M3 | R1, R2 | todo |
| [P23](phases/p23-navigation-and-panel-shell.md) | Navigation groups and badges, branding, shell behaviour | M3 | R2, R4 | todo |
| [P24](phases/p24-table-columns-and-search.md) | Table columns and search | M3 | R3 | todo |
| [P25](phases/p25-table-filters-and-pagination.md) | Table filters, pagination and list states | M3 | R3 | todo |
| [P27](phases/p27-field-behaviour-and-authorization.md) | Field behaviour, field authorization and validation | M3 | R4 | todo |
| [P28](phases/p28-relationship-and-choice-inputs.md) | Relationship and choice inputs | M3 | R4, P22 | todo |
| [P29](phases/p29-tabs-wizard-and-groups.md) | Tabs, Wizard, Fieldset, Group | M3 | R4 | todo |
| [P30](phases/p30-file-upload.md) | FileUpload | M3 | R4, P22 | todo |
| [P31](phases/p31-rich-and-markdown-editors.md) | RichEditor and MarkdownEditor | M3 | R4 | todo |
| [P32](phases/p32-repeater-and-builder.md) | Repeater and Builder | M3 | R4, P22 | todo |
| [P33](phases/p33-infolists.md) | Infolists and View entries | M3 | P22, R4 | todo |
| [P34](phases/p34-custom-pages-and-extensions.md) | Custom pages and host React extensions | M3 | R2, R4 | todo |
| [P35](phases/p35-localization-and-accessibility.md) | Localization and accessibility | M3 | R2 | todo |
| P11 | Dashboard widgets | M4 | M3 | todo |
| P13 | Database notifications | M4 | M3 | todo |
| P14 | Auth pages: password reset, email verification, profile | M4 | M3 | todo |
| P17 | Import/export over queue batches | M4 | P13, P30 | todo |
| [P36](phases/p36-release-hardening.md) | Release hardening: docs, CI gates, frontend tests, generators | M4 | M3 | todo |
| P18 | Plugin API and schema v1 freeze | M4 | P34, P35 | todo |
| P19 | Docs site | M4 | P18 | todo |
| P21 | Launch | Launch | gate | todo |
| P12 | Global search | 1.x | P22 | todo |
| P15 | MFA (TOTP, recovery codes) | 1.x | P14 | todo |
| P16 | Multiple panels and tenancy | 1.x | P22 | todo |
| P20 | shadcn eject registry | 1.x | P34 | todo |
| [P26](phases/p26-inline-editing-and-reordering.md) | Inline-editable columns, reordering, summaries | 1.x | P24 | todo |
| [P37](phases/p37-soft-deletes.md) | Soft deletes | 1.x | P22 | todo |
| [P38](phases/p38-realtime-and-performance.md) | Realtime tables and performance evidence | 1.x | P24 | todo |

## Upstream (laravel-rust)

Issues and pull requests for the framework. Each one removes a workaround in Halogen. Before opening one, check that it doesn't already exist, then follow the repository's templates.

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U1 | Public typed create/fill by column | P2 write path | won't do (S4 uses generated per-field setters) |
| U2 | Rules introspection (laravel/rust-framework#369) | Client-side validation hints | open upstream |
| U3 | Column type and relation metadata in `Model::META` | Generator, schema drift checks | todo |
| U4 | Public `auth::unauthenticated()`, and a way for packages to query the app's login page | P14 | todo |
| U5 | Writable request extensions in middleware | P16 | todo |
| U6 | Model-level soft deletes | P37 | todo |
| U7 | Translation module | P35 | todo |
| U8 | Precognition support | Live validation | todo |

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
