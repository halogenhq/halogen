# Decisions

This is the register of decisions in force. When a decision changes, its entry is rewritten; git history keeps earlier wording. IDs are stable, so docs and specs can cite them.

## Principles

### D23: Best of each, Rust-first

Filament is the reference for feature coverage and a source of familiar names. It is not a spec to clone. Halogen takes the best idea from each source: Filament, React-Admin, Refine, Inertia 3, TanStack, shadcn, Laravel and laravel-rust.

Wherever Rust, laravel-rust or a real SPA allows a better design, Halogen uses it. That covers compile-time guarantees, generated types, performance, async, queues and durable workflows, realtime, and single-binary deploys. When Halogen's design departs from Filament's, the phase spec says why. Halogen wins by being better, not by being a port.

### D33: Inertia 3 primitives before hand-rolled code

D23 applied to the frontend. Before writing a custom equivalent, use what Inertia 3 already ships and tests: native optimistic visits, cache tags and invalidation, `optional` props with `<WhenVisible>`, instant visits, `rememberKey`/`dontRemember`, live props and Precognition. Specs cite the Inertia source they build on (`IN/packages/core/src/router.ts`, `response.ts:136-141`).

### D10: Vocabulary comes from Filament 6.x

Where Halogen reuses a Filament concept, it uses the Filament 6.x name. It never ships a name that 5.x deprecated, so `BadgeColumn`, `BooleanColumn`, `Placeholder`, `actions`/`bulkActions` and Action `form` are all out. Phase specs are checked against `.claude/references/filament-6.x/docs/14-upgrade-guide.md`. Renaming after v1 would break schema v1.

### D7: Form comes from Rust and Laravel for Rust

Filament supplies what things are called. Rust and laravel-rust decide how they are written:

- **Constructors are `new`:** `TextInput::new(Post::title)`. The Rust API Guidelines and laravel-rust use `new`, and the laravel-rust docs never use `make`.
- **Arguments are typed, not strings:** `hidden_on(Operation::Edit)`, `Model::field` column constants, and typed relationships (D21).
- **No `get_` prefix.**
- **Package commands carry the package name:** `make:halogen-*` generators and `halogen:*` tasks, following the convention of Laravel packages.

### D6: Naming conventions

When conventions disagree, this order wins: the Rust API Guidelines, then laravel-rust's docs and skeleton, then the Laravel React starter kit and shadcn for frontend files, then Filament for concepts (D10).

