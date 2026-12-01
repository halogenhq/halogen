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
