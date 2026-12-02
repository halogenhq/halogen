# P26: Inline-editable columns, reordering and summaries

- **Status:** todo
- **Effort:** 5 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P24, P8
- **Priority:** should-v1

| Task | Scope | Owns | Status |
|---|---|---|---|
| T26.1 | `ToggleColumn` (`V: Boolean`), `CheckboxColumn`, `SelectColumn` (options or relationship) and `TextInputColumn` (rules). `PATCH {panel}/{resource}/{key}/columns/{name}` (action `update`) writes through the typed setters and **checks `update` by default**, which is stricter than Filament (`F5/packages/tables/docs/02-columns/01-overview.md:1166-1207`). Optimistic UI with rollback. | `crates/halogen/src/table/columns/{toggle,checkbox,select,text_input}_column.rs`, `crates/halogen/src/http/handlers/column_updates.rs` (new) | todo |
| T26.2 | `Table::reorderable(Post::sort)` with `POST {panel}/{resource}/reorderings` (action `store`, body `{ keys }`), authorized by a `reorder` policy method (compile error when missing), written in a transaction. Drag and drop on rows. | `crates/halogen/src/http/handlers/reorderings.rs` (new), `crates/halogen-macros/src/resource.rs`, `packages/react/src/components/data-table-reorder.tsx` | todo |
| T26.3 | Summaries: `.summarize([Sum::new(), Average::new(), Count::new(), Range::new()])` on numeric `V`, computed over the filtered query (`LR/crates/database/src/db/builder/execute.rs:360-421`), shown in a footer row. Cell `.url(..)` and `.url_to_related()`. | `crates/halogen/src/table/summaries.rs` (new), `packages/react/src/components/data-table-summary.tsx` | todo |

**Acceptance:** a toggle on a row whose policy denies returns 403 and rolls back the UI; reorder persists; the footer shows the sum over all filtered rows.
