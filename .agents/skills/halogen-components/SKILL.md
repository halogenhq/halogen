---
name: halogen-components
description: Adds or changes Halogen form fields, layouts, table columns, filters, entries, actions and resource features end to end — the typed Rust builder bound to model columns, the schema it emits, its validation, its framework-free logic and types in @halogenhq/core, its rendering in the React renderer on UI SDK through shadcn's ui-sdk base, the conformance corpus, its place in the demo, its tests and its docs — and where a host's custom component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A Halogen component, whether a field, layout, column, filter, entry or action, is one feature that spans the stack: the typed Rust builder, the schema it emits, the framework-free logic and types every renderer shares, its rendering in each renderer, its corpus cases, its place in the reference app, and its tests and docs. All of them change together, in the same commit.

The rule that decides where the frontend half goes is D57's: no UI framework outside a renderer. Types come from Rust; a rule over data lives in `@halogenhq/core`; only what renders lives in a renderer, and v1's only renderer is React (`packages/react`).

## Where each layer lives

| Layer | Location |
|---|---|
| Rust builder | `crates/halogen/src/form/fields/<name>.rs`, `form/layouts/`, `table/columns/`, `table/filters/`, `entries/`, `action/` |
| Schema | `crates/halogen-schema/src/components/<name>.rs` for a field, layout, entry or column; `Filter` in `lib.rs`; the actions in `action.rs`; a page's props in `props/` |
| TypeScript types | `packages/core/src/schema.gen.ts`, which `cargo test -p halogen-schema` writes from the schema |
| Framework-free logic | `packages/core/src/`: a condition in `expr.ts`, a value's encoding or decoding in `form-store.ts`, a format in `format.ts`, with its Vitest test beside it |
| Rendering | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions}/<kebab-name>.tsx` |
| Messages | `crates/halogen/resources/lang/en.json`, for every text the builder or the renderer shows |
| Schema corpus | `crates/halogen/tests/corpus.rs`, which writes every built-in from the real builders into `packages/conformance/corpus/v{VERSION}` (D31) |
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
- **Icons** are the schema's `Icon`, whose list `crates/halogen-schema/src/icon.rs` checks against the `lucide-static` release that `LUCIDE_VERSION` names, so every renderer's lucide package draws them.
- **Key bindings** are typed: an action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string. The schema carries an action's bindings as one string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it arrives. The boot check (`crates/halogen/src/action/key_binding.rs`) refuses a binding that two actions of one page share, that takes the panel's `mod+k`, `?` or a form's `mod+s`, that is a bare Enter, or that UI SDK can't match yet: `,`, `.` or `/` with Alt, and `,` or `.` with Shift (vercel-labs/ui#1974).
- **A heavy dependency** goes behind a default-on cargo feature of `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do. CI's `--no-default-features` clippy run keeps the crate building without it.
- **No framework in the crate.** Code, comments, stubs and tests of `halogen`, `halogen-schema` and `halogen-macros` name no UI framework, which the root `npm run check` enforces; test data that needs a word picks another one.
- **No escape hatches.** No string-typed API for what the type system can express, and no framework internals (`writing-laravel-rust-packages`).

## The schema

- A built-in has a module of its own in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. Register it in `components/mod.rs` (its `mod` and `pub use` lines, and its `BuiltinComponent` or `BuiltinColumn` variant) and its types in `declare!` in `typescript.rs`.
- A builder builds its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, and converts it into the open `Component` or `Column`. A filter returns a `Filter`, whose `component` names its renderer.
- Keys are camelCase, with Filament's names.
- A page's prop is a field of its props type in `crates/halogen-schema/src/props/`, never a key added only in a handler: `halogen::testing` reads every page into its type with unknown fields denied, and `tsc` checks the renderer against the generated type. A page that is new adds its `PageComponent` variant.
- Add the built-in's cases to `crates/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`crates/halogen-schema/src/corpus.rs`; v1 is), so renaming or removing a key breaks it, while an optional key adds its cases in a file of their own.

## The frontend: core, then the renderer

**In `@halogenhq/core`** goes whatever a second renderer would write again otherwise:

