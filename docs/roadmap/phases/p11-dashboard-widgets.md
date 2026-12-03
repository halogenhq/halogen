# P11: Dashboard widgets

- **Status:** todo
- **Effort:** about 7 d (estimate)
- **Source:** `docs/research/filament-parity-2026-12-02.md` (section 5, P11); `docs/research/rust-first-differentiators-2026-12-02.md` (typed aggregates, cache)

- **Milestone:** M4
- **Depends on:** P34 (schema pages and the host registry), P9 (namespaced `TableQuery::parse`), P8 (`halogen::Input`), P22 (query scope)
- **Priority:** must-v1
- **Goal:** stat, chart and table widgets on the dashboard and on resource pages, authorized before any query runs, with aggregates typed by column so a wrong aggregate fails `cargo check`. Charts use shadcn `chart.tsx` on Recharts (D18), not Chart.js.

| Task | Scope | Owns | Status |
|---|---|---|---|
| T11.1 | **Widget core.**<br>- `.can_view(ability)` is checked before any prop is computed and again on every partial reload;<br>- each widget prop is `inertia::defer(..).group(name).rescue()` (`REG/inertia-laravel-rust-0.1.1/src/props/prop.rs:152-167`), so widgets load in parallel and one failure doesn't break the page; Skeleton placeholders, with an `.eager()` opt-out;<br>- opt-in `.poll(..)`, off by default;<br>- opt-in `.cache(fresh, stale)` through `cache::flexible` (`REG/laravel-rust-cache-0.1.4/src/cache.rs:528`); the cache key includes the widget, the validated filters and the user's scope;<br>- the dashboard is built on the P34 schema-page mechanism, and resources get `header_widgets()` and `footer_widgets()`, aware of the record or the `TableQuery`;<br>- `CustomWidget` through the P34 host registry. | `crates/halogen/src/widgets/{mod,widget}.rs` (new), `crates/halogen/src/dashboard.rs` (new), `crates/halogen-schema/src/components/widget.rs` (new), `crates/halogen-macros/src/resource.rs` (header and footer widgets), `packages/react/src/pages/Dashboard.tsx`, `packages/react/src/components/widgets/widget.tsx` (new) | todo |
| T11.2 | **Typed stats and charts.**<br>- Typed aggregates: `Trend::count(Post::query(), Post::created_at).per(Interval::Day).last(30)` and `Stat::sum(Order::total)`, bounded on the column's value type, so a `sum` of a `String` column fails to compile;<br>- date bucketing is checked on Postgres, MySQL and SQLite in CI;<br>- `StatsOverviewWidget` with labelled stats and descriptions;<br>- `ChartWidget` with the must-v1 types line, bar, area, pie and doughnut, on vendored shadcn `chart.tsx`;<br>- every chart has an accessible data-table alternative and an empty state. | `crates/halogen/src/widgets/{stats,chart,aggregate}.rs` (new), `packages/react/src/components/ui/chart.tsx` (vendored), `packages/react/src/components/widgets/{stats-overview,chart}.tsx` (new), `packages/react/package.json` (Recharts) | todo |
| T11.3 | **Table widgets and dashboard filters.**<br>- `TableWidget` reuses the resource table with a namespaced query (`orders[page]`) through P9's namespaced `TableQuery::parse`;<br>- dashboard filters are a typed `halogen::Input` struct carried in the query string and always validated (D12). | `crates/halogen/src/widgets/table.rs` (new), `crates/halogen/src/widgets/filters.rs` (new), `packages/react/src/components/widgets/{table,dashboard-filters}.tsx` (new) | todo |
| T11.4 | **Generator.** `make:halogen-widget --stats\|--chart\|--table`. | `crates/halogen/src/console/make_widget.rs` (new), `crates/halogen/src/console/stub.rs` | todo |

**Acceptance**
- A widget the user can't view is not computed: its prop is absent and its query never runs, including on a forced partial reload (feature test).
- A widget whose query fails is rescued, and the rest of the dashboard renders.
- `Stat::sum(Post::title)` fails to compile (trybuild).
- A daily `Trend` returns the same buckets on Postgres, MySQL and SQLite.
- A cached stat gives two users with different `query` scopes different values.
- An invalid dashboard filter value is rejected, not passed to the query (feature test).
- The demo dashboard shows a stats overview, a line chart and a table widget over the demo's posts and comments, and axe reports no violations on it. P43 then moves the demo's widgets to the places its coverage map names.
- Each `make:halogen-widget` variant generates code that compiles.
