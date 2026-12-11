# P26: Inline-editable columns, reordering and summaries

- **Status:** in progress
- **Effort:** 5 d (+2 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M6
- **Depends on:** P24, P8, P22 (the T22.4 version token)
- **Priority:** must-v1 (moved into v1 by the maintainer's decision of 2026-12-04)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T26.1 | `ToggleColumn` (`V: Boolean`), `CheckboxColumn`, `SelectColumn` (options or relationship) and `TextInputColumn` (rules). `PATCH {panel}/{resource}/{key}/columns/{name}` (action `update`) writes through the typed setters and **checks `update` by default**, which is stricter than Filament (`F5/packages/tables/docs/02-columns/01-overview.md:1166-1207`). **Optimistic updates use Inertia's native optimistic visits (D33):** `router.patch(url, data, { optimistic: (props) => ({ records: patchRow(..) }), only: ['records'] })` (`IN/packages/core/src/router.ts:102`). Inertia snapshots the baseline, replays stacked updates and restores on failure. Handlers answer with `back()` and a typed `Notification`. The payload carries `version` (T22.4), so an optimistic write can't overwrite a newer one. `without_optimistic()` opts out. | `rust/halogen/src/table/columns/{toggle,checkbox,select,text_input}_column.rs`, `rust/halogen/src/http/handlers/column_updates.rs` (new) | todo: the post columns (`ToggleColumn` on `featured`, `CheckboxColumn` on `comments_enabled`, `TextInputColumn` on `reading_time`) and the `columns.md` section on editable columns aren't built, as they change the posts list's snapshots and baselines, and `SelectColumn`'s relationship options wait on the resource macro, which reads a `relationship` constructor as a relation column |
| T26.2 | `Table::reorderable(Post::sort)` with `POST {panel}/{resource}/reorderings` (action `store`, body `{ keys }`), authorized by a `reorder` policy method (compile error when missing), written in a transaction. Drag and drop on rows. | `rust/halogen/src/http/handlers/reorderings.rs` (new), `rust/halogen-macros/src/resource.rs`, `packages/react/src/components/data-table-reorder.tsx` | todo |
| T26.3 | Summaries: `.summarize((Sum::new(), Average::new(), Count::new(), Range::new()))` on numeric `V`, computed over the filtered query (`LR/crates/database/src/db/builder/execute.rs:360-421`), shown in a footer row. | `rust/halogen/src/table/summaries.rs` (new), `packages/react/src/components/data-table-summary.tsx` | done: one query per scope reads every summary, the page's (numbered and simple pages), all the matching records' and each value group's over all its matching records, for the columns the user sees; a tuple takes several, since one array can't hold summaries of different types; the demo sums the posts' fees for admins (`tests/posts/table.rs`, `conformance/http/lists/summaries.json`) |
| T26.7 | **Cell links and the summaries that T26.3 leaves.** A cell's `.url_with(..)` and `.url_to_related()`, with `open_url_in_new_tab()`; a group by day's summaries, in the panel's time zone; summaries in a table widget and in the list's cards; `IconColumn` counts and custom summarizers over a typed aggregate (TBL-67). Demo: the posts' author cell links to the author's staff page; the comments queue's day groups count each day's pending comments. | `rust/halogen/src/table/summaries.rs`, `rust/halogen/src/table/columns/text_column.rs`, `packages/react/src/components/data-table-summary.tsx` | todo |
| T26.4 | **Optimistic record actions (ACT-24).** `ActionDefinition::optimistic(\|record\| RowPatch)` for idempotent, version-guarded record actions, on Inertia's optimistic visits with rollback and a danger toast. Demo: Approve and Mark as spam in the Comments queue. | `rust/halogen/src/action/definition.rs`, `packages/react/src/components/actions/action-modal.tsx` | done |
| T26.5 | **An editable cell read-only for one record.** An editable column can't be disabled per record, which needs typed access to the row's record in the table's builder. Demo: the moderation queue's status column, which shows a comment that the moderator may not moderate read-only. | `rust/halogen/src/table/column.rs`, `rust/halogen-macros/src/resource.rs` | todo |
| T26.6 | **A cell's write reloads its row alone.** After a cell writes, an infinite-scroll table reloads every row it holds, rather than the written one. Demo: the comments moderation queue, which scrolls without end. | `packages/react/src/components/columns/cell-write.tsx`, `packages/react/src/components/data-table.tsx` | todo |

**Acceptance:** a toggle on a row whose policy denies returns 403 and rolls back the UI; a toggle on a row another user has saved since the page loaded writes nothing and rolls back; reorder persists; the footer shows the sum over all filtered rows. In the demo, as P43's coverage map places them: comment `status` is a `SelectColumn`, post `featured` a `ToggleColumn`, post `comments_enabled` a `CheckboxColumn` and post `reading_time` a `TextInputColumn`; categories reorder by a new `position` column, which orders the website's menu; the posts table sums writers' fees for admins.

**v1 audit notes**
- **T26.1 (TBL-65):** add Filament 6's `SelectColumn` option search, relationship and disabled options (`F6/packages/tables/docs/02-columns/06-select.md:44-400`) and `TextInputColumn` type, input mode, step and affixes (`08-text-input.md:28-112`).
- **T26.2 (TBL-66):** add a direction, a condition, keyboard reordering and typed before and after hooks (`F6/packages/tables/docs/01-overview.md:432-541`).
- **T26.3 (TBL-67):** add page and all-records summaries, date and text ranges, icon counts, custom summarizers over a typed aggregate, and group summaries once P49 groups rows.
- **T26.3's locale (P35 T35.6):** a summary formats its value in the request's formatting locale, and `locale("vi-VN")` pins one, as `TextColumn::locale` does, with the column's `NumberFormat`. Place: the posts table's fee summary for admins (the demo README's planned P26 row).

**Acceptance of the v1 audit additions**
- Approving a comment shows at once and rolls back with a toast when the policy denies (E2E).

**D55 notes (Filament's specification, `roadmap/research/filament-spec-2026-12-05.md`)**
- **Summaries are a shared read (S-RD-15).** T26.3's summaries come from a read over the table's scoped, filtered and searched query, and each result names its scope (the page, all matching records, or a group), so P55 T55.8's `list-records` and P59 T59.3's list return the values the footer shows. A summary over a column with `visible_for` is computed only for users who pass it, as the column's search is in P12.

**Acceptance of the D55 notes**
- The posts list's fee sum, `list-records` and the API's list return the same total for an admin under one filter, and none of them returns it to a writer (feature test).