| Area | Convention | Example |
|---|---|---|
| Crates, packages | kebab-case, `halogen` prefix | `halogen-schema`, `halogen-demo`, `@halogenhq/react` |
| Rust | snake_case modules and functions; UpperCamelCase types; SCREAMING_SNAKE_CASE constants; predicates `is_`, `has_`, `can_`, `should_`; opt-outs `without_` | `can_view_any`, `without_login`, `LOGIN_LIMIT` |
| Handlers and middleware | Laravel resource verbs; framework middleware names | `index` … `destroy`, `show_login`; `HandleInertiaRequests` |
| Views, assets, session | Lowercase namespace | `halogen::app`, `/vendor/halogen/*` |
| URLs | Laravel resource routes, kebab-case segments, plural slugs | `/admin/posts/{key}/edit`, `/admin/posts/bulk-actions/delete` |
| Query string | snake_case | `search`, `sort=-name`, `filter[verified]=1`, `page`, `per_page` |
| Halogen JSON | camelCase, Filament property names | `modelLabel`, `recordTitleAttribute`, `recordRouteKeyName` |
| Record attributes, framework JSON | Left as stored or as the framework emits them | `created_at`; paginator `current_page` |
| Inertia components, React pages | PascalCase under `Halogen/` | `Halogen/Resources/Index` → `pages/Resources/Index.tsx` |
| React components, layouts, hooks, lib | kebab-case files with named exports; pages and layouts default-export | `app-sidebar.tsx` → `AppSidebar` |
| TS types | `types/*.ts`, `types/global.d.ts`, generated `types/schema.gen.ts` | `SharedData`, `LayoutProps` |
| Env vars, databases | `HALOGEN_` prefix; snake_case | `HALOGEN_DATABASE_URL`, `halogen_demo` |
| Markdown files | Lowercase kebab-case, except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` | `phases/p1-schema-builders.md` |
| Roadmap IDs, branches, commits | Uppercase IDs; lowercase branches; imperative commit subjects | `P1`, `T1.2`; `phase/p1-l1`; `Add the Select field` |

The laravel-rust docs write `auth/Login` with a lowercase directory. Halogen keeps PascalCase for every segment, following the skeleton skill's rule.

## Architecture and contract

### D1: TypeScript generation with ts-rs

`halogen-schema` generates TypeScript with `ts-rs` 12, using the `serde-json-impl` feature. Large integers are exported as `number` (`TS_RS_LARGE_INT=number`). The export runs in `cargo test`, so CI fails when the generated types drift from the Rust ones.

Alternatives considered:
- **specta 2:** only release candidates, and `serde_json::Value` can be exported only with a global bigint remap.
- **specta 1:** emits `any` and gets optional fields wrong.

The union of built-in and plugin components is hand-written in `@halogenhq/react`, as `AnyComponent` plus an `isBuiltin` guard. A generated "built-ins plus fallback" union breaks TypeScript narrowing.

Record values are not schema types. On 2026-12-04 the maintainer decided that an unsigned value above 2^53, a key above all, goes over the wire as a string, since a JSON number past JavaScript's `Number.MAX_SAFE_INTEGER` loses digits in the browser (the v1 audit's DX-01, P52 T52.1). Smaller values stay numbers, and Halogen's decoders take both forms.

### D2: Open component model

Components are open `{ component, ...props }` objects, so plugins can add components without forking the schema crate. Built-ins are typed structs with a discriminated TypeScript union.

### D3: Resource user type

`#[halogen::resource(model, policy, user = User)]`. `user` defaults to `crate::models::User`, which matches the skeleton.

### D11: Browser payload projection

Records reach the browser projected to the declared columns and fields, the route key and the title. The projection is a generated row struct per page (index, edit, View), not a runtime map, so an undeclared column can't be serialized. Its `Serialize` impl is generated too rather than derived, because its keys are the model's column and route key names, and a derive would need Halogen to re-export all of `serde`, which degrades the host's compiler errors. Opt out with `without_projection`. The shared user is a typed `PanelUser`.

This is stricter than Filament's whole-model exposure, which matters because an SPA keeps props in page JSON and in history.

### D13: Typed icons

`halogen::Icon` is a typed lucide icon name with one associated const per icon (`Icon::Users`), exported as a TypeScript string-literal union of the 2,169 names that lucide-react's `dynamicIconImports` lists. It isn't an enum: variants such as `Option` and `Box` would be importable items, and rustc would then print `std::option::Option` in every compile error.

Icons load the way lucide-react and the bundler document, with no machinery of Halogen's own (AGENTS.md, standard over custom):
- **An icon that the schema names** renders through lucide-react's `DynamicIcon` (`lucide-react/dynamic`), loaded with `React.lazy` on the first one. Its map imports every icon, so each icon is a chunk of its own.
- **The renderer's own icons** are lucide-react static named imports. The map imports them too, so they are chunks of their own as well, which the page that shows them preloads: the posts list loads 28, 7.2 KB of gzip.
- **Every icon chunk is named by its content hash**, and the panel serves it `immutable` (P41 T41.6), so a browser fetches an icon once per release and never revalidates it. The icon runtime and React are a chunk of their own, so the icons keep their hashes when the panel's code changes. The map is 37 KB of gzip, 18 KB more than with unhashed names, and loads once per release.

The renderer's 72 icons could join the shell chunk: Rolldown's lazy barrel optimization (`experimental.lazyBarrel`) tells the statically imported icons apart, and a `codeSplitting` group moves them. That makes every first load larger, the login page's included, which needs one icon: its JavaScript grows from 148.5 KB to 153.4 KB of gzip, over the 150 KB budget (T4.5), so the icons stay one chunk each until that budget changes. A sprite or a generated map would hold the same icons, but as build machinery that Halogen would own (P47 T47.4). Before this, a page fetched 54–83 unhashed icon chunks with `no-cache` and revalidated each of them on every reload (the v1 audit's PF-05).

