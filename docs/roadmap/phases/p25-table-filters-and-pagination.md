# P25: Table filters, pagination and list states

- **Status:** in progress
- **Effort:** 6 d
- **Source:** `docs/research/filament-parity-2026-12-02.md`

- **Milestone:** M3
- **Depends on:** P24
- **Priority:** must-v1 (custom query filters, the past-the-last-page fix); should-v1 (the rest)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T25.1 | **Custom filters.** `QueryFilter::new("mine").toggle()` in `table()`, plus a host method `#[filter("mine")] fn mine(q: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` wired by the macro; a declared name without a method is a compile error. `Constraint` gains `In`, `Gt`, `Gte`, `Lt`, `Lte` and `Between`. `TableQuery` keeps repeated keys (`filter[x][]`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/filter.rs`, `crates/halogen/src/resource.rs` (parser) | done |
| T25.2 | **Filter features:**<br>- relationship filters use the relation-typed form `SelectFilter::relationship(Post::user, User::name)` (D21);<br>- `SelectFilter::multiple()`, `.searchable()` (over a new `filters/{filter}/options` endpoint authorized like the form one), `.preload()` and `has_empty_option()`;<br>- `DateFilter::new(Post::created_at)` (`from`/`until`) on `V: DateTime`;<br>- `.default(value)`;<br>- indicator chips and a Reset control;<br>- a Filters popover above three filters, with `Table::filters_layout(FiltersLayout::AboveContent)`. | `crates/halogen/src/table/filters/**`, `crates/halogen/src/http/handlers/filter_options.rs` (new), `packages/react/src/components/filters/**` | blocked: everything is merged except the relation-typed `SelectFilter::relationship(Post::user, User::name)`, which needs the macro to read relation paths in filters and constrain through the relation |
| T25.3 | **Pagination and selection:**<br>- numbered links with ellipsis;<br>- `Table::paginated([10, 25, 50])` and `default_pagination_page_option(25)` sent in the schema, replacing the TS constant (`packages/react/src/components/data-table-pagination.tsx:6-7`);<br>- non-listed sizes snap to the default (6.x enforcement), with `MAX_PER_PAGE` kept as the hard cap;<br>- `PaginationMode::Simple` over `simple_paginate`;<br>- `Table::max_selectable_records(n)` (default 1000) and `select_current_page_only()`; the select-all banner hides above the cap;<br>- a page past the last one no longer paginates twice (`crates/halogen-macros/src/resource.rs:358-364`): reuse the first result's `total` and fetch only the last page's rows, built with `Paginator::new`, so `COUNT(*)` runs once. `Count::Capped` for very large tables is in P40. | `crates/halogen-macros/src/resource.rs` (`paginate`), `crates/halogen/src/table/pagination.rs`, `crates/halogen/src/http/handlers/bulk_deletions.rs`, `packages/react/src/components/{data-table-pagination,data-table-bulk-bar}.tsx` | done |
| T25.4 | **List states:**<br>- `empty_state_heading`, `empty_state_description` and `empty_state_icon`, with a create action, and a "no results" variant with Reset;<br>- skeleton rows during visits (router start/finish);<br>- the list query is carried to create and edit and restored after save or delete;<br>- `Table::poll(Duration)` via `usePoll` with `only: ['records']` (`IN/packages/react/src/index.ts`);<br>- list tabs (`Table::tabs([Tab::new("published").filter(..).badge_count()])`, `?tab=`). | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/http/handlers/resources.rs` (redirect target), `packages/react/src/components/{data-table,data-table-empty,data-table-tabs}.tsx` | done |

**Acceptance**
- A "Mine" toggle filter works.
- `filter[status][]=draft&filter[status][]=published` returns both.
- `per_page=7` returns 10.
- `page=999` returns the last page and runs `COUNT(*)` once (query-log feature test).
- After editing record 37 on page 3 with a filter, the user returns to page 3 with the filter.
- Polling preserves selection.
