---
name: halogen-components
description: Adds or changes Halogen form fields, layouts, table columns, filters, entries, actions and resource features end to end — the typed Rust builder bound to model columns, the schema it emits, its validation, its framework-free logic and types in @halogenhq/core, its rendering in the React renderer on UI SDK through shadcn's ui-sdk base, its conformance corpus, its place in the demo, its tests and its docs — and where a host's or a plugin's own component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A field, a layout, a column, a filter, an entry or an action is one feature that runs through the whole stack: a typed Rust builder, the schema it emits, the framework-free logic and types that every renderer shares, its rendering in each renderer, its cases in the conformance corpus, its place in the reference app, and its tests and docs. A lane changes all of them together, in one commit.

Where the frontend half goes follows from D57: no UI framework outside a renderer. Types come from Rust, a rule over data lives in `@halogenhq/core`, and only what draws lives in a renderer. v1's only renderer is React, in `packages/react`.

## Where each layer lives

| Layer | Where it lives |
|---|---|
| The Rust builder | Under `crates/halogen/src/`: `form/fields/<name>.rs`, `form/layouts/`, `table/columns/`, `table/filters/`, `entries/` or `action/` |
| The schema | Under `crates/halogen-schema/src/`: `components/<name>.rs` for a field, a layout, an entry or a column, `Filter` in `lib.rs`, the actions in `action.rs`, and a page's props in `props/` |
| The TypeScript types | `packages/core/src/schema.gen.ts`, generated from the schema by `cargo test -p halogen-schema` |
| The framework-free logic | `packages/core/src/`, with a Vitest test beside each file: a condition in `expr.ts`, the encoding and decoding of a value in `form-store.ts`, a format in `format.ts`, and the lists of built-ins in `components.ts` |
| The rendering | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions}/<kebab-name>.tsx` |
| The messages | `crates/halogen/resources/lang/en.json`, which holds every text that the builder or the renderer shows |
| The schema corpus | `packages/conformance/corpus/v{VERSION}`, which `crates/halogen/tests/corpus.rs` writes from the real builders for every built-in (D31) |
| The reference app | `examples/demo/src/admin/**`, the tests of its domain area, and the coverage map in `examples/demo/README.md` |
| The compile-fail tests | `crates/halogen/tests/ui/*.rs` and `crates/halogen-macros/tests/ui/*.rs` |
| The user docs | The page of `crates/halogen/docs/` where the feature belongs |

## The Rust builder

- **Typed columns, never strings.** A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts, through the traits of `crates/halogen/src/model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Numeric`, `Time` and `TextList`, or a trait of the component's own, such as `Colors` for a color column and entry or `EntryItems` for a repeatable entry over a `Json<Vec<T>>`. The `halogen` crate builds without a database driver, so it can't name `laravel::model::Column`; the host's `halogen::columns!(Post);` implements `ModelColumn` for the model's columns, and for the fields of a JSON item type such as `Speaker`. Each bound trait carries `#[diagnostic::on_unimplemented]`, so a mismatch fails to compile with a message that names the fix.
- **Typed relations (D21).** A read goes through the relation, as in `TextColumn::relationship(Meetup::venue, Venue::name)`, and a written foreign key keeps its column, as in `Select::relationship(Post::user_id, User::name)`.
- **Typed actions (D26).** A component that shows an action names it by its type, as an entry's `suffix_action::<Publish>()` does, or takes the `UrlAction` itself, as `suffix_url_action(open_original())` does, never by a string.
- **Modifiers** consume `self` and return `Self`. Their names are Filament 6.x's, written in Rust form (`AGENTS.md`, Names), such as `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when`, `visible_to`, `searchable` and `sortable`.
- **Enum metadata comes from derives.** A builder that maps an enum's values, such as `colors`, `icons`, `labels` or `descriptions`, takes a list of pairs, which the host's enum supplies as `Stage::colors()`, `Stage::icons()`, `Stage::options()` or `Visibility::descriptions()` through `#[derive(HasColor, HasIcon, HasOptions, HasDescription)]` (the derives in `crates/halogen-macros/src/options.rs`, the traits in `crates/halogen/src/options.rs`). Rust has no specialization, so a builder never reads the traits itself.
- **Validation.** A field adds `laravel::validation::Rule`s for its column, and puts client hints such as `required` and `maxLength` in the schema. The server decides; the hints only help the user.
- **Writing.** A field's input decodes through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column's type to the JSON it reads, and encodes it back for `halogen::testing::FormData`. A column type without an impl fails to compile at the field.
- **What a user may see is decided on the server.** A value that a user may not see never reaches the browser: a field's or a layout's `visible_to` leaves it out of the form, and an infolist's `InfolistAccess` (`crates/halogen/src/entries/infolist.rs`) leaves out each entry that `visible_to` or `visible` hides, with its value and the layouts it empties, before the page's props are built. The renderer never hides a value that the server sent.
- **Markup is sanitized on the server.** A value that renders as HTML, such as `TextEntry::html()` or `markdown()`, goes through the rich editor's allow-list (`form/fields/rich_editor.rs`) before the page receives it, so a `<script>` that reached the database never runs under the panel's CSP.
- **Labels.** The panel's boot check refuses an empty label and names the resource and the control (D37).
- **Icons** are the schema's `Icon`, whose list `crates/halogen-schema/src/icon.rs` checks against the `lucide-static` release that `LUCIDE_VERSION` names, so that every renderer's lucide package draws them.
- **Key bindings** are typed. An action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string, and the schema carries an action's bindings as one string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it arrives. The boot check (`crates/halogen/src/action/key_binding.rs`) refuses a binding that two actions of one page share, one that takes the panel's `mod+k`, `?` or a form's `mod+s`, a bare Enter, and one that UI SDK can't match yet: `,`, `.` or `/` with Alt, and `,` or `.` with Shift (vercel-labs/ui#1974). An action shown a second time on a page, such as an entry's suffix action, leaves its bindings to the first.
- **A heavy dependency** goes behind a default-on cargo feature of `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do, and CI's `--no-default-features` clippy run keeps the crate building without it.
- **No framework in the crates.** The code, comments, stubs and tests of `halogen`, `halogen-schema` and `halogen-macros` name no UI framework, which the root `npm run check` enforces; test data that needs a word picks another one.
- **No escape hatches.** What the type system can express never gets a string-typed API, and nothing reaches into the framework's internals (`writing-laravel-rust-packages`).

## The schema

- Each built-in has a module of its own in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. Register it in `components/mod.rs`, with its `mod` and `pub use` lines and its `BuiltinComponent` or `BuiltinColumn` variant, and register its types in `declare!` in `typescript.rs`.
- A builder builds its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, and converts it into the open `Component` or `Column`. A filter returns a `Filter`, whose `component` names what renders it.
- Its keys are camelCase and take Filament's names. An option that is off by default is skipped when off, so the schema of a component that doesn't use it stays as it was.
- A page's prop is a field of its props type in `crates/halogen-schema/src/props/`, never a key that only a handler adds: `halogen::testing` reads every page into its type with unknown fields denied, and `tsc` checks the renderer against the generated type. A page that the panel gains adds its `PageComponent` variant.
- The built-in's cases go in `crates/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`crates/halogen-schema/src/corpus.rs`; v1 is), so renaming or removing a key breaks it, while an optional key or a new built-in adds its cases in a file of their own, whose checksum joins `v{n}.sha256` (`shasum -a 256 *.json > ../v{n}.sha256` in the version's directory).

## The frontend: core first, then the renderer

**`@halogenhq/core`** takes whatever a second renderer would otherwise write again:

- the types, from `schema.gen.ts` and never a hand-written copy, and core's hand-written `FieldProps<C>` (`types.ts`), which every built-in field receives: `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled`;
- the built-ins' names (`components.ts`), which a new built-in joins;
- the value a field starts with (`initialValue` in `form-store.ts`) and the JSON it writes, a condition's operator (`expr.ts`, with its cases in `crates/halogen-schema/fixtures/expr-cases.json` for both evaluators), a formatter, a URL check, a rule of the table's layout.

Core imports nothing that renders, and nothing of Inertia but `@inertiajs/core`; the neutrality gate fails otherwise (`halogen-frontend`).

**The React renderer** takes the component itself:

- **A field** is a controlled component over `FieldProps`, exported as `<Name>Field`, whose `onChange` writes the JSON value that the server reads. It draws `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, the last with the `error` that the form store hands it.
- **A field on the View page.** A View page without an infolist shows each field as its value, through `FieldValue` in `entries/field-value.tsx`, which `form-renderer.tsx` renders in view mode: text, the chosen option's label, a date, a swatch, code, or rendered Markdown and rich text, with no control, hint, placeholder or toolbar. A new field adds its case there, or joins the fields that `isPresented` keeps as their read-only control, such as a file upload or a field with affix actions.
- **An entry and its column look alike.** An entry shows its value as the column of the same kind does and reuses that column's pieces, such as `TEXT_SIZES` and `FONT_WEIGHTS` of `columns/text-column.tsx`, `ColorSwatches` of `columns/color-column.tsx` and `IconValue` of `columns/icon-column.tsx`. A value shows in the foreground color under a small, muted label.
- **Dispatch.** `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with core's `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter needs its case in `filters/table-filters.tsx` by hand; an unknown one renders nothing.
- **Code splitting.** A component that brings a heavy library loads through `React.lazy` in a chunk of its own, as the code entry's CodeMirror and the rich text's Markdown renderer do, so that a page that never shows one never downloads it, and the bundle keeps its budgets.
- **Primitives** come from `src/components/ui`, shadcn's ui-sdk files over UI SDK, used through UI SDK's documented API. Before using a prop or a part that the shadcn file doesn't already use, read the component's page in `node_modules/@ui-sdk/react/docs/components/`, and never write UI SDK's API from memory. Take the behavior that UI SDK provides rather than handling keys by hand: a list of tags is a multiple `Combobox` with chips and free values, options from the server load through `useAsyncOptions`, and a shortcut registers through `useKeyBindings`.
- **Accessibility.** Every control is labelled and usable by keyboard. A composition of UI SDK's parts follows its WAI-ARIA pattern, and its test runs `checkPattern` from `@ui-sdk/core/testing`. Any text that the control announces comes from the catalog. A value shown only as an icon or a swatch carries its label, beside it, on hover and focus, or for screen readers.
- **Styling** uses the Precision tokens' utilities (core's `css/`) in light and dark mode, never a hard-coded value, with logical sides (`ps-`, `me-`, `text-start`), and keeps a built-in's `data-halogen-*` hook where it has one.
- The rest is `halogen-frontend`'s: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), toasts and shortcuts, the Content Security Policy, code splitting and the build.

## A host's or a plugin's own component

A component of a host or a plugin has one Rust type per kind, whatever draws it: `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` (`crates/halogen/src/custom.rs`), `CustomWidget` (`widgets/widget.rs`) and `HookComponent` (`render_hook.rs`), each with its `COMPONENT` name and its typed `Props`, which ts-rs exports. The asset module that registers the component decides what draws it, so a component moves between the two kinds below with no change in Rust:

| Kind | Its loader calls | Its module | Its generator |
|---|---|---|---|
| A component of the renderer, such as a React component | `registerHalogenComponent(name, () => import(..))` or `registerHalogenPage(name, load)` | `AssetModule::new::<React>(url)` or `embedded::<React>(..)`, which only that renderer loads | `make:halogen-component Name` (with `--column` or `--entry`) or `make:halogen-page Name --custom`, writing from the renderer's stubs in `crates/halogen-react/stubs/` |
| A custom element, which any renderer hosts | `registerHalogenElement(name, tag, load)` | `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)`, which every renderer loads | The same commands with `--element`, and `--widget` or `--hook` besides, writing from Halogen's `element.*.js` stubs in `crates/halogen/src/console/stubs/` |

- A custom element suits what has to run under any renderer, such as a plugin that other applications install; the demo's Redirects notice is one. The renderer's component suits the application's own pieces, which build on the renderer's primitives, as The Forge's map picker and Calendar do.
- The element's contract is core's `elements.ts` (`halogen-frontend`, The registry and custom elements): properties in, `halogen-change` and `focusout` out, light DOM. Three props take other names on an element than on a renderer's component: a field's `id` is `controlId`, its `ariaDescribedBy` is `describedBy`, and a page's `title` is `pageTitle`.
- A custom page's header actions are typed on the server, `CustomPage::header_actions` with `PageAction<P>`, and the renderer draws them for an element's page and a renderer's page alike.
- The boot check refuses a plugin's component that neither a module for the panel's renderer nor a custom-element module lists, and a host's module written for another renderer (D32).

## Resources

- **Declaration.** A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table`, and optional functions such as `query`, `rules`, `infolist`, `record_actions`, `view_header_actions` and `relation_managers` (`examples/demo/src/admin/resources/*.rs`). `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by its type: `.resource::<PostResource>()`.
- **Generated code.** The macro (`crates/halogen-macros/src/resource.rs`) generates the `halogen::Resource<U>` impl and the typed write path, one call of the model's setter per column of the form, so that the model's hooks and events run. It also builds the View page's per-record infolist, with what the user may see and the states of its entries' suffix actions, from the resource's `record_actions` and `view_header_actions`. Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone. A type or a function that only generated code calls goes there, never in the crate's root or a builder's module, so that the API that hosts name stays small.
- **The doctor.** The macro also generates `doctor`, which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`crates/halogen/src/console/doctor.rs`). A feature that needs an index, a unique constraint or a column's nullability to work at scale adds its check there, so that the doctor flags a table that lacks it.
- **Authorization.** No read or write skips the policy: `view_any`, `view`, `create`, `update` or `delete`, each called as a `laravel::auth::Ability`, and always within the resource's `query` scope.
- **Input.** The names of sorts, searches and filters come from the builders' whitelist, never from the request as it stands. Keys parse as the model's route key type (`RouteModel::Key`), and a bad key is a 404.
- **Projection.** A record reaches the browser as its route key, its title attribute and the table's columns, the form's fields or the infolist's entries, never with a password's value (D11), and a repeatable entry's items as the fields that its entries show. The macro's `without_projection` argument opts out of that.

## Placing the feature in the demo

The demo is The Forge, the reference app (`AGENTS.md`, Demo), and a feature lands where the magazine needs it:

1. Read the coverage map in `examples/demo/README.md`. A planned feature already has its row under "Planned phases". Otherwise, find the model whose work needs it: a moderation queue for tabs with counts, a venue for a map, a subscriber list for a large table, a meetup's speakers for a running order.
2. Prefer a column that the model already has. A column that the domain does need gets a doc comment saying what it means to the magazine, and goes into its table's `create` migration, its factory and the seed: until launch each table keeps a single migration, so no `add_*` migration is written (D36).
3. Make a denial come from a role of the `Role` enum through its policy, or from a rule on the record, as a post's fee is the admins' through `PostPolicy::view_fee`.
4. Word the phase spec's acceptance and demo lines for that place, and in the same commit fill in the map's row: the feature, its place, why it belongs there, and the docs link.
5. A feature with no honest place goes in the map's "Not placed" list, and crate tests cover it. A feature that the magazine needs and Halogen lacks is recorded as a task with its place in the demo, never faked.

Shared `mod.rs` and panel files only take appended lines, so that parallel lanes merge cleanly.

## Lane checklist

1. A feature test in the demo, among the tests of the domain area where the coverage map places the feature, which writes through the panel's routes and asserts on the database and the error bag, or for what a page shows, on its props, including what they must not hold (`testing-halogen`).
2. A compile-fail case under `trybuild` for every type bound that the builder adds.
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then a commit of the regenerated `packages/core/src/schema.gen.ts` and corpus files, with a new corpus file's checksum.
4. `npm run check`, `types:check`, `test` and `build` at the root, then a commit of `crates/halogen-react/dist` and the demo's theme. Core's Vitest covers the logic that the feature adds there; the renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field, `entries/entry.test.tsx` for an entry and a field's View presentation), and `src/corpus.test.tsx` renders its corpus cases through `@halogenhq/conformance` under axe.
5. An E2E step in the demo when the behavior is visual, which finds elements by role, label and text (`testing-halogen`).
6. Docs: the user docs page or pages that the feature belongs to, rewritten whole, as `AGENTS.md` (User docs and skills) has it.
