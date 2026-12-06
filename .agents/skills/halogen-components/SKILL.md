---
name: halogen-components
description: Adds or changes a Halogen form field, layout, table column, filter, entry, action or resource feature end to end — the typed Rust builder over model columns, the schema it emits, its validation and boot checks, its framework-free logic and types in @halogenhq/core, its drawing in the React renderer on UI SDK through shadcn's ui-sdk base, the chunk it loads from with its placeholder, its conformance corpus, its place in The Forge, its tests and its docs — and decides where a host's or a plugin's own component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

Each field, layout, column, filter, entry or action is a single feature that crosses the whole stack. It has a typed Rust builder, the schema that the builder emits, the framework-free logic and types that every renderer shares, its drawing in each renderer, its cases in the conformance corpus, its place in the reference app, and its tests and docs. A lane changes all of these together, in one commit.

D57 decides where the frontend half goes: no UI framework outside a renderer. Types come from Rust, a rule over data goes in `@halogenhq/core`, and a renderer holds only what draws. React, in `packages/react`, is v1's only renderer.

## Where each layer lives

| Layer | Its place |
|---|---|
| The Rust builder | Under `crates/halogen/src/`: `form/fields/<name>.rs`, `form/layouts/<name>.rs`, `table/columns/`, `table/filters/`, `entries/` or `action/` |
| The schema | Under `crates/halogen-schema/src/`: `components/<name>.rs` for a field, a layout, a content component, an entry or a column, `Filter` in `lib.rs`, the actions in `action.rs`, and a page's props in `props/` |
| The TypeScript types | `packages/core/src/schema.gen.ts`, which `cargo test -p halogen-schema` generates from the schema |
| The framework-free logic | `packages/core/src/`, each file with its Vitest test beside it: a condition in `expr.ts`, a value's encoding and decoding in `form-store.ts`, a format in `format.ts`, and the lists of built-ins in `components.ts` |
| The drawing | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions}/<kebab-name>.tsx`, on the primitives of `packages/react/src/components/ui/` |
| The chunk it loads from | A form's controls, layouts and entries: the `chunks` map and its `React.lazy` components at the top of `packages/react/src/components/form-renderer.tsx` |
| The messages | `crates/halogen/resources/lang/en.json`, which holds every text that a builder or the renderer shows |
| The schema corpus | `packages/conformance/corpus/v{VERSION}`, written by `crates/halogen/tests/corpus.rs` from the real builders, for every built-in (D31) |
| The reference app | `examples/demo/src/admin/**`, with the tests of the feature's domain area and the coverage map in `examples/demo/README.md` |
| The compile-fail tests | `crates/halogen/tests/ui/*.rs` for the builders and `crates/halogen-macros/tests/ui/*.rs` for the macros |
| The user docs | The page of `crates/halogen/docs/` where a reader looks for the feature |

## The Rust builder

- **Columns are typed, never strings.** A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts, through the traits of `crates/halogen/src/model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` and `Code`, or through a trait of the component's own, such as `Colors` for a color column and entry, or `EntryItems` for a repeatable entry over a `Json<Vec<T>>`. The `halogen` crate builds without a database driver, so it can't name `laravel::model::Column`: the host's `halogen::columns!(Post);` implements `ModelColumn` for the model's columns, and for the fields of a JSON item type such as `Speaker`. Every bound trait carries `#[diagnostic::on_unimplemented]`, so a mismatch fails to compile with a message that names the fix.
- **Relations are typed (D21).** A read goes through the relation, as `TextColumn::relationship(Meetup::venue, Venue::name)` does, and a written foreign key keeps its column, as in `Select::relationship(Post::user_id, User::name)` or `Select::tree(Category::parent_id, Category::name, Category::parent_id)`, whose `parent` must hold a key of the related model.
- **Actions are typed (D26).** A component that shows an action names it by its type, as an entry's `suffix_action::<Publish>()` and a section's `header_actions(Actions::new().add::<PublishNow>())` do, or takes the `UrlAction` itself, as `suffix_url_action(open_original())` does, never a string.
- **Modifiers** consume `self` and return `Self`, under Filament 6.x's names written in Rust form (`AGENTS.md`, Names), such as `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when`, `visible_to`, `searchable` and `sortable`. The shared ones come from macros rather than copies: a field type with a `field: Field` member and a `to_builtin` method takes every field's modifiers from `field!(Name<V>)` in `form/field.rs`, a text field adds `derived!` and `trimmed!`, a live field `modifiers!` from `form/live.rs`, a layout its visibility from `visibility!(Name, "..")` in `form/layouts/mod.rs`, and a content component, such as a callout or a prime, its placement and conditions from `content!`.
- **Enum metadata comes from derives.** A builder that maps an enum's values, through `colors`, `icons`, `labels` or `descriptions`, takes a list of pairs, which the host's enum supplies as `Stage::colors()`, `Stage::icons()`, `Stage::options()` or `Visibility::descriptions()` through `#[derive(HasColor, HasIcon, HasOptions, HasDescription)]` (the derives in `crates/halogen-macros/src/options.rs`, the traits in `crates/halogen/src/options.rs`). Rust has no specialization, so a builder never reads the traits itself.
- **The server validates.** A field adds `laravel::validation::Rule`s for its column, and puts hints such as `required` and `maxLength` in the schema, which only help the user. A check that a rule can't express runs in the save, as a tree's ancestry walk does, under row locks inside the save's transaction.
- **A misconfiguration stops the boot.** What the types can't rule out, such as an option outside the column's values, a picker's step out of range or a template that doesn't match its columns, panics while the panel builds the form, under `#[track_caller]`, with a message that names the field.
- **Writing.** A field decodes its input through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column's type to the JSON that it reads, and encodes it back for `halogen::testing::FormData`. A column type without an impl fails to compile at the field.
- **The server decides what a user sees.** A value that a user may not see never reaches the browser: a field's or a layout's `visible_to` leaves it out of the form, a layout whose components are all hidden leaves itself out, and an infolist's `InfolistAccess` (`crates/halogen/src/entries/infolist.rs`) leaves out each entry that `visible_to` or `visible` hides, with its value and the layouts that it empties, before the page's props are built. A form that another resource opens, such as a relationship select's option form, follows the same rules and that resource's policy. The renderer never hides a value that the server sent.
- **Markup is sanitized on the server.** A value that renders as HTML, such as `TextEntry::html()`, `markdown()` or a field's Markdown hint, goes through the rich editor's allow-list (`form/fields/rich_editor.rs`) before the page receives it, so a `<script>` that reached the database never runs under the panel's CSP.
- **Labels.** An empty label fails the panel's boot check, which names the resource and the control (D37).
- **Icons** are the schema's `Icon`. `crates/halogen-schema/src/icon.rs` checks its list against the `lucide-static` release that `LUCIDE_VERSION` names, so that every renderer's lucide package can draw each one.
- **Key bindings are typed.** An action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string, and the schema carries an action's bindings as one string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it arrives. The boot check (`crates/halogen/src/action/key_binding.rs`) refuses a binding that two actions of one page share, one that takes the panel's `mod+k`, `?` or a form's `mod+s`, a bare Enter, and one that UI SDK can't match yet: `,`, `.` or `/` with Alt, and `,` or `.` with Shift (vercel-labs/ui#1974). An action that a page shows twice, such as an entry's suffix action, leaves its bindings to its first place.
- **A heavy dependency** sits behind a default-on cargo feature of `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do, and CI's `--no-default-features` clippy run keeps the crate building without it.
- **No framework in the crates.** The code, comments, stubs and tests of `halogen`, `halogen-schema` and `halogen-macros` name no UI framework, which the root `npm run check` enforces, so test data that needs a word picks another one.
- **No escape hatches.** Nothing that the type system can express gets a string-typed API, and nothing reaches into the framework's internals (`writing-laravel-rust-packages`).

## The schema

- Each built-in has a module of its own in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and its round-trip tests. It is registered in `components/mod.rs`, with its `mod` and `pub use` lines and its `BuiltinComponent` or `BuiltinColumn` variant, and its types join `declare!` in `typescript.rs`.
- A builder builds its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, and converts it into the open `Component` or `Column`. A filter returns a `Filter`, whose `component` names what draws it.
- Keys are camelCase under Filament's names. An option that is off by default is skipped while off, so a component that doesn't use it keeps the schema that it had. A setting that every renderer reads belongs to the schema object that owns it, as a form's width is `Form.maxWidth`.
- A page's prop is a field of its props type in `crates/halogen-schema/src/props/`, never a key that a handler alone adds: `halogen::testing` reads every page into its type with unknown fields denied, and `tsc` checks the renderer against the generated type. A page that the panel gains adds its variant to `PageComponent`.
- A built-in's cases go in `crates/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`crates/halogen-schema/src/corpus.rs`, whose `FROZEN` is 1), so renaming or removing a key breaks it, while an optional key or a built-in that the version gains adds its cases in a file of their own, whose checksum joins `v{n}.sha256` (`shasum -a 256 *.json > ../v{n}.sha256` in the version's directory).

## The frontend: core first, then the renderer

**`@halogenhq/core`** holds whatever a second renderer would otherwise write again:

- the types, which come from `schema.gen.ts` and are never copied by hand, beside core's hand-written `FieldProps<C>` (`types.ts`), which every built-in field receives: `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled`;
- the built-ins' names and predicates (`components.ts`), which every built-in joins, among them `isPresented`, which says which fields a View page shows as their value;
- the value that a field starts with (`initialValue` in `form-store.ts`) and the JSON that it writes, a condition's operator (`expr.ts`, with its cases in `crates/halogen-schema/fixtures/expr-cases.json` for both evaluators), a formatter, a URL check, and a rule of the table's layout.

Core imports nothing that draws, and nothing of Inertia but `@inertiajs/core`, or the neutrality gate fails (`halogen-frontend`).

**The React renderer** holds the component itself:

- **A field** is a controlled component over `FieldProps`, exported as `<Name>Field` from `fields/<kebab-name>.tsx`, whose `onChange` writes the JSON value that the server reads. It draws `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, and hands the last the `error` that the form store gives it. `form-renderer.tsx`'s `Control` renders it in its case of `component`, with the props that `controlProps` builds, and `showsReadOnly` lists the controls that show a read-only value themselves, while every other one shows it disabled.
- **A field on the View page.** A View page without an infolist shows each field as its value, through `FieldValue` in `entries/field-value.tsx`, which `form-renderer.tsx` renders in view mode: text, the chosen option's label, a date, a swatch, code, or rendered Markdown and rich text, with no control, hint, placeholder or toolbar. A field adds its case there, or joins the fields that core's `isPresented` leaves out, which keep their read-only control on the View page, such as a file upload, a slider or a field with affix actions.
- **A layout** is a case of `Layout` in `form-renderer.tsx` over its file in `layouts/`, or in `fields/section.tsx` for a section. It places its children with the grid helpers of `fields/grid.tsx`, where the form's own grid and a layout that keeps the form's columns span each child across every column, and a layout with columns of its own gives each child one, and it hides itself through `isHidden` once every child is hidden.
- **An entry and its column look alike.** An entry shows its value as the column of its kind does and reuses that column's pieces, such as `TEXT_SIZES` and `FONT_WEIGHTS` of `columns/text-column.tsx`, `ColorSwatches` of `columns/color-column.tsx` and `IconValue` of `columns/icon-column.tsx`. A value shows in the foreground color under a small, muted label.
- **Dispatch.** `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with core's `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter needs its case in `filters/table-filters.tsx` by hand, and an unknown one draws nothing.
- **Primitives** come from `src/components/ui`, shadcn's ui-sdk files over UI SDK, used through UI SDK's documented API. Before using a prop or a part that the shadcn file doesn't use yet, read the component's page in `node_modules/@ui-sdk/react/docs/components/`, and never write UI SDK's API from memory. Take the behavior that UI SDK provides rather than handling keys by hand: the pickers are `@ui-sdk/react/date-picker`, `time-input` and the calendar of `ui/calendar.tsx`, whose `range` mode draws a date range; a slider is `ui/slider.tsx`; a tree select is `@ui-sdk/react/tree`; a color picker is `@ui-sdk/react/color-picker`, beside the field's swatches; a list of tags is a multiple `Combobox` with chips and free values; options from the server load through `useAsyncOptions`; and a shortcut registers through `useKeyBindings`.
- **Accessibility.** Every control is labelled and usable by keyboard. A composition of UI SDK's parts follows its WAI-ARIA pattern, and its test runs `checkPattern` from `@ui-sdk/core/testing`. Every text that the control announces comes from the catalog. A value shown only as an icon or a swatch carries its label, beside it, on hover and focus, or for screen readers.
- **Styling** uses the Precision tokens' utilities (core's `css/`) in light and dark mode, never a hard-coded value, with logical sides (`ps-`, `me-`, `text-start`), and keeps a built-in's `data-halogen-*` hook where it has one.
- Everything else belongs to `halogen-frontend`: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), toasts and shortcuts, the Content Security Policy, the bundle's chunks and budgets, and the build.

### Loading a form's components by chunk

A page loads only the code that its schema draws, so `FormRenderer` holds few components of its own:

- **With the form.** A text input, a textarea, a checkbox and a toggle, the light layouts (section, grid, group, flex, fieldset and fused group) and the content components (callout, actions, empty state, text, icon, image and unordered list) are imported statically into `form-renderer.tsx`. The login form, which draws text inputs and a checkbox, therefore loads no other control, and `examples/demo/e2e/posts-table.spec.ts` holds the login page's first load under its budget (`halogen-frontend`, Budgets).
- **From a chunk of its own.** Every other control, the tabs and the wizard are keys of the `chunks` map at the top of `form-renderer.tsx`: select, tree select, date-time, date range and time pickers, checkbox list, radio, toggle buttons, tags input, key-value, color picker, slider, file upload, repeater, builder, and the rich, Markdown and code editors. The entries that a form shows load from `entryChunk` (`entries/entry.tsx`), and a View page's values from `valueChunk` (`entries/field-value.tsx`).

A field or a layout that the form gains loads from its own chunk, unless nearly every form draws it, as the four controls above are. Registering it takes three steps in `form-renderer.tsx`:

1. Add its loader to `chunks` under its schema name, `Name: () => import('@/components/fields/<kebab-name>')`. The map `satisfies Partial<Record<BuiltinComponent['component'], …>>`, so a key that names no built-in fails `tsc`.
2. Declare its lazy component beside the others with `lazyExport(chunks.Name, 'NameField')`, which wraps the module's named export in `React.lazy`, and render it in its case of `Control` (a field) or `Layout` (a layout). Never import the module statically anywhere the form's chunk reaches, which would put it back into every form.
3. Give it a placeholder that holds its place while its chunk loads:
   - a field gets `FieldPlaceholder` from `BuiltinField`'s `Suspense` on its own: its label, through `FieldHeading`, above a box of `--control-h` (`ControlPlaceholder`);
   - an editor that starts taller than a control joins the editors in `BuiltinField`'s `editor` test, and gets `EditorPlaceholder`: its label, then a box with the toolbar's row and the editor's height, which says `forms.fields.editor.loading` to assistive technology as a `status`;
   - a layout wraps its case in `<Suspense fallback={<LayoutPlaceholder />}>`, which shows a row as tall as its tabs or steps and a block below;
   - a field that a layout's case renders, as a date range does, wraps itself in a `Suspense` whose fallback draws its label (a `FieldLegend` in a `FieldSet` for the range) above `ControlPlaceholder`.

   A placeholder draws no control: beside the field's label, its box is `aria-hidden`, or a `status` for an editor. It holds the layout, so the form doesn't jump as the chunk arrives, and it takes no input that the control would lose.

As the form mounts, `preload` starts the loader of every component in its schema, so the chunks load side by side rather than one after another. It walks `children` and a builder's `blocks`, so a field inside tabs, a repeater or a block doesn't wait for its parent's chunk. A component that nests children under another key extends `preload` in the same change. On a View page, `preload` starts `valueChunk` for a field that `isPresented` shows as its value, rather than its control's chunk, so the value of a field that the form gains is a case of `FieldValue`. A chunk that has loaded renders at once on the next form, with no placeholder.

Beyond the form's own chunks, a piece that brings a heavy library, or opens rarely, loads through a `React.lazy` of its own, as the code entry's CodeMirror (`entries/entry.tsx`), the rich text's Markdown renderer (`entries/field-value.tsx`), a relationship select's option form dialog (`fields/select.tsx`) and the form actions' triggers (`fields/form-actions.tsx`) do. The columns, the filters and the infolist's entries load with the table's and the View page's own chunks, so a column or a filter that brings a heavy library loads it the same way, behind its own `React.lazy`, and the posts list's chunks stay within their budget.

A test that renders a form with a lazy control, layout, entry or form action waits for it with a `findBy*` query before it reads the form, so it passes alone as well as after another test has loaded the chunk (`testing-halogen`).

## A host's or a plugin's own component

A host's or a plugin's component has one Rust type per kind, whatever draws it: `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` (`crates/halogen/src/custom.rs`), `CustomWidget` (`widgets/widget.rs`) and `HookComponent` (`render_hook.rs`), each with its `COMPONENT` name and its typed `Props`, which ts-rs exports. The asset module that registers the component decides what draws it, so a component moves between the two kinds below without a change in Rust:

| Kind | Its loader calls | Its module | Its generator |
|---|---|---|---|
| A component of the renderer, such as a React component | `registerHalogenComponent(name, () => import(..))` or `registerHalogenPage(name, load)` | `AssetModule::new::<React>(url)` or `embedded::<React>(..)`, which only that renderer loads | `make:halogen-component Name` (with `--column` or `--entry`) or `make:halogen-page Name --custom`, which write from the renderer's stubs in `crates/halogen-react/stubs/` |
| A custom element, which any renderer hosts | `registerHalogenElement(name, tag, load)` | `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)`, which every renderer loads | The same commands with `--element`, and `--widget` or `--hook` besides, which write from Halogen's `element.*.js` stubs in `crates/halogen/src/console/stubs/` |

- A custom element suits what has to run under any renderer, such as a plugin that other applications install, as the demo's Redirects notice is. The renderer's component suits the application's own pieces, which build on the renderer's primitives, as The Forge's map picker and Calendar do.
- Either kind loads on first use: the React renderer wraps a registered loader in `React.lazy` (`lib/registry.ts`), and a host's field holds its place with its label and `ControlPlaceholder` while its module loads (`HostField` in `form-renderer.tsx`).
- Core's `elements.ts` is the element's contract (`halogen-frontend`, The registry and custom elements): properties go in, `halogen-change` and `focusout` come out, and the element renders into the light DOM. Three props are named differently on an element than on a renderer's component: a field's `id` is `controlId`, its `ariaDescribedBy` is `describedBy`, and a page's `title` is `pageTitle`.
- A custom page's header actions are typed on the server, through `CustomPage::header_actions` with `PageAction<P>`, and the renderer draws them for an element's page and a renderer's page alike.
- The boot check refuses a plugin's component that no module for the panel's renderer and no custom-element module lists, and a host's module written for another renderer (D32).

## Resources

- **Declaration.** A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table`, and optional functions such as `query`, `rules`, `infolist`, `record_actions`, `view_header_actions` and `relation_managers` (`examples/demo/src/admin/resources/*.rs`). `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by its type: `.resource::<PostResource>()`.
- **Generated code.** The macro (`crates/halogen-macros/src/resource.rs`) generates the `halogen::Resource<U>` impl and the typed write path, one call of the model's setter per column of the form, so that the model's hooks and events run. It also builds the View page's per-record infolist, with what the user may see and the states of its entries' suffix actions, from the resource's `record_actions` and `view_header_actions`. Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone, and a type or a function that only generated code calls goes there, never in the crate's root or a builder's module, so that the API that hosts name stays small.
- **The doctor.** The macro also generates `doctor`, which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`crates/halogen/src/console/doctor.rs`). When a feature needs an index, a unique constraint or a column's nullability to work at scale, it adds its check there, so that the doctor flags a table without it.
- **Authorization.** No read or write skips the policy: `view_any`, `view`, `create`, `update` or `delete`, each called as a `laravel::auth::Ability`, always within the resource's `query` scope. A write that one resource makes for another, as an option form does, goes through the other resource's policy and write path.
- **Input.** Sorts, searches and filters are named from the builders' whitelist, never from the request as sent. Keys parse as the model's route key type (`RouteModel::Key`), and a key that doesn't parse is a 404.
- **Projection.** A record reaches the browser as its route key, its title attribute and the table's columns, the form's fields or the infolist's entries, never with a password's value (D11), and a repeatable entry's items as the fields that its entries show. The macro's `without_projection` argument opts out of that.

## Placing the feature in the demo

The demo is The Forge, the reference app (`AGENTS.md`, Demo), and each feature lands where the magazine's work needs it:

1. Read the coverage map in `examples/demo/README.md`, where a planned feature already has its row under "Planned phases". Otherwise, find the model whose work needs the feature: a moderation queue for tabs with counts, a venue for a map, a subscriber list for a large table, a meetup's speakers for a running order, a category's parent for a tree.
2. Prefer a column that the model already has. A column that the domain does need gets a doc comment that says what it means to the magazine, and goes into its table's `create` migration, its factory and the seed: until launch, each table keeps a single migration, so no `add_*` migration is written (D36).
3. Make a denial come from a role of the `Role` enum through its policy, or from a rule on the record, as a post's fee is the admins' through `PostPolicy::view_fee`.
4. Word the acceptance and demo lines of the phase spec for that place, and fill in the map's row in the same commit: the feature, its place, why it belongs there, and the docs link.
5. A feature with no honest place goes in the map's "Not placed" list, as the slider does, with crate tests to cover it. A feature that the magazine needs and Halogen lacks is recorded as a task with its place in the demo, never faked.

Shared `mod.rs` and panel files take appended lines only, so that parallel lanes merge cleanly.

## Lane checklist

1. A feature test in the demo, among the tests of the domain area where the coverage map places the feature, which writes through the panel's routes and asserts on the database and the error bag, or for what a page shows, on its props, including what they must not hold (`testing-halogen`).
2. A `trybuild` compile-fail case for each type bound that the builder adds.
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then a commit of the regenerated `packages/core/src/schema.gen.ts` and corpus files, with the checksum of a corpus file that the version gains.
4. `npm run check`, `types:check`, `test` and `build` at the root, then a commit of `crates/halogen-react/dist` and the demo's theme. Core's Vitest covers the logic that the feature adds there, the renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field, `entries/entry.test.tsx` for an entry and a field's View presentation, `form-renderer.test.tsx` for a layout), and `src/corpus.test.tsx` renders its corpus cases through `@halogenhq/conformance` under axe. `npm run size --workspace @halogenhq/react` checks the bundle's budgets (`halogen-frontend`, Budgets).
5. When the behavior is visual, an E2E step in the demo that finds its elements by role, label and text (`testing-halogen`).
6. Docs: the user docs pages that the feature belongs to, each rewritten whole, as `AGENTS.md` (User docs and skills) has it.
