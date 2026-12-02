# Decisions

Each entry gives the context, the options, the choice and the reason. Supersede an entry with a new one; never edit a decision after the fact.

## D1: TypeScript generation (`ts-rs` or `specta`)

- **Status:** decided 2026-12-02 (P0/T0.3)
- **Context:** `halogen-schema` generates the TypeScript types that `@halogenhq/react` consumes. The types must match serde's JSON exactly and pass `tsc --strict`.
- **Options:**
  - `ts-rs` 12.0.1, the latest stable release;
  - `specta` 2.0.0-rc.28 with `specta-typescript` 0.0.15, `specta-serde` 0.0.15 and `specta-util` 0.0.15, the latest release;
  - `specta` 1.0.5, the only stable `specta` release (2023), as a baseline.
- **Method:** a throwaway scratch crate per tool, not committed. Each crate had the same serde types:
  - an open `Component { component: String, #[serde(flatten)] props: serde_json::Map<String, Value> }`;
  - `#[serde(tag = "op", rename_all = "camelCase")] enum Condition`, which is recursive through `All { conditions: Vec<Condition> }`;
  - `Option` fields with `default, skip_serializing_if = "Option::is_none"`, and one plain `Option` field;
  - `rename_all = "camelCase"` structs and a `BTreeMap<String, String>`;
  - `#[serde(tag = "component")] enum BuiltinComponent { TextInput(..), Select(..), Toggle(..) }`, the typed built-ins from D2;
  - `Toggle { #[serde(flatten)] base: FieldBase, #[serde(rename = "default")] .., #[serde(skip)] .. }`, where `FieldBase` has a `Vec` with `skip_serializing_if = "Vec::is_empty"`;
  - a `u64` pagination total.

  Each tool's output was checked with `tsc --strict` (TypeScript 5.9.3, the version `packages/react` uses, and 7.0.2) together with two more files:
  - a fixture, `const fixture: ResourceSchema = <serde_json output of a sample value>`, which proves that the types accept what serde actually emits;
  - a consumer that does exhaustive `switch`es with a `never` check on `op` and `component`, reads `props`, and uses `@ts-expect-error` on a component without `component`.
- **Results:**
  - **ts-rs 12.0.1** (`features = ["serde-json-impl"]`, `Config::from_env()` with `TS_RS_LARGE_INT=number`) passes `tsc --strict`. It writes one file per type with relative imports. `ResourceSchema::export_all(&cfg)` follows the dependencies, and `#[ts(export)]` exports on `cargo test`.

    ```ts
    export type Component = { component: string, } & ({ [key in string]: number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null });
    export type Condition = { "op": "equals", field: string, value: JsonValue, } | { "op": "notIn", field: string, values: Array<JsonValue>, } | { "op": "filled", field: string, } | { "op": "all", conditions: Array<Condition>, };
    export type TextInput = { name: string, label: string, placeholder?: string | null, maxLength?: number | null, visibleWhen?: Condition | null, isRequired: boolean, };
    export type Select = { name: string, label: string, options: { [key in string]: string }, placeholder?: string | null, };
    export type Toggle = { default: boolean, name: string, label: string, hiddenOn?: Array<string>, };
    export type BuiltinComponent = { "component": "TextInput" } & TextInput | { "component": "Select" } & Select | { "component": "Toggle" } & Toggle;
    export type ResourceSchema = { version: number, modelLabel: string, pluralModelLabel: string, navigationIcon?: string | null, navigationGroup: string | null, labels: { [key in string]: string }, form: Array<Component>, builtins: Array<BuiltinComponent>, total: number, };
    export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null; // serde_json/JsonValue.ts
    ```

  - **specta 2.0.0-rc.28** passes `tsc --strict` only after the `Remapper` workaround described under the problems below. `Types::default().register::<ResourceSchema>()` follows the dependencies, and `Typescript::default().export_to(file, &types, specta_serde::Format)` writes a single file. Its output, with doc comments trimmed:

    ```ts
    export type BuiltinComponent = { component: "TextInput", } & TextInput | { component: "Select", } & Select | { component: "Toggle", } & Toggle;
    export type Component = { component: string, } & { [key in string]: Value };
    export type Condition = { op: "equals"; field: string; value: Value } | { op: "notIn"; field: string; values: Value[] } | { op: "filled"; field: string } | { op: "all"; conditions: Condition[] };
    export type FieldBase = { name: string, label: string, hiddenOn?: string[], };
    export type ResourceSchema = { version: number, modelLabel: string, pluralModelLabel: string, navigationIcon?: string | null, navigationGroup: string | null, labels: { [key in string]: string }, form: Component[], builtins: BuiltinComponent[], total: number, };
    export type Select = { name: string, label: string, options: { [key in string]: string }, placeholder?: string | null, };
    export type TextInput = { name: string, label: string, placeholder?: string | null, maxLength?: number | null, visibleWhen?: Condition | null, isRequired: boolean, };
    export type Toggle = { default: boolean, } & FieldBase;
    export type Value = null | boolean | number | string | Value[] | { [key in string]: Value };
    ```

  - **specta 1.0.5** fails `tsc --strict`. It emits `serde_json::Value` as `any`, for example `Component = ({ [key: string]: any }) & { component: string }`. It also emits `hiddenOn: string[]`, ignoring `skip_serializing_if` on a non-`Option` field, so the fixture fails with `Property 'hiddenOn' is missing`.