### D14: Controlled form state

One Inertia `useForm` store holds JSON values, switching to multipart only while files are pending. Every field takes `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, and this is also the contract for plugin fields.

The previous approach read values back from the DOM, which blocks repeaters, uploads, dirty tracking and plugin fields.

### D15: Extension contract before the schema freeze

P34 ships before P18. It covers custom pages (schema pages that need no Node, and host React pages loaded as a registered ES module) and custom field, column and entry components with ts-rs props. No Node remains the default.

This is the ground Filament's `feat/inertia-pages` contests, and that branch can neither render resource pages nor generate types.

### D21: Relationship form

Reads use the relation-typed form: `TextColumn::count(Post::comments)`, `TextColumn::relationship(Post::user, User::name)`, `RelationManager::new(User::posts)`, `SelectFilter::relationship(Post::user, User::name)` and `Repeater::has_many(Post::comments)`. They are bounded on the public `laravel::model::Relation<M>` and `R::Related` (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), as verified by the S5 spike (`docs/spike/s5-typed-relations.md`).

Written columns keep the foreign-key form `Select::relationship(Post::user_id, User::name)`, because the foreign-key name of a relation is internal (`__relation`). If S5 fails, the foreign-key form applies everywhere.

### D22: Table state

Shareable state lives in the URL: search, sort, filters, page and tab. Per-viewer conveniences live in `localStorage`: the column layout (visibility, order, pinning, sizing and density) and the last list query. Named saved views live on the server (P49 T49.6): a view is a named table state, private to its owner or shared with the team, and applying one writes its query to the URL, so the URL stays the one source of shareable state.

On 2026-12-04 the maintainer put saved views in core, free, both per-user named views and views shared with a team through the server (the v1 audit's TBL-64; React-Admin ships them free, `RA/docs/SavedQueriesList.md`). Until then this entry kept no server-side state in v1 and left named views to a paid plugin (D34).

### D41: One search and sort semantics on every engine

A table searches and sorts the same way on Postgres, MySQL, MariaDB and SQLite (D16):
- **Search is case- and accent-insensitive by default,** so "pho" and "PHỞ" both find "Phở". Each engine gets there with its own tool: `unaccent` on Postgres, an accent- and case-insensitive collation on MySQL and MariaDB, and on SQLite a Unicode folding of case and accents (U23). A column opts out for exact matching with `without_search_folding()`.
- **SQLite's large-table search is FTS5,** with the `unicode61` tokenizer and `remove_diacritics`, so P40's full-text mode works on every engine (U30).
- **NULLs sort last in both directions** on every engine, emulated where an engine has no `NULLS LAST` (U22), and a column overrides it with `sort_nulls(Nulls::First)`.

Users of a production target see one behaviour, and a test on one engine means the same on the others (P45). What laravel-rust's public builder lacks for this is asked upstream first (D38).

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 8 and 9, the NULL order delegated to Halogen).

### D42: Exact counts by default

A paginated table counts its records exactly, as Filament and Laravel do: the count is correct, and on most tables it is cheap. A large table opts in explicitly, per table, to one of three modes (P40 T40.3):
- `simple_paginate()`: previous and next, with no count;
- `cursor_paginate()`: previous and next after a cursor, with no count and no offset;
- `count_limit(n)`: a bounded `SELECT count(*) FROM (SELECT 1 … LIMIT n+1)` subquery, which shows "n+" past n and works on every engine.

Halogen never shows an estimate from engine statistics: each engine keeps them its own way, and they are inexact. The docs say when to choose each mode.

The maintainer decided this on 2026-12-04 (the v1 audit's PF-10 and open decision 10).

### D24: Stale-write protection is on by default

Every edit carries a version token: an integer `version` column, else `updated_at`, else a hash of the projected form columns. `update` re-reads the row with `lock_for_update` inside the P22 transaction. On a mismatch nothing is written, and the response is `Redirect::back()` with a typed `conflict` flash limited to projected, policy-visible fields; React merges per field. Opt out with `without_version_check`.

The response is never 409 or 423: Inertia reserves 409 for version and location conflicts, and any other non-Inertia status opens its error modal. Filament keeps the last write silently.

### D25: Write events are a core contract

`RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` are dispatched inside the P22 transaction, so `#[listener(at_dispatch)]` listeners commit or roll back with the write (`LR/docs/events.md:376-396`). They carry a projected diff, with `PasswordHash` and `Encrypted<T>` values masked by type, and the actor from `context::add_hidden("halogen.actor")`.

