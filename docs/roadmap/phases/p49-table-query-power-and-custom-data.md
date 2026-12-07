# P49: Table query power and custom data

- **Status:** todo
- **Effort:** about 16 d (estimate) (+4 d for saved views, the maintainer's decision of 2026-12-04)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 3.8, TBL-29–TBL-47, TBL-49–TBL-52, TBL-64)

- **Milestone:** M6
- **Depends on:** P25, P48, P8 (actions that read the selection), P42 (T42.5 and T42.9: the column layout that a saved view keeps). P40 T40.4 builds its search modes on T49.3's `search_using`.
- **Priority:** must-v1
- **Goal:** the query side of Filament 6's tables, typed: grouping, the query builder, custom and deferred filters, per-column search, multi-sort, selection that scales, tables over data that isn't a database model, and saved views. Every new piece of query state is whitelisted in the URL (D22), as filters and sorts are today.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T49.1 | **Grouping (TBL-29).** `Table::groups([Group::new(Post::stage).label(..).collapsible(), Group::date(Comment::created_at), Group::relationship(Post::category, Category::name)])` and `default_group(..)`, chosen by the user from the table's groups. Grouping runs on the server: the group key orders first, then the sort, and each page carries its group boundaries; `group=stage` in the query string; group summaries with P26 T26.3. Demo: Posts grouped by stage (the editors' weekly plan); Comments by received day. | `crates/halogen/src/table/group.rs` (new), `crates/halogen-macros/src/resource.rs` (`sorted`), `packages/react/src/components/data-table-group-row.tsx` (new) | todo |
| T49.2 | **Filters (TBL-30–TBL-35).** See the notes below. | `crates/halogen/src/table/filters/{query_builder,custom}.rs` (new), `crates/halogen-schema/src/lib.rs` (`FiltersLayout`), `packages/react/src/components/filters/**` | todo |
| T49.3 | **Search and sort (TBL-36–TBL-43).** `searchable_individually()` and `without_global_search()` with `search_columns[name]=`, whitelisted; `computed(..).searchable_by([..])`, a `#[search(name)]` method, relation paths in `Table::searchable`, and `Table::search_using(name)` as the primitive P40's modes build on; `search_placeholder`, `search_debounce` (500 ms by default, as Filament) and `search_on_blur`, with a default placeholder naming the searched columns; a `#[sort(name)]` method and `default_sort_by([..])`; user multi-sort with `sort=-published_at,title` and shift-click, every level whitelisted; `Tab::query(name)`, `Tab::constraint(..)`, `badge_color` and `Table::default_tab`; `SelectFilter::enum_options()`, options typed `(C::Value, label)`, and `relationship(..).modify_query(..).option_label(..)`; `TernaryFilter::query(name)` with `Option<bool>`. Demo: Subscribers searched by email and name apart; the Subscriber name computed from first and last; "Search title, slug or ID"; Meetups by next occurrence; Posts by stage then date; "Scheduled" and "Needs review" tabs; the Author filter limited to writers; "Has comments". | `crates/halogen/src/table/{search,sort,tab}.rs`, `crates/halogen/src/table/filters/{select_filter,ternary_filter}.rs`, `crates/halogen-macros/src/resource.rs` (`filtered`, `sorted`), `packages/react/src/components/data-table.tsx` | todo |
| T49.4 | **Pagination and selection (TBL-44–TBL-47).** `without_pagination()` for bounded tables, a configurable per-page cap and "all" under the selection cap (a D12 trade-off, documented); `extreme_pagination_links()` and "Go to page"; `PaginationMode::Infinite` over cursor pages with Inertia's `<InfiniteScroll>` and merge props, used by P48's cards on phones; shift-click ranges; selection sent as `{all: true, except: [keys]}` and honoured on the server under the cap. Demo: Categories without pagination; Subscribers with extreme links; Comments infinite on a phone; the spam sweep by shift-click; "unsubscribe all bounced except two". | `crates/halogen/src/table/pagination.rs`, `crates/halogen/src/action/bulk.rs` (the selection), `packages/react/src/components/{data-table-pagination,data-table-bulk-bar}.tsx`, `packages/react/src/hooks/use-bulk-selection.ts` | todo |
| T49.5 | **Data sources and views (TBL-49–TBL-52).** See the notes below. | `crates/halogen/src/table/source.rs` (new), `crates/halogen-macros/src/row.rs` (new), `crates/halogen/src/resource/lens.rs` (new), `crates/halogen/src/routes.rs`, `packages/react/src/components/data-table.tsx` | todo |
| T49.6 | **Saved views (TBL-64, D22).** See the notes below. | `crates/halogen/src/table/saved_view.rs` (new), `crates/halogen/src/saved_views/{mod,store}.rs` (new), `crates/halogen-macros/src/saved_view.rs` (new), `crates/halogen/src/http/handlers/saved_views.rs` (new), `crates/halogen/src/{panel,routes}.rs`, `crates/halogen/src/console/install.rs`, `packages/react/src/components/saved-views-menu.tsx` (new), `packages/react/src/components/data-table.tsx` | todo |