- **Problems found:**
  - **ts-rs:**
    - By default `u64` and `i64` become `bigint`, but serde_json writes numbers, so the fixture fails with `Type 'number' is not assignable to type 'bigint'`. The fix is `Config::with_large_int("number")` or `TS_RS_LARGE_INT=number` for the whole export, or `#[ts(type = "number")]` on a single field.
    - `Option` with `skip_serializing_if` becomes `?: T | null`. That is accurate for input, because `default` accepts `null`, but it is wider than the output.
    - A flattened `Map` inlines the whole `JsonValue` union.
    - Output is one file per type, so the renderer needs an index file.
  - **specta 2:**
    - It has no stable release: 28 release candidates, and its companion crates are at 0.0.x, so the API can break between them.
    - `serde_json::Value` cannot be exported by default. `specta-typescript` rejects the `i64` and `u64` inside `serde_json::Number` ("Specta forbids exporting BigInt-style types"), and `#[specta(type = specta_typescript::Number)]` cannot reach a foreign type. The only fix is `specta_util::Remapper::new().dangerous_bigints_as_number()`, which turns off the guard for every type, so the schema's `u64` fields lose it too.
    - `serde_json::Value` is exported under the global name `Value`.
  - **specta 1:** it emits `any` and wrong optionality, as shown above. It also does not collect dependencies, so every type has to be listed by hand.
  - **Both tools** handled the other shapes the same way:
    - the internally tagged unions are discriminated and exhaustive;
    - `rename_all`, `rename`, `skip` and `flatten` of a struct are respected;
    - a `BTreeMap<String, String>` becomes `{ [key in string]: string }`;
    - the recursive `Condition` is supported.
- **Choice:** `ts-rs` 12, with `serde-json-impl` and large integers exported as `number`. Prefer `u32` for counts and use `#[ts(type = "number")]` only where a 64-bit value is unavoidable. Wire the export into a test so that CI can fail when the generated files drift from the Rust types.
- **Reason:**
  - It is a stable release.
  - It produced correct strict types for every planned shape, including `serde_json::Value` in the open component (D2), without turning off a safety check for the whole schema.
  - Its `cargo test` export fits the existing Rust test workflow.
  - specta 2's output is slightly nicer, being a single file that references `FieldBase`. That does not outweigh a release-candidate dependency chain and a global lossy remap.
