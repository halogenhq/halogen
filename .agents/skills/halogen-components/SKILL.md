---
name: halogen-components
description: Adds or changes a Halogen form field, layout, table column, filter, entry, widget, action or resource feature end to end. Covers the typed Rust builder and its shared setters, Halogen's vocabulary and setter grammar with the assistant's words, what the server decides (validation, the one write path, the query's whitelist, boot checks, uploads, visibility, sanitizing, and the gates that the AI tools pass), the schema and its contract, the files that each kind touches in core and in the React renderer, its chunk and placeholder, interactive controls and the agent bridge left out, a host's or a plugin's own component, resource declarations and what the macros generate, tenant ownership, several panels, and the feature's place in The Forge, its tests and its docs. Use for any change that adds, renames, moves or removes one of them, and for naming anything public.
---

# Building a Halogen component

Start with the declaration and follow the feature through both backends to the page. Use `writing-halogen-go-packages` for Go builders. The vocabulary, contract, corpus, HTTP cases and official locales are common to both editions.

The path, in order, in one change:

1. Name the feature and its setters. Decide its rules in each panel, under a tenant and for the AI tools.
2. Describe what goes on the wire in `contract/v1`, then the schema's type, the corpus case and the parity declarations.
3. Write the builder, and everything that the server decides.
4. Put the rules that two renderers would share in `@halogenhq/core`. Draw in the renderer.
5. Give it its place in The Forge, its tests and its docs.

| Read | For |
|---|---|
| [references/vocabulary.md](references/vocabulary.md) | Each term's one meaning, the assistant's among them, the setter grammar in full, where Go's shape differs |
| [references/resources.md](references/resources.md) | Declarations, hooks, pages, navigation, capabilities, what the macros write, authorization, queued work, realtime |
| [references/tenants-and-panels.md](references/tenants-and-panels.md) | Who owns a resource's records, and one definition in several panels |

Load `halogen-frontend` with the renderer's half, `ui-sdk` with anything that a person types into, presses, opens or drags, `testing-halogen` before you write a test, and `writing-halogen-docs` before you write a page.

## Where each layer lives

| Layer | Place |
|---|---|
| Forms | `rust/halogen/src/form/`: `fields/`, `layouts/`, `rules/`, `field/macros.rs`, `expr.rs`, `live.rs`, `input.rs`, `related.rs` |
| Tables | `rust/halogen/src/table/`: `columns/`, `filters/`, `builder.rs`, `to_schema.rs`, and a file per part of the query |
| Entries, widgets, actions | `entries/`, `widgets/` and `action/` in `rust/halogen/src/` |
| Pages | `page/`, `custom/`, `dashboard.rs`, `cluster.rs`, `relation_manager.rs` |
| Columns and engines | `model_column.rs` for what a model's column can do, `model_database.rs` for what depends on the database |
| Resources | `resource/`, `hooks.rs`, and the macros in `rust/halogen-macros/src/` |
| AI | `ai/` for a resource's AI access, the credentials and the tools, `assistant/` for the conversations and their runs, `screens/` for what the assistant composes |
| Schema | `rust/halogen-schema/src/`: `components/`, `filter.rs`, `table.rs`, `action.rs`, `props/` |
| Contract | `contract/v1/*.schema.json`, by `contract/README.md`'s rules |
| Core and the renderer | `packages/core/src/`, `packages/react/src/components/` |
| Evidence | `conformance/corpus/v1/`, `conformance/parity/`, `conformance/vectors/`, `conformance/http/`, `conformance/assistant/` |
| The Forge | `rust/examples/demo/` |

A module that outgrows a file becomes a directory of its name, with the shared code in `mod.rs`, a file per concern and the unit tests in `tests.rs`.

## Words and setters

One concept has one word in Rust, in Go, on the wire, in the tests and in the docs. Look it up in [the vocabulary](references/vocabulary.md) before you name anything. The concept's name comes from Filament 6.x or from Laravel, and the grammar around it from the language. The assistant's words (assistant, provider, conversation, run, step, tool, proposal, approval, shared context, screen, part) are Halogen's own, since Filament has none of them.

What a setter takes decides its suffix:

| Rust | Takes | Example |
|---|---|---|
| `x(value)`, `x()` | A fixed value, or nothing for a flag | `label("Title")`, `required()` |
| `without_x()` | Nothing: turns a default off | `without_optimistic()` |
| `x_on(operation)` | An `Operation` | `hidden_on(Operation::Edit)` |
| `x_when(expression)` | An `Expression` that the browser and the server both evaluate | `visible_when(field(Post::stage).eq("ready"))` |
| `x_with(closure)` | A closure that runs on the server, or one over a builder that Halogen hands it | `default_with(..)`, `add_with::<Publish>(..)` |
| `x_for(ability)` | A policy's ability | `visible_for(PostPolicy::view_fee)` |
| `x_from(size)` | A `ContainerSize` | `visible_from(ContainerSize::Md)` |

- One setter takes one kind of argument, and never a `bool`.
- Use the setter that a sibling builder already has for the concept.
- A rename reaches the types, the messages, the tests and the docs in the same change, with no alias (D36). It goes in the upgrade guide of the minor that ships it.

## The builder in Rust

### Types carry the mistakes

- **A column, never a string.** Take `C: ModelColumn<M>`, and bound `C::Value` by what the component accepts: `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` or `Code`. A component may have a bound of its own, as `Colors` and `EntryItems` are.
- **A relation, by its declaration (D21).** A read goes through the relation, `TextColumn::relationship(Post::user, User::name)`. A write binds the foreign key, `Select::relationship(Post::category_id, Category::name)`. Related records are `Repeater::has_many(Meetup::agenda_items)`, whose item form binds the related model.
- **An action, by its type (D26):** `suffix_action::<Publish>()`, `ActionResult::undo::<A>()`, `AiAccess::read().action::<Publish>()`.
- **A panel, by its type:** `url_in::<Write>(..)`.
- **A query of the host's, by a closure.** `Tab::query_with`, `TernaryFilter::query`, `Sort::named(..).query_with`, `Table::search_with`. Nothing refers to a method by its name.
- **The value, by `FormValue`** (`form/input.rs`), which maps a column's type to its JSON, its schema and back.

Give each bound a `#[diagnostic::on_unimplemented]` that says what to write instead, and a case in `rust/halogen/tests/ui/`.

### Setters come from the shared macros

| Builder | Macros |
|---|---|
| A field | `field!`, with `derived!`, `trimmed!`, `modifiers!`, `text_rules!`, `date_rules!` and `affix_actions!` for what its kind adds |
| A layout, a content component | `visibility!`, `content!` |
| A column | `column!`, with `editable!` for a cell that writes |
| A filter, a query builder's constraint | `filter!`, `constraint!` |
| An entry | `entry!`, `entry_component!`, `form_entry!` |
| An action's trigger | `trigger_methods!`, `trigger_style_methods!` |

- A setter that several kinds have goes in the macro, so that all of them gain it with one doc.
- Setters consume `self` and return `Self`.
- Implement `Debug` on every public type, without the closures (`finish_non_exhaustive`).
- A field provides its `Field` and `to_builtin`, which returns the schema's type.

### Labels are worded per request

Keep the label until the request builds the schema. A panel can serve several languages. Resolving a field's label at boot would give every reader the same words.

- Accept `impl Into<Label>` for a label, placeholder or title. A caller can pass text or a variant of an enum that derives `halogen::i18n::Catalog`.
- A host component's `Props` can hold a `Label`. In Go, use `i18n.Label`. Both serialize in the request's locale. An action keeps its label beside the schema for the toast and the queued run.
- Core and every official plugin maintain complete English (`en`) and Vietnamese (`vi`) messages (D82). Define core keys in `packages/core/lang/en.json` and supply both translations in the same change.
- Hosts add interface locales through their own catalogs. An application's labels must cover every panel locale. A third-party plugin must supply English and can fall back to it for locales it omits. The boot check covers every key in every locale a catalog supplies (#821).

What only the model reads, as the assistant's `instructions` and a resource's AI `description`, is a `String`: the user never sees it.

An enum's colours, icons, labels and descriptions are lists that the host passes, as `.colors(Stage::colors())`, from `HasColor`, `HasIcon`, `HasOptions` and `HasDescription`.

### Sizes follow the container

Spans, starts and orders take `impl Into<Responsive<T>>` keyed by `ContainerSize`, and grids take `impl Into<Columns>`. The server spreads a bare column count over the container's sizes (`halogen-schema`'s `components/responsive.rs`), so every renderer gets the same steps. `ScreenSize` is for what depends on the window, such as the sidebar.

