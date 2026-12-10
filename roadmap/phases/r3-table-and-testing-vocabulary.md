# R3: Table and testing vocabulary

- **Status:** done
- **Effort:** 3 d
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M2 (redo)
- **Depends on:** R2

| Task | Scope | Owns | Status |
|---|---|---|---|
| R3.1 | Delete `BadgeColumn`, `BooleanColumn` and `DateColumn`.<br>- `TextColumn::badge()`, `.color(Color)` and `.colors(impl IntoIterator<Item = (V, Color)>)` keyed by the column's own `V: Serialize` (no more `("true", Color)` strings).<br>- `impl<M, V: DateTime> TextColumn<M, V> { date(), date_time(), time(), since() }`.<br>- `IconColumn<M, V>` with `boolean()` on `V: Boolean`, `true_color`/`false_color` and `true_icon`/`false_icon` (typed `Icon`).<br>- Schema: one `TextColumn` (`badge`, `format`) and `IconColumn` (`boolean`).<br>- Fold the renderers into `text-column.tsx` and `icon-column.tsx`. | `crates/halogen/src/table/columns/**`, `crates/halogen-schema/src/components/{text_column,icon_column}.rs`, `packages/react/src/components/columns/**`, `crates/halogen/tests/ui/*column*` | done |
| R3.2 | The generator emits `TextColumn::..date_time()` and `IconColumn::..boolean()`. Update README.md:127,147,170,236-237 and the getting-started guide. Update the demo resources. | `crates/halogen/src/console/{make_resource,stub}.rs`, `README.md`, `docs/getting-started.md`, `examples/demo/src/admin/resources/*.rs` | done |
| R3.3 | Rename the helpers to Filament assertion names in snake_case:<br>- `has_record` → `assert_can_see_table_records([..])`;<br>- `missing_record` → `assert_can_not_see_table_records`;<br>- `has_column` → `assert_table_column_exists`;<br>- `form_has_field` → `assert_form_field_exists`;<br>- `toast` → `assert_notified(Status, "…")`.<br>Add `assert_count_table_records` and `assert_table_filter_exists`. Request helpers gain `.search()`, `.sort()` and `.filter()`, mirroring `searchTable`, `sortTable` and `filterTable` (`F5/packages/tables/src/Testing/TestsColumns.php:685-703`, `TestsFilters.php:24`). | `crates/halogen/src/testing/**`, `examples/demo/tests/*.rs`, the testing guide | done |

**Acceptance**
- `rg 'BadgeColumn|BooleanColumn|DateColumn'` over `crates`, `packages/react/src` and `docs` returns nothing, apart from CHANGELOG history.
- `.date()` on a `String` column and `.boolean()` on a non-bool column fail to compile (trybuild).
- The demo posts table renders the same cells (E2E DOM check).
- The demo tests use only the renamed helpers.