- **The D2 union is hand-written, not generated.** The spike exported `BuiltinComponent` and the open `Component` as separate types, and neither tool emits "built-ins plus a fallback" as one type. Writing `type AnyComponent = BuiltinComponent | UnknownComponent`, where `UnknownComponent = { component: string } & { [key in string]: JsonValue }`, breaks narrowing: after `c.component === "TextInput"` the fallback member stays in the union, so `c.isRequired` is `JsonValue` (`tsc --strict` 5.9.3: ``Type 'JsonValue' is not assignable to type 'boolean'``). So `@halogenhq/react` hand-writes `AnyComponent` and an `isBuiltin(c): c is BuiltinComponent` guard that checks `c.component` against the set of built-in names. Renderers call the guard first and then `switch` on `component`, which narrows exhaustively with a `never` check. Both shapes were checked with `tsc --strict`. P1 owns the hand-written file next to the generated types.

## D2: Component model

- **Status:** decided 2026-12-02
- **Context:** plugins and third-party fields must be able to add components without forking the schema crate.
- **Options:** a closed `enum Component`, or an open `{ component: string, ...props }` object.
- **Choice:** the open model. Built-in components are typed structs that convert into `Component { component, props }`. On the TypeScript side, built-ins form a discriminated union, plus an `UnknownComponent` fallback for plugins.
- **Reason:** extensibility is a core promise, "plugins must not break across majors".

## D3: User type in `#[halogen::resource]`

- **Status:** decided 2026-12-02
- **Choice:** `#[halogen::resource(model = Post, policy = PostPolicy, user = User)]`, where `user` defaults to `crate::models::User`.
- **Reason:** that default matches the Laravel for Rust skeleton, where the user model is `src/models/user.rs`, and an app with a different user type can still override it.

## D4: Frontend lint and format

- **Status:** decided 2026-12-02
- **Options:** Prettier with ESLint, or Oxc (`oxlint` and `oxfmt`, which the Laravel for Rust skeleton runs through `vp check`).
- **Choice:** Oxc. `packages/react` uses `oxlint` and `oxfmt` directly, with npm scripts `lint`, `format` and `check`. Generated shadcn files in `src/components/ui` are formatted too.
- **Reason:** it matches the framework's own tooling and is fast. `packages/react` uses stock Vite, so it calls the Oxc tools directly rather than through vite-plus.

## D5: v0.1.0 release date

- **Status:** decided 2026-12-02
- **Choice:** target **2027-01-12**, with 2027-01-05 as a stretch date. Scope is fixed to M1 (lean); cut from the bottom rather than slip.

## D6: Naming conventions

- **Status:** decided 2026-12-02
- **Rule:** Halogen is a Laravel for Rust package. When conventions disagree, follow this order:
  1. Rust API Guidelines, for Rust code.
  2. Laravel for Rust docs and skeleton.
  3. The official Laravel React starter kit and shadcn, for frontend files.
  4. Filament, for admin-panel concepts and schema keys.
- **Evidence:**
  - laravel-rust 0.1.2 docs render `Posts/Show`, `Users/Index`, `Dashboard` and `auth/Login`, and the skeleton has `pages/Welcome.tsx` and `pages/Error.tsx`.
  - The Laravel React starter kit has `components/app-sidebar.tsx`, `layouts/app-layout.tsx`, `hooks/use-flash-toast.ts` (flash key `toast`, shaped `{ type, message }`) and `types/global.d.ts`.
  - shadcn uses kebab-case files with named exports.