### Features and drivers

- A heavy dependency is a default feature of `rust/halogen/Cargo.toml`, and a framework's opt-in is off by default. CI lints the crate without its default features too.
- What differs by engine is decided at run time, in `model_database.rs`. Halogen names no driver.
- No UI framework is named in the neutral crates (D57), in a comment either.

## What the server decides

The browser is told the outcome. It never holds the rule alone.

### Validation

- A rule is a `laravel::validation::Rule` on the column (`form/rules/`). The schema's `required` and `maxLength` only help the user.
- What a rule can't see, such as a cycle in a tree, is checked in the write's transaction.
- An error names the field by its label, on every path: the save, an upload, an action's modal, a proposal.
- Precognition authorizes and validates as the write does, and stops before it.

### One write path

A record changes through its resource's form and generated write, which hold the policy, the rules, the hooks, the tenant, the version and the events. Add a way to write by calling it, not by writing beside it:

- an editable cell is an update of one field, which needs a field on the edit form;
- an undo puts back the fields that `ActionRan` and `BulkActionRan` recorded, through the same update;
- an option form and a has-many repeater use the related resource's write, under its policy;
- a related value saves in the record's transaction, through its `RelatedValue`'s `check` and `save`;
- a tool's write and the assistant's approved proposal are the same update, create, delete or run, with the origin `Origin::Assistant` or `Origin::Mcp`;
- a host's `create_record`, or `CreateAction::create_with`, replaces the model operation inside the path.

