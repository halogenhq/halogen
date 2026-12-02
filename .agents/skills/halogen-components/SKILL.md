---
name: halogen-components
description: Adds or changes Halogen form fields, table columns, filters and resources end to end — typed Rust builder bound to model columns, schema output, validation rules, React component, demo usage and tests. Use for any roadmap lane that adds a field, column, filter, action or resource feature (P3, P4, P6–P9).
---

# Building Halogen Components

A component exists in four places. Every one must change together.

| Layer | Location | Notes |
|---|---|---|
| Rust builder | `crates/halogen/src/form/fields/<name>.rs`, `table/columns/<name>.rs`, `table/filters/<name>.rs` | Filament-style API with Rust casing: `TextInput::new(Post::title).required().max_length(255)` |
| Schema | `crates/halogen-schema/src/components/<name>.rs`: one module per built-in, with its typed props, `builtin!(Name);` and its round-trip tests. Add the `mod`/`pub use` lines and the `BuiltinComponent` variant in `components/mod.rs`, and the types to `declare!` in `typescript.rs`. A field builds its typed built-in (`schema::TextInput`, a `BuiltinComponent` variant) and converts it into the open `Component`; columns and filters return a `Column` or `Filter` | camelCase keys with Filament's names (`AGENTS.md`). Adding an optional key is fine. Renaming or removing one is a breaking change to schema `v`. |
| React | `packages/react/src/components/{fields,columns,filters}/<kebab-name>.tsx` | Named exports only. A field exports `<Name>Field` and `transform`. `form-renderer.tsx` narrows with `isBuiltin` and switches on `component`, so `tsc` flags a new built-in until it has a case there |
| Demo and tests | `examples/demo/src/admin/resources/*.rs`, `examples/demo/tests/*.rs`, `crates/halogen/tests/ui/*.rs` (trybuild) | Lines in the shared demo and test files are append-only |

## Rust builder rules

- **Bind fields to typed columns**, not strings: `new<M>(column: Column<M, T>)`, with a trait bound that encodes what the field accepts (text, `bool`, `Timestamp`, numeric, `Option<_>`). A mismatch must fail to compile with a readable message. Use `#[diagnostic::on_unimplemented]` on the bound trait.
- **Modifiers take `self` and return `Self`.**
  - Names follow Filament: `label`, `placeholder`, `helper_text`, `required`, `hidden_on`, `visible_when`, `column_span`, `searchable`, `sortable`, `toggleable`.
  - Predicates are named `is_*`. Opt-outs are named `without_*`.
- **Validation:** the field contributes `laravel::validation::Rule`s for its column, plus client hints (`required`, `maxLength`, …) in the schema. The server is the source of truth; hints are UX only.
- **No string-typed escape hatches** for things the type system can express. No `#[doc(hidden)]` framework APIs (see `writing-laravel-rust-packages`).

## React component rules

- Props are the generated schema type for that component (from `src/types/schema.gen.ts`). Never hand-write a duplicate type.
- Build from shadcn primitives in `src/components/ui`.
  - They use Base UI, so composition goes through the `render` prop (`<Button render={<Link href=… />} />`), not `asChild`.
  - Add missing primitives with `npx shadcn@4.23.1 add <name>`.
- Use `Field`, `FieldLabel`, `FieldError` and `FieldDescription`. Show `errors[name]` from the Inertia `<Form>` render props.
- Support dark mode (use the CSS variables, no hard-coded colors) and keyboard access. Label every control.
- Wire values are JSON. Dates are ISO strings. Booleans are real booleans; transform checkbox `"on"` values.

## Tests (each lane)

1. A feature test in `examples/demo`. Create and update through the panel route, and assert the database and the error bag.
2. A `trybuild` compile-fail case for the type bound.
3. `npm --prefix packages/react run types:check && npm --prefix packages/react run build`, then commit `crates/halogen/dist`.
4. If behaviour is visual, an E2E step in the demo on port 8001+ (see `testing-halogen`).

## Resources

- Until P2 lands, resources implement `halogen::Resource<U>` by hand (see `examples/demo/src/admin/resources/users.rs`). After P2 they use `#[halogen::resource(model = …, policy = …)]`.
- Every write checks a policy: `create`, `update` or `delete` through `BoxAbility`/`BoxRecordAbility`.
- Sort, search and filter column names are whitelisted from the builder, never taken from the request as-is.
- Keys are parsed with `Model::Key`. A bad key is a 404.
