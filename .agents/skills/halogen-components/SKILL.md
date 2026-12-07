---
name: halogen-components
description: Adds or changes a Halogen form field, layout, table column, filter, entry, widget, action or resource feature end to end — the typed Rust builder over model columns, the schema it emits, its validation and boot checks, its framework-free logic and types in @halogenhq/core and the entry they ship in, its drawing in the React renderer on UI SDK through shadcn's ui-sdk base, the chunk it loads from with its placeholder, its uploads and the places that take them, its conformance corpus, its place in The Forge, its tests and its docs — and decides where a host's or a plugin's own component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A field, a layout, a column, a filter, an entry, a widget or an action crosses the whole stack, and a lane builds every layer of it in one commit:

- the typed Rust builder, and the schema it emits;
- the logic and types that every renderer shares, in `@halogenhq/core`;
- how each renderer draws it, and the chunk it loads from;
- its cases in the conformance corpus;
- its place in The Forge, the reference app;
- its tests and its docs.

The frontend half follows D57: no UI framework outside a renderer. A type comes from Rust, a rule over data belongs to `@halogenhq/core`, and a renderer keeps only what draws. v1 has one renderer, React's, in `packages/react`.

## Where each layer lives

| Layer | Its place |
|---|---|
| The Rust builder | `crates/halogen/src/`: `form/fields/<name>.rs`, `form/layouts/<name>.rs`, `table/columns/`, `table/filters/`, `entries/`, `widgets/`, `export/`, `import/` or `action/` |
| The schema | `crates/halogen-schema/src/`: `components/<name>.rs` for a field, layout, content component, entry or column, `Filter` in `lib.rs`, the actions in `action.rs`, and each page's props in `props/` |
| The TypeScript types | `packages/core/src/schema.gen.ts`, generated from the schema by `cargo test -p halogen-schema` |
| The framework-free logic | `packages/core/src/`, each module beside its Vitest test: conditions in `expr.ts`, a value's encoding and decoding in `form-store.ts`, formats in `format.ts`, the filters' rules in `filters.ts`, the built-ins' names in `components.ts`, and the modules that only a lazy component runs, each its own entry (see [Core first](#the-frontend-core-first-then-the-renderer)) |
| The drawing | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions,widgets}/<kebab-name>.tsx`, built on the primitives in `packages/react/src/components/ui/` |
| The chunk | For a form's controls, layouts and entries, the `chunks` map and its `React.lazy` components at the top of `packages/react/src/components/form-renderer.tsx`; anything else heavy or rare, a `React.lazy` of its own beside the code that opens it |
| The messages | `crates/halogen/resources/lang/en.json`, which holds every text that a builder or the renderer shows |
| The schema corpus | `packages/conformance/corpus/v{VERSION}`, written from the real builders by `crates/halogen/tests/corpus.rs`, with cases for every built-in (D31) |
| The reference app | `examples/demo/src/admin/**`, the tests of the feature's domain area, and the coverage map in `examples/demo/README.md` |
| The compile-fail tests | `crates/halogen/tests/ui/*.rs` for the builders, `crates/halogen-macros/tests/ui/*.rs` for the macros |
| The user docs | The page of `crates/halogen/docs/` where a reader would look for the feature |

## The Rust builder

- **Columns are typed, never strings.** A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts. The bounds are the traits of `crates/halogen/src/model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` and `Code`, or a trait of the component's own, such as `Colors` for a color column and entry, or `EntryItems` for a repeatable entry over a `Json<Vec<T>>`. The `halogen` crate builds without a database driver and so can't name `laravel::model::Column`; the host's `halogen::columns!(Post);` implements `ModelColumn` for the model's columns, and for the fields of a JSON item type such as `Speaker`. Each bound trait carries `#[diagnostic::on_unimplemented]`, so a mismatch fails to compile with a message that says how to fix it.
- **Relations are typed (D21).** A read goes through the relation, as in `TextColumn::relationship(Meetup::venue, Venue::name)`. A written foreign key keeps its column, as in `Select::relationship(Post::user_id, User::name)`, or `Select::tree(Category::parent_id, Category::name, Category::parent_id)`, whose `parent` must hold a key of the related model.
- **Actions are typed (D26).** A component that shows an action names its type, as an entry's `suffix_action::<Publish>()` and a section's `header_actions(Actions::new().add::<PublishNow>())` do, or takes the `UrlAction` itself, as `suffix_url_action(open_original())` does. It never takes a string.
- **Modifiers** consume `self` and return `Self`, under Filament 6.x's names in Rust form (`AGENTS.md`, Names): `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when`, `visible_to`, `searchable`, `sortable`. Shared modifiers come from macros, never from copies:
  - a field type with a `field: Field` member and a `to_builtin` method gets every field's modifiers from `field!(Name<V>)` in `form/field.rs`;
  - a text field adds `derived!` and `trimmed!`, and a live field `modifiers!` from `form/live.rs`;
  - a layout gets its visibility from `visibility!(Name, "..")` in `form/layouts/mod.rs`;
  - a content component, such as a callout or a prime, gets its placement and conditions from `content!`.
- **Enum metadata comes from derives.** A builder that maps an enum's values through `colors`, `icons`, `labels` or `descriptions` takes a list of pairs. The host's enum supplies it as `Stage::colors()`, `Stage::icons()`, `Stage::options()` or `Visibility::descriptions()`, through `#[derive(HasColor, HasIcon, HasOptions, HasDescription)]` (the derives in `crates/halogen-macros/src/options.rs`, the traits in `crates/halogen/src/options.rs`). Rust has no specialization, so a builder never reads those traits itself.
- **The server validates.** A field adds `laravel::validation::Rule`s for its column, and puts hints such as `required` and `maxLength` in the schema, where they only help the user. A check that no rule can express runs in the save, as a tree's walk up its ancestors does, under row locks inside the save's transaction.
- **A misconfiguration stops the boot.** Whatever the types can't rule out, such as an option outside the column's values, a picker's step out of range or a template that doesn't match its columns, panics while the panel builds the form, under `#[track_caller]`, with a message that names the field.
- **Writing.** A field decodes its input through `FormValue` (`crates/halogen/src/form/input.rs`), which maps the column's type to the JSON it reads, and encodes it back for `halogen::testing::FormData`. A column type with no impl fails to compile where the field names it.
- **Files go where a run takes them.** A file field uploads to `{panel}/uploads` (`http/handlers/uploads.rs`) for a target that its token binds to, together with the field's path: a resource's form, the modal of a record or resource action, a schema page's form, or the modal of a page's header action, and in the items of a repeater or the blocks of a builder over a JSON list, a path such as `speakers.headshot` or `sections.sponsor.logo`, which every item shares (`form::located` finds the field at a path). The places whose runs take no uploads refuse a file field at boot, with a message that names the action or the field: a bulk action's modal and a user menu action's (`assert_no_uploads` in `action/mod.rs`) and the items of a `Repeater::has_many`, which are records of their own (`form/fields/repeater.rs`). A relation manager's forms and modals have no target, so their file fields show locked. A component that takes files reuses `FileUpload`'s rules and storage (`form/fields/file_upload.rs`, `has_uploads`) rather than writing its own, as the rich and Markdown editors' attachments do.
- **The server decides what a user sees.** A value the user may not see never reaches the browser. A field's or a layout's `visible_to` leaves it out of the form, and a layout whose components are all hidden leaves itself out. An infolist's `InfolistAccess` (`crates/halogen/src/entries/infolist.rs`) leaves out every entry that `visible_to` or `visible` hides, with its value and the layouts it empties, before the page's props are built. A form that another resource opens, such as a relationship select's option form, follows the same rules under that resource's policy. The renderer never hides a value that the server sent.
- **Markup is sanitized on the server.** A value that renders as HTML, such as `TextEntry::html()`, `markdown()` or a field's Markdown hint, passes through the rich editor's allow-list (`form/fields/rich_editor.rs`) before the page receives it, so a `<script>` that reached the database never runs under the panel's CSP. The allow-list widens only by what an editor declares: its plugins' elements, and its custom blocks, mentions and merge tags.
- **Labels.** The panel's boot check refuses an empty label, naming the resource and the control that carry it (D37).
- **Icons** are the schema's `Icon`. `crates/halogen-schema/src/icon.rs` checks the list against the `lucide-static` release that `LUCIDE_VERSION` names, so every renderer's lucide package can draw each icon.
- **Key bindings are typed.** An action's `key_bindings` take `KeyBinding` and `Key` (`crates/halogen-schema/src/components/key_binding.rs`), never a string. The schema carries one action's bindings as a single string in UI SDK's shortcut syntax, such as `p mod+shift+p`, which the renderer registers as it arrives. The boot check (`crates/halogen/src/action/key_binding.rs`) refuses a binding that two actions of a page share, one that takes the panel's `mod+k`, `?` or a form's `mod+s`, a bare Enter, and one that UI SDK can't match yet: `,`, `.` or `/` with Alt, and `,` or `.` with Shift (vercel-labs/ui#1974). An action that a page shows twice, such as an entry's suffix action, leaves its bindings to the first place it shows.
- **A heavy dependency** sits behind a default-on cargo feature in `crates/halogen/Cargo.toml`, as `xlsx`, `custom-components` and `generators` do, and CI's `--no-default-features` clippy run keeps the crate building without it.
- **No framework in the crates.** The code, comments, stubs and tests of `halogen`, `halogen-schema` and `halogen-macros` name no UI framework, as the root `npm run check` enforces, so test data that needs a word picks a different one.
- **No escape hatches.** Nothing the type system can express gets a string-typed API, and nothing reaches into the framework's internals (`writing-laravel-rust-packages`).

## The schema

- Every built-in has a module of its own in `crates/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and round-trip tests. `components/mod.rs` registers it with its `mod` and `pub use` lines and its `BuiltinComponent` or `BuiltinColumn` variant, and its types join `declare!` in `typescript.rs`.
- A builder produces its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, then converts it into the open `Component` or `Column`. A filter produces a `Filter`, and its `component` names what draws it.
- Keys are camelCase, under Filament's names. An option that is off by default is skipped while off, so a component that doesn't use it keeps the schema it had. A setting that every renderer reads belongs to the schema object that owns it, as a form's width is `Form.maxWidth`.
- A page's prop is a field of its props type in `crates/halogen-schema/src/props/`, never a key that only a handler adds: `halogen::testing` reads every page into its type with unknown fields denied, and `tsc` checks the renderer against the generated type. A page that the panel gains adds its variant to `PageComponent`.
- A built-in's cases go in `crates/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`crates/halogen-schema/src/corpus.rs`, whose `FROZEN` is 1), so renaming or removing a key breaks it. An optional key or a built-in that the version gains adds its cases in a file of their own, whose checksum joins `v{n}.sha256` (`shasum -a 256 *.json > ../v{n}.sha256` in the version's directory).

## The frontend: core first, then the renderer

**`@halogenhq/core`** holds everything that a second renderer would otherwise write again:

- the types, which come from `schema.gen.ts` and are never copied by hand, beside core's hand-written `FieldProps<C>` (`types.ts`) that every built-in field receives: `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled`;
- the built-ins' names and predicates (`components.ts`), which every built-in joins, among them `isPresented`, which says which fields a View page shows as a value;
- the value a field starts with (`initialValue` in `form-store.ts`) and the JSON it writes, a condition's operator (`expr.ts`, whose cases in `crates/halogen-schema/fixtures/expr-cases.json` both evaluators run), a formatter, a URL check, a rule of the table's layout, and the filters' rules (`filters.ts`);
- the rules of uploads, images, the editors, charts and the import's dialog.

Nothing in core draws, and of Inertia it imports `@inertiajs/core` alone; anything else fails the neutrality gate (`halogen-frontend`).

Where a module of core goes depends on who runs it. Every module that `src/index.ts` exports joins the panel's shell chunk, which every page loads under its 130 kB budget. A module that only a lazy component runs is therefore an entry of its own, which only that component imports, so the shell leaves it out. Core has six such entries beside its index:

| Entry | What it holds | Who imports it |
|---|---|---|
| `@halogenhq/core/registry` | The registry of a host's components, pages, elements, icons and editor extensions | Asset modules, and the renderer's `lib/registry.ts` |
| `@halogenhq/core/upload` | `uploadFile` to `{panel}/uploads`, `UploadTarget` and `actionUploadTarget`, `storedFileName`, and `createUploadQueue` for `maxParallelUploads` | The file field, the editors' attachments and the action modal |
| `@halogenhq/core/image` | `prepareImage`, which turns an image upright, crops and scales it before it uploads, with `centeredCrop` and `preparesImages`, on UI SDK's image code | The file field |
| `@halogenhq/core/rich-content` | The editors' routes: mentions, a custom block's form, preview and stored preview, and a Markdown image's text | The rich and Markdown editors |
| `@halogenhq/core/chart` | `CHART_LABELS_HOOK`, `formatBucket`, `isPartialBucket`, `isChartEmpty` and `comparisonChange` | The chart widget and the stats overview |
| `@halogenhq/core/import` | `importHeaders`, which reads a CSV file's header as the server does, `guessHeader` and `importMapping` | The import's dialog |

An entry that core gains is a key of the `exports` in `packages/core/package.json`, with its `@halogenhq/source` condition, and an entry of `vite.lib.config.ts`'s library build; the comment at the top of `src/index.ts` names it among the others.

**The React renderer** holds what draws the component:

- **A field** is a controlled component over `FieldProps`, exported as `<Name>Field` from `fields/<kebab-name>.tsx`, whose `onChange` writes the JSON value that the server reads. It draws `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, and passes the last the `error` that the form store hands it. `form-renderer.tsx`'s `Control` renders it in the case of its `component`, with the props that `controlProps` builds. `showsReadOnly` lists the controls that show a read-only value themselves; every other control shows it disabled.
- **A field on the View page.** A View page without an infolist shows each field as its value, through `FieldValue` in `entries/field-value.tsx`, which `form-renderer.tsx` renders in view mode: text, the chosen option's label, a date, a swatch, code, or rendered Markdown and rich text, with no control, hint, placeholder or toolbar. A field adds its case there, or joins those that core's `isPresented` leaves out and that keep their read-only control on the View page: a hidden field, a file upload, a repeater, a builder, a slider, a rich editor on JSON and a field with affix actions.
- **A layout** is a case of `Layout` in `form-renderer.tsx` over its file in `layouts/`, or `fields/section.tsx` for a section. It places its children with the grid helpers of `fields/grid.tsx`: the form's own grid, and a layout that keeps the form's columns, span each child across every column, while a layout with columns of its own gives each child one. It hides itself through `isHidden` once every child is hidden.
- **An entry and its column look alike.** An entry shows its value as the column of its kind does and reuses that column's pieces, such as `TEXT_SIZES` and `FONT_WEIGHTS` from `columns/text-column.tsx`, `ColorSwatches` from `columns/color-column.tsx` and `IconValue` from `columns/icon-column.tsx`. The value is in the foreground color, under a small, muted label.
- **Dispatch.** `form-renderer.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with core's `isBuiltin` and switch on `component`, so `tsc` flags a built-in until it has its case. A filter's `component` is a plain string, so a filter's case goes into `filterControl` in `filters/table-filters.tsx` by hand, and an unknown filter draws nothing.
- **Primitives** come from `src/components/ui`, shadcn's ui-sdk files over UI SDK, used through UI SDK's documented API. Before using a prop or a part that the shadcn file doesn't use yet, read the component's page in `node_modules/@ui-sdk/react/docs/components/`; never write UI SDK's API from memory. Take the behavior UI SDK provides instead of handling keys by hand: the pickers are `@ui-sdk/react/date-picker`, `time-input` and the calendar of `ui/calendar.tsx`, whose `range` mode draws a date range; a slider is `ui/slider.tsx`; a tree select is `@ui-sdk/react/tree`; a color picker is `@ui-sdk/react/color-picker` beside the field's swatches; a list of tags is a multiple `Combobox` with chips and free values; the image editor is UI SDK's image cropper; options from the server load through `useAsyncOptions`; and a shortcut registers through `useKeyBindings`.
- **Accessibility.** Every control is labelled and works from the keyboard. A composition of UI SDK's parts follows its WAI-ARIA pattern, and its test runs `checkPattern` from `@ui-sdk/core/testing`. Every text the control announces comes from the catalog. A value shown only as an icon or a swatch carries its label, beside it, on hover and focus, or for screen readers.
- **Styling** uses the utilities of Precision's tokens (core's `css/`) in light and dark mode, never a hard-coded value, with logical sides (`ps-`, `me-`, `text-start`), and keeps a built-in's `data-halogen-*` hook where it has one.
- Everything else is `halogen-frontend`'s: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), the requests in flight, toasts and shortcuts, the Content Security Policy, the bundle's chunks and budgets, and the build.

### Loading a component by chunk

A page loads only the code that its schema draws, so `FormRenderer` holds few components itself:

- **With the form.** A text input, a textarea, a checkbox, a toggle, the light layouts (section, grid, group, flex, fieldset and fused group) and the content components (callout, actions, empty state, text, icon, image and unordered list) are static imports of `form-renderer.tsx`. The login form, which draws text inputs and a checkbox, loads no other control, and `examples/demo/e2e/posts-table.spec.ts` holds the login page's first load under its budget (`halogen-frontend`, Code splitting and budgets).
- **From a chunk of its own.** Every other control, the tabs and the wizard are keys of the `chunks` map at the top of `form-renderer.tsx`: the select, tree select, date-time, date range and time pickers, checkbox list, radio, toggle buttons, tags input, key-value, color picker, slider, file upload, repeater, builder, and the rich, Markdown and code editors. The entries that a form shows load from `entryChunk` (`entries/entry.tsx`), and a View page's values from `valueChunk` (`entries/field-value.tsx`).

A field or a layout that the form gains loads from its own chunk, unless nearly every form draws it, as the four controls above do. Registering it takes three steps in `form-renderer.tsx`:

1. Add its loader to `chunks` under its schema name: `Name: () => import('@/components/fields/<kebab-name>')`. The map `satisfies Partial<Record<BuiltinComponent['component'], …>>`, so a key that names no built-in fails `tsc`.
2. Declare its lazy component next to the others with `lazyExport(chunks.Name, 'NameField')`, which wraps the module's named export in `React.lazy`, and render that in its case of `Control` for a field or `Layout` for a layout. A static import of the module anywhere the form's chunk reaches would pull it back into every form, so there is none.
3. Give it a placeholder that holds its place while the chunk loads:
   - a field gets `FieldPlaceholder` from `BuiltinField`'s `Suspense` without further work: its label, through `FieldHeading`, above a box of `--control-h` (`ControlPlaceholder`);
   - an editor that starts taller than a control joins the editors in `BuiltinField`'s `editor` test and gets `EditorPlaceholder`: its label, then a box with the toolbar's row and the editor's height, which tells assistive technology `forms.fields.editor.loading` as a `status`;
   - a layout wraps its case in `<Suspense fallback={<LayoutPlaceholder />}>`, a row as tall as its tabs or steps and a block below;
   - a field that a layout's case renders, such as a date range, wraps itself in its own `Suspense`, whose fallback draws the field's label above `ControlPlaceholder`; for the range, that label is a `FieldLegend` in a `FieldSet`.

   A placeholder draws no control: beside the label, its box is `aria-hidden`, or a `status` for an editor. It holds the layout, so the form doesn't jump as the chunk arrives, and it takes no input that the control would then lose.

As the form mounts, `preload` starts the loader of every component in its schema, so the chunks load side by side rather than one after another. It walks `children` and a builder's `blocks`, so a field inside tabs, a repeater or a block doesn't wait for its parent's chunk; a component that nests children under another key extends `preload` in the same change. On a View page, `preload` starts `valueChunk` rather than the control's chunk for a field that `isPresented` shows as its value, so the value of a field the form gains is a case of `FieldValue`. A chunk that has loaded renders at once in the next form, with no placeholder.

Beyond the form's own chunks, a piece that brings a heavy library, or that opens rarely, loads through a `React.lazy` of its own beside the code that opens it:

- in forms: the code entry's CodeMirror (`entries/entry.tsx`), the rich text's Markdown renderer (`entries/field-value.tsx`), a relationship select's option form dialog (`fields/select.tsx`), the form actions' triggers (`fields/form-actions.tsx`), the image editor, which brings UI SDK's cropper and loads the first time a file field opens it while the file's row holds its place (`fields/file-upload.tsx`), and a custom block's modal, which brings the form renderer (`fields/rich-editor/block-dialog.tsx`);
- in lists: the date filter's calendar (`filters/table-filters.tsx`, behind a skeleton of `--control-h`), the column manager, the bulk bar, the cards, the row expansion, the tabs and the View modal (`data-table.tsx`), and the export's and the import's dialogs (`actions/header-actions.tsx`);
- in widgets: the chart widget, whose Recharts loads with the first chart (`widgets/widget.tsx`).

The columns, the filters and the infolist's entries load with the table's and the View page's chunks, so a column or a filter that brings a heavy library loads it the same way, behind its own `React.lazy`, and the posts list's chunks stay within their budget.

A test that renders a form with a lazy control, layout, entry or form action waits for it with a `findBy*` query before reading the form, so it passes alone and after another test has already loaded the chunk (`testing-halogen`).

### Files, editors and widgets

- **A form's uploads.** `FormRenderer` takes `files`, the form's `UploadTarget` and the URLs of the files the record holds: the resource form passes its resource and record, a schema page its slug, and the action modal the target that `actionUploadTarget` derives from the run's endpoint. A form without `files`, such as a relation manager's, can't upload, so its file fields show locked. Inside a list's items, a field uploads under its path in the form, which the renderer's context builds as it descends: the list's name, a builder block's type, and the field's name, as `sections.sponsor.logo`, which every item shares; relationship selects in items search their options under the same path. An upload is a background request, so `uploadFile` starts it once no save is in flight, and the form doesn't save while a file uploads.
- **The rich editor** lives in `fields/rich-editor/`: `index.tsx` holds the field, `toolbar.tsx` and `tools.ts` the toolbar, its groups, dropdowns and floating toolbars, `extensions.ts` the TipTap extensions that the server's allow-list keeps, `custom-block.tsx` a custom block's node, which shows the server's preview of its stored config, `block-dialog.tsx` the block's modal, and `suggestions.tsx` the mentions' and merge tags' lists. A plugin's extensions load from the registry (`registerHalogenEditorExtensions`), on the panel's one `@tiptap/core`, which the renderer shares through the import map.
- **Widgets** draw in `widgets/widget.tsx`. Each widget's data is a page prop of its own, which `<Deferred>` holds behind a skeleton the widget's height, or its `placeholderHeight`, until it arrives, and whose failure offers to load it again. A chart's prop waits, under `WhenShown` (`components/when-shown.tsx`), until the chart scrolls into view and no save is in flight, unless the widget is eager. A widget's `visibleFrom` hides it below its breakpoint, so its chart never scrolls into view there and its data never loads. A chart puts the renderer contract's `data-halogen-chart-labels` hook (`CHART_LABELS_HOOK`) on each label of its category axis, which the conformance corpus and the screenshots' stylesheet find it by.

## A host's or a plugin's own component

A host's or a plugin's component has one Rust type per kind, whatever draws it: `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` (`crates/halogen/src/custom.rs`), `CustomWidget` (`widgets/widget.rs`) and `HookComponent` (`render_hook.rs`), each with its `COMPONENT` name and its typed `Props`, which ts-rs exports. The asset module that registers it decides what draws it, so a component moves between the two kinds below with no change in Rust:

| Kind | Its loader calls | Its module | Its generator |
|---|---|---|---|
| A component of the renderer, such as a React component | `registerHalogenComponent(name, () => import(..))` or `registerHalogenPage(name, load)` | `AssetModule::new::<React>(url)` or `embedded::<React>(..)`, which only that renderer loads | `make:halogen-component Name` (with `--column` or `--entry`) or `make:halogen-page Name --custom`, which write from the renderer's stubs in `crates/halogen-react/stubs/` |
| A custom element, which any renderer hosts | `registerHalogenElement(name, tag, load)` | `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)`, which every renderer loads | The same commands with `--element`, and `--widget` or `--hook` besides, which write from Halogen's `element.*.js` stubs in `crates/halogen/src/console/stubs/` |

- A custom element suits what must run under any renderer, such as a plugin that other applications install, as the demo's Redirects notice is. A renderer's component suits the application's own pieces, which build on the renderer's primitives, as The Forge's map picker and Calendar do.
- Either kind loads on first use. The React renderer wraps a registered loader in `React.lazy` (`lib/registry.ts`), and a host's field holds its place with its label and `ControlPlaceholder` while its module loads (`HostField` in `form-renderer.tsx`).
- The element's contract is core's `elements.ts` (`halogen-frontend`, The registry and custom elements): the props arrive as properties, the element reports through `halogen-change` and `focusout`, and it renders into its light DOM. Three props take other names on an element: a field's `id` becomes `controlId` and its `ariaDescribedBy` `describedBy`, and a page's `title` becomes `pageTitle`.
- A custom page declares its header actions on the server, typed, through `CustomPage::header_actions` and `PageAction<P>`; the renderer draws them the same way whether an element or a renderer's component draws the page.
- A rich editor's plugin is a `RichEditorPlugin` in Rust, naming the elements, nodes and marks that the sanitizers keep, and a module that registers its TipTap extensions with `registerHalogenEditorExtensions(name, load)`.
- The boot check refuses a host's module written for a renderer other than the panel's, and a plugin's component that neither a module for the panel's renderer nor a custom-element module lists (D32).

## Resources

- **Declaration.** A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table` and optional functions such as `query`, `rules`, `infolist`, `record_actions`, `view_header_actions`, `relation_managers`, `export`, `import`, `header_widgets` and `footer_widgets` (`examples/demo/src/admin/resources/*.rs`). `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by its type: `.resource::<PostResource>()`.
- **Generated code.** The macro (`crates/halogen-macros/src/resource.rs`) generates the `halogen::Resource<U>` impl and the typed write path, one call of the model's setter per column of the form, so the model's hooks and events run. It also builds the View page's infolist for each record, with what the user may see and the states of its entries' suffix actions, from the resource's `record_actions` and `view_header_actions`. Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone. A type or a function that only generated code calls goes there, never in the crate's root or a builder's module, so the API that hosts name stays small.
- **The doctor.** The macro also generates `doctor`, which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`crates/halogen/src/console/doctor.rs`). A feature that needs an index, a unique constraint or a column's nullability to work at scale adds its check there, so the doctor flags a table that lacks it.
- **Authorization.** No read or write skips the policy: `view_any`, `view`, `create`, `update` or `delete`, each called as a `laravel::auth::Ability`, always within the resource's `query` scope, and for exports and imports the `ResourceAbility::Export` and `Import` that fall back on them. A write that one resource makes for another, as an option form does, goes through the other resource's policy and write path.
- **Input.** A sort, a search or a filter is looked up in the builders' whitelist by name, and the request never names a column directly. A key parses as the model's route key type (`RouteModel::Key`), and one that fails to parse answers 404.
- **Projection.** A record reaches the browser as its route key, its title attribute and the table's columns, the form's fields or the infolist's entries, never with a password's value (D11), and a repeatable entry's items as the fields its entries show. The macro's `without_projection` argument opts out of it.

## Placing the feature in the demo

The demo, The Forge, is the reference app (`AGENTS.md`, Demo): a feature lands where the magazine's own work calls for it, which these steps find:

1. Read the coverage map in `examples/demo/README.md`, where a planned feature already has its row under "Planned phases". Otherwise, find the model whose work needs the feature: a moderation queue for tabs with counts, a venue for a map and a grid of photos, a subscriber list for a large table and its workbook, a meetup's speakers for a running order and its decks for an action's upload, a category's parent for a tree.
2. Prefer a column the model already has. A column that the domain does need gets a doc comment that says what it means to the magazine, and goes into its table's `create` migration, its factory and the seed: until launch, each table keeps a single migration, so no `add_*` migration is written (D36).
3. Let a denial come from a `Role` through the policy, or from a rule on the record, as `PostPolicy::view_fee` keeps a post's fee to the admins.
4. Word the phase spec's acceptance and demo lines for that place, and fill in the map's row in the same commit: the feature, its place, why it belongs there, and the docs link.
5. A feature with no honest place goes into the map's "Not placed" list, as the slider and a repeater item's upload do, with crate tests to cover it. A feature that the magazine needs and Halogen lacks is recorded as a task with its place in the demo, never faked.

Shared `mod.rs` and panel files take appended lines only, so parallel lanes merge cleanly.

## Lane checklist

1. A feature test in the demo, in the crate of the domain area where the coverage map places the feature. It writes through the panel's routes and asserts on the database and the error bag, or, for what a page shows, on the page's props, what they must leave out included (`testing-halogen`).
2. A `trybuild` compile-fail case for each type bound the builder adds.
3. `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus`, then a commit of the regenerated `packages/core/src/schema.gen.ts` and corpus files, with the checksum of any corpus file the version gains.
4. `npm run check`, `types:check`, `test` and `build` at the root, then a commit of `crates/halogen-react/dist` and the demo's theme. Core's Vitest covers the logic the feature adds there; the renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field, `entries/entry.test.tsx` for an entry and a field's View presentation, `form-renderer.test.tsx` for a layout, `widgets/widget.test.tsx` and `widgets/chart.test.tsx` for a widget); and `src/corpus.test.tsx` renders its corpus cases through `@halogenhq/conformance` under axe. `npm run size --workspace @halogenhq/react` checks the bundle's budgets (`halogen-frontend`, Code splitting and budgets).
5. For behavior that the browser decides, an E2E step in the demo, which finds its elements by role, label and text (`testing-halogen`).
6. Docs: each user docs page the feature belongs to, rewritten whole, as `AGENTS.md` (User docs and skills) requires.
