# P47: Request efficiency

- **Status:** todo
- **Effort:** about 8 d (estimate)
- **Source:** `docs/research/v1-audit-2026-12-04.md` (section 6.1, PF-05, PF-07–PF-09, PF-14, PF-16, PF-19–PF-22)

- **Milestone:** M5
- **Depends on:** P22, P25, P11, P13; P38 T38.2 measures it
- **Priority:** must-v1
- **Goal:** a request does only the work it was asked for. Today a partial reload for the bell count re-runs the whole list (11 queries), every list request preloads up to 1,000 whole related rows per relationship filter, rows are fetched with every column, and the streamed export pages with OFFSET. On the frontend, each page fetches 54–83 icon chunks one by one.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T47.1 | **Lazy props (PF-07, PF-21, PF-22).** Every prop of the list and record pages (records, `can`, record URLs, record and bulk action states, query, widgets, relation managers, option labels) becomes a closure that Inertia evaluates only when the visit asks for it; the shared navigation becomes a lazy or `once` prop keyed by user and version, and the panel access decision is reused from `Authenticate`; the schema is serialized and hashed once per resource, ability set and locale, and one key is shared where list and record schemas are equal. Feature tests count queries for a bell reload, a badge reload and one widget's reload. Demo: the posts list with its bell, badges and weekly chart. | `crates/halogen/src/http/handlers/resources.rs`, `crates/halogen/src/http/middleware/handle_inertia_requests.rs`, `crates/halogen/src/navigation.rs`, `examples/demo/tests/posts/query_counts.rs` (new) | todo |
| T47.2 | **Lean queries (PF-08, PF-09, PF-14, PF-19).** A select list generated from the projected columns (route key, title, shown columns, the foreign keys relationship columns need, the version column), and eager loads limited to key and title; relationship filter options computed only when the schema is sent, or served by the options endpoint, key and title only, searchable by default above a threshold, with selected labels in one `whereIn`; tab badges through a count-only path (bounded by the table's `count_limit`, P40 T40.3); `record_options_for(keys)` as one `whereIn` for option labels and their validation. Demo: the Comments Post filter; the Posts Author and Category filters; the Comments tab badges; Post Tags. | `crates/halogen-macros/src/resource.rs` (`eager`, `index_schema`, the projection), `crates/halogen/src/table/filters/select_filter.rs`, `crates/halogen/src/http/handlers/{filter_options,resources}.rs`, `crates/halogen/src/form/{input,fields/relation}.rs` | blocked: the filter options (read with the schema only, searchable above 50, labels in one `in (..)`), the count-only tab badges and `record_options_for` are done; the select list and the key-and-title eager loads wait for U34 (D38's second case: a model query reads every column), and the badges' bound for `count_limit` (P40 T40.3) |
| T47.3 | **Keyset export and sargable trends (PF-16, PF-20).** The streamed export pages with a keyset on (sort columns, key) that the macro generates, or one server cursor with batched eager loads; trend filters use a half-open timestamp range in the panel's zone, with `date()` only in the GROUP BY (the cross-engine bucketing test stays). Demo: the Posts export; the dashboard's New subscribers. | `crates/halogen-macros/src/resource.rs` (the export stream), `crates/halogen/src/model_column.rs` (`trend`) | done: a keyset with the list's NULL order and collation; a queued export's chunk jobs, which run apart, still page by offset. The range is UTC's, Laravel's only zone (`LR/docs/time.md:49`) |
| T47.4 | **A static icon set (PF-05).** The icons a panel can use are a typed union known at build time, so the shell's own icons go into the shell chunk and schema icons resolve through a generated static map or one sprite served immutable; `DynamicIcon` stays only for names that host modules bring (D13, as revisited on 2026-12-04). D13 is rewritten with the measured numbers. Demo: the sidebar, the table toolbar and the rich editor's toolbar load no per-icon chunk. | `packages/react/src/components/icon.tsx`, `packages/react/vite.config.ts`, `crates/halogen-schema/src/icon.rs`, `docs/roadmap/decisions.md` (D13) | todo |

**Design notes**
- **D33 already says how:** Inertia's lazy, optional and `once` props exist so a partial reload computes one prop. Halogen used them for widgets and managers, but not for the page's own props.
- **Numbers to beat** are in the audit's section 6.1, and P38 T38.2 turns them into a gate: at 1M posts, a bell reload on the list costs 119 ms today and the Comments list's filter preload 239 ms.

**Acceptance**
- A partial reload of `unreadDatabaseNotificationsCount` on the posts list runs only the count query (query listener).
- No list query selects `users.password` or `posts.content` unless a shown column needs it (query listener).
- A 1M-row streamed export runs in time linear in its rows in the bench.
- A cold load of the posts list fetches no per-icon chunk (E2E network log).