| Area | Convention | Example |
|---|---|---|
| Crates, packages | kebab-case, prefixed with `halogen` | `halogen-schema`, `halogen-demo`, `@halogenhq/react` |
| Rust modules and files | snake_case | `redirect_if_authenticated.rs`, `field_options.rs` |
| Rust types and traits | UpperCamelCase, Filament nouns | `Panel`, `Resource`, `TextInput`, `TableQuery`, `BoxAbility` |
| Rust functions and methods | snake_case verbs. Predicates start with `is_`, `has_`, `can_` or `should_`. Builder modifiers are named after Filament methods in snake_case. Opt-outs start with `without_`. No `get_` prefix. | `new`, `max_length`, `hidden_on`, `can_view_any`, `without_login` |
| Rust constants and statics | SCREAMING_SNAKE_CASE | `LOGIN_LIMIT`, `VERSION` |
| Handler actions | Laravel resource verbs | `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`; auth: `show_login`, `login`, `logout` |
| Middleware | Framework names | `HandleInertiaRequests`, `Authenticate`, `RedirectIfAuthenticated` |
| Console commands | `make:*` generators, `halogen:*` package tasks | `make:admin-resource`, `halogen:install` |
| Views, assets, session | lowercase namespace | `halogen::app`, `/vendor/halogen/*`, `url.intended` |
| URLs | Laravel resource routes, kebab-case segments, plural resource slugs | `/admin/users/create`, `/admin/users/{key}/edit`, `/admin/posts/bulk-deletions` |
| Query string | snake_case (Laravel and JSON:API style) | `search`, `sort=-name`, `filter[verified]=1`, `page`, `per_page` |
| Halogen JSON (schema and props) | camelCase, using Filament's property names | `modelLabel`, `pluralModelLabel`, `navigationIcon`, `recordTitleAttribute`, `recordRouteKeyName`, `canCreate`, `hiddenOn` |
| Record attributes | The column names as stored (snake_case) | `created_at`, `email_verified_at` |
| Framework-owned JSON | Unchanged from laravel-rust | Paginator: `current_page`, `per_page`, `last_page`, `data`, `links` |
| Inertia components | PascalCase segments under `Halogen/` | `Halogen/Resources/Index`, `Halogen/Auth/Login`, `Halogen/Error` |
| React pages | PascalCase files matching the component | `pages/Resources/Index.tsx`, `pages/Auth/Login.tsx` |
| React components, layouts, hooks, lib | kebab-case files. Exports are PascalCase components or camelCase hooks. Named exports, except pages and layouts, which default-export. | `app-sidebar.tsx` → `AppSidebar`, `use-flash-toast.ts` → `useFlashToast` |
| TS types | PascalCase types in `types/*.ts`. `InertiaConfig` augmentation in `types/global.d.ts`. Generated file `types/schema.gen.ts`. | `SharedData`, `FlashToast`, `BreadcrumbItem` |
| CSS | `css/app.css`, with shadcn tokens as CSS variables | `--primary` |
| Env vars | SCREAMING_SNAKE_CASE, prefixed with `HALOGEN_` | `HALOGEN_DATABASE_URL` |
| Databases | snake_case | `halogen_demo` |
| Markdown files | lowercase kebab-case, except the conventional uppercase files (`README`, `CHANGELOG`, `LICENSE*`, `AGENTS`, `CLAUDE`, `SKILL`). IDs stay uppercase in prose. | `docs/roadmap/phases/p1-schema-builders.md`, `docs/spike/s4-typed-writes.md` |
| Roadmap IDs | Uppercase letter plus number | `P1`, `T1.2`, `D6`, `U2`, `S4` |
| Git branches | lowercase kebab-case | `phase/p1`, `phase/p1-t1.2`, `spike/week0` |
| Commits | Imperative subject line, about 72 characters at most | `Add the Select field` |

- **Known exception:** the laravel-rust docs write `auth/Login` with a lowercase `auth` directory. Halogen keeps PascalCase for every segment (`Halogen/Auth/Login`), following the skeleton skill's stated rule (`Posts/Index` → `pages/Posts/Index.tsx`).

## D7: Filament vocabulary, Rust and Laravel for Rust form

- **Status:** decided 2026-12-02. This refines D6.
- **Rule:**
  - Filament supplies the **vocabulary**: what things are called (`Panel`, `Resource`, `TextInput`, `TernaryFilter`, `BulkAction`, `required`, `max_length`, `hidden_on`, `searchable`, `relationship`, `recordTitleAttribute`).
  - Rust and Laravel for Rust supply the **form**: casing, constructors, types, file layout, commands.
  - When the two disagree, the form wins.
