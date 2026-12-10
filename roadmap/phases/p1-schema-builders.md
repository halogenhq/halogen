# P1: Schema crate, TypeScript generation, builder core

- **Milestone:** M1
- **Status:** done (2026-12-02)
- **Depends on:** P0 (decisions D1–D3, the demo app)
- **Effort:** 5–7 d
- **Branch:** `phase/P1`
- **Mode:** wave 1 is T1.1 alone (the schema types). Wave 2 runs T1.2 and T1.3 in parallel; both consume the merged schema types.

## Goal

Replace the hand-written `json!` schema with typed, versioned schema types that generate TypeScript. Add `Form<M>` / `Table<M>` builders whose fields are bound to typed model columns, so a wrong column type fails to compile. Scaffold every v0.1 field, column and filter module so that P3 and P4 lanes only fill in their own files.

## Wave 1

### T1.1 `halogen-schema` v1 types and TS generation (lane A): done

- **Owns:** `crates/halogen-schema/**`, `packages/react/src/types/schema.gen.ts`, a generation script (`cargo test -p halogen-schema` writes or checks the TS file)
- **Do:**
  - Define `VERSION = 1` and these serde types (camelCase, using the key names in `AGENTS.md`):
    - `Panel`, `Resource`, `Form`, `Table`, `Column`, `Filter`, `Action`;
    - `Component`, using the open model from D2;
    - `Expr`, a placeholder that is reserved for P7 but already shaped (`{ op, field, value }`).
  - Generate the TypeScript with the tool chosen in D1.
  - Add a test that fails when the generated file is stale.
- **Acceptance:**
  - The types round-trip through serde.
  - The generated TS compiles under `tsc --strict`.
  - The `v` field appears in every `Resource` payload.

## Wave 2

### T1.2 Builder core and typed columns (lane A2): done

- **Owns:** `crates/halogen/src/form/**`, `crates/halogen/src/table/**`, `crates/halogen/src/model_column.rs`, `crates/halogen/src/lib.rs` (exports), `examples/demo/src/models/**` (one `columns!` line per model), `examples/demo/src/admin/**`
- **Do:**
  - Write `Form<M>` and `Table<M>`. Components are trait objects; each produces a `halogen_schema::Component`, plus metadata (column name and rules) for the write path chosen in S4.
  - Bind fields to model columns through the S4 bridge (see `roadmap/spike/s4-typed-writes.md`, "Note for P1"), now `crates/halogen/src/model_column.rs`; the write path it serves is generated in `crates/halogen-macros/src/resource.rs`. `halogen` can't name `laravel::model::Column` because it has no `database` feature, so:
    - `halogen` defines `trait ModelColumn<M> { type Value; fn name(&self) -> &'static str; }`;
    - `halogen` exports a declarative macro `halogen::columns!(Post);` that expands in the host to `impl<T: 'static> ::halogen::ModelColumn<Post> for ::laravel::model::Column<Post, T>`.
    - Host apps write one `columns!` line per model, next to the model. `make:halogen-resource` emits it in P5, and `examples/demo` needs it for `User`.
  - Field bounds:
    - `TextInput::new(Post::title)` requires a text type;
    - `Toggle::new(Post::published)` requires `bool`;
    - `DateTimePicker` requires a `Timestamp`, optionally wrapped in `Option`.
  - Add common modifiers: `label`, `required`, `hidden_on`, `placeholder`, `helper_text`, `column_span`.
  - **Scaffold** these modules with a TODO-free minimal implementation, so P3 and P4 never edit the same file. Each module exists and is exported:
    - fields: `text_input`, `textarea`, `select`, `toggle`, `date_time_picker`, `relation` (`Select::relationship`)
    - columns: `text_column`, `badge_column`, `boolean_column`, `date_column`
    - filters: `ternary_filter`, `select_filter`
  - Add compile-fail tests (`trybuild`) for mismatched column types.
- **Acceptance:**
  - A hand-written `UserResource` in `examples/demo`, using `Form<User>` and `Table<User>` and no `json!`, passes the 13 admin tests.
  - The `trybuild` mismatch tests fail with a readable message.

### T1.3 React renderer on the generated types (lane B): done

- **Owns:**
  - `packages/react/src/types/index.ts`
  - `packages/react/src/components/form-renderer.tsx`
  - `packages/react/src/components/fields/*.tsx`: one file per scaffolded field, discovered with `import.meta.glob`, so there is no shared registry file
  - `packages/react/src/components/data-table.tsx`
- **Do:**
  - Switch to `schema.gen.ts`.
  - Add a component registry that resolves `component` names through `import.meta.glob('./fields/*.tsx')`, falling back to an "unknown component" notice.
  - Turn `resource-form.tsx` into a renderer over `Form.components`.
  - Apply D4: add `oxlint` and `oxfmt` dev dependencies and the npm scripts `lint`, `format` and `check`. Format the whole package once, and add `npm run check` to `.github/workflows/assets.yml`.
- **Acceptance:**
  - `types:check` and `build` pass.
  - The E2E flow from the spike still works on the demo app (port 8001+).

## Integration checks

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
npm --prefix packages/react run types:check && npm --prefix packages/react run build && git diff --exit-code crates/halogen/dist
```
