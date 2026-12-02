# P4: Table (v0.1)

- **Milestone:** M1
- **Status:** done (2026-12-02)
- **Depends on:** P2. Runs in parallel with P3: no shared files apart from the append-only demo lines.
- **Effort:** 3–4 d
- **Branch:** `phase/P4`
- **Mode:** fan-out, 5 lanes in wave 1

## Lanes

| Task | Scope | Owns | Status |
|---|---|---|---|
| T4.1 | Column types: `TextColumn` (`searchable`, `sortable`, `toggleable`, `limit`, `copyable`), `BadgeColumn` (color map), `BooleanColumn` (icon), `DateColumn` (`since()`, format) | `crates/halogen/src/table/columns/*.rs`, `packages/react/src/components/columns/*.tsx` (glob registry) | done |
| T4.2 | Filters: `TernaryFilter` (null/not null or bool), `SelectFilter` (static and relationship options) | `crates/halogen/src/table/filters/*.rs`, `packages/react/src/components/filters/*.tsx` | done |
| T4.3 | Row selection and bulk delete: a selection column, a "select all N matching" banner, and the resource module `http/handlers/bulk_deletions.rs` with action `store` (`POST {panel}/{resource}/bulk-deletions`, body `{ keys }`). The handler calls `Resource::destroy_many` (added in P2, which checks the `delete` policy for each record), and the result is a summary toast ("Deleted 4, skipped 1"). | `crates/halogen/src/http/handlers/bulk_deletions.rs`, one route line, `packages/react/src/components/data-table-bulk-bar.tsx` | done |
| T4.4 | Pagination: per-page selector (10/25/50/100, server cap 100), optional `cursor_paginate()` on the table builder (simple prev/next) | `crates/halogen/src/table/pagination.rs`, `packages/react/src/components/data-table-pagination.tsx` | done |
| T4.5 | Bundle and shell: per-page code splitting with stable entry `app.js` and hashed chunks under `assets/` (served by `embed!`), target under 150 KB gzip for the initial load, plus a test that `vendor_asset` still versions `app.js`. Switch to Inertia v3 persistent layouts through the `layout` option, as the Laravel React starter kit does, so the sidebar doesn't remount on every visit. Pages pass title and breadcrumbs through layout props. | `packages/react/vite.config.ts`, `packages/react/src/app.tsx` | done |

`data-table.tsx` is shared. The lanes only add imports and render the new subcomponents at marked slots, and the integrator merges them.

## Acceptance

The demo `Posts` table has search, sort, a ternary and a select filter, bulk delete with a policy-denied row, per-page switching and cursor mode, and passes E2E.