### What shows before the reply

`optimistic(RowPatch::new().set(Comment::status, CommentStatus::Approved))` is for an action without input. `optimistic_with` computes the patch from the record, so it sends the record's version. A refusal puts the rows back with a toast, and a success shows what the server saved.

### The table's query

- A sort, a group, a search, a tab, a filter and a constraint are looked up among what the table declares. The server ignores the rest, and never takes a column's name from the input.
- The sizes are bounded: the sort's levels, the search's terms, the query builder's rules and depth, the records per page, the selection. The constants are beside each part in `table/`.
- A saved view is checked when it is saved and again when it applies.
- How a table searches is its `SearchMode`, and how far it counts its `count_limit` (D41, D42).

### What the AI tools reach

A resource opens itself to AI in `fn ai()`, a method of `ResourceHooks` (`AI` on a Go resource). `AiAccess::read()` is the default, `none()` keeps the resource out, and `create`, `update`, `delete`, `action::<A>()` and `bulk_action::<A>()` each open one more operation. `without_fields` keeps columns out of every answer, and so out of every search, filter, sort, aggregate and shared form.

The toolbox's gates run in this order, for the MCP server's clients and for the assistant alike:

1. the resource's `fn ai()`;
2. the policy that the panel's pages ask for the same operation;
3. the tenant's and the resource's scope;
4. the hidden fields, which `resource/withheld.rs` and Go's `hidingAccess` keep out;
5. validation;
6. the version.

- **A way to read or write records that you add** reaches the tools through these gates, never beside them. A feature that hides a field from a user hides it from the tools too.
- **No gate depends on the model's behaviour.** A record's text reaches the model as a tool result alone, and a test scripts a model that does what an attacker asks.
- **Every write asks.** The assistant's write is a proposal, checked before the user sees it and frozen with its records and versions. Every gate runs again on the frozen call after the approval.
- **What only the panel's pages can do**, as a password confirmation, a file or a redirect, is refused with a link to the page.
- **A shared form's values** reach the model for the fields that the user's form shows and `fn ai()` leaves open, without passwords, secrets and files. `suggest-edits` suggests a value only for those fields, checked as the form's input through the resource's write, which stops before it saves.
- **A screen's query** names columns that the viewer sees and the resource opens, through the same reads that a typed widget runs.