- the types, from `schema.gen.ts`, never a hand-written copy; core's hand-written `FieldProps<C>` (`types.ts`) is what every built-in field receives: `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled`;
- the value a field starts with (`initialValue` in `form-store.ts`) and the JSON it writes, a condition's operator (`expr.ts`, with its cases in `crates/halogen-schema/fixtures/expr-cases.json` for both evaluators), a formatter, a URL check, a table layout rule.

Core imports nothing that renders, and `@inertiajs/core` alone of Inertia; the neutrality gate fails otherwise (`halogen-frontend`).

**In the React renderer** goes the component itself:

- **A field** exports `<Name>Field`, a controlled component over `FieldProps` that writes the JSON value the server reads. It renders `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, with the `error` that the form store passes it.
- **Dispatch.** `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with core's `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter needs its case in `filters/table-filters.tsx` by hand: an unknown one renders nothing.
- **Primitives.** Build from `src/components/ui`, shadcn's ui-sdk files over UI SDK, through UI SDK's documented API. Read the component's page in `node_modules/@ui-sdk/react/docs/components/` before using a prop or part that the shadcn file doesn't already use, and never write UI SDK's API from memory. Take the behavior UI SDK provides rather than handling keys by hand: a list of tags is a multiple `Combobox` with chips and free values, options from the server load through `useAsyncOptions`, and a shortcut registers through `useKeyBindings`.
- **Accessibility.** Label every control and keep it usable by keyboard. A composition of UI SDK's parts follows its WAI-ARIA pattern, and its test runs `checkPattern` from `@ui-sdk/core/testing`. Any text the control announces comes from the catalog.
- **Styling.** Use the Precision tokens' utilities (core's `css/`) in light and dark mode, never a hard-coded value, and keep a built-in's `data-halogen-*` hook where it has one.
- `halogen-frontend` holds the rest: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), toasts and shortcuts, the Content Security Policy, code splitting and the build.

## A host's custom component

A host's or a plugin's own component keeps one Rust type per kind, whatever renders it: `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` (`crates/halogen/src/custom.rs`), `CustomWidget` (`widgets/widget.rs`) and `HookComponent` (`render_hook.rs`), each with its `COMPONENT` name and its typed `Props`, exported by ts-rs. The asset module that registers it decides what draws it, so a component moves between the two kinds below without a change in Rust:

| Kind | Registered with | Module | Written by |
|---|---|---|---|
| The renderer's component, such as a React component | `registerHalogenComponent(name, () => import(..))`, `registerHalogenPage(name, load)` | `AssetModule::new::<React>(url)` or `embedded::<React>(..)`, loaded only on that renderer | `make:halogen-component Name` (`--column`, `--entry`), `make:halogen-page Name --custom`, from the renderer's stubs in `crates/halogen-react/stubs/` |
| A custom element, which every renderer hosts | `registerHalogenElement(name, tag, load)` | `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)`, loaded on every renderer | the same commands with `--element` (and `--widget` or `--hook`), from Halogen's `element.*.js` stubs in `crates/halogen/src/console/stubs/` |

- Choose a custom element for what must run under any renderer, such as a plugin that other applications install: the demo's Redirects notice is one. Choose the renderer's component for the application's own pieces that build on the renderer's primitives, as The Forge's map picker and Calendar do.
- The element's contract is core's `elements.ts` (`halogen-frontend`, The registry and custom elements): properties in, `halogen-change` and `focusout` out, light DOM. A custom page's header actions are typed on the server, `CustomPage::header_actions` with `PageAction<P>`, and the renderer draws them for an element's page and a renderer's page alike.
- The boot check refuses a plugin's component that no module for the panel's renderer and no custom-element module lists, and a host module written for another renderer (D32).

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
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then commit the regenerated `packages/core/src/schema.gen.ts` and corpus files.
4. `npm run check`, `types:check`, `test` and `build` at the root, then commit `crates/halogen-react/dist` and the demo's theme. Core's Vitest covers the logic the feature adds there; the renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field), and `src/corpus.test.tsx` renders its corpus cases through `@halogenhq/conformance` under axe.
5. An E2E step in the demo when the behavior is visual, found by role, label and text (`testing-halogen`).
6. Docs: rewrite the user docs page or pages the feature belongs to, whole, as `AGENTS.md` (User docs and skills) has it.
