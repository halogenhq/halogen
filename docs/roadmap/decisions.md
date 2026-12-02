# Decisions

This is the register of decisions in force. When a decision changes, its entry is rewritten; git history keeps earlier wording. IDs are stable, so docs and specs can cite them.

## Principles

### D23: Best of each, Rust-first

Filament is the reference for feature coverage and a source of familiar names. It is not a spec to clone. Halogen takes the best idea from each source: Filament, React-Admin, Refine, Inertia 3, TanStack, shadcn, Laravel and laravel-rust.

Wherever Rust, laravel-rust or a real SPA allows a better design, Halogen uses it. That covers compile-time guarantees, generated types, performance, async, queues and durable workflows, realtime, and single-binary deploys. When Halogen's design departs from Filament's, the phase spec says why. Halogen wins by being better, not by being a port.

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
| URLs | Laravel resource routes, kebab-case segments, plural slugs | `/admin/posts/{key}/edit`, `/admin/posts/bulk-deletions` |
| Query string | snake_case | `search`, `sort=-name`, `filter[verified]=1`, `page`, `per_page` |
| Halogen JSON | camelCase, Filament property names | `modelLabel`, `recordTitleAttribute`, `recordRouteKeyName` |
| Record attributes, framework JSON | Left as stored or as the framework emits them | `created_at`; paginator `current_page` |
| Inertia components, React pages | PascalCase under `Halogen/` | `Halogen/Resources/Index` → `pages/Resources/Index.tsx` |
| React components, layouts, hooks, lib | kebab-case files with named exports; pages and layouts default-export | `app-sidebar.tsx` → `AppSidebar` |
| TS types | `types/*.ts`, `types/global.d.ts`, generated `types/schema.gen.ts` | `SharedData`, `FlashToast` |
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

### D2: Open component model

Components are open `{ component, ...props }` objects, so plugins can add components without forking the schema crate. Built-ins are typed structs with a discriminated TypeScript union.

### D3: Resource user type

`#[halogen::resource(model, policy, user = User)]`. `user` defaults to `crate::models::User`, which matches the skeleton.

### D11: Browser payload projection

Records reach the browser projected to the declared columns and fields, the route key and the title. Opt out with `without_projection`. The shared user is a typed `PanelUser`.

This is stricter than Filament's whole-model exposure, which matters because an SPA keeps props in page JSON and in history.

### D13: Typed icons

`halogen::Icon` is an enum of lucide icon names, exported as a ts-rs union. Icons are resolved through lucide `DynamicIcon` in code-split chunks, which keeps the initial-load budget.

### D14: Controlled form state

One Inertia `useForm` store holds JSON values, switching to multipart only while files are pending. Every field takes `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`, and this is also the contract for plugin fields.

The previous approach read values back from the DOM, which blocks repeaters, uploads, dirty tracking and plugin fields.

### D15: Extension contract before the schema freeze

P34 ships before P18. It covers custom pages (schema pages that need no Node, and host React pages loaded as a registered ES module) and custom field, column and entry components with ts-rs props. No Node remains the default.

This is the ground Filament's `feat/inertia-pages` contests, and that branch can neither render resource pages nor generate types.

### D21: Relationship form

Relationship fields, columns, entries and filters use the foreign-key form `(Post::user_id, User::name)`. A relation-typed overload comes only once it is verified that typed relations can be named in the driver-free crate.

### D22: Table state

Shareable state lives in the URL: search, sort, filters, page and tab. Column visibility and the last list query are per-viewer conveniences and live in `localStorage`. There is no server-side persistence in v1.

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
- validated dashboard filters.

They match or exceed Filament 6.x, and typed builders let Halogen enforce them at compile time or at boot.

## Release

### D8: Release gate

Nothing is published to crates.io or npm until the must-v1 set (D16) is complete and verified.

The repository `halogenhq/halogen` is private until the launch, and all work lands through pull requests. Each phase branch passes the full checks locally, then is pushed and opened as a PR, which is merged into `main` straight away. For now, CI runs alongside the merge rather than gating it.

The local `v0.1.0` tag marks milestone M1. It is not a release, it is not pushed, and versions are set at release time.

A first public impression is set by completeness.

### D16: Must-v1 set

The must-v1 phases listed in `docs/roadmap/README.md` gate publishing. should-v1 work ships in 1.x minors, and "later" items go to the backlog. The parity research (`docs/research/filament-parity-2026-12-02.md`) defines the set.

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

## Frontend and tooling

### D4: Lint and format with Oxc

`packages/react` uses `oxlint` and `oxfmt` through the npm scripts `lint`, `format` and `check`. This matches the framework's own tooling.

### D18: Charts

Charts use shadcn `chart.tsx` vendored on top of Recharts.

### D20: Version floors

- `laravel-rust = "0.1.2"` (caret). Nothing Halogen uses changed through 0.1.4; revisit at publish.
- `@inertiajs/react ^3.11.0`, because 3.9.1 fixed same-origin XSRF and the history-encryption IV.

## Framework gaps

### D17: Localization

Halogen owns a message-key contract: an embedded `en` catalog, host overrides, and a locale resolved per request. Other locales and RTL come in 1.x. laravel-rust has no translation module; one is requested upstream as U7.

### D19: Soft deletes

Halogen offers an opt-in (`soft_deletes = Post::deleted_at`) until laravel-rust has model-level soft deletes (U6). After that, Halogen delegates to the framework.