- **Consequences:**
  - **Constructors are `new`, not `make`:** `TextInput::new(Post::title)`, `Action::new("publish")`. The Rust API Guidelines (C-CTOR) and laravel-rust use `new`: the 0.1.2 docs have about 100 `::new(` calls and no `::make(`. Filament's `make` is a PHP idiom.
  - **Typed arguments replace Filament strings:**
    - `hidden_on(Operation::Edit)`, not `'edit'`;
    - `Select::relationship(Post::user_id, User::name)`, not `('user', 'name')`;
    - columns are typed `Model::field` constants, not strings.
  - **No `get_` prefix:** Filament's `getSlug()` becomes `slug()`.
  - **Package commands use the package prefix**, as Laravel packages do (`make:filament-resource`, `make:livewire`): `make:halogen-resource` and `halogen:install`. They replace `make:admin-resource`, which reads like an app command and could collide with one.

## D8: Public release gate

- **Status:** decided 2026-12-02, at the maintainer's direction.
- **Choice:** nothing is published (crates.io, npm) or pushed until the must-v1 feature set is complete and verified.
  - The must-v1 set is Filament-parity table stakes, defined by the parity research and the phases it adds.
  - The local `v0.1.0` tag marks the M1 milestone. It is not a release, and versions will be set at release time.
- **Reason:** a first public impression of an admin framework is set by completeness. An early partial release invites "not ready" judgments that are hard to undo.

## D9: Redo before features

- **Status:** decided 2026-12-02 (parity research, `docs/research/filament-parity-2026-12-02.md`)
- **Choice:**
  - R1–R4 run before any new feature phase.
  - In the P6/P7/P10 run, T7.3 waits for R4's form store.
  - T6.1 `NumberInput`, T6.5 `Password` and T6.6 `Placeholder` are superseded by R4 (TextInput on numeric columns, `revealable()`, `TextEntry`).
- **Reason:** the shipped code has security and contract defects, and every later phase builds on those files. Under D8, fixing them now costs nothing.

## D10: Vocabulary baseline is Filament 6.x

- **Status:** decided 2026-12-02
- **Choice:**
  - Halogen uses the Filament 6.x vocabulary and never ships a name that 5.x marks `@deprecated`.
  - Each phase spec is checked against the 6.x upgrade guide in `.claude/references/filament-6.x/docs/14-upgrade-guide.md`.
- **Reason:** 5.x deprecations are removed in 6.x, for example BadgeColumn, BooleanColumn, Placeholder, `actions`/`bulkActions`, and Action `form`. D7 takes the vocabulary from Filament, and renaming after v1 would break schema v1.

## D11: Browser payload projection

- **Status:** decided 2026-12-02
- **Choice:**
  - Records reach the browser projected to the declared columns and fields, the route key and the title. Opt out with `without_projection`.
  - The shared user is a typed `PanelUser`.
- **Reason:** this is stricter than Filament, which exposes whole models. Halogen knows the columns at compile time, and an SPA stores props in page JSON and browser history.

## D12: Secure defaults stricter than Filament

- **Status:** decided 2026-12-02
- **Choice:** these defaults are on, and none can be turned off in v1:
  - authorization per record for bulk actions, and inline edits check `update`;
  - encrypted history;
  - an install policy that fails closed outside `local`;
  - file-path and attachment tamper protection;
  - formula-injection protection on exports;
  - processing caps (500 repeater items / 500 builder items / 1,000 repeatable entries) and pagination enforcement;
  - a TOTP window of ±1 period;
  - dashboard filters are always validated.
- **Reason:** this matches or exceeds 6.x. Typed builders let Halogen enforce these at compile time or at boot.

## D13: Typed icons

- **Status:** decided 2026-12-02
- **Choice:** `halogen::Icon` is an enum of lucide names, generated as a ts-rs union. Icons are resolved through lucide `DynamicIcon` in code-split chunks.
- **Reason:** it removes the silent fallback to a four-icon map and keeps the initial-load budget.

## D14: Controlled form state

