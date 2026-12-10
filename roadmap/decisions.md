# Decisions

This is the register of decisions in force. When a decision changes, its entry is rewritten; git history keeps earlier wording. IDs are stable, so docs and specs can cite them.

## Principles

### D23: Best of each, Rust-first

Filament is the reference for feature coverage and a source of familiar names. It is not a spec to clone. Halogen takes the best idea from each source: Filament, React-Admin, Refine, Inertia 3, TanStack, shadcn, Laravel and laravel-rust.

Wherever Rust, laravel-rust or a real SPA allows a better design, Halogen uses it. That covers compile-time guarantees, generated types, performance, async, queues and durable workflows, realtime, and single-binary deploys. When Halogen's design departs from Filament's, the phase spec says why. Halogen wins by being better, not by being a port.

### D46: Independent, complete and AI-forward

On 2026-12-04 Taylor Otwell posted that he is "very interested in the next-gen Nova / admin for Rust / Go", that "it will be very AI forward, possibly a mix of generative UI and fixed, and have MCP", and that he would "like it to be free and open source" (https://x.com/taylorotwell/status/2128905845635428441). It is an intent; no product exists. A free first-party admin would compete with Halogen for the same users.

The maintainer decided on 2026-12-05 that Halogen keeps going independently, under the MIT licence, and competes on four things at once:
- **Type-safe:** builders bound to typed columns, relations and actions, so misuse fails `cargo check` (D7, D21, D26).
- **Complete:** full Filament 6.x parity and what Nova, React-Admin and Refine do better, in v1 (D16).
- **Fast:** a real SPA on Inertia 3 (D33) and a Rust server measured by the bench (P38 T38.2).
- **AI-forward in core:** an MCP server (D47), AI access through tokens and OAuth (D48) under the policies (D49), generative UI (D50), an in-panel chat on the host's own provider (D51) and dev-time MCP for coding agents (D52), all free (D34), after 1.0 (D53, D60).

Two rules follow:
- **Standards, not Halogen-only protocols:** MCP 2026-07-28, MCP Apps, OAuth 2.1 as MCP's authorization spec profiles it, and the AI SDK's UI message stream, so any MCP host and client works with a Halogen panel.
- **On the framework's own facilities where they exist:** the framework's maintainers are building its MCP (#321) and its AI SDK (#909), and the phase that needs one builds on it if it has shipped when the phase starts; tokens and OAuth are Halogen's own (D38, D48). Halogen never competes with the framework: a first-party admin and Halogen would share its base.

The research behind D46–D52 is `roadmap/research/ai-and-mcp-2026-12-05.md`.

Later on 2026-12-05, "complete" came to include Filament's cross-language specification (D55). On 2026-12-09 the maintainer put a credible 1.0 first (D60): v1 competes on the first three, and all of the AI follows 1.0.

### D55: Filament's cross-language specification is v1's parity contract

On 2026-12-05 Dan Harrin committed a draft cross-language Filament specification to the 5.x branch of `filamentphp/filament` ([`specification/`](https://github.com/filamentphp/filament/tree/5.x/specification), commit `bc124d5`). It describes "the concepts and behavior shared by PHP, Rust, and future implementations", so an official Filament for Rust is coming and will compete with Halogen for the same users. The maintainer decided the same day:
- **Parity contract:** every requirement of the specification's initial scope is covered or planned before the gate (D8, D16). The review, `roadmap/research/filament-spec-2026-12-05.md`, checks 188 requirements against `main` and wave J: 83 covered, 56 planned and 49 gaps. Each gap is now a task in the phase that owns it (P8 T8.14, P16 T16.9, P35 T35.6–T35.7, P38 T38.7, P55 T55.8, P56's chat tasks, and scope notes on P12, P26, P49 and P50) or a new phase: P59 (an HTTP API and API-only panels), P60 (page discussions), P61 (collaborative rich text) and P62 (resources beyond one ORM).
- **A capability contract, not an API:** the specification leaves each language's API to its implementation (its future-scope, "Open decisions"). Halogen meets each capability its own way: typed builders, typed actions and generated types (D23), its naming rules (D6), and Filament 6.x's names where a concept is shared (D10). It copies neither the specification's terms nor PHP's methods.
- **Its later scope stays later:** the specification's approved later features and open ideas aren't v1 requirements. Where Halogen ships one already, it keeps it: the activity log (P53), which the specification defers as "history", and soft deletes (P37), which it lists as an idea.
- **Its agent and API interfaces follow 1.0 (D60):** the MCP server and the agent chat of "Collaboration and agents" (P55 with T55.8, P56) and the API interface with API-only panels (P59) come after 1.0, so 1.0 covers the rest of the initial scope, record collaboration (P60, P61) and resources beyond one ORM (P62) included.
- **A new revision is reviewed again:** the specification is a draft. When it changes, the matrix is redone against the new commit, and each new gap becomes a task the same way.

Why: the specification is the yardstick against which users will measure any Rust admin, and Filament for Rust will be built to it. Halogen already meets most of it and goes further in places (stale-write protection by default, typed actions, a schema typed from one source, the activity log in v1), so closing the rest before the launch leaves no capability of the contract that only the official port has.

Amends:
- **D16:** the must-v1 set adds the specification's parity, about 56 lane-days by the new tasks' and phases' estimates.
- **D17:** Halogen still ships English only, but its layouts support right-to-left languages (P35 T35.7) and its numbers, money, dates and times follow a configurable locale (P35 T35.6), as the specification's localization requires.
- **D46:** "complete" means full Filament 6.x parity and the specification's contract.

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
| Crates, packages | kebab-case, `halogen` prefix; a renderer is a crate and a package of the same framework name (D57) | `halogen-schema`, `halogen-demo`, `@halogenhq/core`, `halogen-react` and `@halogenhq/react` |
| Rust | snake_case modules and functions; UpperCamelCase types; SCREAMING_SNAKE_CASE constants; predicates `is_`, `has_`, `can_`, `should_`; opt-outs `without_` | `can_view_any`, `without_login`, `LOGIN_LIMIT` |
| Handlers and middleware | Laravel resource verbs; framework middleware names | `index` … `destroy`, `show_login`; `HandleInertiaRequests` |
| Views, assets, session | Lowercase namespace | `halogen::app`, `/vendor/halogen/*` |
| URLs | Laravel resource routes, kebab-case segments, plural slugs | `/admin/posts/{key}/edit`, `/admin/posts/bulk-actions/delete` |
| Query string | snake_case | `search`, `sort=-name`, `filter[verified]=1`, `page`, `per_page` |
| Halogen JSON | camelCase, Filament property names | `modelLabel`, `recordTitleAttribute`, `recordRouteKeyName` |
| Record attributes, framework JSON | Left as stored or as the framework emits them | `created_at`; paginator `current_page` |
| Inertia components, renderer pages | PascalCase under `Halogen/`, typed as `PageComponent` | `Halogen/Resources/Index` → `pages/Resources/Index.tsx` in the React renderer |
| React components, layouts, hooks, lib | kebab-case files with named exports; pages and layouts default-export | `app-sidebar.tsx` → `AppSidebar` |
| TS types | `@halogenhq/core`'s generated `schema.gen.ts` and hand-written `types/*.ts`; a renderer's own in its `types/` | `SharedData`, `LayoutProps` |
| Env vars, databases | `HALOGEN_` prefix; snake_case | `HALOGEN_DATABASE_URL`, `halogen_demo` |
| Markdown files | Lowercase kebab-case, except `README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL` | `phases/p1-schema-builders.md` |
| Roadmap IDs, branches, commits | Uppercase IDs; lowercase branches; imperative commit subjects | `P1`, `T1.2`; `phase/p1-l1`; `Add the Select field` |

The laravel-rust docs write `auth/Login` with a lowercase directory. Halogen keeps PascalCase for every segment, following the skeleton skill's rule.

## Architecture and contract

### D1: TypeScript generation with ts-rs

`halogen-schema` generates TypeScript with `ts-rs` 12, using the `serde-json-impl` feature. Large integers are exported as `number` (`TS_RS_LARGE_INT=number`). The export runs in `cargo test`, so CI fails when the generated types drift from the Rust ones. The types go to `@halogenhq/core`, which every renderer imports (D57, P63).

Alternatives considered:
- **specta 2:** only release candidates, and `serde_json::Value` can be exported only with a global bigint remap.
- **specta 1:** emits `any` and gets optional fields wrong.

The union of built-in and plugin components is hand-written in `@halogenhq/core`, as `AnyComponent` plus an `isBuiltin` guard. A generated "built-ins plus fallback" union breaks TypeScript narrowing.

Record values are not schema types. On 2026-12-04 the maintainer decided that an unsigned value above 2^53, a key above all, goes over the wire as a string, since a JSON number past JavaScript's `Number.MAX_SAFE_INTEGER` loses digits in the browser (the v1 audit's DX-01, P52 T52.1). Smaller values stay numbers, and Halogen's decoders take both forms.

### D2: Open component model

Components are open `{ component, ...props }` objects, so plugins can add components without forking the schema crate. Built-ins are typed structs with a discriminated TypeScript union.

### D3: Resource user type

`#[halogen::resource(model, policy, user = User)]`. `user` defaults to `crate::models::User`, which matches the skeleton.

### D11: Browser payload projection

Records reach the browser projected to the declared columns and fields, the route key and the title. The projection is a generated row struct per page (index, edit, View), not a runtime map, so an undeclared column can't be serialized. Its `Serialize` impl is generated too rather than derived, because its keys are the model's column and route key names, and a derive would need Halogen to re-export all of `serde`, which degrades the host's compiler errors. Opt out with `without_projection`. The shared user is a typed `PanelUser`.

This is stricter than Filament's whole-model exposure, which matters because an SPA keeps props in page JSON and in history.

### D13: Typed icons

`halogen::Icon` is a typed lucide icon name with one associated const per icon (`Icon::Users`), exported as a TypeScript string-literal union of the 2,169 names that lucide-react's `dynamicIconImports` lists. From P63 the list follows a lucide release, checked against `lucide-static`'s `icon-nodes.json`, and every renderer pins its framework's lucide package at that release, since lucide versions all its packages together (D57). It isn't an enum: variants such as `Option` and `Box` would be importable items, and rustc would then print `std::option::Option` in every compile error.

In the React renderer, icons load the way lucide-react and the bundler document, with no machinery of Halogen's own (AGENTS.md, standard over custom); another renderer loads them through its framework's lucide package the same way:
- **An icon that the schema names** renders through lucide-react's `DynamicIcon` (`lucide-react/dynamic`), loaded with `React.lazy` on the first one. Its map imports every icon, so each icon is a chunk of its own.
- **The renderer's own icons** are lucide-react static named imports. The map imports them too, so they are chunks of their own as well, which the page that shows them preloads: the posts list loads 28, 7.2 KB of gzip.
- **Every icon chunk is named by its content hash**, and the panel serves it `immutable` (P41 T41.6), so a browser fetches an icon once per release and never revalidates it. The icon runtime and React are a chunk of their own, so the icons keep their hashes when the panel's code changes. The map is 37 KB of gzip, 18 KB more than with unhashed names, and loads once per release.

The renderer's 72 icons could join the shell chunk: Rolldown's lazy barrel optimization (`experimental.lazyBarrel`) tells the statically imported icons apart, and a `codeSplitting` group moves them. That makes every first load larger, the login page's included, which needs one icon: its JavaScript grows from 148.5 KB to 153.4 KB of gzip. The maintainer decided on 2026-12-09 that the panel has no hard first-load target, and that the size-limit budgets (P38 T38.4) keep today's sizes from growing, so the icons stay one chunk each. A sprite or a generated map would hold the same icons, but as build machinery that Halogen would own (P47 T47.4). Before this, a page fetched 54–83 unhashed icon chunks with `no-cache` and revalidated each of them on every reload (the v1 audit's PF-05).

### D14: Controlled form state

One Inertia `useForm` store holds JSON values, switching to multipart only while files are pending. Every field takes `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, and this is also the contract for plugin fields. The values' rules and the props' types are `@halogenhq/core`'s, and each renderer binds them with its own framework's form (D57).

The previous approach read values back from the DOM, which blocks repeaters, uploads, dirty tracking and plugin fields.

### D15: Extension contract before the schema freeze

P34 ships before P18. It covers custom pages (schema pages that need no Node, and host pages loaded as a registered ES module) and custom field, column and entry components with ts-rs props. The host writes them for the panel's renderer, React in v1 (D57). No Node remains the default.

This is the ground Filament's `feat/inertia-pages` contests, and that branch can neither render resource pages nor generate types.

### D21: Relationship form

Reads use the relation-typed form: `TextColumn::count(Post::comments)`, `TextColumn::relationship(Post::user, User::name)`, `RelationManager::new(User::posts)`, `SelectFilter::relationship(Post::user, User::name)` and `Repeater::has_many(Post::comments)`. They are bounded on the public `laravel::model::Relation<M>` and `R::Related` (`REG/laravel-rust-database-0.1.4/src/model/relation.rs:121-123`), as verified by the S5 spike (`roadmap/spike/s5-typed-relations.md`).

Written columns keep the foreign-key form `Select::relationship(Post::user_id, User::name)`, because the foreign-key name of a relation is internal (`__relation`). If S5 fails, the foreign-key form applies everywhere.

### D22: Table state

Shareable state lives in the URL: search, sort, filters, page and tab. Per-viewer conveniences live in `localStorage`: the column layout (visibility, order, pinning, sizing and density) and the last list query. Named saved views live on the server (P49 T49.6): a view is a named table state, private to its owner or shared with the team, and applying one writes its query to the URL, so the URL stays the one source of shareable state.

On 2026-12-04 the maintainer put saved views in core, free, both per-user named views and views shared with a team through the server (the v1 audit's TBL-64; React-Admin ships them free, `RA/docs/SavedQueriesList.md`). Until then this entry kept no server-side state in v1 and left named views to a paid plugin (D34).

### D41: One search and sort semantics on every engine

A table searches and sorts the same way on Postgres, MySQL, MariaDB and SQLite (D16):
- **Search is case- and accent-insensitive by default,** so "pho" and "PHỞ" both find "Phở". Each engine gets there with its own tool: `unaccent` on Postgres, an accent- and case-insensitive collation on MySQL and MariaDB, and on SQLite a Unicode folding of case and accents (U23). A column opts out for exact matching with `without_search_folding()`.
- **SQLite's large-table search is FTS5,** with the `unicode61` tokenizer and `remove_diacritics`, so P40's full-text mode works on every engine (U30).
- **NULLs sort last in both directions** on every engine, emulated where an engine has no `NULLS LAST` (U22), and a column overrides it with `sort_nulls(Nulls::First)`.

Users of a production target see one behaviour, and a test on one engine means the same on the others (P45). What laravel-rust's public builder lacks for this, Halogen builds with it where it can (D38): the NULL order, FTS5 on SQLite and exact search are Halogen's own, and SQLite's Unicode folding waits on U23, which the public API can't register.

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 8 and 9, the NULL order delegated to Halogen).

### D42: Exact counts by default

A paginated table counts its records exactly, as Filament and Laravel do: the count is correct, and on most tables it is cheap. A large table opts in explicitly, per table, to one of three modes (P40 T40.3):
- `simple_paginate()`: previous and next, with no count;
- `cursor_paginate()`: previous and next after a cursor, with no count and no offset;
- `count_limit(n)`: a bounded `SELECT count(*) FROM (SELECT 1 … LIMIT n+1)` subquery, which shows "n+" past n and works on every engine.

Halogen never shows an estimate from engine statistics: each engine keeps them its own way, and they are inexact. The docs say when to choose each mode.

The maintainer decided this on 2026-12-04 (the v1 audit's PF-10 and open decision 10).

### D24: Stale-write protection is on by default

Every edit carries a version token: an integer `version` column, else `updated_at`, else a hash of the projected form columns. `update` re-reads the row with `lock_for_update` inside the P22 transaction. On a mismatch nothing is written, and the response is `Redirect::back()` with a typed `conflict` flash limited to projected, policy-visible fields; the renderer merges per field. Opt out with `without_version_check`.

The response is never 409 or 423: Inertia reserves 409 for version and location conflicts, and any other non-Inertia status opens its error modal. Filament keeps the last write silently.

### D25: Write events are a core contract

`RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` are dispatched inside the P22 transaction, so `#[listener(at_dispatch)]` listeners commit or roll back with the write (`LR/docs/events.md:376-396`). They carry a projected diff, with `PasswordHash` and `Encrypted<T>` values masked by type, the actor from `context::add_hidden("halogen.actor")`, and the origin: the panel, an MCP token or OAuth client, or the panel's assistant (D49, P55 T55.6).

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

A fixture corpus per schema version is generated from the real builders, frozen at release, and rendered with axe on every change by every renderer, through `@halogenhq/conformance` (D57). Every renderer accepts schema N-1. It keeps D2's open component model compatible across versions, and it extends the `crates/halogen-schema/fixtures/expr-cases.json` pattern.

### D32: Plugins are typed and checked at boot

`halogen::Plugin<U>` has `const ID`, `type Config`, `const SCHEMA` and `register(&self, panel, &config)`. `Config` is a struct that derives `laravel::config::Section`; laravel-rust 0.1.x has no `Section` trait to bound it by (U21), so the bound is `Default + Send + Sync + 'static`. A panel adds a plugin as it adds its resources, pages and dashboard: by type, `.plugin::<Redirects>()`, which builds it with `Default`, or as a value configured in code for that panel, `.plugin_with(Redirects::default().navigation_group(..))` (P65 T65.1, D61). The deployment's settings come through the plugin's config section either way (P52 T52.4, the v1 audit's DX-25). Boot fails, naming the plugin, on a schema version mismatch, a duplicate ID, a slug collision, an unset config section or a component with no renderer. `halogen::testing::assert_plugin_conforms::<User, Redirects>()` checks a plugin in CI. A plugin that fails fast at boot, with a named error, makes D2's open component model safe to depend on across versions.

Since D57 (P63), an asset module is typed by its target, one renderer or `CustomElements`, and boot also fails, naming the plugin, the component and the renderer, when a component that the plugin renders has neither a module for the panel's renderer nor a custom-element module. A plugin with no components of its own, or whose components are all custom elements, runs on any renderer.

### D57: Renderer-neutral, with React as v1's renderer

On 2026-12-06 the maintainer asked whether a later Vue or Svelte renderer would be easy, extensible and clean and, answered with recommendations, decided that Halogen is fully prepared for other frontend stacks in v1, in the maintainer's words "ko khuyen nghi gi het, can chuan bi san sang het toan bo" (no recommendations, prepare everything fully). Adding a stack takes a renderer and nothing else: nothing in the Rust crates, the schema, the plugin contract, the theme, the generators or the tests is redesigned for it, and a plugin's component can already be written once for every renderer. v1 ships one renderer, React; the Vue and Svelte renderers come after v1, as the roadmap's Backlog records. The research is `roadmap/research/renderer-neutral-2026-12-06.md`, and the phase is P63.

The contract:
- **A framework-free core.** `@halogenhq/core` holds what two renderers would otherwise each write: the generated types, the page names, the evaluator and field states, value decoding, URLs, cache tags, the writes queue on `@inertiajs/core`'s router, the translator and formatting, the registry, the props that custom components receive, and the design system's tokens, preset and fonts (D45). It depends on no UI framework and no framework adapter, as `@inertiajs/core` doesn't.
- **Types from one source.** The shared props and each page's props are Rust types that ts-rs exports into core beside the schema's, and the Inertia page names are a typed `PageComponent`, so a renderer that misses a page or a renamed key fails `tsc`, as Filament's specification asks of a shared frontend. TypeScript is the contract's language: every renderer in view is written in it, and a renderer written in Rust would use `halogen-schema` itself, so v1 generates no JSON Schema of the UI schema.
- **A renderer is a pair:** an npm package that renders the schema on one framework, and a Rust crate that embeds its built bundle and generator stubs and implements `halogen::Renderer`. In v1 they are `@halogenhq/react` and `halogen-react`, and `halogen` names no framework. A panel chooses by type, `.renderer::<React>()`, and fails to boot without one unless it serves no UI; `HalogenServiceProvider::<React>` gives the installer and the generators the renderer before a panel exists. The renderer selects the bundle, served at `/vendor/halogen-{id}/`, the framework half of the import map, the theme's stylesheet and the stubs. Halogen owns the neutral half of the import map (`@halogenhq/core`, its registry and `@inertiajs/core`).
- **Plugins** without components of their own run on any renderer; components come in asset modules typed by their renderer (D32). Components and pages register by loaders and custom icons as lucide icon nodes, so a module's registrations read the same on every renderer.
- **Framework-free components on Custom Elements,** Filament's `JsField` counterpart on the platform's standard: a field, column, entry, widget, render hook or page written as a custom element, in a module typed `CustomElements`, runs on every renderer, which hosts it with properties in and a `halogen-change` event out, in its light DOM. It goes through the plugin boot check and the conformance suite like a renderer's component, and the generators write it with `--element`. A custom page of either kind declares its header actions in Rust with P8's typed page actions, under the same authorization as a schema page's. The Rust side keeps one type per kind; the module decides the technology.
- **The theme contract** is Tailwind 4 with core's preset, D45's tokens and the frozen `data-halogen-*` hooks (P44 T44.5). A host theme targets nothing else, never `data-slot` or a renderer's classes.
- **Conformance:** every renderer renders the schema corpus and hosts the suite's custom elements through `@halogenhq/conformance`, runs the demo's E2E scenarios as its own Playwright project, with selectors by role, label and text only and axe, and passes `halogen::testing::assert_renderer_conforms::<R>()`.
- **A gate** in `npm run check` keeps framework names and imports out of `halogen`, `halogen-schema`, `halogen-macros`, core and the conformance package.
- **No speculative second renderer.** The contract is proved by core's tests, which run with no framework installed, by a fixture renderer in `halogen`'s own tests, and by the gate, not by a half-built Vue package.

Why: Inertia, which Halogen stands on, is a framework-free core with an adapter per framework, and laravel-rust documents Inertia with React, Vue and Svelte (`LR/docs/documentation.md:28`). Refine shares its logic and a UI test suite across its UI packages the same way (`@refinedev/core`, `@refinedev/ui-tests`). Filament's `JsField` shows that plugin authors want one component for every framework; Custom Elements give it a platform contract that every framework renders and produces, where `JsField`'s `mount` function is Filament's own. Making the split later would move package paths and change the plugin contract after the schema's v1 freeze and after waves K–U had written their frontend code against the old paths, so it runs before them, alone, as wave J3, right after P58.

Amends:
- **D1:** the types are generated into core.
- **D6:** the crates and packages, the page files and the TS types rows name core and the renderer.
- **D13:** the icon names follow a lucide release, not lucide-react's map, and each renderer draws them.
- **D14, D15:** the form store's semantics and the custom components' props are core's; each renderer binds them.
- **D16:** the must-v1 set adds P63, about 21.5 lane-days.
- **D18:** charts are the React renderer's choice; the schema's chart stays library-neutral.
- **D31:** every renderer renders the corpus.
- **D32:** asset modules are typed by renderer or as custom elements, and the boot check covers both.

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

## AI and MCP

### D47: An MCP server in core

Each panel can serve a Model Context Protocol server at `{panel}/mcp`, in core and free (P55). The host turns it on with `Panel::mcp(..)`, and `halogen:install` turns it on for a new application. It speaks MCP 2026-07-28 over Streamable HTTP, and the initialize-based versions that its SDK still serves, since which clients speak 2026-07-28 is unverified.

- **A few generic tools, not one per resource:** `describe-resources`, `list-records`, `get-record`, `search-records`, `create-record`, `update-record`, `delete-record` and `run-action`. A model chooses tools worse past 30–50 of them (`roadmap/research/ai-and-mcp-2026-12-05.md`, section 5), and a tool per resource and operation grows with the panel. `describe-resources` returns each reachable resource's fields, filters, sorts and actions, with the JSON Schemas of their inputs generated from the typed forms and action inputs (D26).
- **Listed per caller:** `tools/list` holds only the tools the credential's scopes and the user's policies allow, which the spec permits (it may vary by credentials, never by connection).
- **The panel's own code path:** a tool runs the resource's query scope, projection, validation, transaction, write events and action handlers. It is another door into the same handlers, not a second implementation, so a fix or a policy applies to both.
- **On the framework's MCP if it has shipped:** the framework's maintainers are building an `mcp` feature (#321 on #320, U33). If it has shipped when P55 starts, P55 builds on it; otherwise P55 mounts rmcp 3.x, the Tier 1 Rust SDK, with laravel-rust's public API, carrying the request's context into rmcp's tasks with `Context::scope`, as Halogen's own (D38).

This supersedes D34's MCP gateway, which was not in v1 "because it exposes real permissions to prompt-injected agents and needs its own token and scope design". D48 is that design and D49 bounds what an agent can do; leaving the server out was the alternative, and the maintainer chose to answer the risk instead.

The maintainer decided the server in core on 2026-12-05, and the same day that it is opt-in per panel with `Panel::mcp(..)`, which `halogen:install` turns on for a new application, while an existing panel opts in.

### D48: AI clients sign in as the user

An AI client always acts as a user of the panel, never as a service account, through one of two credentials. Both carry scopes (D49), and neither ever reaches further than the user can in the panel.

- **Personal access tokens:** a user creates them on their account page (P54): a name, read-only or read-and-write scopes, optionally narrowed to some resources, and an expiry. The token is shown once, stored as a hash, revocable, and records its last use; creating one asks for a recent confirmation (P51 T51.3). For CI and clients without OAuth.
- **OAuth 2.1, as MCP's authorization spec profiles it:**
  - Halogen is the resource server: RFC 9728 protected-resource metadata, RFC 8707 audience validation, `WWW-Authenticate` challenges with `resource_metadata` and `scope`, 403 `insufficient_scope` for step-up, `Origin` validation, and no token issued for anything else accepted or passed on.
  - The authorization server registers clients by Client ID Metadata Documents, and by Dynamic Client Registration only as a fallback, since 2026-07-28 deprecates it. It checks the RFC 9207 issuer and asks the user's consent on a panel page that names the client, its redirect URI and the scopes, where the user can narrow them; the user revokes a client on the same account page.
  - **Enterprise-managed authorization:** the authorization server also takes MCP's Enterprise-Managed Authorization extension (`io.modelcontextprotocol/enterprise-managed-authorization`, Stable, revision 2026-07-28). An organization's identity provider issues an Identity Assertion JWT Authorization Grant, which the client exchanges through the RFC 7523 JWT bearer grant with no consent screen, since the IdP's policy grants the access. Halogen trusts only the issuer the deploy configures, links the assertion's subject to an existing user and never creates one, issues no refresh token, and caps the grant with the user's policies (D49), as for any credential (P54 T54.7).
- **Halogen's own (D38).** laravel-rust has neither, only `RequestGuard`:
  - Personal access tokens are Halogen's: a host-generated token store and its own guard, all public API, in the token format of Taylor Otwell's #268, which upstream closed with its base branch (U36).
  - The authorization server is Halogen's, built on laravel-rust's public API; nothing upstream offers one (U37). It is written from the specifications, since no maintained Rust OAuth server library covers MCP's profile (oxide-auth's last release is 0.6.1, of 2024-06-02): OAuth 2.1 with PKCE, RFC 8414 metadata, RFC 9728, RFC 8707 audiences, RFC 9207's `iss`, Client ID Metadata Documents with Dynamic Client Registration only as a fallback, and the consent screen in the panel. The MCP conformance suite's authorization-server scenarios run against it in CI.
  - The resource server answers its own challenges, which the public API allows; the request-guard hooks that would shape them are other contributors' open pull requests (U35).

The maintainer decided the two credentials on 2026-12-05, with enterprise-managed authorization among them, and on 2026-12-09 that the token store and the authorization server are Halogen's own for good (D38).

### D49: What an AI client may do

- **The policies are the ceiling.** What a call may do is the intersection of the user's policies, the credential's scopes and the resource's AI access. A token can narrow what the user may do, and nothing widens it.
- **Read by default:** in a panel with MCP on, every resource can be described, listed, read and searched under its policies. A resource opts out with `McpAccess::none()`.
- **Writes are opt-in per resource:** `McpAccess::read().create().update().delete()`, and actions one by one by type, `.action::<Publish>()` (D26).
- **Fields are what the panel shows that user:** lists carry the table's projection and reads the View page's (D11), narrowed by `visible_to` (P27). `PasswordHash` and `Encrypted<T>` values, hidden fields and undeclared columns never leave the server, and `.without_fields([Post::fee])` keeps a field that the user may see away from AI clients.
- **Destructive work is confirmed by the user:** a delete, and an action that requires confirmation or is marked destructive, answers `input_required` with a form elicitation that names what will change, its state signed and bound to the user (MCP's multi-round-trip requests). A client without form elicitation gets a URL elicitation to the panel's own confirmation modal (P8 T8.11's deep links); a client with neither is refused. A consent or a token's scope is not a confirmation.
- **Annotations tell the truth:** `readOnlyHint`, `destructiveHint` and `idempotentHint` per tool, and `openWorldHint: false`, since a tool never reaches outside the application.
- **Rate limits:** per credential and per user, after authentication, and per address before it, through the framework's limiter; MCP's tools page requires them.
- **Every write keeps its origin:** write events carry the origin (the panel, an MCP token or OAuth client, or the panel's assistant), and the activity log shows it, such as "Minh Nguyen via Claude" (P53). Creating a token, a consent, a step-up and a revocation are security events (P46 T46.4).
- **Record content is data, never instructions:**
  - a result carries `structuredContent` and a text block that marks record values as untrusted data from the application;
  - tool and server descriptions come only from code and the host's labels, never from records;
  - results are bounded (at most 50 rows a page, long text truncated with the way to read it whole);
  - no tool runs SQL, code or a URL that the model supplies;
  - state between calls is a signed handle bound to the user, never a credential.

The maintainer decided the read default, opt-in writes, the elicitation, the origin and the rate limits on 2026-12-05. The field rules and the untrusted-data handling follow from D11 and MCP's security guidance.

### D50: Generative UI is Halogen's schema, emitted by the model

The AI composes interfaces from Halogen's own component catalog (D2): it emits Halogen schema, and the prebuilt renderer draws it. It never writes code, HTML, CSS or styles, and nothing it writes is executed.

- **Constrained and checked twice.** A generated screen is a composition of a subset of the catalog: layouts (grid, section, tabs), stats, charts, tables, record views and Markdown text. A JSON Schema generated from the Rust types constrains the model's output (the tool's input schema, or structured output), and the server validates it again: every resource, column, filter, aggregate and action it names must be declared, reachable and visible to the viewer.
- **Queries, not data.** A chart or a table names a resource, its filters, a typed aggregate and a grouping (P11's typed aggregates), and the server runs it under the viewer's query scope and projection. The model can't invent a number or read past a policy, and a saved screen shows today's data.
- **Mixed with the declared UI.** A generated screen opens beside the declared pages. The user can save it as a dashboard of their own or share it with the team, stored on the server as saved views are (D22), and pin it to the navigation. It never replaces or changes a declared page.
- **In MCP hosts, through MCP Apps.** One `ui://` resource holds Halogen's prebuilt catalog; `list-records`, `get-record` and `render-view` point at it, and paging, saving and actions inside it are app-only tools, authorized as every tool is (D49). Claude, ChatGPT, VS Code and Microsoft 365 Copilot render it.
- **Versioned with the schema.** Compositions are schema v1 and join the corpus (D31).

Alternatives:
- **A2UI 1.0** is the same pattern as a generic standard: a flat component list bound to a data model, with a catalog per renderer. Halogen's catalog carries the resource, column, field and policy semantics that the server checks; A2UI would add a second format and a data-binding model, and it has no Rust SDK.
- **Model-written code or HTML,** as an artifact, would run model output on the panel's privileged origin.

The maintainer decided full generative UI, both surfaces, on 2026-12-05; it comes after 1.0 (D53). The research (section 6) chose the mechanism: A2UI and json-render standardise it, and MCP Apps is the one cross-host standard.

### D51: An in-panel assistant on the host's provider

The panel ships an AI chat in core, free, off until the host configures a provider (P56). The host chooses the provider and model and supplies its own key in its configuration, as Laravel's `config/ai.php` does. Halogen ships no key, no proxy, no hosted service and no telemetry.

- **The same tools and rules as MCP:** the assistant calls the MCP server's tools in the process, as the logged-in user with their session, under D49: the policies, the resources' AI access, the field rules, the confirmation of destructive work (shown as the panel's own confirmation modal), the rate limits and the origin ("via the assistant").
- **Generative UI** (D50) appears in the conversation and opens as a screen.
- **A standard stream:** the AI SDK's UI message stream over laravel-rust's streamed responses, read by `@ai-sdk/react`'s `useChat`. Inertia has no streaming chat primitive (D33), and the protocol is documented for custom servers, typed per tool and emitted by Laravel's own AI SDK. AG-UI was the alternative; its React layer is CopilotKit's.
- **The provider layer:** the framework's AI SDK, which Taylor Otwell is building (#909, U41: agents, tools with approvals, structured output, conversations, fakes, and streams in the AI SDK's UI message format), if it has shipped when P56 starts. Otherwise rig-core, the maintained multi-provider crate, behind an internal trait shaped like #909's agents, tools, streams and approvals, out of Halogen's public API (D38).
- **Conversations are the user's:** stored per user in a host-generated table, never shown to others, and pruned by `halogen:prune`. The docs say what reaches the provider: the user's messages and the results of the tools it calls.
- **Cost:** a per-user rate limit and a daily token budget that the host sets.

The assistant follows the specification's "Agent interfaces" (D55):
- **context and authority:** the agent receives only the context the user shares, through a visible control (the page, the record, the selection, the form's unsaved input), and calls only the reads and actions that MCP exposes (D49);
- **on behalf of the requester:** it acts as the signed-in user, never with another discussion participant's permissions, and every call is authorized when it runs;
- **confirmation of a specific proposal:** a write that needs confirmation shows the panel's own modal naming the action, its targets and its input, bound to exactly those arguments, as P55 T55.5's elicitation is; a changed proposal asks again, and a confirmation overrides no policy or stale-version check;
- **results that respect the audience:** in a page discussion (P60) the agent's reads are limited to what the discussion's audience may read, and the tables it posts resolve for each viewer;
- **application-controlled rendering:** tables and widgets that the application declares render in the conversation through tool calls, the application fetching their data, with paging, sorting and filtering inside the view and no further model turn. Agent-processed data renders in the same components, marked as such and never live.

The research's "AI query bar" is this assistant, opened from the command palette (P42).

The maintainer decided the assistant in core on the host's provider on 2026-12-05, and the same day its agent-interface rules (formerly D56). The provider layer follows D38 since 2026-12-09: the framework's AI SDK once it ships, rig-core otherwise. The chat comes after 1.0 (D53, D60).

### D52: Dev-time MCP for coding agents

Coding agents get Halogen's context through MCP while a developer builds a panel (P57). It is local-only (stdio), read-only, and fails closed outside `local` and `testing`, as Laravel Boost does.

- **What it serves:** a search of Halogen's version-matched docs that the crate bundles (P19 T19.2); each resource's declaration (fields, columns, filters, actions and the policy matrix); the schema a page emits for a role (P41 T41.4); `halogen:doctor`'s report (P41 T41.1); and the bundled agent skill.
- **On the framework's MCP if it has shipped, rmcp otherwise:** the tools run on Halogen's own local server, over rmcp's stdio transport behind `halogen:mcp`, or through the framework's MCP if it has shipped when P57 runs (U33, D38). Laravel Boost isn't part of the framework (#571 was closed, U39), so `halogen:install --agents` writes Halogen's skill.
- **Never records:** the dev server reads code, schema and configuration. Records go only through the runtime server, under D48 and D49.

The maintainer decided dev-time MCP on 2026-12-05. It comes after 1.0 (D53), and only its move onto the framework's MCP (P57 T57.5) waits for upstream.


### D53: AI comes after 1.0

All of Halogen's AI comes after 1.0: AI access (P54), the MCP server (P55), the in-panel agent chat and generative UI (P56) and dev-time MCP (P57). D46–D52 stand as the design: AI stays in core and free (D34), on the same access, safety and generative-UI rules. Halogen's v1 competes on being type-safe, complete and fast (D46); the AI-forward part follows it.

P54 is the exception in time, not in scope: it was running in wave S when the maintainer decided D60, so it finishes there and ships in the 0.x releases, but it is outside v1's gate, and no v1 task depends on it.

The maintainer first decided this on 2026-12-05, after recording D46–D52: "bo qua AI di, se lam sau v1" (skip AI, do it after v1). Later that day D56 brought AI access, the MCP server and the agent chat back into v1, and on 2026-12-09 D60 moved them after 1.0 again.

### D56: Core AI is back in v1, in part

Superseded by D60: AI access, the MCP server and the agent chat come after 1.0 with the rest of the AI (D53). The chat's agent-interface rules are in D51.

## Release

### D8: Releases and the gate

1.0 is published when the must-v1 set (D16) is complete and verified: that is the gate. Before it, Halogen publishes 0.x previews of its crates (`halogen`, `halogen-schema`, `halogen-macros`, `halogen-react`) and its npm packages (`@halogenhq/core`, `@halogenhq/react`) from `main`: 0.1.0 on 2026-12-08, 0.2 after wave S, then a minor whenever `main` is green and has something to show (D60). Before 1.0 a minor may change the public API, with a section of `upgrade.md` for each (D36), and each release builds on laravel-rust's current minor. The roadmap's README lists the releases and what the next one needs.

The repository `halogenhq/halogen` is public, and all work lands through pull requests. Each phase branch passes the full checks locally, then is pushed and opened as a PR, which is merged into `main` straight away. For now, CI runs alongside the merge rather than gating it; P36's hardening makes it the gate before 1.0.

A release is tagged `v{version}` on its merge commit, with a GitHub release marked as a prerelease before 1.0; `v0.1.0` marks the merge of PR #57.

Why previews before 1.0: Laravel for Rust's ecosystem moves weekly, a host needs a Halogen that builds on the current laravel-rust minor, which 0.1.0, on `^0.2`, no longer does since 0.3.0, and a project that ships often earns the trust that a complete one only promises. The gate governs the 1.0 version number, not visibility. Until the maintainer published 0.1.0 on 2026-12-08 and opened the repository, this decision kept both the packages and the repository private until the gate.

### D16: Must-v1 set

Every phase in the roadmap's table that isn't marked "After 1.0" gates 1.0 (D8). v1 ships complete and production ready rather than as a minimum: full Filament 6.x parity (5.x where 6.x changed), the cross-language specification apart from its agent and API interfaces (D55), what Nova, React-Admin and Refine do better, a design system of Halogen's own (P44, P64), a renderer-neutral core with React as its renderer (P63), the plugin platform (P65), and Postgres, MySQL, MariaDB and SQLite as production targets, in English only (D17). No hacks, workarounds or quick wins. The Backlog holds only gaps that no phase owns; a gap found later becomes a task in the phase that owns it.

How the set came to be:
- **2026-12-04:** the maintainer made v1 complete and production ready: the former should-v1 phases (P12, P15, P16, P26, P37–P42) moved into it (P20 was dropped the same day, D43), with the v1 audit's additions (`roadmap/research/v1-audit-2026-12-04.md`), about 380 lane-days by its estimate. MariaDB joined the production targets the same day (the audit's open decision 11), as a driver of its own in laravel-rust (`LR/docs/queries.md:36`) and in the CI matrix (P45). The parity research and the Rust-first research had defined and amended the first set.
- **2026-12-05:** the specification's parity (D55) added its gaps' tasks and the phases P59–P62, and the move to shadcn's UI SDK base added P58 (D54). AI joined the set (D46), left it (D53) and came back in part (D56) the same day.
- **2026-12-06:** P63, the renderer-neutral core (D57), about 21.5 lane-days.
- **2026-12-08:** P64, the design system rebuilt container-first (D45).
- **2026-12-09:** a credible 1.0 first (D60): P54–P57 and P59 left the set, and the plugin platform (P65) joined it (D61).

### D60: A credible 1.0 first

On 2026-12-09 the maintainer re-cut v1 around what a team needs to put a panel in production, so that Halogen reaches a credible 1.0 before Filament's official Rust panel stabilises. Since 2026-12-04 Filament has built that panel in public, in the `laravel-rust/` directory of `filamentphp/filament`: an Inertia 3, React 19 and UI SDK application, the stack Halogen chose, with panels, pages and forms and, on 2026-12-09, no tables, resources or actions yet. Its stable release is expected around the first quarter of 2027.

- **After 1.0:**
  - P54, AI access. It finishes in wave S, which was running when the maintainer decided, so it ships in the 0.x releases, but it is outside v1's gate (D53);
  - P55, the MCP server, with T55.8's agent interface;
  - P56 whole: the in-panel agent chat (T56.4, T56.5, T56.7–T56.11) as well as the generative UI;
  - P57, dev-time MCP;
  - P59, the HTTP API and API-only panels.
- **What v1 still needs after wave S:** the 0.2 release, a core cleanup (P67), the plugin platform (P65, D61), the open follow-up tasks of the phases in progress, the blocked tasks that Halogen can build itself (D38), hardening (P36's additions), then the demo's coverage, the docs and the schema freeze. The roadmap's README orders them in waves T–Z.
- **The specification's parity (D55)** stays v1's contract apart from its agent and API interfaces, which come with P55, P56 and P59.
- **Releases keep coming:** 0.2 after wave S, then a 0.x minor whenever `main` is green and has something to show (D8).

Why:
- **The competitor that matters is Filament's own panel,** with the same stack and the Laravel community's trust. A stable 1.0 that a team can put in production before Filament's stabilises is worth more than a larger one after it.
- **The five phases sit at the end of the dependency chain.** P55, P59 and the chat depend on more phases than any other (P54, P8, P12, P16, P26, P39, P49, P50, P53 and more), they come to about 50 lane-days by their estimates beside P54 (P55 with T55.8 22, the chat 16, P59 12), and they would freeze two more public contracts in 1.0: MCP's tools and an OpenAPI document.
- **AI is not where Halogen wins first.** A free, AI-forward admin from Laravel itself would set what is expected of AI for free (D46), and the framework's maintainers are building its MCP (#321) and AI SDK (#909), so P55 and the chat built after them are written once, on them (D38).

Supersedes D56. Amends:
- **D16:** the must-v1 set drops P54–P57 and P59, and adds P65.
- **D46:** v1 competes on being type-safe, complete and fast; the AI follows 1.0.
- **D53:** AI comes after 1.0, P54 included.
- **D55:** its agent and API interfaces follow 1.0.

### D61: A plugin platform in v1, free official plugins after it

On 2026-12-09 the maintainer decided how Halogen grows an ecosystem:
- **The plugin platform is in v1 (P65).** It closes the gaps that the ecosystem review found in the extension API (G1–G17): plugins configured in code for each panel; a publishable crate from `make:halogen-plugin --crate` and a template repository; a test harness for plugin crates; Tailwind for plugin crates; themes as crates; frozen CSS hooks for every part a theme restyles and a written stability contract for everything plugins and themes rely on; plugins that add actions and columns to every resource; an inventory of the panel's abilities and a grant hook, which a permissions editor needs; `@halogenhq/conformance` published; and a plugin directory, `halogenhq/plugins`, with one TOML file per listing, checks in CI and a Verified badge. It lands before the schema freeze (P18 T18.6), so the contract that authors build on is frozen with 1.0, and the call for authors comes after it.
- **Official plugins come right after 1.0 (P66), all free:** Health, Media library, Roles and permissions, Settings, Translatable, Backup and Tags, each a `halogen-<name>` crate under `halogenhq` built on Spatie's Rust crate where one exists and compiles on Halogen's laravel-rust minor. Core gains the language switcher that Translatable needs (P35 T35.8). Maps and Phone input are invited from community authors, and Operations (queues, failed jobs, the scheduler) waits on its upstream asks (U9–U11).

Why:
- **Demand is concentrated, and core covers most of it.** About 18 of Filament's 30 most-downloaded plugins are features Halogen ships in core; what remains is a short list led by the media library, roles and permissions, settings, translatable content and a language switcher.
- **Filament's top tier is official and free:** its Spatie integrations and Shield, on spatie/permission, are among its most installed plugins, and authorization plugins are nearly all free. Spatie publishes official Rust ports of those packages, so Halogen's plugins are the panel's half over them.
- **A plugin is one crate,** whose bundle is embedded, so a host installs it with `cargo add` and no Node; what authors lack is a template, a harness, styling, themes and a contract that holds.

Amends:
- **D16:** the must-v1 set adds P65.
- **D32:** a plugin can also be configured in code (P65 T65.1).
- **D34:** the official plugins are free, and nothing is paid until Halogen has users.

### D34: Open-core boundary

Core ships complete contracts and the features users reach for daily, free: write events (D25) and the activity log built on them (P53), `Resource<U>`, per-viewer table layout and saved views, private or shared through the server (D22), the plugin platform (P65), and Halogen's AI when it comes after 1.0: the MCP server, AI access, generative UI, the in-panel assistant and dev-time MCP (D46–D53). The official plugins are free too (P66, D61).

Everything is free first: on 2026-12-09 the maintainer decided that no paid product is built until Halogen has users. A paid product, if one ever comes, builds on core's contracts and never takes a feature that core users reach for daily; the private `commercial.md` keeps the ideas.

On 2026-12-04 the maintainer moved two planned paid plugins into core: named saved views and per-user layouts (D22, P49 T49.6), and the audit trail: recording who did what to which record, its timeline and diff UI, and its filters (D25, P53).

On 2026-12-05 the maintainer moved AI into core (D46, D47). Until then an MCP gateway was out of v1, because it exposes real permissions to prompt-injected agents and needs its own token and scope design, and whether it shipped in core or in the paid AI assistant plugin was open; D48 and D49 now answer those risks.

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

### D36: No legacy before 1.0

The tree only holds code that is correct and in use. Before 1.0 a minor release may change the public API, with a section of `upgrade.md` for each (D8), so:
- a change deletes whatever it supersedes;
- there are no compatibility aliases, shims or deprecated paths;
- dead, unused, redundant or incorrect code, tests, docs and dependencies are removed as soon as they are found.

Each phase's review checks for leftovers, and R5 sweeps the whole repository once.

### D58: The Forge in its own repository, checked out as a submodule

Superseded by D59: The Forge is back in Halogen's repository.

### D59: The Forge lives in Halogen's repository

On 2026-12-09 the maintainer moved The Forge back from its own repository, `halogenhq/demo`, into Halogen's, as the plain directory `examples/demo`, with its history (`git subtree add`). This supersedes D58, which had checked it out as a submodule since 2026-12-08.

Why:
- **One pull request per change.** Under the submodule a demo change took two pull requests, the demo's and then Halogen's to move its pointer, and an API change could not land atomically with the demo tests that cover it.
- **No work outside the repository.** Agents committed demo work in clones of the demo that lived outside Halogen's branches, and some of it was lost.
- **The split's benefit never held.** The demo builds only inside a Halogen checkout, through its path and workspace dependencies, so a repository of its own gave it no independence.

How work lands: a change commits Halogen's code and the demo's code, tests, coverage map and built assets on one branch, and lands as one pull request. CI checks out one repository, and the deploy builds from its `examples/demo`. `halogenhq/demo` is archived.

## Frontend and tooling

### D4: Lint and format with Oxc

`packages/react` uses `oxlint` and `oxfmt` through the npm scripts `lint`, `format` and `check`. This matches the framework's own tooling.

### D18: Charts

The React renderer's charts use shadcn `chart.tsx` vendored on top of Recharts. The schema's chart is labels and datasets, which any chart library draws, so another renderer chooses its own (D57).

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

The defaults that shape every page belong to the design system and are set by D45: the content width (PNL-02), the default form columns and width (LAY-01), and the breakpoint below which the sidebar goes off-canvas (PNL-03). They are schema values or core tokens, never a renderer's constants, so every renderer reads the same ones (D57).

The maintainer decided this on 2026-12-04 (the v1 audit's open decisions 1, 5 and 6). Nothing is styled on interim values and then styled again, and no default is chosen twice.

### D43: No eject registry

Halogen ships no shadcn eject registry, and the planned P20 is dropped. Hosts change how the panel looks through P44's host theming (T44.5: the exported primitives, the Tailwind preset, the `data-halogen-*` hooks and `make:halogen-theme`), and add what it lacks through custom pages and components (P34) and plugins (P18). An ejected component is a fork that the host owns: it no longer takes Halogen's fixes, accessibility work or schema changes, so each upgrade becomes a merge by hand.

The maintainer decided this on 2026-12-04 (the v1 audit's open decision 15).

### D45: The design system: shadcn's registry, Halogen's tokens and patterns, container-first layout

On 2026-12-08 the maintainer found the panel's UI, UX and responsive behaviour not good enough and asked for a design system and a layout that never breaks, chosen on the evidence as the best for Halogen, with no hacks and no custom machinery, following neither Filament where it is only one option nor the maintainer's own preference. The audit, the inventory, the comparison with Filament and the reasons for each choice are in `roadmap/research/ui-audit-2026-12-08.md`. P64 builds it, alone, after wave O.

It replaces the Precision direction (P44 T44.1–T44.2, chosen on 2026-12-04), whose colours stay and whose brief and specimens go: its type, radius, spacing and layout values were never tokens, and the code drifted from them.

**The layers.**
- **Primitives:** shadcn's `ui-sdk-nova` components on UI SDK (D54), exactly as the pinned shadcn CLI writes them. `components/ui/**` is never edited; `shadcn add --diff` reports no change, in `npm run check`.
- **Tokens:** shadcn's token names, with Halogen's additions for type roles, spacing and layout, layers, density, motion, the semantic colours and the surfaces, in `packages/core/css`. Halogen's components use no arbitrary values.
- **Patterns:** one of each, its look in core's CSS and its behaviour in the renderer: page header, section, toolbar with priority-plus overflow, filter trigger with chips, selection bar, empty state, banner, description list, sticky action bar, status badge, and one colour map.
- **Page templates:** list, form, View, dashboard, auth, error and custom pages, each made of the patterns.

**The values.**
- **Colour:** graphite neutrals at hue 265 and Forge cobalt, `oklch(0.505 0.2 268)` (`#3654d5`) in light and `#4366e8` in dark; info in cyan; success, warning, danger and gray as semantic tokens; four surfaces per theme (chrome, inset, card, popover), a higher surface lighter in dark mode. Every pair is checked for contrast in both themes and both densities.
- **Type:** Inter with tabular figures and JetBrains Mono, self-hosted, behind `Panel::font(..)`. Body text is 14/20 px, the registry's `text-sm`; small 12/16; section titles 16/24 semibold; page titles 24/32 semibold (20/28 on a phone); stat values 30/36.
- **Shape and motion:** the registry's `--radius` and its scale; hairlines separate content and shadows mark floating surfaces; 100–220 ms, off under `prefers-reduced-motion`.
- **Density:** `Panel::density(..)`, `Density::Comfortable` by default and `Density::Compact` as the option, one set of token overrides. On a coarse pointer every control and hit area is at least 44 px whatever the density, and nothing is under 24 px.

**Layout.**
- **Container first.** Every content region is a container, and what it holds responds to its width through container queries. Window breakpoints are for the shell alone: the sidebar, the top bar and the page's padding. No JavaScript copy of a breakpoint.
- **Columns in the schema by container size:** `Responsive<T>` keyed by `ContainerSize` (Tailwind's container sizes) replaces `Breakpoints<T>`. A bare `columns(n)` gives `n` columns once each keeps 14 rem, resolved in Rust into steps.
- **The shell:** a full top bar (the sidebar toggle, breadcrumbs, search with its `⌘K` hint, notifications and the user menu), and a sidebar for navigation only, whose open or icon-rail state is shadcn's `sidebar_state` cookie, read on the server for the first paint.
- **Defaults (D39):** content width 1280 px (PNL-02); forms as sections in a main column and a 320 px aside, which sits beside the main column only when the form's own region holds both (LAY-01); the sidebar off-canvas below `lg` (PNL-03). They are schema values or tokens.
- **Lists:** cards on a phone, by priority (title, description, badge, meta); a one-row toolbar; filters behind a trigger that opens a popover, or a bottom sheet on a phone, with chips for the active ones, and the inline and aside layouts as opt-ins; bulk actions in a selection bar only while records are selected.
- **Overlays:** a modal is a centred dialog from `sm` and a bottom sheet below.

**Verification:** screenshots at 390, 768, 1024, 1280, 1440 and 1920 px in both themes, of every page kind, overlay and state, and layout assertions on every page: no overflow, no overlapping controls, no clipped text, touch targets of at least 44 px on touch and 24 px with a mouse, and aligned form rows.

### D54: The renderer on shadcn's UI SDK base

On 2026-12-05 the maintainer decided to move the renderer's primitives from shadcn on Base UI (`@base-ui/react`, style `base-nova`) to shadcn's UI SDK base: Vercel's UI SDK (`@ui-sdk/react` and `@ui-sdk/core`, [ui-sdk.dev](https://ui-sdk.dev), [vercel-labs/ui](https://github.com/vercel-labs/ui)), which shadcn CLI 4.24.0 ships as `--base ui-sdk` with the `ui-sdk-nova` style ([shadcn-ui/ui#12942](https://github.com/shadcn-ui/ui/pull/12942)). In the maintainer's words, "diem ko hop co the chap nhan duoc" (the downsides are acceptable).

The trade-offs accepted:
- **A beta:** `0.1.0-beta.24` on 2026-12-05, under Vercel's beta terms, whose APIs may change. Halogen pins the exact version and upgrades on purpose (P58 T58.1).
- **Heavier components:** select is about 47.6 kB gzip and combobox 50.7 kB in UI SDK's own budget, each with its core, against the shell's 130 kB budget. The budgets are measured again and rise only by the measured amount, with the reason (P58 T58.4).
- **CSS added at run time:** UI SDK takes the nonce from the `<meta property="csp-nonce">` that the panel's page already renders, and needs `style-src-attr 'unsafe-inline'` only for server-rendered pages, which Halogen doesn't have. The policy keeps its directives (P46), with no new `'unsafe-inline'` (P58 T58.2).
- **Toasts redone:** wave I had just moved them to Base UI (P44 T44.7); they move again.

Why: one library of tested behaviors under every primitive, in the top layer without portals or providers, which also covers what later phases would otherwise take from other libraries or build by hand (a command palette, keyboard shortcuts, a date picker, time input, color picker, tree, OTP input, image cropper and resizable panes), and an agent bridge on the same components for the AI phases. The research is `roadmap/research/ui-sdk-2026-12-05.md`.

The switch is one clean rewrite, and these rules bind P58:
- **One base only.** Every primitive comes from shadcn's ui-sdk base and UI SDK: no mix of Base UI and UI SDK, no compatibility wrapper, no adapter that keeps an old component API alive, and no fallback to Base UI where UI SDK lacks something.
- **Rewrite, don't patch.** The shadcn CLI regenerates every `components/ui/**` file on the ui-sdk base, and each Halogen component that uses them (fields, tables, actions, toasts, the command palette, the layouts) is rewritten to UI SDK's documented API, with no shimmed props.
- **Superseded code goes in the same phase (D36):** `@base-ui/react`, `cmdk`, `tinykeys` and any other library UI SDK replaces, with their code, CSS selectors, tests, docs and dependencies.
- **A genuine gap is decided, never hidden.** Where UI SDK lacks something Halogen needs, P58's spec names the gap and decides it: the standard way to fill it, or an issue on vercel-labs/ui. The old library never stays silently.
- **CSP the documented way:** UI SDK's `csp-nonce` meta, or its constructed style sheets, with every changed directive written down and why, and no blanket `'unsafe-inline'`.
- **No feature flag and no dual path:** P58 lands the switch whole.

It supersedes the choice of Base UI for the primitives (the base under P44's components, and its T44.7 toasts) and cmdk under P42's command palette. The design system (D45) is applied on the new components. The phase is P58, after wave J and before wave K, so waves K–S build on the new base.

UI SDK's agent bridge (`createAgent`, `agentTools`, WebMCP's `registerTools`, `allow`, and the `data-agent-confirm`, `data-agent-hidden` and `data-agent-secret` marks) comes after v1, with P55 and P56 (D53).

## Framework gaps

### D38: Halogen owns what the framework lacks

When Halogen needs something laravel-rust lacks:
- **Halogen can implement it correctly with laravel-rust's public API,** with no internals (`#[doc(hidden)]` or `__`-prefixed items) and no hacks: Halogen ships its own implementation, and it is permanent, not a stopgap. It is designed, documented and tested as Halogen's own, with no plan to delete it when the framework adds something similar; moving onto a framework facility later is an ordinary change, decided on its merits, after which D36 removes Halogen's.
- **It can't be done cleanly:** the work that needs it is `blocked` on its ask, and the gate waits with it unless the maintainer accepts the gap as a documented limitation.
- **Only bug fixes go upstream.** Halogen opens a pull request on `laravel/rust-framework` only when the ask is shaped as a bug fix: a failing test on `0.x` that the change makes pass, about correctness, performance or security. It searches the open and closed pull requests first, and words the pull request as any laravel-rust user's problem, never naming admin panels, Halogen or Filament. Features and new public APIs aren't asked for, and an ask that upstream closed isn't asked again.
- **The framework's maintainers' own work is used once it ships.** Where they build a facility themselves (MCP in #321, the AI SDK in #909, translations in #309), the phase that needs it checks its state when the phase starts and builds on it if it has shipped.

The phase that needs something applies the rule when its task starts, against the laravel-rust versions CI tests, and records which case holds in the ask's row of the roadmap's Upstream table. D17 (localization), D19 (soft deletes) and D29 (Precognition) follow it.

Why: laravel-rust has turned GitHub issues off, and its maintainers closed 322 outside pull requests without merging them between 2026-12-05 and 2026-12-08, Halogen's #683, #684, #687 and #690 among them. The outside pull requests they merge are bug, performance and security fixes, often after a failing test is confirmed; features come from the maintainers themselves (AI in #909, MCP in #320–#322, translations in #309). An ask that waits for an outside feature pull request would wait indefinitely, and the gate with it.

The maintainer decided this on 2026-12-09. It replaces the rule of 2026-12-04 (the v1 audit's open decision 14), under which every ask went upstream first as an issue and a pull request, and Halogen's own implementation was deleted once the framework's landed.

### D17: Localization

Halogen owns a message-key contract: an embedded `en` catalog, host overrides, and a locale resolved per request. Halogen ships English only (the maintainer's decision of 2026-12-04): it bundles no other catalog. Its layouts support right-to-left languages, and its numbers, money, dates and times follow a configurable locale, as Filament's cross-language specification requires (D55, P35 T35.6–T35.7). Hosts translate Halogen's messages through overrides and their own labels through catalogs of their own (P35 T35.4). laravel-rust has no translation module. Taylor Otwell's prototype of one is open upstream (#309, U7); Halogen's catalogs are its own (D38), with a host API kept close to #309's.

### D19: Soft deletes

Halogen's soft deletes are an opt-in of its own (`soft_deletes = Post::deleted_at`, P37), built on the model's typed update and an `is_null` filter, all public API. laravel-rust's models have none, and upstream closed the pull requests that added them (#387, #399, #578, U6), so Halogen's are permanent (D38).
