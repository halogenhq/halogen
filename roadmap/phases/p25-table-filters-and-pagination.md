# P25: Table filters, pagination and list states

- **Status:** done
- **Reopened:** on 2026-12-04 by the v1 audit (`roadmap/research/v1-audit-2026-12-04.md`); its additions are T25.5, and the earlier tasks stay done.
- **Effort:** 6 d (+3 d for the v1 audit additions)
- **Source:** `roadmap/research/filament-parity-2026-12-02.md`

- **Milestone:** M3; the v1 audit addition (T25.5) in M6
- **Depends on:** P24
- **Priority:** must-v1 (the maintainer's decision of 2026-12-04 moved every should-v1 item into v1)

| Task | Scope | Owns | Status |
|---|---|---|---|
| T25.1 | **Custom filters.** `QueryFilter::new("mine").toggle()` in `table()`, plus a host method `#[filter("mine")] fn mine(q: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` wired by the macro; a declared name without a method is a compile error. `Constraint` gains `In`, `Gt`, `Gte`, `Lt`, `Lte` and `Between`. `TableQuery` keeps repeated keys (`filter[x][]`). | `crates/halogen-macros/src/resource.rs`, `crates/halogen/src/table/filter.rs`, `crates/halogen/src/resource.rs` (parser) | done |
| T25.2 | **Filter features:**<br>- relationship filters use the relation-typed form `SelectFilter::relationship(Post::user, User::name)` (D21);<br>- `SelectFilter::multiple()`, `.searchable()` (over a new `filters/{filter}/options` endpoint authorized like the form one), `.preload()` and `has_empty_option()`;<br>- `DateFilter::new(Post::created_at)` (`from`/`until`) on `V: DateTime`;<br>- `.default(value)`;<br>- indicator chips and a Reset control;<br>- a Filters popover above three filters, with `Table::filters_layout(FiltersLayout::AboveContent)`. | `crates/halogen/src/table/filters/**`, `crates/halogen/src/http/handlers/filter_options.rs` (new), `packages/react/src/components/filters/**` | done |
| T25.3 | **Pagination and selection:**<br>- numbered links with ellipsis;<br>- `Table::paginated([10, 25, 50])` and `default_pagination_page_option(25)` sent in the schema, replacing the TS constant (`packages/react/src/components/data-table-pagination.tsx:6-7`);<br>- non-listed sizes snap to the default (6.x enforcement), with `MAX_PER_PAGE` kept as the hard cap;<br>- `PaginationMode::Simple` over `simple_paginate`;<br>- `Table::max_selectable_records(n)` (default 1000) and `select_current_page_only()`; the select-all banner hides above the cap;<br>- a page past the last one no longer paginates twice (`crates/halogen-macros/src/resource.rs:358-364`): reuse the first result's `total` and fetch only the last page's rows, built with `Paginator::new`, so `COUNT(*)` runs once. `count_limit(n)` for very large tables is in P40 (D42). | `crates/halogen-macros/src/resource.rs` (`paginate`), `crates/halogen/src/table/pagination.rs`, `crates/halogen/src/http/handlers/bulk_deletions.rs`, `packages/react/src/components/{data-table-pagination,data-table-bulk-bar}.tsx` | done |
| T25.4 | **List states:**<br>- `empty_state_heading`, `empty_state_description` and `empty_state_icon`, with a create action, and a "no results" variant with Reset;<br>- skeleton rows during visits (router start/finish);<br>- the list query is carried to create and edit and restored after save or delete;<br>- `Table::poll(Duration)` via `usePoll` with `only: ['records']` (`IN/packages/react/src/index.ts`);<br>- list tabs (`Table::tabs([Tab::new("published").filter(..).badge_count()])`, `?tab=`). | `crates/halogen/src/table/mod.rs`, `crates/halogen/src/http/handlers/resources.rs` (redirect target), `packages/react/src/components/{data-table,data-table-empty,data-table-tabs}.tsx` | done |
| T25.5 | **Filter and pagination UX (TBL-53–TBL-59).** Above-content filters in a labelled grid, with search, toolbar actions and Columns on a fixed first row; multiple select filters with checkbox items, a count in the trigger and search above seven options; the dropdown panel with a "Filters" heading, Reset and equal widths; no pagination under an empty result; long option lists virtualized, searchable above a threshold and in a full-height sheet on phones; a page change scrolls to the table's top; the `query` prop returns the normalized query that applied; the date filter on T6.11's range picker with presets, times on datetime columns and stacked fields below `sm`. Demo: the Posts filters; Subscribers; Comments "Received"; the dashboard's From and To. | `packages/react/src/components/filters/*.tsx`, `packages/react/src/components/data-table-pagination.tsx`, `crates/halogen/src/http/handlers/resources.rs` (the query prop) | done |
| T25.6 | **A select in a filter's form that searches the server.** A relationship select, or one whose options the host finds, in the form of a `QueryFilter`, at `{list}/filters/{filter}/fields/{field}/options` for a list, a lens and a relation manager. It runs the form's own option search: the related resource's policy, scope and limits. A record that it doesn't offer refuses the value. A filter's form refuses at boot what only a record's form can serve: `unique`, uploads, `after_state_updated`, and an option's form or table. | `rust/halogen/src/http/handlers/filter_options.rs`, `go/options.go`, `php/src/Http/Controllers/OptionsController.php` | done: The Forge's Posts "Waiting for review" |

**Acceptance**
- A "Mine" toggle filter works.
- `filter[status][]=draft&filter[status][]=published` returns both.
- `per_page=7` returns 10.
- `page=999` returns the last page and runs `COUNT(*)` once (query-log feature test).
- After editing record 37 on page 3 with a filter, the user returns to page 3 with the filter.
- Polling preserves selection.

**Acceptance of the v1 audit additions**
- `?sort=-password&per_page=100000` comes back as the applied sort and page size (feature test).
- The Posts toolbar keeps search and Columns on its first row at 1280 px with every filter set (E2E).
