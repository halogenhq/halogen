# Halogen roadmap

Planning starts on Thursday 2026-12-03. Estimates are working days for one full-time maintainer with AI agents. The calendar allows for Christmas, New Year and Tết (about 2027-02-04 to 02-12). Near-term phases are specified in detail; later ones are refined when they come up (rolling-wave planning).

Status legend: `todo` · `in progress` · `review` · `done` · `blocked`

## Milestones

| Milestone | Scope | Phases | Effort | Target | Confidence |
|---|---|---|---|---|---|
| **M1: v0.1.0** (lean public release) | Typed schema, builders, `#[halogen::resource]`, 6 core fields, table with bulk delete, generator, README | P0–P5 | 18–24 d | **2027-01-05 → 01-12** | ~70% |
| **M2: v0.2.0** | Remaining fields, client-side reactivity, actions and modals, relation managers, test helpers | P6–P10 | 15–20 d | **2027-01-29 → 02-05** (before Tết) | ~60% |
| **M3: v0.3.0** | Dashboard widgets, global search, notifications, auth pages, MFA, multiple panels and tenancy | P11–P16 | 20–28 d | **2027-03-18 → 03-31** | ~60% |
| **M4: v1.0.0** | Import/export, plugin API, schema v1 freeze, docs site, demo, eject registry | P17–P21 | 15–22 d | **2027-04-15 → 05-05** | ~70% |

If a milestone slips, cut scope from the bottom of its phase list rather than move the date.

**Progress:** M1 was finished on 2026-12-02 and tagged `v0.1.0` locally. That tag is a milestone marker, not a release. Per D8, nothing is published until the must-v1 parity set is complete.

## Phases

| ID | Phase | Milestone | Mode | Depends on | Effort | Window | Status |
|---|---|---|---|---|---|---|---|
| [P0](phases/p0-foundation.md) | Foundation: demo app, CI, S4 typed-write spike, decisions | M1 | 3 parallel lanes | none | 3–4 d | 12-03 → 12-08 | done |
| [P1](phases/p1-schema-builders.md) | Schema crate, TS generation, builder core | M1 | 2 lanes | P0 | 5–7 d | 12-09 → 12-17 | done |
| [P2](phases/p2-resource-macro.md) | `#[halogen::resource]` and builder validation | M1 | 2 lanes | P1 | 6–9 d | 12-17 → 12-24 | done |
| [P3](phases/p3-core-fields.md) | 6 core field types | M1 | Fan-out, 6 lanes | P2 | 3–4 d | 12-28 → 12-31 | done |
| [P4](phases/p4-table.md) | Table: columns, filters, bulk delete, per-page, code splitting | M1 | Fan-out, 5 lanes | P2 (parallel with P3) | 3–4 d | 12-28 → 12-31 | done |
| [P5](phases/p5-release.md) | Generator, install command, README, demo, publish 0.1.0 | M1 | 3 lanes, then a release step | P3, P4 | 4–6 d | 01-04 → 01-12 | done |
| [P6](phases/p6-more-fields.md) | Remaining fields (Number, Checkbox, Radio, Date, Password, Hidden, Placeholder, Section/Grid) | M2 | Fan-out | P5 | 3 d | 01-13 → 01-15 | todo |
| [P7](phases/p7-reactivity.md) | `visible_when` / `required_when` / `disabled_when` expressions, dependent options | M2 | 2 lanes | P5 | 3 d | 01-13 → 01-18 | todo |
| [P8](phases/p8-actions.md) | Actions, modals, confirmation, bulk-action API | M2 | 2 lanes | P7 | 4–5 d | 01-19 → 01-25 | todo |
| [P9](phases/p9-relation-managers.md) | Relation managers (has-many tables on the edit page) | M2 | 2 lanes | P8 | 3–4 d | 01-26 → 01-29 | todo |
| [P10](phases/p10-test-helpers.md) | Test helpers (`assert_halogen_page`, resource fakes) | M2 | 1 lane | P5 | 1–2 d | 01-13 → 01-14 | todo |
| P11 | Dashboard widgets (stats, chart, table) | M3 | Fan-out | M2 | 4 d | 02-15 → | todo |
| P12 | Global search | M3 | 1 lane | M2 | 3 d | | todo |
| P13 | Database notifications (own table and bell UI, since the framework has no database channel) | M3 | 2 lanes | M2 | 3 d | | todo |
| P14 | Auth pages: password reset, profile, email verification | M3 | 3 lanes | M2 | 4 d | | todo |
| P15 | MFA (TOTP, recovery codes) | M3 | 2 lanes | P14 | 4 d | | todo |
| P16 | Multiple panels (panel marker type) and tenancy | M3 | Sequential | M2 | 6 d | → 03-31 | todo |
| P17 | Import/export over queue batches | M4 | 2 lanes | M3 | 5 d | 04-01 → | todo |
| P18 | Plugin API and schema v1 freeze | M4 | Sequential | M3 | 5 d | | todo |
| P19 | Docs site | M4 | Fan-out per page | P18 | 5 d | | todo |
| P20 | shadcn eject registry (`registry.json`, component map) | M4 | 1 lane | M3 | 3 d | | todo |
| P21 | Public demo and launch | M4 | Sequential | P19 | 2 d | → 05-05 | todo |