**T49.2 notes**
- **Query builder:** `QueryBuilder::new().constraints((TextConstraint::new(Subscriber::email), DateConstraint::new(..), SelectConstraint::new(..), RelationshipConstraint::new(..)))`. Constraints and operators follow the column's value type, so a Number operator on a `String` column fails to compile. The rule tree travels as `filter[builder][..]`, is validated against a whitelist with Filament's limits (100 rules, depth 5) and compiles to condition groups. Demo: audience segments on Subscribers before an Issue goes out.
- **Custom filters:** `QueryFilter::schema::<I: Input>()` reuses P8's typed modal input; a `#[filter(name)]` method receives the validated `&I`; `Filter::indicators(|input| ..)` with a `removable` flag. Demo: Posts "Reading time between"; Meetups "Within N km of a venue", which waits for U48: the venue's `location` is JSON, whose numbers no query compares as numbers on every engine.
- **Deferred filters:** Filters are deferred by default in the dropdown and modal layouts (Filament's default), with an Apply button and a dirty count; `Table::without_deferred_filters()` opts out, and the inline layout stays live unless `Table::defer_filters()` opts it in. Demo: Subscribers.
- **Layouts:** `FiltersLayout::{Modal, AboveContentCollapsible, BelowContent, BeforeContent, AfterContent, BeforeContentCollapsible, AfterContentCollapsible}`; below `md` every layout becomes a "Filters (n)" button opening a sheet, with chips kept inline. Demo: Posts on a phone; Subscribers' segments as a sidebar.
- **Form:** `filters_form_columns`, `filters_form_width`, `filters_form_max_height` and `filters_form_schema(..)` with Grid and Section; `Filter::always_on()` and an "Add filter" menu for the rest. Demo: the Subscribers dropdown; the Posts list's six filters on one row.

**T49.5 notes**
- **`TableSource`:** a typed trait, `async fn records(query: &TableQuery, user: &U) -> laravel::Result<Page<Row>>`, with `Row: Serialize` and a key, columns bound to a `#[derive(halogen::Row)]` struct's fields, and capability flags (sortable, searchable, filterable) checked at boot against the columns that claim them. P34 T34.4 puts such a table on a page. Demo: the Redirects plugin's Search Console page lists crawl errors from the Search Console API, with "Create redirect" per row.
- **Lenses:** `Resource::lenses([Lens::new("top_writers").table(|t| ..).query("top_writers")])` at `{resource}/lenses/{lens}`, policy-checked, reusing `Table` (Nova's lenses). Demo: Staff "Top writers by published posts this quarter".
- **Client-side mode:** `Table::client_side()` for bounded tables, with a boot-checked row cap: all rows are sent once and TanStack sorts and filters them. Demo: Categories and Venues.
- **Polling toggle:** `poll(..).with_toggle()`, persisted per viewer. Demo: the Comments queue.

**T49.6 notes**
- **What a view keeps:** a name and a table state: the query (search, filters, sort, group, tab and page size) and the column layout of P42 T42.5.
- **Panel:** `Panel::saved_views::<SavedView>()` gives every resource table a Views menu in its toolbar; `Table::without_saved_views()` opts a table out.
- **Owner:** saves the current state as a view, renames, updates or deletes it, and marks one view per table as their default, which a visit without a query applies.
- **Sharing:** a view is private, or shared with the team (the panel's users, and only the tenant's under P16) when the resource's policy allows the optional `share_views` method, denied by default. Others apply a shared view or copy it into their own; only its owner changes it.
- **Applying:** a view writes its query to the URL (D22), so its link is shareable like any list URL. Its stored state goes through the table's whitelist each time it is applied, so a view that names a removed column, filter or sort applies without it.
- **Store:** host-generated, as P13's notifications keep `halogen` driver-free. `#[halogen::saved_view(user = User)]` on the host's model implements the store with typed queries, each filtered by the user's key or the view's sharing; `halogen:install --saved-views` writes the model and the `saved_views` migration (ULID `id`, `user_id` with a cascading foreign key, `panel`, `resource`, `name`, `state` JSON, `shared`, `is_default`, timestamps, an index on `(panel, resource, user_id)`).
- **Routes:** `POST {panel}/{resource}/saved-views`, and `PATCH` and `DELETE {panel}/{resource}/saved-views/{id}` (`saved_views::{store,update,destroy}`), each answering `Redirect::back()`; another user's view is a `404`.
- **Demo:** a moderator's private "My spam sweep" on Comments; "This week's tutorials" on Posts, which an editor shares with the newsroom.

**Acceptance**
- A Posts list grouped by stage keeps each group's rows together across pages, and the group survives a reload through the URL (E2E).
- A query-builder rule on an unlisted column, or past 100 rules, is rejected, not run (feature test).
- With deferred filters, changing three filters runs one list query (query listener).
- `filter[builder]` with a Number operator on a text column fails to compile (trybuild).
- A `TableSource` that claims a sortable column it can't sort fails at boot.
- "All except two" unsubscribes exactly the others under the cap (feature test).
- An editor's shared "This week's tutorials" applies for another editor, who can copy it but not rename or delete it; another user's private view is a `404` (feature test).
- A view saved with a filter that the table later drops applies without it (feature test).
- A moderator's default view applies when they open Comments with no query, and the URL shows its query (E2E).

**D55 notes (Filament's specification, `docs/research/filament-spec-2026-12-05.md`)**
- **Groups are a read (S-RD-14).** T49.1's group key, labels and order belong to the table's read, not to the renderer: P55 T55.8 and P59 T59.3 take `group` from the same whitelist and return each page's group boundaries and, with P26 T26.3, each group's summaries.
- **One selection (S-AC-18).** T49.4's `{ all, except }` with the list's filters and search resolves to the same capped key set for the table, an agent's tool call (P55 T55.8) and an API request (P59 T59.4). An `except` key outside the scope is ignored, never an error that would tell whether it exists.
- **A stable order everywhere (S-RD-13).** A `TableSource` (T49.5) declares its key, and Halogen appends it to every sort it asks for, as `Sort` appends the model's key today, so a page boundary never repeats or skips a row; a source that can't sort by its key fails at boot. P62's record stores keep the same rule.

**Acceptance of the D55 notes**
- `list-records` grouped by stage returns the posts list's groups for the same query (feature test).
- Two rows of a `TableSource` with equal sort values keep one order across pages (unit test).