### Uploads

A file goes to `{panel}/uploads` before the save. Its `UploadTarget` says what the form belongs to: a resource with its record or action, a page with its action, or a record's page. The handler asks what the save or the run would ask, and the token that it returns holds the target, the field's path and the session.

- A field in a list has the list's path, as `speakers.photo`.
- Use `FileUpload`'s rules and storage for each thing that takes a file, the editors' images among them.
- A save keeps the stored files of what it doesn't write, such as an item of a related record (`keep_unwritten`).
- Where a run has no target, such as a bulk action's modal, the boot refuses the field (`assert_no_uploads`).

### What the user sees

- **Leave it out of the props.** An entry, a column, a field or a layout that `visible_for` denies isn't sent, nor what it emptied. Its sort, its search, its group and its constraint go with it.
- **Read-only** is a value without a control: `editable_for` on a field or a cell, `read_only_for` on a table.
- **A link, a tab or a page** that the user can't open isn't listed.
- **HTML is sanitized before it leaves,** a stored body and a Markdown hint too. The rich editor's allow-list is in `form/fields/rich_editor/sanitize.rs`, and an element that the editor gains joins it there. The assistant's answer is Markdown that the browser draws without HTML or images.

### What stops the boot

What the types can't catch is a problem of the boot, which reports all of them at once (`BootChecks` in `rust/halogen/src/boot.rs`). Name the resource, the component and what to write instead. A constructor panics with `#[track_caller]` only for what is wrong on its own.

Each area has its function, and a check that you add joins it: `Form::check`, `Table::list_problems`, `source_problems`, `editable_problems`, `tenant_problems`, `navigation`'s `problems`, `action/key_binding.rs`, the panel's AI problems in `panel/ai.rs`. Two general rules:

- A label is never empty (D37).
- A setting without effect is refused, not ignored, as `screens` without an assistant or an AI action that the resource doesn't run.

What a macro can see is a compile error at the argument instead. What only the database knows, such as a missing index, is the doctor's.

## The schema

1. Write the wire in `contract/v1` first. `testing-halogen` has the commands that copy it and generate the types.
2. Give a built-in a module in `rust/halogen-schema/src/components/`, with `builtin!` or `builtin_column!`, and its variant in `BuiltinComponent` or `BuiltinColumn`. A filter uses `builtin_filter!` in `filter.rs`.
3. Test its round trip beside it.
4. Add the corpus file from the contract and these rules, then the declaration in both languages or its entry in `known-missing.json`. `testing-halogen` has the rules of parity, and `contract/README.md` what may change in v1 (D31).

- Keys are camelCase with Filament's property names. A record's attributes keep their columns' names.
- Leave out what is off or absent. A member that may be absent or `null` keeps the two apart, as `Option<Option<T>>` in Rust and `schema.Nullable[T]` in Go, with a presence case.
- Resolve on the server what each renderer would otherwise compute.
- An icon is the schema's `Icon`, a Lucide name of `contract/v1/icons.schema.json` or the host's `custom:<name>`.
- A key binding is UI SDK's shortcut string, from a typed `KeyBinding`.

## Core, then the renderer

Put a rule in core when a second renderer would need it: what a field decodes, when it shows, what a request sends, how a value reads. Core gets its test there. `halogen-frontend` lists core's modules and entries, and what each may import.

Then touch, in `packages/react/src/components/`:

| Kind | Drawing | Registered in |
|---|---|---|
| Field | `fields/<name>.tsx`, as `<Name>Field` over `FieldProps` | `Control` in `form/form-field.tsx`, and `form/form-chunks.ts` |
| A field's value on a View page | `entries/field-value.tsx` | Its switch, or core's `isPresented` when the View page keeps the control |
| Layout, content component | `layouts/`, or `fields/section.tsx` and `fields/grid.tsx` | `Layout` or `Content` in `form/form-renderer.tsx` |
| Entry | `entries/<name>-entry.tsx` | `EntryContent` in `entries/entry.tsx` |
| Column | `columns/<name>-column.tsx` | `columns/column-cell.tsx`, or `columns/editable-cell.tsx` with core's `isEditableColumn` |
| Filter | `filters/` | `filterControl` in `filters/table-filters.tsx` |
| Widget | `widgets/` | `Content` in `widgets/widget.tsx` |
| Action | `actions/` | `actions/builtin-actions.tsx` for a built-in's labels and icons |