Phases P11–P21 get a spec file in `phases/` once the milestone before them is done.

## Dependency graph

```
P0 ─▶ P1 ─▶ P2 ─┬─▶ P3 ─┬─▶ P5 ══ v0.1.0
                └─▶ P4 ─┘
P5 ─┬─▶ P6 ───────────────┐
    ├─▶ P7 ─▶ P8 ─▶ P9 ───┼══ v0.2.0
    └─▶ P10 ──────────────┘
v0.2 ─▶ P11 · P12 · P13 · P14 ─▶ P15 · P16 ══ v0.3.0
v0.3 ─▶ P17 · P18 ─▶ P19 ─▶ P21 · P20 ══ v1.0.0
```

## Upstream track (laravel-rust)

These are pull requests or issues to open with the framework. Each one removes a workaround in Halogen.

| ID | Ask | Unblocks | Status |
|---|---|---|---|
| U1 | Public typed create/fill by column (`Model::create().set(Column, value)`) | P0 S4 and P2 write path | won't do (S4: generated per-field setters) |
| U2 | Rules introspection (laravel/rust-framework#369) | Client-side validation hints | open upstream |
| U3 | Column type and relation metadata in `Model::META` | Generator and schema drift checks | todo |
| U4 | Public `auth::unauthenticated()`, and let packages query the app's login page | P14 | todo |
| U5 | Writable request extensions in middleware | P16 multiple panels | todo |

## How phases are executed

Phases run with the saved workflow `.claude/workflows/halogen-phase.js`, with args `{ "phase": "P6" }` or several at once, such as `{ "phase": ["P6", "P7", "P10"] }`. All the listed phases share one integration branch: `phase/p6-p7-p10`.

1. **Plan:**
   - read the specs and skip tasks already marked `done`;
   - order the remaining tasks into waves, then pack them into balanced lanes. Small related tasks share a lane, because each agent pays a fixed cost to read context, build and merge. Each wave has 3-5 lanes, at most 6;
   - warm the shared build seed (`.claude/target-seed`, incremental).
2. **Implement:**
   - one agent per lane, in parallel, each in its own git worktree on `phase/<p>-<task>`;
   - each worktree starts from an APFS copy-on-write clone of the seed, so builds are warm and no lane shares a target dir (trybuild deadlocks on a shared one);
   - lanes run only the checks that cover their change, and make small edits outside their owned files when they must, listing them.
3. **Integrate:** merge the lanes, run the full check suite once, and run E2E when the UI or HTTP layer changed.
4. **Review:** Codex runs a standard review and an adversarial review in parallel, read-only, through the codex-plugin-cc runtime. Review doesn't use Claude. A failed review stops the run.
5. **Fix:** one Claude agent:
   - checks each finding against the code, fixes the real ones and rejects the rest with a reason;
   - closes lane gaps;
   - runs the full checks once;
   - records task and phase status.

The maintainer reviews the branch and merges it into `main`. Agents never push or merge to `main`.

The commercial roadmap (paid plugins and themes) lives in `docs/roadmap/commercial.md`. It is gitignored and never committed.