- **Status:** decided 2026-12-02
- **Choice:**
  - Forms use one Inertia `useForm` store with JSON values, switching to multipart only when files are pending.
  - Every field receives `{ value, onChange, onBlur, id, ariaDescribedBy, error, disabled }`. This is also the contract for plugin fields.
- **Reason:** reading values back from the DOM blocks repeaters, file uploads, dirty tracking and plugin fields.

## D15: Extension contract before the schema freeze

- **Status:** decided 2026-12-02
- **Choice:** P34 ships before P18:
  - custom pages: schema pages that need no Node, and host React pages loaded as a registered ES module;
  - custom field, column and entry components with ts-rs props.
  
  Zero Node stays the default.
- **Reason:** this is the ground Filament's `feat/inertia-pages` contests. That branch rejects resource pages and cannot generate types.

## D16: Release gate set (amends D8)

- **Status:** decided 2026-12-02
- **Choice:** publishing is gated on the must-v1 set listed in the roadmap README. should-v1 work goes into 1.x minors, and "later" items into the backlog.
- **Reason:** it makes D8 concrete, and it stops scope creep from blocking the release indefinitely.

## D17: Localization

- **Status:** decided 2026-12-02
- **Choice:**
  - Halogen owns a message-key contract, with an embedded `en` catalog and host overrides, and resolves the locale per request.
  - Other locales and RTL come in 1.x.
  - Request a translation module upstream (U7).
- **Reason:** laravel-rust has no translation module, and the message keys must exist before the schema freeze.

## D18: Charts

- **Status:** decided 2026-12-02
- **Choice:** vendor shadcn `chart.tsx` on Recharts.
- **Reason:** it matches the shadcn stack Halogen already uses.

## D19: Soft deletes

- **Status:** decided 2026-12-02
- **Choice:** Halogen provides an opt-in, `soft_deletes = Post::deleted_at`, until upstream U6 lands. After that it delegates to the framework.
- **Reason:** laravel-rust only has the `soft_deletes()` migration helper.

## D20: Version floors

- **Status:** decided 2026-12-02
- **Choice:**
  - Keep `laravel-rust = "0.1.2"` (caret) and revisit at publish.
  - Raise `@inertiajs/react` to `^3.11.0`.
- **Reason:**
  - Nothing Halogen uses changed between 0.1.2 and 0.1.4.
  - Inertia 3.9.1 fixed same-origin XSRF and the history-encryption IV.

## D21: Relationship form

- **Status:** decided 2026-12-02
- **Choice:**
  - Relationship fields, columns, entries and filters use the foreign-key form `(Post::user_id, User::name)`.
  - A relation-typed overload comes only after typed relations are verified to be nameable in the driver-free crate.
- **Reason:** it is one consistent typed form that already works.

## D22: Per-viewer table state

- **Status:** decided 2026-12-02
- **Choice:**
  - Shareable state stays in the URL: search, sort, filters, page and tab.
  - Column visibility and the last list query live in `localStorage`.
  - There is no server-side persistence in v1.
- **Reason:** the URL is already the single source of table state. `localStorage` suits conveniences that belong to one viewer.

## D23: Best of each, Rust-first (refines D7 and D10)

- **Status:** decided 2026-12-02, at the maintainer's direction.
- **Choice:**
  - Filament is a reference for feature coverage, and a source of names where familiarity helps. It is not a spec to clone.
  - Halogen takes the best idea from each source: Filament, React-Admin, Refine, Inertia 3, TanStack, shadcn, Laravel and laravel-rust.
  - Halogen prefers a Rust-first design wherever Rust, laravel-rust or a real SPA allows something better: compile-time guarantees, generated types, performance, async, queues and durable workflows, realtime, single-binary deploys.
  - Where a Halogen design is better than Filament's, Halogen keeps its own shape and name, and records why in the phase spec. D10 still forbids shipping names Filament has deprecated, so familiar names stay current.
- **Reason:** Halogen wins by being better, not by being a port. Copying a PHP/Livewire design forfeits what a typed, compiled, SPA-native stack makes possible.