Panel writes stay instance writes, because bulk query writes fire no events (`LR/docs/models.md:1638-1642`). The event shape is plugin API and is frozen by P18. On 2026-12-04 the maintainer put the audit trail in core (D34): P53's activity log stores the events, with a timeline and diffs on View pages and a filterable panel page; until then audit storage and the timeline UI were left to a paid plugin.

### D40: Undo through inverse patches

Deletes and action updates, bulk ones included, are undoable as in React-Admin (`RA/docs/Edit.md:391-392`): the change shows at once, and a toast offers Undo. React-Admin's undoable mode holds the request back until the toast closes; Halogen writes at once, so a closed tab loses nothing, and Undo sends an inverse patch that the server issued (P37):
- **A delete is undone by restoring it,** so its undo needs soft deletes. A resource without them keeps its confirmation modal, since re-inserting a row can't bring back what was deleted with it.
- **An update is undone by an inverse patch:** per record, the previous values of the columns that changed, taken from the write events' diff (D25) and kept on the server under an ID that the toast carries. The client never sends the values.
- **Stale-write protection guards the undo (D24).** Each record's patch carries its version after the write; a record changed since is kept as it is and reported as a conflict, so an undo never overwrites a later save. Each record is authorized again.

The maintainer decided this on 2026-12-04 (the v1 audit's NTF-03 and open decision 13).

### D26: Actions are typed items

An action is a type implementing `halogen::Action<R>`, with `type Input: Serialize + DeserializeOwned`, `authorize` and `handle`. Its wire ID is derived from the type. URL-only actions use `UrlAction`, so nothing that reaches the server is identified by a string. Tests call `call_action::<Publish>()`.

Action IDs become wire contract at P18, and a renamed action or a mistyped input then fails `cargo check`; Filament uses strings (`F5/packages/actions/src/Testing/TestsActions.php:84`). A serializable `Input` keeps queued actions (P39) and later approval flows possible.

### D27: Export streams by default

CSV export is a `Download::try_stream` over the policy-scoped cursor, with a row cap and a timeout, so it works on a fresh install with no worker, batch table or notification. `.queued()` exports (XLSX through rust_xlsxwriter, or very large exports) and imports use queue batches. Durable workflow imports come in 1.x (P39). Filament needs batches, notifications and its own tables before export works (`F6/packages/actions/docs/12-export.md:7-10`).

### D28: Realtime transport

Panel writes broadcast a Halogen-owned, IDs-only `RecordsChanged` after commit, with `to_others()`. The `records` prop is a throttled live prop on that channel, so every user's data is re-queried under their own policy scope and projection (D11). The transport is Inertia's `pusher.ts` with lazily loaded `pusher-js`, with no Echo. Channel auth is a Halogen-owned `Channels` POST route under the panel middleware, because `Routing::channels` mounts in `web` (`REG/laravel-rust-http-0.1.4/src/broadcast/channels.rs:463-477`). The default UI is a manual "N updated · Refresh" pill, because rows moving under the cursor hurt usability.

### D29: Halogen speaks the Precognition protocol

The `store` and `update` routes answer Precognition requests: authorize, validate, then stop before writing. Wizard steps use it in v1, and per-field live validation later. Halogen owns its validation pipeline and the client already ships with Inertia (`IN/packages/react/package.json:94`), so upstream ask U8 is optional.

### D31: Schema compatibility is a CI fact

A fixture corpus per schema version is generated from the real builders, frozen at release, and rendered by Vitest with axe on every change. The renderer accepts schema N-1. It keeps D2's open component model compatible across versions, and it extends the `crates/halogen-schema/fixtures/expr-cases.json` pattern.

### D32: Plugins are typed and checked at boot

`halogen::Plugin<U>` has `const ID`, `type Config`, `const SCHEMA` and `register(&self, panel, &config)`. `Config` is a struct that derives `laravel::config::Section`; laravel-rust 0.1.x has no `Section` trait to bound it by (U21), so the bound is `Default + Send + Sync + 'static`. A panel adds a plugin as it adds its resources, pages and dashboard, by type: `.plugin::<Redirects>()` builds it with `Default`, and the deployment configures it through its section rather than through fields set in code (P52 T52.4, the v1 audit's DX-25). Boot fails, naming the plugin, on a schema version mismatch, a duplicate ID, a slug collision, an unset config section or a component with no renderer. `halogen::testing::assert_plugin_conforms::<User, Redirects>()` checks a plugin in CI. A plugin that fails fast at boot, with a named error, makes D2's open component model safe to depend on across versions.

### D44: Tenant billing is hooks only

Halogen ships the billing hooks of a tenant panel, as Filament does, and no billing integration of its own: a `BillingProvider` trait, a billing route in the tenant menu, and a middleware that requires the current tenant's subscription, for the whole panel or per resource and page (P16 T16.8). The provider decides what billing means; Halogen bundles no Stripe or other payment client. Filament's own integration is a separate Spark package (`F6/docs/07-users/03-tenancy.md:244-350`).

The maintainer decided this on 2026-12-04 (the v1 audit's AUTH-20 and open decision 4).

## Security

### D12: Secure defaults, stricter than Filament

These defaults are on in v1, with no opt-out:
- authorization per record for bulk actions;
- inline edits check `update`;
- encrypted history;
- an install policy that fails closed outside `local`;
- file-path and attachment tamper protection;
- formula-injection protection on exports;
- processing caps (500/500/1,000);
- pagination enforcement;
- a TOTP window of ±1 period;
- validated dashboard filters;
- a strict script CSP: a per-request nonce, `'strict-dynamic'` and no `'unsafe-eval'` (D30).

They match or exceed Filament 6.x, and typed builders let Halogen enforce them at compile time or at boot.

### D30: Strict script CSP and a theme set on the server

The default policy is `script-src 'nonce-…' 'strict-dynamic'` with no `'unsafe-eval'`, and a Playwright test fails on any violation. A strict `style-src` is claimed only after it is measured. The theme comes from an `appearance` cookie that Halogen middleware renders into `<html>`. That replaces next-themes and its inline script, which would otherwise need a nonce. With no SSR, the server is the only place to set the theme before first paint. Filament can't drop `'unsafe-eval'` (`F6/docs/09-advanced/06-security.md:516`).

## Release

### D8: Release gate

Nothing is published to crates.io or npm until the must-v1 set (D16) is complete and verified.

The repository `halogenhq/halogen` is private until the launch, and all work lands through pull requests. Each phase branch passes the full checks locally, then is pushed and opened as a PR, which is merged into `main` straight away. For now, CI runs alongside the merge rather than gating it.

The local `v0.1.0` tag marks milestone M1. It is not a release, it is not pushed, and versions are set at release time.

A first public impression is set by completeness.

### D16: Must-v1 set

Every phase listed in `docs/roadmap/README.md` gates publishing. On 2026-12-04 the maintainer decided that v1 ships complete and production ready rather than as a minimum: the former should-v1 phases (P12, P15, P16, P20, P26, P37–P42) moved into v1 (P20 was dropped the same day, D43), and the set covers full Filament 6.x parity (5.x where 6.x changed), what Nova, React-Admin and Refine do better, a design system of Halogen's own whose direction the maintainer picks from three (P44 T44.1–T44.2), Postgres, MySQL, MariaDB and SQLite as production targets, and English only (D17). No hacks, workarounds or quick wins, and nothing slips to a later release. The Backlog holds only gaps that no phase owns. The parity research (`docs/research/filament-parity-2026-12-02.md`) defined the first set, the Rust-first research (`docs/research/rust-first-differentiators-2026-12-02.md`) amended it, and the v1 audit (`docs/research/v1-audit-2026-12-04.md`) completes it.

MariaDB joined the production targets later on 2026-12-04 (the v1 audit's open decision 11): it is officially supported and in the CI matrix beside Postgres, MySQL 8 and SQLite (P45). laravel-rust supports it as a driver of its own (`LR/docs/queries.md:36`).

The maintainer also accepted the scope as the gate the same day: about 380 lane-days by the v1 audit's estimate (section 8, decision 16), with the answers to its open decisions.

### D34: Open-core boundary

Core ships complete contracts and the features users reach for daily, free: write events (D25) and the activity log built on them (P53), `Resource<U>`, per-viewer table layout and saved views, private or shared through the server (D22). The paid plugins planned in `commercial.md` build on core's contracts: the AI assistant. An MCP gateway is not in v1, because it exposes real permissions to prompt-injected agents and needs its own token and scope design. Whether it ships in core or in the paid AI plugin is still open; the research recommends the plugin.

On 2026-12-04 the maintainer moved two planned paid plugins into core: named saved views and per-user layouts (D22, P49 T49.6), and the audit trail: recording who did what to which record, its timeline and diff UI, and its filters (D25, P53).

### D5: v0.1.0 date

Withdrawn: D8 and D16 replace a date-driven release.

## Process

### D9: Redo before features

R1–R4 run before new feature phases, because shipped code had security and contract defects that every later phase builds on.

R4 supersedes the planned `NumberInput`, `Password` and `Placeholder`:
- `NumberInput` becomes `TextInput` on numeric columns;
- `Password` becomes `TextInput::password().revealable()`;
- `Placeholder` becomes `TextEntry`.

P7 T7.3 waits for R4's form store.

### D35: Every async feature ships its test assertion

Each async feature (write events, broadcasts, queued actions, workflows) adds an assertion to `halogen::testing`, built on the framework's fakes, in the same change. Hosts then test async behaviour deterministically in CI, without Reverb, workers or sleeps.

### D36: No legacy before launch

The tree only holds code that is correct and in use. Nothing is published before launch (D8), so:
- a change deletes whatever it supersedes;
- there are no compatibility aliases, shims or deprecated paths;
- dead, unused, redundant or incorrect code, tests, docs and dependencies are removed as soon as they are found.

Each phase's review checks for leftovers, and R5 sweeps the whole repository once.

## Frontend and tooling

### D4: Lint and format with Oxc

`packages/react` uses `oxlint` and `oxfmt` through the npm scripts `lint`, `format` and `check`. This matches the framework's own tooling.

### D18: Charts

Charts use shadcn `chart.tsx` vendored on top of Recharts.

### D20: Version floors

- `laravel-rust = "0.1.2"` (caret). Nothing Halogen uses changed through 0.1.4; revisit at publish.
- `@inertiajs/react ^3.11.0`, because 3.9.1 fixed same-origin XSRF and the history-encryption IV.

### D37: WCAG 2.2 AA, enforced by the builders

The panel targets WCAG 2.2 level AA in light and dark mode. axe-core gates it in E2E: no serious or critical violation on the login, list, create, edit and View pages.

Accessible names and alternatives are required where they are declared, not left to audits:
- **Empty labels fail at boot.** `Panel::resource` rejects an empty navigation, field, entry, column, filter or action label, naming the resource and the control. Labels are runtime strings, so no type can rule them out.
- **Image alternatives are a typestate.** `ImageColumn` (P24) and `ImageEntry` (P33) implement their column or entry trait only after `alt(..)` or `decorative()`, so an image without either fails to compile. A boot check was the alternative. The typestate needs no schema inspection and fails earlier, and the crate already uses one for `TextInput::revealable`.
- **Icon buttons** (P8) are named by their action's label, which can't be empty, so they need no typestate.

### D39: Layout now, style with the design system

A visual fix outside P44 lands in two parts:
- **Layout and semantics land now,** in the phase that owns them: breakpoints, widths, structure and hierarchy, such as the shell's reflow (P23 T23.4), form width and `Flex` (P29 T29.4) and the infolist's label and value hierarchy (P33 T33.4).
- **Colors, spacing and style wait for P44's tokens** (T44.3). Until then a phase uses today's tokens and adds no color, spacing or style value of its own, and T44.3–T44.4 restyle every page once.

The defaults that shape every page belong to the design system and are chosen with its direction in P44 T44.2: the content width (PNL-02), the default form columns and width (LAY-01), and the breakpoint below which the sidebar goes off-canvas (PNL-03). The tasks that build them, P23 T23.4 and P29 T29.4, depend on T44.2.

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 1, 5 and 6). Nothing is styled on interim values and then styled again, and no default is chosen twice.

### D43: No eject registry

Halogen ships no shadcn eject registry, and the planned P20 is dropped. Hosts change how the panel looks through P44's host theming (T44.5: the exported primitives, the Tailwind preset, the `data-halogen-*` hooks and `make:halogen-theme`), and add what it lacks through custom pages and components (P34) and plugins (P18). An ejected component is a fork that the host owns: it no longer takes Halogen's fixes, accessibility work or schema changes, so each upgrade becomes a merge by hand.

The maintainer decided this on 2026-12-04 (the v1 audit's open decision 15).

### D45: The Precision design direction

Halogen's design system follows the Precision direction (`docs/design/directions/precision.md`, specimen `docs/design/specimens/precision.html`), chosen by the maintainer on 2026-12-04 from the three directions of P44 T44.1 (D39). The other two, Editorial and Glow, stay in `docs/design/` as the record of the choice.

The tokens it fixes for T44.3–T44.6:
- **Colour:** graphite neutrals at hue 265 and one accent, Forge cobalt: `oklch(0.505 0.2 268)` (`#3654d5`) in light and `#4366e8` in dark. Info moves to cyan so it never reads as the accent. Success, warning, danger and gray are semantic tokens in both themes, with the values and computed contrast ratios in the brief.
- **Surfaces:** four levels per theme, defined once: chrome, inset, card and popover. The sidebar uses the chrome tone. In dark mode a higher surface is lighter, not shadowed.
- **Type:** Inter 4 with its optical-size axis and tabular figures for UI text, and JetBrains Mono for code. Both are self-hosted woff2 under OFL 1.1, served behind `Panel::font(..)`.
- **Shape:** 1 px hairlines separate content, and shadows appear only on floating surfaces. Radius is 4, 6, 8 and 12 px (the 12 px radius only on the bottom drawer's top corners).
- **Density:** compact, with 13/20 px text, 32 px controls and 44 px table rows on a fine pointer. On a coarse pointer, controls and hit areas grow to 44 px, and nothing is under 24 px.
- **Motion:** 100–220 ms, off under `prefers-reduced-motion`. Overlays dim without blur.

The layout defaults it fixes (D39):
- **Content width (PNL-02):** 1280 px.
- **Forms (LAY-01):** a main column of sections and a 320 px aside, filling the content width. Below 1100 px the aside moves under the main column, and below `sm` every grid is one column.
- **Sidebar breakpoint (PNL-03):** below `lg` (1024 px) the sidebar is an off-canvas sheet.

## Framework gaps

### D38: Upstream first

When Halogen needs something laravel-rust lacks, the ask goes upstream first: an issue and a pull request on `laravel/rust-framework`, once a search shows that neither exists. Then:
- **Halogen can implement it correctly with laravel-rust's public API,** with no internals (`#[doc(hidden)]` or `__`-prefixed items) and no hacks: Halogen ships its own implementation, and moves to the framework's API when that lands, deleting its own (D36).
- **It can't be done cleanly:** the v1 work that needs it waits for upstream, and the gate waits with it.

The phase that needs an ask applies the rule when its task starts, against the laravel-rust versions CI tests, and records which case holds in the ask's row of the roadmap's Upstream table. D17 (localization), D19 (soft deletes) and D29 (Precognition) already follow it.

The maintainer decided this on 2026-12-04 (the v1 audit's open decision 14).

### D17: Localization

Halogen owns a message-key contract: an embedded `en` catalog, host overrides, and a locale resolved per request. Halogen ships English only (the maintainer's decision of 2026-12-04): it bundles no other catalog and no RTL support. Hosts translate Halogen's messages through overrides and their own labels through catalogs of their own (P35 T35.4). laravel-rust has no translation module; one is requested upstream as U7.

### D19: Soft deletes

Halogen offers an opt-in (`soft_deletes = Post::deleted_at`) until laravel-rust has model-level soft deletes (U6). After that, Halogen delegates to the framework.
