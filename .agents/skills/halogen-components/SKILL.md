---
name: halogen-components
description: Adds or changes Halogen form fields, layouts, table columns, filters, entries, actions and resource features end to end — the typed Rust builder bound to model columns, the schema it emits, its validation, the React renderer on UI SDK through shadcn's ui-sdk base, its place in the demo, its tests and its docs. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A Halogen component, whether a field, layout, column, filter, entry or action, is one feature that spans five layers: the typed Rust builder, the schema it emits, the React renderer, its place in the reference app, and its tests and docs. All five change together, in the same commit.

## Where each layer lives

| Layer | Location |
|---|---|
| Rust builder | `crates/halogen/src/form/fields/<name>.rs`, `form/layouts/`, `table/columns/`, `table/filters/`, `entries/`, `action/` |
| Schema | `crates/halogen-schema/src/components/<name>.rs` for a field, layout, entry or column; `Filter` in `lib.rs`; the actions in `action.rs` |
| TypeScript types | `packages/react/src/types/schema.gen.ts`, which `cargo test -p halogen-schema` writes from the schema |
| React renderer | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions}/<kebab-name>.tsx` |
| Messages | `crates/halogen/resources/lang/en.json`, for every text the builder or the renderer shows |
| Schema corpus | `crates/halogen/tests/corpus.rs`, which renders every built-in from the real builders (D31) |
| Reference app | `examples/demo/src/admin/**`, its tests in the domain area, and the coverage map in `examples/demo/README.md` |
| Compile-fail tests | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs` |
| User docs | The page of `crates/halogen/docs/` that the feature belongs to |

## The Rust builder

- **Typed columns, never strings.** A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts, through the traits of `crates/halogen/src/model_column.rs`: `Text`, `Boolean`, `DateTime`, `Numeric`, `Time`, `TextList` and the rest. The `halogen` crate builds without a database driver, so it can't name `laravel::model::Column`; the host's `halogen::columns!(Post);` implements `ModelColumn` for the model's columns. Each bound trait carries `#[diagnostic::on_unimplemented]`, so a mismatch fails to compile with a message that names the fix.
- **Typed relations (D21).** A read goes through the relation, as in `TextColumn::relationship(Meetup::venue, Venue::name)`. A written foreign key keeps its column, as in `Select::relationship(Post::user_id, User::name)`.
- **Modifiers** take `self` and return `Self`, with Filament 6.x names in Rust form (`AGENTS.md`, Names): `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when`, `searchable`, `sortable`.
- **Enum metadata comes from derives.** A builder that maps an enum's values, such as `colors`, `icons` or `descriptions`, takes a list of pairs. The host's enum supplies them as `Stage::colors()`, `Stage::icons()` or `Visibility::descriptions()`, which `#[derive(HasColor, HasIcon, HasDescription)]` gives it (the derives in `crates/halogen-macros/src/options.rs`, the traits in `crates/halogen/src/options.rs`). Rust has no specialization, so a builder never reads the traits itself.
- **Validation.** A field adds `laravel::validation::Rule`s for its column, and client hints such as `required` and `maxLength` to the schema. The server decides; the hints only help the user.
- **Writing.** A field's input decodes through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column's type to the JSON it reads and encodes it back for `halogen::testing::FormData`. A column type with no impl fails to compile at the field.
- **Labels.** The panel's boot check refuses an empty label, naming the resource and the control (D37).
- **Key bindings** are typed: an action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string. The schema carries an action's bindings as one string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it arrives. The boot check (`crates/halogen/src/action/key_binding.rs`) refuses a binding that two actions of one page share, that takes the panel's `mod+k`, `?` or a form's `mod+s`, that is a bare Enter, or that UI SDK can't match yet: `,`, `.` or `/` with Alt, and `,` or `.` with Shift (vercel-labs/ui#1974).
- **A heavy dependency** goes behind a default-on cargo feature of `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do. CI's `--no-default-features` clippy run keeps the crate building without it.
- **No escape hatches.** No string-typed API for what the type system can express, and no framework internals (`writing-laravel-rust-packages`).

## The schema

- A built-in has a module of its own in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. Register it in `components/mod.rs` (its `mod` and `pub use` lines, and its `BuiltinComponent` or `BuiltinColumn` variant) and its types in `declare!` in `typescript.rs`.
- A builder builds its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, and converts it into the open `Component` or `Column`. A filter returns a `Filter`, whose `component` names its renderer.
- Keys are camelCase, with Filament's names.
- Add the built-in's cases to `crates/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`crates/halogen-schema/src/corpus.rs`; v1 is), so renaming or removing a key breaks it, while an optional key adds its cases in a file of their own.

## The React renderer

- **Props** are the generated schema type from `src/types/schema.gen.ts`, never a hand-written copy.
- **A field** exports `<Name>Field`, a controlled component over `FieldProps` (`component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error`, `disabled`) that writes the JSON value the server reads. It renders `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, with the `error` that the form store passes it. `initialValue` in `lib/form-store.ts` gives the value it starts with.
- **Dispatch.** `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter needs its case in `filters/table-filters.tsx` by hand: an unknown one renders nothing.
- **Primitives.** Build from `src/components/ui`, shadcn's ui-sdk files over UI SDK, through UI SDK's documented API. Read the component's page in `packages/react/node_modules/@ui-sdk/react/docs/components/` before using a prop or part that the shadcn file doesn't already use, and never write UI SDK's API from memory. Take the behavior UI SDK provides rather than handling keys by hand: a list of tags is a multiple `Combobox` with chips and free values, options from the server load through `useAsyncOptions`, and a shortcut registers through `useKeyBindings`.
- **Accessibility.** Label every control and keep it usable by keyboard. A composition of UI SDK's parts follows its WAI-ARIA pattern, and its test runs `checkPattern` from `@ui-sdk/core/testing`. Any text the control announces comes from the catalog.
- **Styling.** Use the Precision tokens' utilities in light and dark mode, never a hard-coded value.
- `halogen-frontend` holds the rest: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), toasts and shortcuts, the Content Security Policy, code splitting and the build.

## Placing the feature in the demo

The demo is The Forge, the reference app (`AGENTS.md`, Demo), and a feature lands where the magazine needs it.

1. Read the coverage map in `examples/demo/README.md`. A planned feature already has its row under "Planned phases". Otherwise find the model whose work needs it: a moderation queue for tabs with counts, a venue for a map, a subscriber list for a large table.
2. Use an existing column when one fits. Add a column only when the domain needs it, with a doc comment that says what it means to the magazine, in its table's `create` migration, its factory and the seed. Migrations stay one per table until launch, so a column needs no `add_*` migration (D36).
3. A denial comes from a role of the `Role` enum and its policy, or from a rule on the record.
4. Write the phase spec's acceptance and demo lines against that place, and update the map's row (feature, place, why, docs link) in the same commit.
5. When no place is honest, list the feature under the map's "Not placed" and cover it with crate tests.

Shared `mod.rs` and panel files take appended lines only, so that parallel lanes merge cleanly.

## Resources

- **Declaration.** A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table` and optional functions such as `query`, `rules`, `infolist`, `record_actions` and `relation_managers` (`examples/demo/src/admin/resources/*.rs`). `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by type: `.resource::<PostResource>()`.
- **Generated code.** The macro (`crates/halogen-macros/src/resource.rs`) generates the `halogen::Resource<U>` impl and the typed write path, one call of the model's setter per form column, so the model's hooks and events run. Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone. A type or function that only generated code calls goes there, never in the crate root or a builder module, so the API that hosts name stays small.
- **The doctor.** The macro also generates `doctor`, which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`crates/halogen/src/console/doctor.rs`). A feature that needs an index, a unique constraint or a column's nullability to work at scale adds its check there, so the doctor flags a table that lacks it.
- **Authorization.** Every read and write checks the policy's `view_any`, `view`, `create`, `update` or `delete`, called as a `laravel::auth::Ability`, within the resource's `query` scope.
- **Input.** Sort, search and filter names come from the builders' whitelist, never from the request as it stands. Keys parse as the model's route key type (`RouteModel::Key`), and a bad key is a 404.
- **Projection.** Records reach the browser projected to the route key, the title attribute and the table's columns or the form's fields, without password values (D11). The macro's `without_projection` argument opts out.

## Lane checklist

1. A feature test in the demo, among the tests of the domain area where the coverage map places the feature: write through the panel's routes and assert the database and the error bag (`testing-halogen`).
2. A `trybuild` compile-fail case for each type bound.
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then commit the regenerated `schema.gen.ts` and corpus files.
4. `npm --prefix packages/react run check`, `types:check`, `test` and `build`, then commit `crates/halogen/dist` and the demo's theme. The renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field), and `src/corpus.test.tsx` renders its corpus cases under axe.
5. An E2E step in the demo when the behavior is visual (`testing-halogen`).
6. Docs: rewrite the user docs page or pages the feature belongs to, whole, as `AGENTS.md` (User docs and skills) has it.
