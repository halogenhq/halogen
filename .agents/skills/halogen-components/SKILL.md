---
name: halogen-components
description: Adds or changes Halogen form fields, table columns, filters and resources end to end — typed Rust builder bound to model columns, schema output, validation rules, React component, demo usage and tests. Use for any roadmap lane that adds a field, column, filter, action or resource feature (P3, P4, P6–P9).
---

# Building Halogen Components

A component exists in four places. Every one must change together.

| Layer | Location | Notes |
|---|---|---|
| Rust builder | `crates/halogen/src/form/fields/<name>.rs`, `table/columns/<name>.rs`, `table/filters/<name>.rs` | Filament-style API with Rust casing: `TextInput::new(Post::title).required().max_length(255)` |
| Schema | `crates/halogen-schema/src/components/<name>.rs`: one module per built-in, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. Add the `mod`/`pub use` lines and the `BuiltinComponent` or `BuiltinColumn` variant in `components/mod.rs`, and the types to `declare!` in `typescript.rs`. A field or column builds its typed built-in (`schema::TextInput`, `schema::TextColumn`) and converts it into the open `Component` or `Column`; filters return a `Filter` | camelCase keys with Filament's names (`AGENTS.md`). Adding an optional key is fine. Renaming or removing one is a breaking change to schema `v`. |
| React | `packages/react/src/components/{fields,columns,filters}/<kebab-name>.tsx` | Named exports only. A field exports `<Name>Field`, a controlled component over `FieldProps` (`value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error`, `disabled`), which writes the JSON value the server receives; `initialValue` in `lib/form-store.ts` gives the value it starts with, and its Vitest spec in `fields/fields.test.tsx` covers `value`/`onChange`. `form-renderer.tsx` and `columns/column-cell.tsx` narrow with `isBuiltin` and switch on `component`, so `tsc` flags a new built-in until it has a case there |
| Demo and tests | `examples/demo/src/admin/**`, the demo's tests for the domain area, `crates/halogen/tests/ui/*.rs` (trybuild) | The feature goes where the demo's domain needs it (below). Lines in shared `mod.rs` and panel files are append-only |

## Rust builder rules

- **Bind fields to typed columns**, not strings: `new<C: ModelColumn<M>>(column: C)`, with a bound on `C::Value` that encodes what the field accepts, such as `Text`, `Boolean`, `DateTime` or `Numeric` in `crates/halogen/src/model_column.rs`. `halogen` can't name `laravel::model::Column` (it builds without a database driver), so the host's `halogen::columns!(Post);` line implements `ModelColumn` for the model's columns. A mismatch must fail to compile with a readable message. Use `#[diagnostic::on_unimplemented]` on the bound trait.
- **Modifiers take `self` and return `Self`.**
  - Names follow Filament: `label`, `placeholder`, `helper_text`, `required`, `hidden_on`, `visible_when`, `column_span`, `searchable`, `sortable`, `toggleable`.
  - Predicates are named `is_*`. Opt-outs are named `without_*`.
- **Validation:** the field contributes `laravel::validation::Rule`s for its column, plus client hints (`required`, `maxLength`, …) in the schema. The server is the source of truth; hints are UX only.
- **Writing:** the input decodes through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column type to the type its JSON decodes into, and encodes that type back for `halogen::testing::FormData`. A column type without an impl fails to compile at the field.
- **No string-typed escape hatches** for things the type system can express. No `#[doc(hidden)]` framework APIs (see `writing-laravel-rust-packages`).

## React component rules

- Props are the generated schema type for that component (from `src/types/schema.gen.ts`). Never hand-write a duplicate type.
- Build from shadcn primitives in `src/components/ui`.
  - They use Base UI, so composition goes through the `render` prop (`<Button render={<Link href=… />} />`), not `asChild`.
  - Add missing primitives with `npx shadcn@4.23.1 add <name>`.
- Use `Field`, `FieldLabel`, `FieldError` and `FieldDescription`. Show `errors[name]` from the Inertia `<Form>` render props.
- Support dark mode (use the CSS variables, no hard-coded colors) and keyboard access. Label every control.
- Wire values are JSON. Dates are ISO strings. Booleans are real booleans; transform checkbox `"on"` values.

## Placing a feature in the demo

The demo is the reference app, The Forge: a software magazine with its newsroom, events and audience (P43). A feature lands in it the way a real app would use it.

1. Read the coverage map in `examples/demo/README.md` (until P43 lands, the one in `docs/roadmap/phases/p43-reference-demo-app.md`). A planned feature already has its row; otherwise find the model whose job needs it: a moderation queue for a tab with counts, a venue for a map, a subscriber list for a large table.
2. Use an existing column when it fits. Add a column only when the domain needs it, with a doc comment that says what it means to the magazine, and add it to its table's `create` migration, its factory and the seed. Once P43 has squashed the migrations to one per table, they stay so until launch: nothing is published, so no `add_*` migration is needed (D36).
3. A denial comes from a role in `Role` and its policy, or from a rule on the record, never from an email address.
4. Write the phase spec's acceptance and demo lines against that place, and update the map's row (feature, place, why) in the same commit.
5. If no place is honest, say so in the map's "Not placed" list and cover the feature with crate tests. Never add a model, field, column or resource only to show it.

## Tests (each lane)

1. A feature test in the demo, in the tests of the domain area where the feature lives. Create and update through the panel route, and assert the database and the error bag.
2. A `trybuild` compile-fail case for the type bound.
3. `npm --prefix packages/react run types:check && npm --prefix packages/react run build`, then commit `crates/halogen/dist`.
4. If behaviour is visual, an E2E step in the demo on port 8001+ (see `testing-halogen`).

## Resources

- Resources are an `impl` block with `form`, `table` and an optional `rules`, under `#[halogen::resource(model = …, policy = …)]` (see `examples/demo/src/admin/resources/*.rs`). The macro, in `crates/halogen-macros/src/resource.rs`, generates the `halogen::Resource<U>` impl and the typed write path: one call of the model's setter per form column, so hooks and events run.
- Every read and write checks the policy: `view_any`, `create`, `update` or `delete`, called as a `laravel::auth::Ability`.
- Sort, search and filter column names are whitelisted from the builder, never taken from the request as-is.
- Records reach the browser projected to the route key, the title attribute and the table's columns or the form's fields, without password values (D11). Opt out with `without_projection`.
- Keys are parsed as the model's route key type (`RouteModel::Key`). A bad key is a 404.
