# Halogen roadmap

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

**Release gate (D8):** nothing is published or pushed until the must-v1 feature set, which covers Filament parity table stakes, is complete and verified. The local `v0.1.0` tag marks milestone M1. It is not a release.

## Milestones

| Milestone | Scope | Phases | Status |
|---|---|---|---|
| **M1** | Typed schema, builders, `#[halogen::resource]`, core fields, table, generator, installer, docs | P0–P5 | done (2026-12-02) |
| **M2** | Remaining fields, client-side reactivity, actions and modals, relation managers, test helpers | P6–P10 | in progress |
| **M3** | Dashboard widgets, global search, notifications, auth pages, MFA, multiple panels and tenancy | P11–P16 | todo |
| **M4** | Import/export, plugin API, schema v1 freeze, docs site, eject registry, demo | P17–P21 | todo |

The parity research against the latest Filament adds redo phases (R*) and new phases (P22+) here when it lands. P11–P21 get specs in `phases/` before they run.

## Phases

| ID | Phase | Milestone | Depends on | Status |
|---|---|---|---|---|
| [P0](phases/p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | none | done |
| [P1](phases/p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | P0 | done |
| [P2](phases/p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | P1 | done |
| [P3](phases/p3-core-fields.md) | Core field types | M1 | P2 | done |
| [P4](phases/p4-table.md) | Table: columns, filters, bulk delete, pagination, code splitting | M1 | P2 | done |
| [P5](phases/p5-release.md) | Generator, installer, docs, release preparation | M1 | P3, P4 | done |
| [P6](phases/p6-more-fields.md) | Remaining fields and layout (Number, Checkbox, Radio, Date, Password, Hidden, Placeholder, Section, Grid) | M2 | P5 | in progress |
| [P7](phases/p7-reactivity.md) | `visible_when` / `required_when` / `disabled_when`, dependent options | M2 | P5 | in progress |
| [P8](phases/p8-actions.md) | Actions, modals, confirmation, bulk-action API | M2 | P7 | todo |
| [P9](phases/p9-relation-managers.md) | Relation managers | M2 | P8 | todo |
| [P10](phases/p10-test-helpers.md) | Test helpers | M2 | P5 | in progress |
| P11 | Dashboard widgets (stats, chart, table) | M3 | M2 | todo |
| P12 | Global search | M3 | M2 | todo |
| P13 | Database notifications (own table and bell UI; the framework has no database channel) | M3 | M2 | todo |
| P14 | Auth pages: password reset, profile, email verification | M3 | M2 | todo |
| P15 | MFA (TOTP, recovery codes) | M3 | P14 | todo |
| P16 | Multiple panels and tenancy | M3 | M2 | todo |
| P17 | Import/export over queue batches | M4 | M3 | todo |
| P18 | Plugin API and schema v1 freeze | M4 | M3 | todo |
| P19 | Docs site | M4 | P18 | todo |
| P20 | shadcn eject registry | M4 | M3 | todo |
| P21 | Public demo and launch | M4 | P19 | todo |

```
P0 ─▶ P1 ─▶ P2 ─┬─▶ P3 ─┬─▶ P5
                └─▶ P4 ─┘
P5 ─┬─▶ P6
    ├─▶ P7 ─▶ P8 ─▶ P9
    └─▶ P10
M2 ─▶ P11 · P12 · P13 · P14 ─▶ P15 · P16
M3 ─▶ P17 · P18 ─▶ P19 ─▶ P21 · P20
```

## Upstream (laravel-rust)

Issues and pull requests for the framework. Each one removes a workaround in Halogen. Before opening one, check that it doesn't already exist, and follow the repository's templates.

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U1 | Public typed create/fill by column | P2 write path | won't do (S4 uses the generated per-field setters) |
| U2 | Rules introspection (laravel/rust-framework#369) | Client-side validation hints | open upstream |
| U3 | Column type and relation metadata in `Model::META` | Generator, schema drift checks | todo |
| U4 | Public `auth::unauthenticated()`, and a way for packages to query the app's login page | P14 | todo |
| U5 | Writable request extensions in middleware | P16 | todo |

## Running a phase

Run the workflow by path: `.claude/workflows/halogen-phase.js` with args `{ "phase": "P8" }`, or with several independent phases, such as `{ "phase": ["P6", "P7", "P10"] }`. The listed phases share one integration branch, `phase/p6-p7-p10`.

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

The maintainer merges the branch into `main`. Agents never push, publish or merge to `main`.

The commercial roadmap is kept in `commercial.md`, which is gitignored.