Rules of the kinds:

- **A field** is controlled. It writes what the server decodes through `onChange`, and takes its ids, its error and its help from the props. A control that shows its own read-only state joins `showsReadOnly`. The others are disabled. The assistant's suggestion for it shows under it, drawn by the field's wrapper in `form/form-renderer.tsx`, so a field draws nothing for one.
- **A layout** hides when all of its children are hidden. It gives them their columns and spans through core's `placement`, and moves the focus to what it opens.
- **A column and its entry look alike,** so they share the part that draws the value. Two controls that look alike share theirs, as the toggle field and the toggle column do.
- **A column has a place on a card too,** on a narrow screen. `card_title`, `card_description`, `card_badge` and `card_meta` claim it, an image column's `card_image` the image at its start, and `table/cards.rs` fills what nobody claimed.
- **An editable cell** writes through `cellWrite`, takes its own clicks, and shows a value alone to a user who can't edit the record.
- **A filter's value** becomes a query through core. A filter that the renderer doesn't know draws nothing.
- **A widget** draws on a dashboard, on a resource's page, and in a screen's part when the panel's assistant offers it (`widget::<W>()`), with the part's data in place of its prop.
- **A switch over the schema** ends with `unreachable`, so that `tsc` names the missing case.

`halogen-frontend`'s references have the rest: [forms](../halogen-frontend/references/forms.md), [lists and widgets](../halogen-frontend/references/lists.md) and [the design system](../halogen-frontend/references/design-system.md).

### The chunk and its placeholder

The form's own chunk holds what nearly every form has: the text input, the checkbox, the toggle, the light layouts and the content components. Anything else loads when a schema has it, the textarea among them.

1. Add `Name: () => import('@/components/fields/<name>')` to `chunks`, which is keyed by the schema's name.
2. Draw it with `lazyExport(chunks.Name, 'NameField')`. A static import on the form's eager path undoes the split.
3. Reserve its size: `FieldPlaceholder` with the field's heading, `EditorPlaceholder` for a tall editor, `LayoutPlaceholder` for tabs and steps. A placeholder takes no input.
4. Let `preload` find the controls nested in it. It walks `children` and a builder's `blocks`, so another member that holds components joins that walk.

A list's cells load with the table, except the editable ones. A chart, an editor, a modal or a panel of filters loads when it opens or shows. Measure against the budgets in `halogen-frontend`.

### Interactive controls

Take UI SDK's component first, from shadcn's registry or directly. When it has none, build the behaviour in core over UI SDK's blocks and draw it with `createParts`. [ui-sdk.md](../halogen-frontend/references/ui-sdk.md) has Halogen's way through both, and the packaged `ui-sdk` skill the API and its testing guide. Test what Halogen adds: the name, the value, the keys, the focus after it closes and what is submitted.

### The agent bridge

UI SDK can let an agent read and press a page's controls, through its agent bridge and WebMCP. Halogen leaves both out (D54). The assistant reaches everything through the tools and the server's gates, and a model that pressed the page's buttons would need a second set of them.

- A core primitive declares `agent: { actions: [] }`, and no component passes `agent`.
- Nothing writes a `data-agent-*` attribute, which `bundle:check` refuses in the bundle.
- The part of the `ui-sdk` skill on agent tools, WebMCP and their tests doesn't apply.

A feature that the assistant should reach is a tool's operation on the server, through `fn ai()` and the gates above.

## A host's or a plugin's own component

The Rust type says what it is, and the asset module who draws it. The declaration is the same for a host and a plugin.

