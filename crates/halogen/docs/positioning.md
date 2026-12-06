# Halogen and its alternatives

- [Introduction](#introduction)
- [laravel-rust-admin](#laravel-rust-admin)
- [Filament 6](#filament-6)
- [Filament's Inertia pages](#filaments-inertia-pages)
- [Benchmark](#benchmark)
- [What Halogen doesn't have yet](#what-halogen-doesnt-have-yet)
- [Sources](#sources)

## Introduction

Halogen is "Filament, but type-safe and a real SPA", for applications written in Laravel for Rust. This page compares it with the other admin panel crate for Laravel for Rust and with Filament, whose vocabulary Halogen takes, and measures how Halogen's panel holds up at a million rows. Every claim about another project cites its source, pinned to the version read on 2026-12-04: `laravel-rust-admin` 0.1.1, the latest release on crates.io; Filament's `6.x` branch at commit `b49192b`, which has no release yet; and Filament's `feat/inertia-pages` branch at commit `1efcefc`, the last commit of its pull request.

## laravel-rust-admin

[`laravel-rust-admin`](https://github.com/n7olkachev/laravel-rust-admin) 0.1.1 is an admin panel for Laravel for Rust, published on crates.io on 2026-12-02. The comparison rests on its README and source as published, which call it "early work, and the API will change" ([README:56][lra-readme]).

| | laravel-rust-admin 0.1.1 | Halogen |
|---|---|---|
| Laravel for Rust | `laravel-rust` 0.1 ([Cargo.toml:63-66][lra-cargo]), "only run on SQLite so far" ([README:56][lra-readme]) | 0.2.0 or later, below 0.3, tested on PostgreSQL, MySQL, MariaDB and SQLite ([Installation](installation.md#requirements)) |
| Framework API | Calls `laravel::model::__query` and `__delete`, which Laravel for Rust exports but doesn't document ([src/model.rs][lra-model], [README:290][lra-readme]) | Documented API only; the macros generate typed code in your crate ([Resources](resources.md)) |
| Columns and fields | Named by strings, as `Column::text("number")` and `Field::select("status")` ([README:187, 213][lra-readme]) | Typed columns, as `TextColumn::new(Post::title)`: a wrong column or type fails to compile ([Fields](fields.md)) |
| What a save may write | The `#[laravel::input]` structs that a resource names ([README:117][lra-readme]) | The form's fields, validated and written through the model's setters ([Fields](fields.md#validation)) |
| Authorization | Every `authorize_*` method allows everything until you override it ([README:250][lra-readme], [src/resource.rs:268-310][lra-resource]) | The policy's `view_any`, `create`, `update` and `delete` are required: a missing one is a compile error ([Resources](resources.md#authorization)) |
| Panel access | A panel without middleware or an `authorize` gate answers in `local` and `testing` only ([README:152][lra-readme]) | A policy method that `Panel::new` requires, and a login page of its own ([Installation](installation.md#who-may-enter-the-panel)) |
| Frontend types | The app's types "mirror the Rust types in `src/protocol.rs` by hand" ([README:286][lra-readme]) | Generated from the Rust types of the schema and of each page's props into `@halogenhq/core`, and from ts-rs for your components ([Renderers](renderers.md), [Plugins](plugins.md)) |
| Relationships | "A form can't choose a related record" ([README:319][lra-readme]) | Relationship selects, relationship columns, filters and entries, and relation managers |
| Files | "No file uploads" ([README:320][lra-readme]) | `FileUpload` and the rich editor's images, with signed private files ([Fields](fields.md#files-and-rich-content)) |
| Languages | "English only" ([README:324][lra-readme]) | English built in; your application adds any locale's messages, chosen per request ([Panel configuration](panel.md#languages)) |
| Selection | "the rows on the current page, not every row that matches" ([README:322][lra-readme]) | The page, or every record the list matches, capped ([Columns](columns.md#rows-and-selection)) |

Both embed a prebuilt frontend in a crate, so neither needs Node in the host ([README:12][lra-readme]); Halogen's is the bundle of its React renderer, which the `halogen-react` crate embeds. laravel-rust-admin derives a resource from a model's fields with `#[derive(AdminResource)]`, while Halogen generates a starting resource with `make:halogen-resource --generate`, which you then edit as code.

## Filament 6

Filament 6 is an unreleased hardening release of Filament on Livewire 4: its `6.x` branch requires PHP 8.3 and Livewire 4.4.9 or later ([composer.json:6, 20][f6-composer]) and Laravel 12 or later ([upgrade guide:11][f6-upgrade]). Halogen reuses its names for the concepts the two share, written in Rust's form.

| | Filament 6 | Halogen |
|---|---|---|
| Rendering | "Built on Livewire, Alpine.js, and Tailwind CSS", as a server-driven UI ([introduction:14][f6-intro]). `spa()` makes the server-rendered panel feel like a single-page application through Livewire's `wire:navigate` ([panel configuration:181][f6-panel]) | One Inertia app: every page, resource CRUD included, is a page of the renderer's bundle, which the schema in its props drives. The panel chooses its renderer by type, React through `halogen-react`, and the schema names no frontend framework ([Renderers](renderers.md)) |
| Columns and fields | Named by strings, as `TextInput::make('name')` ([resources:147][f6-resources]) | Typed columns, so a field on a column that doesn't exist, or of a type it can't edit, fails to compile ([Fields](fields.md)) |
| Client-side conditions | `visibleJs` and `hiddenJs` take JavaScript that the browser evaluates with `eval()` ([CanBeHidden.php:209-223][f6-hidden]) | Typed conditions, as `field(Post::published).is_true()`, which the browser interprets and the server evaluates again ([Fields](fields.md#conditions)) |
| Content Security Policy | `script-src` still needs `'unsafe-eval'` for Alpine.js and Livewire, and Filament has no strict `style-src` ([security:516][f6-security]) | A nonce-based `script-src` without `'unsafe-eval'` or `'unsafe-inline'`, on every response, a nonce-based `style-src-elem`, with `'unsafe-inline'` on `style` attributes alone, and violation reports to the panel ([Security](security.md#content-security-policy)) |
| A missing policy method | Allows the operation, unless strict authorization mode is on ([resources:666][f6-resources]) | A compile error that names it ([Resources](resources.md#authorization)) |
| Bulk delete | Checks `deleteAny()` once, unless `authorizeIndividualRecords()` ([resources:660][f6-resources]) | Checks `delete` on each selected record, and skips those it denies ([Actions](actions.md#bulk-actions)) |
| Safe defaults | Filament 6 adds file-path tamper protection, spreadsheet formula protection and processing caps ([upgrade guide:112-160][f6-upgrade]) | The same protections, with no opt-out for file paths, and a selection cap of 1,000 rather than 10,000 ([Security](security.md)) |
| Custom components | Custom fields in JavaScript, React, Vue or Svelte, whose "PHP signatures are not automatically translated into TypeScript" ([custom fields:702][f6-custom]) | Components of the panel's renderer, React with `halogen-react`, or the platform's custom elements, which every renderer hosts; either way the props are a Rust struct that ts-rs exports, so the server and the component share one type ([Plugins](plugins.md#custom-fields-columns-and-entries)) |
| Deployment | `filament:optimize` caches the components and Blade icons, and `filament:upgrade` in `post-autoload-dump` keeps the assets current ([deployment:27-30, 77][f6-deploy]) | One binary: no asset step and nothing to cache ([Deployment](deployment.md)) |
| Tests | Livewire component tests, as `livewire(ListUsers::class)` ([testing:9][f6-testing]) | HTTP feature tests through the panel's routes, with typed requests and input ([Testing](testing.md)) |
| Coding agents | An Agent Skill for Laravel Boost ([AI-assisted development:9][f6-ai]) | An agent skill that `halogen:install --agents` writes, which reads these pages as they ship with your version ([Installation](installation.md#coding-agents)) |

## Filament's Inertia pages

Filament's Inertia work is the closest it has come to a single-page panel. The `feat/inertia-pages` branch added an optional `InertiaPlugin` that renders React, Vue or Svelte pages inside the content area of Filament's custom pages, while Livewire keeps the panel's shell and navigation ([custom pages:23-25][fip-pages]):

- It rejects resource pages, which "depend on the Livewire record lifecycle" ([InteractsWithInertia.php:45][fip-interacts], [custom pages:63][fip-pages]).
- It needs the host's own Inertia, adapter, Vite plugin and Node packages ([custom pages:29-43][fip-pages]), and "the unreleased Inertia `externalNavigation` APIs" ([custom pages:45-47][fip-pages]).
- A partial reload updates the page's props but not the address bar or the history ([custom pages:329][fip-pages]).

Its pull request, [filamentphp/filament#20504][fip-pr], was closed without being merged on 2026-12-02, as was the Inertia change it waited on, [inertiajs/inertia#3259][inertia-pr]. The discussion that the pull request links says that custom fields, schema components and widgets in JavaScript ship in Filament's next minor release, independently of Inertia, and that whether JavaScript pages ship "or what shape the integration will take" isn't decided ([discussion #20644][fip-discussion]).

Halogen's whole panel is one Inertia app, drawn by its renderer: the resources' list, create, edit and View pages, the auth pages and your [custom pages](plugins.md#custom-pages), whose header holds the same typed actions as a schema page's. The renderer brings its own Inertia adapter in its bundle, so a panel without custom components needs no Node in the host.

## Benchmark

Halogen's benchmark ([`examples/demo/benches/panel`][bench]) runs The Forge, its reference app, with the subscribers, the posts and the comments grown to 10,000 rows each, then to 1,000,000. Each case sends the request that the panel's page sends: an Inertia visit of a list, searched, sorted or filtered; a save; a bulk delete of a page of 50 subscribers; the bell's partial reload; a CSV export. The community team's moderator visits the subscribers and the comments, and an admin the posts and the dashboard. A request goes through the application's routing, middleware, policies, Halogen and the database, in the release profile and in the same process, without a socket: the times leave out the network and the browser. Once the tables have grown, the bench updates the engine's planner statistics, as a database that grew over time has them. Each case runs once to warm up, then 5 to 30 times.

The [`bench` workflow][bench-workflow] runs the same cases on GitHub's runners for every change to the code, on each engine, and keeps each run's report. A pull request fails where it regresses on main's latest report: a query more, a payload or a bundle more than 5% larger, a heap more than 25% larger, or a median more than 30% slower. The `accept-bench-regression` label lets a change that means to cost more pass.

The numbers below measure Halogen at commit `a6ce806`, on 2026-12-04, on an Apple M4 with 16 GB of memory, macOS 27, Rust 1.100.1 and laravel-rust 0.2.0, against PostgreSQL 18.7 on the same machine, MySQL 8.4.13 and MariaDB 11.8.10 in local containers, and SQLite in a file. Halogen's code differs from that commit in four of the costs that the numbers show, which [the list below](#where-this-version-differs-from-the-measured-commit) names and the roadmap's [T38.5][bench-task] measures again.

**Latency at 1,000,000 rows,** p50 and p99 in milliseconds:

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 0.7 / 0.9 | 1.2 / 1.5 | 1.2 / 1.5 | 0.5 / 0.6 |
| Subscribers: search | 1.8 / 1.9 | 1.7 / 1.8 | 1.8 / 1.8 | 0.7 / 0.7 |
| Subscribers: sort by name | 16.6 / 38.2 | fails | fails | fails |
| Subscribers: filter | 0.7 / 0.8 | 1.2 / 1.5 | 1.2 / 1.5 | 0.5 / 0.6 |
| Subscribers: store | 0.5 / 8.2 | 2.7 / 3.3 | 1.0 / 1.2 | 0.2 / 0.4 |
| Subscribers: bulk delete of 50 | 18.5 / 19.0 | 159.5 / 175.4 | 40.5 / 41.9 | 8.3 / 12.8 |
| Posts: list | 64.8 / 67.0 | 38.6 / 39.1 | 653.8 / 669.0 | 8.2 / 8.6 |
| Posts: search | 754.7 / 763.9 | 762.4 / 775.5 | 935.4 / 940.6 | 243.1 / 246.9 |
| Posts: sort by title | 60.2 / 62.9 | 37.2 / 37.7 | 657.1 / 670.1 | 148.1 / 150.2 |
| Posts: filter | 54.8 / 74.0 | 27.8 / 28.1 | 27.3 / 28.2 | 25.6 / 26.3 |
| Posts: bell reload | 85.2 / 105.1 | 36.9 / 37.2 | 659.1 / 668.9 | 7.7 / 8.0 |
| Posts: edit page | 0.6 / 0.7 | 1.6 / 2.0 | 1.5 / 1.9 | 0.4 / 0.4 |
| Comments: list | 33.6 / 46.2 | 30.6 / 31.2 | 316.9 / 324.3 | 11.4 / 12.0 |
| Dashboard | 103.3 / 120.5 | 165.5 / 169.0 | 933.7 / 947.6 | 146.1 / 148.4 |

**Latency at 10,000 rows,** p50 and p99 in milliseconds:

| Case | PostgreSQL | MySQL | MariaDB | SQLite |
|---|--:|--:|--:|--:|
| Subscribers: list | 0.6 / 0.8 | 1.3 / 1.4 | 1.2 / 1.8 | 0.5 / 0.6 |
| Subscribers: search | 1.7 / 1.9 | 1.7 / 1.9 | 1.8 / 2.0 | 0.7 / 0.8 |
| Subscribers: sort by name | 0.8 / 0.8 | fails | fails | fails |
| Subscribers: filter | 0.6 / 0.7 | 2.1 / 2.2 | 1.3 / 1.5 | 0.5 / 0.6 |
| Subscribers: store | 0.4 / 0.7 | 2.3 / 3.1 | 1.0 / 1.3 | 0.2 / 0.3 |
| Subscribers: bulk delete of 50 | 18.3 / 21.1 | 145.1 / 162.7 | 47.7 / 66.5 | 8.7 / 9.1 |
| Posts: list | 1.1 / 1.5 | 3.5 / 3.8 | 3.8 / 4.3 | 0.6 / 0.7 |
| Posts: search | 8.4 / 9.0 | 10.2 / 10.6 | 7.1 / 7.4 | 2.9 / 3.0 |
| Posts: sort by title | 1.4 / 1.5 | 3.6 / 3.8 | 4.2 / 4.9 | 1.9 / 2.1 |
| Posts: filter | 1.9 / 2.2 | 3.5 / 3.6 | 4.2 / 4.5 | 0.9 / 1.1 |
| Posts: bell reload | 1.3 / 1.6 | 3.4 / 3.6 | 4.0 / 4.6 | 0.5 / 0.5 |
| Posts: edit page | 0.6 / 0.8 | 1.5 / 1.8 | 1.6 / 1.7 | 0.4 / 0.4 |
| Posts: export of 10,000 rows | 189.5 / 196.5 | 162.7 / 169.4 | 162.2 / 1,107.3 | 92.4 / 92.7 |
| Comments: list | 9.7 / 10.1 | 10.9 / 12.6 | 32.4 / 243.0 | 4.6 / 4.8 |
| Dashboard | 4.2 / 6.7 | 3.2 / 3.4 | 13.0 / 50.5 | 1.6 / 1.6 |

**Work per request** on PostgreSQL, the same at both scales: the queries a request runs, the gzipped payload of the visit, and the most heap the request allocates above what was live before it. The other engines run the same queries, except where noted, and their heap differs by a few kilobytes.

| Case | Queries | Payload, gzip | Peak heap |
|---|--:|--:|--:|
| Subscribers: list, search, sort or filter | 2 | 8.8–9.4 KB | 362–369 KB |
| Subscribers: store | 3, 5 on MySQL | redirect | 181 KB |
| Subscribers: bulk delete of 50 | 201, 301 on MySQL | redirect | 214 KB |
| Posts: list, search, sort or filter | 8 | 9.4–9.8 KB | 416–422 KB |
| Posts: bell reload | 8 | 0.2 KB | 420 KB |
| Posts: edit page | 4 | 8.6 KB | 348 KB |
| Posts: export of 10,000 rows | 83 | 231 KB | 3.4 MB |
| Comments: list | 4 | 8.0 KB | 2.9 MB |
| Dashboard | 5 | 5.9 KB | 214 KB |

**Initial JavaScript per page** of the React renderer's bundle: the bundle's entry, the page's chunk and every module they import statically, which a first visit loads before it renders. The modules a page loads on demand, such as a modal, a chart or an icon that the schema names, come after.

| Page | Files | Size | gzip |
|---|--:|--:|--:|
| Resources/Index | 56 | 801.4 KB | 269.5 KB |
| Resources/Create | 49 | 796.8 KB | 265.3 KB |
| Resources/Edit | 68 | 903.6 KB | 302.5 KB |
| Resources/View | 67 | 904.5 KB | 302.5 KB |
| Dashboard | 63 | 891.5 KB | 297.2 KB |
| Pages/Show | 50 | 802.9 KB | 267.9 KB |
| Auth/Login | 15 | 440.7 KB | 146.6 KB |

What the numbers show:

- **Cursor pages stay flat.** The subscribers list pages by cursor and never counts, so its first page costs about a millisecond at a million rows on every engine, as it does at ten thousand.
- **Counting and searching grow with the table.** The posts list counts its rows for its numbered pages: 8 ms at a million rows on SQLite, 39–65 ms on MySQL and PostgreSQL, and 654 ms on MariaDB. Its search matches `%kubernetes%` in each post's title, slug, key and author, which no index serves: 0.24–0.94 s at a million rows.
- **The bell's reload cost what the list cost.** It asked for the unread count alone, a fifth of a kilobyte, but ran the list's 8 queries.
- **The relationship filter read every option.** The Comments list's Post filter read its options with every visit: 2.4–2.9 MB of heap per request, and up to 317 ms at a million rows.
- **Bulk actions run record by record.** Deleting 50 subscribers runs 201 queries, 301 on MySQL: each record is loaded, authorized and deleted on its own, as its policy and events need.
- **Exports stream up to their cap.** The posts export streamed its 10,000 rows in 92–190 ms. At a million posts it is above the 50,000 rows that an export streams, so it queues instead, which the bench doesn't measure.
- **Sorting the subscribers by name failed on MySQL, MariaDB and SQLite.** The Name column sorted by the last name, which some readers lack, and those engines sort a missing value first, where the cursor can't page from it.
- **The initial JavaScript is large.** A resource page loads 265–303 KB of gzipped JavaScript before it renders, and the login page 147 KB.

### Where this version differs from the measured commit

- **A partial reload computes only the props it asks for.** Each prop of the list and record pages is computed only when a visit asks for it, so the bell's reload runs the notifications' count alone. The sidebar and a resource's schema are sent once and kept by the browser.
- **A relationship filter's options are a prop of their own.** A full visit of the list reads them and a partial reload leaves them out, and a filter of more than 50 related records searches them rather than listing them all.
- **A streamed export pages by keyset**, on the list's sort and the record's key, rather than by offset.
- **The subscribers' Name sorts by the first name and the address**, which every reader has, and the boot refuses a cursor-paginated table that sorts by a column that can be `NULL`.

### Running the benchmark

To run the benchmark, point `DATABASE_URL` at a database created for it, whose name contains `bench`, because the bench empties it:

```shell
DATABASE_URL=postgres://127.0.0.1/halogen_bench BENCH_ROWS=10000,1000000 \
    cargo bench -p halogen-demo --bench panel
```

Build it with `--no-default-features --features mysql` for MySQL and MariaDB, or with `--no-default-features --features sqlite` for SQLite. The bench writes its report to `target/bench/<engine>.json`, and `BENCH_BASELINE` compares a run with an earlier report on the same engine and fails where it regressed; the [bench's source][bench] lists the other settings.

## What Halogen doesn't have yet

Filament has years of features, plugins and users behind it. Halogen has no release yet, and until its first one any change may break your code. That release waits for the whole [roadmap](https://github.com/halogenhq/halogen/blob/main/docs/roadmap/README.md), which still has to build, among others:

- global search, multi-factor authentication, several panels and tenancy;
- inline editing in tables, reorderable records, soft deletes and undo;
- realtime updates, saved table views and an activity log of every write;
- lists that count and search fast at a million rows on every engine, and a list's first load under 150 KB of JavaScript, as the [benchmark](#benchmark) measures;
- Halogen's own design system, in the Precision direction.

React is Halogen's only renderer. The renderer contract and its conformance suite let another frontend stack join as a crate and an npm package, without a change to `halogen`, and renderers for Vue and Svelte are on the roadmap's backlog for after the first release. Until then, a component that must run under any renderer is written as a custom element.

## Sources

Read on 2026-12-04.

- laravel-rust-admin 0.1.1, as published on crates.io: [README.md][lra-readme], [Cargo.toml][lra-cargo], [src/model.rs][lra-model], [src/resource.rs][lra-resource].
- Filament `6.x` at `b49192be4df782a596381f4437e0b711f5efc7f1`: [composer.json][f6-composer], [docs/01-introduction/01-overview.md][f6-intro], [docs/01-introduction/03-ai.md][f6-ai], [docs/03-resources/01-overview.md][f6-resources], [docs/05-panel-configuration.md][f6-panel], [docs/09-advanced/06-security.md][f6-security], [docs/10-testing/01-overview.md][f6-testing], [docs/13-deployment.md][f6-deploy], [docs/14-upgrade-guide.md][f6-upgrade], [packages/forms/docs/22-custom-fields.md][f6-custom], [packages/schemas/src/Components/Concerns/CanBeHidden.php][f6-hidden].
- Filament `feat/inertia-pages` at `1efcefcb1c7506f42b09d37d3aae7df3e0f7b977`: [docs/06-navigation/02-custom-pages.md][fip-pages], [packages/panels/src/Pages/Concerns/InteractsWithInertia.php][fip-interacts]; [pull request #20504][fip-pr] and [discussion #20644][fip-discussion].
- Inertia: [pull request #3259][inertia-pr].
- Halogen's benchmark: [examples/demo/benches/panel][bench], [.github/workflows/bench.yml][bench-workflow] and [T38.5][bench-task].

[lra-readme]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/README.md
[lra-cargo]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/Cargo.toml
[lra-model]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/model.rs
[lra-resource]: https://docs.rs/crate/laravel-rust-admin/0.1.1/source/src/resource.rs
[f6-composer]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/composer.json
[f6-intro]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/01-introduction/01-overview.md
[f6-ai]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/01-introduction/03-ai.md
[f6-resources]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/03-resources/01-overview.md
[f6-panel]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/05-panel-configuration.md
[f6-security]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/09-advanced/06-security.md
[f6-testing]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/10-testing/01-overview.md
[f6-deploy]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/13-deployment.md
[f6-upgrade]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/docs/14-upgrade-guide.md
[f6-custom]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/packages/forms/docs/22-custom-fields.md
[f6-hidden]: https://github.com/filamentphp/filament/blob/b49192be4df782a596381f4437e0b711f5efc7f1/packages/schemas/src/Components/Concerns/CanBeHidden.php
[fip-pages]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/docs/06-navigation/02-custom-pages.md
[fip-interacts]: https://github.com/filamentphp/filament/blob/1efcefcb1c7506f42b09d37d3aae7df3e0f7b977/packages/panels/src/Pages/Concerns/InteractsWithInertia.php
[fip-pr]: https://github.com/filamentphp/filament/pull/20504
[fip-discussion]: https://github.com/filamentphp/filament/discussions/20644
[inertia-pr]: https://github.com/inertiajs/inertia/pull/3259
[bench]: https://github.com/halogenhq/halogen/blob/main/examples/demo/benches/panel/main.rs
[bench-workflow]: https://github.com/halogenhq/halogen/blob/main/.github/workflows/bench.yml
[bench-task]: https://github.com/halogenhq/halogen/blob/main/docs/roadmap/phases/p38-realtime-and-performance.md
