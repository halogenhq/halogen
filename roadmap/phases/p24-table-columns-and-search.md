# P24: Table columns and search

- **Status:** done
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T24.5, and the earlier tasks stay done.
- **Effort:** 6 d (+1 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit addition (T24.5) in M6
- **Depends on:** R3, P22, S5 (decides the relationship form, D21)
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 moved every should-v1 item into v1)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T24.1 | **Relationship columns.** `TextColumn::relationship(Post::user, User::name)`, relation-typed for reads (D21, as verified by S5). The macro eager-loads with `with()` (`LR/crates/database/src/model/relation.rs:669`) and projects the related value as an owned field of the R2.4 row struct (`user__name`); sort and search go through join or `has`. **Aggregates:** `TextColumn::count(Post::comments)`, `.exists`, `.sum` and `.avg`, mapped to laravel-rust `with_count` and friends (`relation.rs:689-811`). **Bridge:** add `HasRelation<R>` and its blanket impl in `halogen::columns!` as `roadmap/spike/s5-typed-relations.md` describes, then delete the spike workspace `roadmap/spike/s5/` and point the record at the real code (D36). | `crates/halogen-macros/src/{resource,columns}.rs`, `crates/halogen/src/model_column.rs`, `crates/halogen/src/table/columns/text_column.rs`, `roadmap/spike/s5/**` | done |
| T24.2 | **Formatting:**<br>- `.numeric(decimals)` and `.money(currency)` on numeric `V`, rendered with Intl on the client;<br>- `.prefix` and `.suffix`;<br>- `.labels(..)` and a `halogen::HasLabel` trait for enum `V`;<br>- `.placeholder` and `.default`;<br>- `.description(col)`, `.icon`, `.color`, `.wrap`, `.line_clamp`;<br>- `.list().limit_list(n)`;<br>- `.tooltip` and `.header_tooltip`;<br>- `.alignment(Alignment::End)` (default for numeric);<br>- `.width`;<br>- `.visible_from(Breakpoint::Md)`.<br>Source: `F5/packages/tables/docs/02-columns/02-text.md`. | `crates/halogen/src/table/columns/**`, `packages/react/src/components/columns/**`, `packages/react/src/lib/format.ts` (new, shared with P33) | done |
| T24.3 | **Visibility and extra columns:**<br>- `.hidden()` and `.visible_when(PostPolicy::view_cost)`, evaluated per request; a hidden column leaves the schema, the projection and the search, sort and filter whitelists;<br>- `toggleable_hidden_by_default()`, with visibility persisted per panel and resource in localStorage (try/catch);<br>- `IconColumn::icons([(value, Icon)])`;<br>- `ImageColumn` for URL strings (`circular`, `size`, `default_url`, `stacked().limit(n)`), which requires `alt(..)` or `decorative()` (T35.3);<br>- `TextColumn::computed("full_name", \|p\| ..)` with `.sortable_by([..])`. | `crates/halogen/src/table/{column,mod}.rs`, `crates/halogen/src/table/columns/{icon_column,image_column}.rs`, `packages/react/src/components/data-table.tsx` | done |
| T24.4 | **Search:**<br>- the schema carries whether anything is searchable, and the input is hidden otherwise (`packages/react/src/components/data-table.tsx:183-192`);<br>- whitespace term splitting with `Table::split_search_terms(false)` (`F5/packages/tables/docs/02-columns/01-overview.md:543-571`);<br>- `Table::searchable([Post::id])` with exact decoded matches for non-text columns. | `crates/halogen-macros/src/resource.rs` (`filtered`), `crates/halogen-schema/src/components/table.rs` | done |
| T24.5 | **Column details (TBL-25–TBL-27).** `IconColumn::exists(relation)`, and booleans rendered Yes or No from the catalog; the row link named after the record title, or the title column made the tabbable link; header tooltips as popovers on a coarse pointer. Demo: Meetups "Agenda"; the Posts row links; Staff "Fees". | `crates/halogen/src/table/columns/{icon_column,text_column}.rs`, `packages/react/src/components/{data-table,columns/text-column}.tsx` | done |

**T24.2 notes**

- **Descriptions:** `.description(Post::canonical_url)` names a model column, which the list's records carry beside the column's own: `index_attributes` adds it, and `#[halogen::resource]` reads it from the `description(..)` call in `table()`, so the row struct has a field for it. The demo's post titles show their canonical URL.

**T24.4 notes**

- **Schema:** `Table.searchable` is true when the table, as the user sees it, has a column to search in; the renderer shows no search input otherwise.
- **Terms:** as Filament's `extractTableSearchWords`, the search is cut to 1,000 characters and split on whitespace, a `"quoted phrase"` stays one term, and more than 50 words are searched for as a whole. Each term must match one searchable column (an `AND` of `OR`s).
- **Added columns:** `Table::searchable((Post::id, Post::slug))` takes typed columns, a tuple to mix types. `#[halogen::resource]` reads them from `table()` and tells each column's type apart by autoref specialization: text matches with `LIKE`, any other type when the term decodes as it (as a JSON string, then as JSON) and isn't `null`, with `=`. A withheld column isn't searched, and a searchable column that `table()` doesn't name as `Model::field` fails at boot.

**Acceptance**
- The demo posts table shows the author's name (sortable and searchable), a comment count, money formatting, and a cost column visible only to admins (feature test that it is absent from props for others).
- A table with no searchable column renders no search box.
- "rust release" matches records containing both words.
- `ImageColumn::new(Post::cover)` with neither `alt` nor `decorative` fails to compile (trybuild), as D37 decided.

**Acceptance of the v1 audit additions**
- A screen reader hears each post row's link by its title (E2E with the accessibility tree).