| The component is | Declared with |
|---|---|
| A field, a column, an entry, a filter or a layout | `CustomField`, `CustomColumn`, `CustomEntry`, `CustomFilter`, `CustomLayout` (`rust/halogen/src/custom/components.rs`) |
| A widget's content | `CustomWidget` (`widgets/widget.rs`) |
| Something at a place of the layout | `HookComponent` (`render_hook.rs`) |
| A whole page | `CustomPage` with its `PageHandler`s (`custom/`) |

Each has a `COMPONENT` and typed props: a `Props` type, or a custom widget's own serialized value. A field's, column's, entry's, filter's and layout's `Props` are `Serialize + Send + Sync + 'static`, since the panel keeps them for every request. The props' JSON Schema is written beside the component and typed by the project's `types:halogen` (D15, D32).

| Target | Choose it for | Registered with |
|---|---|---|
| A renderer's component | An application's own screens, composed from `@halogenhq/react`'s exports | `registerHalogenComponent`, `registerHalogenPage` |
| A custom element | A plugin that works with every renderer | `registerHalogenElement` |

- `make:halogen-component` writes the type, the props' schema, the component and its registration. `--element` writes a custom element.
- A field keeps its rules, its conditions and its visibility on the server, as a built-in does.
- A field whose value lives in rows of its own, such as a plugin's tags or media, takes a `RelatedValue<M>` (`form/related.rs`) through `CustomField::related`. `TextColumn::related`, `CustomColumn::related`, `TextEntry::related` and `CustomEntry::related` show it. Go's is `form.RelatedValue[M, V]`, which the vocabulary's table describes.
- A select filter over values that only the data knows reads them for the user on each visit with `options_with`, outside the schema that every user shares.
- The boot refuses a component that no module of the panel lists. In the browser, one that fails to load says so in its place, and the panel goes on.
- A host module takes UI SDK through `@halogenhq/react`. An import of its own would bring a second instance.
- A plugin never turns the assistant on: `assistant` is the host's alone.

`halogen-frontend` has the registry and the elements' contract, and `writing-laravel-rust-packages` the asset modules. A rich editor's extension declares its elements and marks in `RichEditorExtension`, and registers its TipTap extensions with `registerHalogenEditorExtensions`.

## The Forge

Read the [coverage map](../../../rust/examples/demo/README.md#coverage-map) and `AGENTS.md`'s rules on the demo before you choose a place. The Forge is a software magazine and its community, and a feature goes where its staff or its writers need it.

- **Add no model, column or resource only to show a feature.** One that fits nowhere goes under "Not placed", with the tests that cover it.
- **When the magazine needs what Halogen can't do,** record the place with a task of the phase that owns the area, as `AGENTS.md` says. Never work around it.
- **Denials** come from the `Role` in a policy, or from the record.
- **A change of the domain** edits the table's one create migration, the factory and the seed, with the owner's column where a title owns the records.
- The staff's panel is `/admin/forge` and `/admin/anvil`, a tenant for each title. The contributors' is `/write`, in Vietnamese, for their drafts. The public demo is put back by **Reset the demo** in the user menu, not on a schedule.
- The assistant's scenarios run on the scripted provider of `conformance/assistant/script.json`, never a real model, so a feature that the assistant reaches gets its question there.

The map has one row per feature: its place, why it belongs there, and its docs page. It changes in the same commit as the feature.

## Before you finish

- The names are the vocabulary's, and no setter takes a `bool`.
- The contract, its two copies, the schema's type and the generated TypeScript agree, with a corpus case for each state that the feature adds.
- Both languages declare the case, or `known-missing.json` has it with its phase.
- A misuse fails to compile or to boot, with a message that says what to write.
- The denied user, the other tenant and the stale version are tested, and what a user may not see is absent from the props and from the tools' answers.
- What every panel answers the same is an HTTP case. What depends on the engine is tested on each.
- The control works by keyboard, reserves space while loading and has an accessible name in both official locales.
- The Forge uses it, and the coverage map says where.
- The docs page and any skill that it touches are written again whole, and the upgrade guide has what breaks.
- You ran the formatter, the linter or the one test of what you changed. The suites and the builds are CI's (D72), and no build output is in the commit.
