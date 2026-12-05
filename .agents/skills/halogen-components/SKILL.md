---
name: halogen-components
description: Adds or changes Halogen form fields, layouts, table columns, filters, entries, actions and resource features end to end — the typed Rust builder bound to model columns, the schema it emits, its validation, the React renderer on shadcn's ui-sdk base, its place in the demo, its tests and its docs. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A component is one feature across five layers: the Rust builder, the schema it emits, the React renderer, its place in the reference app, and its tests and docs. A change to one layer changes the others in the same commit.

## Where a component lives

| Layer | Location |
|---|---|
| Rust builder | `crates/halogen/src/form/fields/<name>.rs`, `form/layouts/`, `table/columns/`, `table/filters/`, `entries/` and `action/` |
| Schema | `crates/halogen-schema/src/components/<name>.rs` for a field, layout, entry or column; `Filter` in `lib.rs` and the actions in `action.rs` |
| TypeScript types | `packages/react/src/types/schema.gen.ts`, which `cargo test -p halogen-schema` writes from the schema |
| React renderer | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions}/<kebab-name>.tsx` |
| Messages | `crates/halogen/resources/lang/en.json`, for every text the builder or the renderer shows |
| Schema corpus | `crates/halogen/tests/corpus.rs`, which renders every built-in from the real builders (D31) |
| Reference app | `examples/demo/src/admin/**`, its tests in the domain area, and the coverage map in `examples/demo/README.md` |
| Compile-fail tests | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs` |
| User docs | The page of `crates/halogen/docs/` that the feature belongs to |

## The Rust builder

- **Bind to typed columns, never strings.** A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts: `Text`, `Boolean`, `DateTime`, `Numeric` and the other traits of `crates/halogen/src/model_column.rs`. `halogen` builds without a database driver, so it can't name `laravel::model::Column`; the host's `halogen::columns!(Post);` line implements `ModelColumn` for the model's columns. Give each bound trait you add `#[diagnostic::on_unimplemented]`, so that a mismatch fails to compile with a message that names the fix.
- **Relations are typed too (D21).** A read goes through the relation, as in `TextColumn::relationship(Post::user, User::name)`; a written foreign key keeps the column, as in `Select::relationship(Post::user_id, User::name)`.
- **Modifiers take `self` and return `Self`,** with Filament 6.x names in Rust form (`AGENTS.md`, Names): `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when`, `searchable`, `sortable`.
- **Enum metadata comes from derives.** A builder that maps an enum's values, such as `colors`, `icons` or `descriptions`, takes a list of pairs. The host's enum gives it through `Stage::colors()`, `Stage::icons()` and `Visibility::descriptions()`, which `#[derive(HasColor, HasIcon, HasDescription)]` provides (the derives in `crates/halogen-macros/src/options.rs`, the traits in `crates/halogen/src/options.rs`). Rust has no specialization, so a builder never reads the traits itself.
- **Validation:** a field contributes `laravel::validation::Rule`s for its column, and client hints (`required`, `maxLength`) in the schema. The server is the source of truth; the hints are UX only.
- **Writing:** a field's input decodes through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column's type to the JSON it reads and encodes it back for `halogen::testing::FormData`. A column type without an impl fails to compile at the field.
- **Labels can't be empty.** The panel's boot check rejects an empty label, naming the resource and the control (D37).
- **Key bindings are typed.** An action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string. The schema carries them as one string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it is, and the boot check refuses a binding that clashes or that UI SDK can't match (`crates/halogen/src/action/key_binding.rs`).
- **A heavy dependency goes behind a default-on cargo feature** of `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do, and CI's `--no-default-features` clippy run keeps the crate building without it.
- **No string-typed escape hatch** for what the type system can express, and no framework internals (`writing-laravel-rust-packages`).

## The schema

- A built-in has its own module in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. Add its `mod` and `pub use` lines and its `BuiltinComponent` or `BuiltinColumn` variant in `components/mod.rs`, and its types to `declare!` in `typescript.rs`.
- A builder builds its typed built-in (`schema::TextInput`, `schema::TextColumn`) and converts it into the open `Component` or `Column`. A filter returns a `Filter`, whose `component` names its renderer.
- Keys are camelCase with Filament's names. Add the built-in's cases to `crates/halogen/tests/corpus.rs`. The corpus of a released schema version is frozen (`crates/halogen-schema/src/corpus.rs`), so renaming or removing a key breaks it, while an optional key adds cases in a file of their own.

## The React renderer

- Props are the generated schema type (`src/types/schema.gen.ts`), never a hand-written duplicate.
- A field exports `<Name>Field`, a controlled component over `FieldProps` (`component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error`, `disabled`) that writes the JSON value the server receives. It renders `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, with the `error` that the form store passes it. `initialValue` in `lib/form-store.ts` gives the value it starts with, and `fields/fields.test.tsx` covers its `value` and `onChange`.
- `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter needs its case in `filters/table-filters.tsx` by hand: an unknown one renders nothing.
- Build from the primitives in `src/components/ui`, shadcn's ui-sdk files on UI SDK, through their documented API: read the component's page in `node_modules/@ui-sdk/react/docs/components/` before using a prop the shadcn file doesn't use, and take behavior UI SDK provides, such as a combobox's chips or free values, rather than handling keys by hand. Label every control, keep it keyboard-accessible, and use the theme's CSS variables in light and dark mode. `halogen-frontend` has the stack, UI SDK's conventions (composition with `render`, the top layer, state attributes, logical sides), the toasts and shortcuts, code splitting and the build.

## Placing the feature in the demo

The demo is The Forge, the reference app (`AGENTS.md`, Demo). A feature lands where the magazine needs it.

1. Read the coverage map in `examples/demo/README.md`. A planned feature already has its row; otherwise find the model whose job needs it: a moderation queue for tabs with counts, a venue for a map, a subscriber list for a large table.
2. Use an existing column when it fits. Add one only when the domain needs it, with a doc comment that says what it means to the magazine, in its table's `create` migration, its factory and the seed. The migrations stay one per table until launch, so a column needs no `add_*` migration (D36).
3. A denial comes from a role in `Role` and its policy, or from a rule on the record.
4. Write the phase spec's acceptance and demo lines against that place, and update the map's row (feature, place, why, docs link) in the same commit.
5. When no place is honest, list the feature under the map's "Not placed" and cover it with crate tests.

Shared `mod.rs` and panel files take appended lines only, so that parallel lanes merge cleanly.

## Resources

- A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table` and optional functions such as `query`, `rules`, `infolist`, `record_actions` and `relation_managers` (`examples/demo/src/admin/resources/*.rs`). `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by type, `.resource::<PostResource>()`.
- The macro, in `crates/halogen-macros/src/resource.rs`, generates the `halogen::Resource<U>` impl and the typed write path: one call of the model's setter per form column, so the model's hooks and events run.
- Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone. A type or function that only generated code calls goes there, never in the crate root or a builder module, so that the API hosts name stays small.
- The macro also generates `doctor`, which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`crates/halogen/src/console/doctor.rs`). A feature that needs an index, a unique constraint or a column's nullability to work at scale gets its check there, so that the doctor flags a table that lacks it.
- Every read and write checks the policy's `view_any`, `view`, `create`, `update` or `delete`, called as a `laravel::auth::Ability`, within the resource's `query` scope.
- Sort, search and filter names come from the builders' whitelist, never from the request as is.
- Records reach the browser projected to the route key, the title attribute and the table's columns or the form's fields, without password values (D11). `without_projection` opts out.
- Keys parse as the model's route key type (`RouteModel::Key`), and a bad key is a 404.

## Lane checklist

1. A feature test in the demo, in the tests of the domain area where the coverage map places the feature: write through the panel's routes and assert the database and the error bag (`testing-halogen`).
2. A `trybuild` compile-fail case for each type bound.
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then commit the regenerated `schema.gen.ts` and corpus files.
4. `npm --prefix packages/react run check`, `types:check`, `test` and `build`, then commit `crates/halogen/dist` and the demo's theme.
5. An E2E step in the demo when the behaviour is visual (`testing-halogen`).
6. Docs: rewrite the user docs page or pages that the feature belongs to, whole, as `AGENTS.md` (User docs and skills) has it.
