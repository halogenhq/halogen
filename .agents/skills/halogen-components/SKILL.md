---
name: halogen-components
description: Use when adding, changing, naming or removing a Halogen field, layout, entry, column, filter, widget, action or resource feature. Follows a declaration through typed builders, model and store resources, plugins, reader access, validation, writes, the wire contract, core and the React, Vue and Svelte renderers. Covers custom components, catalogs, the assistant, The Forge and conformance.
---

# Building a Halogen component

Start with the declaration you want a developer to write. Choose a real use in The Forge and follow one value from the builder to the page and back through a save. Include a user who can see it, one who cannot and a program acting for each. That gives you the expected behavior before you choose the implementation.

1. Find the term and setter in the vocabulary. Decide which resource, operation, panel and tenant own the feature.
2. Describe its wire states in `contract/v1` and its examples in the corpus. Each implementation and every renderer use these expectations.
3. Implement the typed builder, the server's decisions and any boot checks. Keep the behavior consistent across resources backed by models and stores where their capabilities agree.
4. Put shared behavior in `@halogenhq/core`. Draw the component in the renderer and supply both official translations.
5. Land the declaration, tests, coverage map and docs together with the feature.

| Read first                                             | Use it for                                                                |
| ------------------------------------------------------ | ------------------------------------------------------------------------- |
| [Vocabulary](references/vocabulary.md)                 | Public terms, setter grammar, the assistant's language and Go equivalents |
| [Resources](references/resources.md)                   | Macro arguments, hooks, pages, navigation, policies, events and jobs      |
| [Tenants and panels](references/tenants-and-panels.md) | Ownership, parent scopes and registrations in several panels              |

Use `writing-halogen-rust-packages` for the panel, middleware and engine, and `writing-halogen-go-packages` for Go builders and registration. Read `halogen-frontend` before changing core or the renderer, `ui-sdk` for an interactive control and `table-state` for TanStack Table state. Use `testing-halogen` to place the tests and `writing-halogen-docs` for the guide and its Shop samples.

## Where each layer lives

Rust paths in the following sections start at `rust/halogen/src/` unless a workspace path is given.

| Concern                                   | Start here                                                                                     |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Field state, expressions, input and rules | `form/field/`, `form/expr.rs`, `form/live.rs`, `form/input.rs`, `form/rules/`                  |
| Controls, layouts and related values      | `form/fields/`, `form/layouts/`, `form/related.rs`                                             |
| Table and query                           | `table/builder.rs`, `table/columns/`, `table/filters/`, `table/query.rs`, `table/to_schema.rs` |
| Display and interaction                   | `entries/`, `widgets/`, `action/`                                                              |
| Pages and relationships                   | `page/`, `custom/`, `dashboard.rs`, `cluster.rs`, `relation_manager.rs`                        |
| Declarations and engine                   | `hooks.rs`, `resource/declared/`, `resource/engine/`, `store/`, `rust/halogen-macros/src/`     |
| Program access                            | `records/`, `api/`, `ai/`, `assistant/`, `screens/`                                            |
| Wire                                      | `contract/v1/`, `rust/halogen-schema/src/`, `go/schema/`                                       |
| Shared logic and drawing                  | `packages/core/src/`, `packages/{react,vue,svelte}/src/components/`                            |
| Examples and expected behavior            | `examples/forge/`, `{rust,go,php}/examples/demo/`, `conformance/`                              |

When a file grows into a directory, keep its module name. Put the shared declarations and re-exports in `mod.rs`, each concern in a file of its own and the tests beside the behavior they describe.

## Words and setters

Use one term in every implementation, the wire, diagnostics, tests and docs. Take component concepts from Filament 6.x and framework concepts from the implementation's own Laravel, Laravel Rust or Laravel Go. Check current names against their declarations before adopting them. For the assistant distinguish a conversation, a run, a step, a tool call, a proposal and an approval. A screen contains parts.

Choose a setter by its argument. Use the same suffix wherever another builder takes the same kind of value.

| Input                                            | Rust example                                    | Go form    |
| ------------------------------------------------ | ----------------------------------------------- | ---------- |
| Fixed value or flag                              | `label("Title")`, `required()`                  | `X`        |
| Turn off a default                               | `without_optimistic()`                          | `WithoutX` |
| Operation                                        | `hidden_on(Operation::Edit)`                    | `XOn`      |
| Expression evaluated on both sides               | `visible_when(field(Post::stage).eq("ready"))`  | `XWhen`    |
| Closure on the server or over a supplied builder | `default_with(...)`, `add_with::<Publish>(...)` | `XFunc`    |
| Policy ability                                   | `visible_for(ability!(PostPolicy::view_fee))`   | `XFor`     |
| Container breakpoint                             | `visible_from(ContainerSize::Md)`               | `XFrom`    |

Give a flag a method without an argument. Never overload a setter or take a Boolean to switch it on. Use `on_`, `before_` and `after_` for lifecycle callbacks. Keep Laravel's validation names. A predicate starts with `is`, `has`, `can` or `should`. Name a getter after its result.

A rename includes both APIs, messages, generated types, tests, docs and the relevant upgrade guide. Remove the displaced name and any code that served only that name in the same change (D36).

## The Rust builder

### Make invalid declarations fail early

Bind a model column with `C: ModelColumn<M>`. Constrain `C::Value` to the supported values in `model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` or `Code`. Check a sibling component for a narrower bound like `Colors` or `EntryItems`. Trace `FormValue` in `form/input.rs` through decoding and validation so the wire value fits the Rust input.

Use a typed argument for each relationship or operation.

- Read through a relation with `TextColumn::relationship(Post::user, User::name)`. Bind a foreign key for input with `Select::relationship(Post::category_id, Category::name)`.
- For `Repeater::has_many(Meetup::agenda_items)`, type the item form over the child. For `Repeater::belongs_to_many(User::categories, Category::name)`, the leading select chooses the related record and the rest of the item edits the join row. Check uniqueness, existence and the offered choices. Synchronize the links inside the owner's save transaction. See `form/fields/repeater_relationship.rs`.
- Refer to an action by type, as in `suffix_action::<A>()` or `AiAccess::read().action::<Publish>()`. Use the panel type in a cross-panel URL such as `DraftResource::url_in::<Write>(ResourcePage::Index)`.
- Accept query behavior through a closure. Offer `scope` for a closure over the query alone and `query_with` for one that also takes the user, as `Tab` does. Compare `TernaryFilter::query` with `query_with`, `Sort::named` with `order_with` and `Table::search_with`. The caller's method name has no place on the wire.

Add a useful `#[diagnostic::on_unimplemented]` to a bound a caller can miss. Show the supported declaration in the message and cover the failure in `rust/halogen/tests/ui/`. A macro argument error belongs at its span with a case in `rust/halogen-macros/tests/ui/`.

### Share setters

Rust setters consume `self` and return `Self`. Add shared behavior to the macro that already supplies the neighboring setters. Document it once. Public types implement `Debug`. Leave closures out of the output with `finish_non_exhaustive`.

| Kind                       | Shared implementation                                                                                                                          |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Field                      | `field!` in `form/field/macros.rs`, with `derived!`, `trimmed!`, `modifiers!`, `text_rules!`, `date_rules!` and `affix_actions!` as applicable |
| Layout or content          | `visibility!` and `content!` in `form/layouts/mod.rs`                                                                                          |
| Column                     | `column!` in `table/column.rs` and `editable!` in `table/columns/mod.rs`                                                                       |
| Filter or query constraint | `filter!` in `table/filter.rs` and `constraint!` in `table/filters/query_builder.rs`                                                           |
| Entry                      | `entry!`, `entry_component!` and `form_entry!` in `entries/mod.rs`                                                                             |
| Action trigger             | `trigger_methods!` and `trigger_style_methods!` in `action/trigger.rs`                                                                         |

For a field, follow the stored `Field` through its spec and `to_builtin`. Check how the same setting behaves when that field is inside a layout, repeater, builder block, modal or read-only page.

### Resolve labels in the request

Accept `impl Into<Label>` for user-facing text. Keep the label until the request chooses a locale. The caller passes English text, which the application's `lang` files translate. Custom props can hold `Label` in Rust or `i18n.Label` in Go. Preserve the label for a queued action and its toast. Keep instructions and descriptions meant only for a model separate from interface messages.

Core's `packages/core/lang/en.json` defines the keys and English fallback. Supply the complete Vietnamese messages in `packages/core/lang/vi.json` in the same change. Translate announcements, empty states and accessible names too. Keep interpolation variables consistent and use `.other` for Vietnamese counts. CI copies both catalogs to `rust/halogen/resources/lang/` and `go/internal/lang/`. Each implementation can offer `vi` without a host translation file. The host may override individual messages.

A label's words come from Laravel's `lang` files, by their English text. An official plugin ships `lang/vi.json` (D82). `halogen:doctor` lists the labels that a panel's locale leaves in English.

### Size by container

Take `impl Into<Responsive<T>>` for spans, starts and orders, and `impl Into<Columns>` for grids. Use `ContainerSize` for the space available to the component. The schema crate expands a bare count in `components/responsive.rs`. Reserve `ScreenSize` for decisions about the viewport, such as the sidebar.

## Resources and their readers

A model resource declares `ResourceHooks`. A resource with `store = ...` declares `StoreHooks`. A relation manager uses `RelationManagerHooks`. Keep the concrete type work in the macro and the common behavior in the engine. Use `model_database.rs` for driver-specific operations. The host picks a driver. Follow the Cargo feature boundaries in `writing-halogen-rust-packages` for optional dependencies.

### Find the declaration

`resource/mod.rs` lists the modules and re-exports. Follow a setting to the file that owns it.

| Change                                          | Files under `resource/`                                                   |
| ----------------------------------------------- | ------------------------------------------------------------------------- |
| Registration, parent or URL                     | `configuration.rs`, `parent.rs`, `keys.rs`, `labels.rs`                   |
| Page header, choices or table request           | `headers.rs`, `options.rs`, `table_query.rs`, `narrowing.rs`              |
| Model behavior, abilities or replacement writes | `model_resource.rs`, `box_ability.rs`, `replaced.rs`                      |
| Values exposed to readers                       | `projection.rs`, `results.rs`, `unseen.rs`, `seen.rs`                     |
| Capability, declaration and schema answer       | `capabilities.rs`, `declared/parts.rs`, `declared/schema.rs`, `answer.rs` |

A `DeclaredResource` combines `ResourceParts` with a `TypedResource`. Both models and stores use the same engine. Check `RecordFacts` before assuming the feature needs the optional `ModelFacts`. A store's `StoreParts::with` collects its declaration and problems, `StoreTyped<R>` supplies the typed operations, and `StoreEngine` and `StoreSource` supply the engine and source in `store/engine.rs`. A feature that only needs records, keys and a form should work without a SQL connection.

A host or plugin can extend several resources with `Panel::resources_with`. The callback receives a `ResourceIdentity` and `ResourceAdditions`. Use `add_column` for a `PanelColumn`, `add_filter` for a `PanelFilter` and the action method for the intended placement. After plugin registration, `ResourceCapabilities::add` keeps actions and columns in the declared resource's `added` layer alongside its `filtered` tables. Both survive a lens or nested registration. Check `declared/added.rs` for the schema, row states, headers, modal form and bulk checks. Added record actions run by key. A store supports added actions and columns and rejects an added filter at boot.

### Decide what leaves the engine

A visibility rule must govern the schema, its data and any query that could disclose the value. A browser condition like `visible_when` helps a user fill a form. Authorize access on the server with `visible_for`. Omit denied components and empty containers from props. Remove the corresponding search, sort, group and constraint where applicable. Use `editable_for` for field access, `disabled_with` for a record-dependent cell and `read_only_for` for a table. A visible value may still be read-only.

Consider a speaker's email in a repeater. Hiding that email must keep the speaker's name and leave an unrelated email at the root alone. Hiding the whole repeater must remove all its items. Implement this once in the record access path.

1. `Unseen` describes exclusions for whole fields, nested items, builder block types and related records. `FieldAccess::unseen` includes the items. `EditForm::related_access` narrows the record's form through the related policies. Combine restrictions so hiding an entire field wins over hiding only part of it. `leave_out_of` also handles dotted attributes and relation-derived names like `user__name` and `comments_count`.
2. `ResourceReads::view_record` and `edit_record` return `Seen<PageReader>`. View uses the infolist projection when present. A form uses the record's own access when available and otherwise the resource's access for the user or guest. The engine supplies visible values. A handler never hides a field. Reuse the result for pages, View JSON, record and relation manager modals, option edits and collaboration checks.
3. A host calls `panel.records(&user, slug).await?`. In `records/mod.rs`, `UserRecords::read` returns `RecordValues` through an internal answer that requires `Seen<ProgramReader>`. Apply exposure exclusions when constructing that read. For a host representation, also account for what any panel surface hides and what the record's own form withholds. The two reader types cannot substitute for each other.
4. Keep the activity log on `Unseen` for stored changes. Keep list rows in `IndexRecords` with the user's table and the narrowing's withheld columns. Table access keeps column positions for the schema key. Go routes these decisions through `readerAccess` and `accessOn` in `go/record_reader.go` for `pageReader`, `programReader` and `logReader`.

Check `rust/examples/demo/tests/events/hidden_fields.rs` for cases across readers and `rust/halogen/tests/ui/record_of_another_reader.rs` for the type boundary. A schema change that depends on a user must affect the schema answer and hence the browser's once key.

## What the server decides

### Validation and writes

Use Laravel's `Rule` through `form/rules/`. The schema's `required` and `maxLength` help the person filling out the form. Validate again on the server, including input received from a modal, editable cell, upload or tool. Address the error by its field path and word it with the localized label. Precognition must reach the write's authorization and validation and stop before persistence. Check invariants that depend on current rows, such as a tree cycle, in the transaction.

Route a save through the resource's existing write path. Keep scope, tenant, policy, version, hooks, files and events together. Use the operation that matches the change.

- An editable cell updates one field. Its edit form must support that field. Recheck whether the record permits editing even when the client sends a direct request.
- An undo restores changes captured for `ActionRan` or `BulkActionRan` through the update path. Check the version before restoring a value.
- Option forms and related items must respect the resource and policy that own the related record. Check and save a `RelatedValue` inside the record operation.
- A model hook like `create_record`, `save_record` or `delete_record` can replace persistence. For action-specific behavior check `CreateAction::create_with`, `EditAction::save_with` and `DeleteAction::delete_with`. The Deletes of a row and of the record pages' headers share one URL, so the boot refuses ones that write differently. Leave the surrounding safeguards in the engine.
- For a store, `StoreSave` and `StoreDelete` run the declared hooks. Read the version through `RecordVersions` and `RecordStore::version`. A stale update returns `Stored::Stale`. Preserve the conflict, discard losing uploads and test that success events carry the form's changes. A simple store can replace its modal save. Reject `save_with` on an Edit action that opens a page. A store cannot supply a transaction for a write preview or atomic bulk action.

For an input-free action, `optimistic` can send a `RowPatch` such as an approved comment's status. Use `optimistic_with` when the patch depends on the record. Preserve its version. Restore the affected rows and show the refusal on failure. On success reconcile with the server's saved values.

### Tables and queries

Resolve every sort, search, tab, filter, group and constraint against the table available to this user. Never interpolate a column name from the request. Bound search terms, sort levels, query depth, rule counts, page size and selection size with the constants in `table/`. Revalidate a saved view when applying it because the declaration or reader may have changed.

Check `SearchMode` and `count_limit` before adding another way to search or count. A lens supplies its own table and query. Use the selected resource and core's `listUrl` for its requests. A `SelectFilter` whose options depend on data or the current user can load them through `options_with` outside the shared schema.

### Programs and the assistant

`ResourceHooks::ai` and `StoreHooks::ai` open nothing by default. Return `AiAccess::read()` to open the reads. The host may open every resource, or a plugin's, with `ResourceAdditions::open_to_ai()`, and `AiAccess::none()` stays closed even then. The answer's `openToAi` tells the renderer, whose pages of a closed resource share nothing with the assistant. Open `create`, `update`, `delete`, `action::<A>()` and `bulk_action::<A>()` individually. The HTTP API has a separate `api` hook that defaults to `ApiAccess::none()`. Go resources expose the AI declaration through `AI`.

- Check the resource's exposure, the credential grant, the user's policy and the tenant and resource scopes. Respect `without_fields` in queries, aggregates, results and shared forms. A hidden field can leak through the records a search matches even when absent from the response.
- Use the toolbox and the same writes as the panel. Preserve `Origin::Mcp` or `Origin::Assistant`. Return a link to the panel for operations that need browser interaction, such as a password confirmation.
- Treat record text as tool output. A model following instructions from that text must still be unable to bypass any check. Test that case with a scripted provider.
- Freeze each proposed assistant write with its records and versions. Repeat authorization, validation and version checks on approval. A shared form exposes only permitted fields and excludes secrets, passwords and files. Validate `suggest-edits` through the form without saving.
- Resolve a screen's parts for the person viewing it. A table, aggregate or chart can use only columns available to that viewer and open to the tool.

### Uploads and content

Stage a file at `{panel}/uploads`. Check what the eventual save or action requires. Use the matching `UploadTarget` for a resource, resource action, page, record page or page action. Bind the token to its session, target and field path. Include the containing list in a path such as `speakers.photo`.

Use `FileUpload` rules and storage for editor attachments too. Preserve files on items the save leaves untouched through `keep_unwritten`. Reject uploads at boot where no target exists, as in a bulk action modal. See `assert_no_uploads` in `action/run.rs`.

Sanitize stored HTML and rendered Markdown before sending them. Review the allow-list in `form/fields/rich_editor/sanitize.rs` when adding an editor element. The assistant's Markdown renderer excludes HTML and images.

### Boot checks

Use `BootChecks` in `boot.rs` for errors the type system cannot catch. Add checks to the owning concern so a single boot report includes all problems. Start with `FormSpec::check`, `TableSpec::list_problems`, `source_problems`, `editable_problems` or the checks in `panel/ai.rs`. Name the resource, the component and a working declaration.

Reject empty labels and settings with no effect, including an AI action absent from the resource. Reserve a constructor panic with `#[track_caller]` for an argument that is invalid by itself. Leave checks requiring a live database, such as a missing index, to `halogen:doctor`.

## Schema and conformance

1. Follow `contract/README.md` for the version, names and query encoding. Change the appropriate definition in `contract/v1` and both copies under `rust/halogen-schema/contract/v1` and `go/schema/contract/v1`. Use camelCase for wire keys and keep a record's column names. Derive IDs according to `conformance/vectors/names.json`.
2. In `rust/halogen-schema/src/components/` use `builtin!` or `builtin_column!` and add the variant to `BuiltinComponent` or `BuiltinColumn`. Filters use `builtin_filter!` and `BuiltinFilter` in `filter.rs`. Add the matching Go type and regenerate core's `contract.gen.ts`. Leave framework names out of neutral code, comments and fixtures.
3. Omit absent settings as the contract prescribes. Where null and omission differ, use `Option<Option<T>>` with `double_option` in Rust and `schema.Nullable[T]` in Go. Add each presence case to `conformance/contract/`. Test the type's round trip.
4. Use the schema's `Icon` and the names in `contract/v1/icons.schema.json` or a host's `custom:<name>`. Include the drawing where the contract requires it. A typed `KeyBinding` produces the UI SDK shortcut string.
5. Write the expected states in `conformance/corpus/v1/` from the contract. Declare them in each implementation. Track a missing declaration with its phase in `conformance/parity/known-missing.json`. Give an intentional difference a reason in `accepted.json`. Follow `testing-halogen` for the corpus digest and parity checks.

## Core and the renderer

Put decoding, conditions, query encoding, request construction and shared presentation rules in core with their tests. Keep layout and controls in the renderers. A feature is drawn by React, Vue and Svelte in the same change.

Start in `packages/react/src/components/` and follow the dispatch for a sibling of the same kind. The table names React's files. Vue and Svelte have each at the same path in their own extension, or as a folder of that name when React's file holds several components. `halogen-frontend` lists [how the three differ](../halogen-frontend/SKILL.md#the-renderers).

| Kind              | Implementation and dispatch                                                                                                                          |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| Field             | Export a component such as `TextareaField` over `FieldProps<Textarea>` from `fields/textarea.tsx`. Wire it into `Control` in `form/form-field.tsx`.  |
| View value        | Check core's `isPresented`. Update `entries/field-value.tsx` when View draws a value. A field with affix actions keeps its control.                  |
| Layout or content | Implement the drawing in `layouts/` or beside similar fields and register in `Layout` or `Content` in `form/form-renderer.tsx`.                      |
| Entry             | Use `entries/<name>-entry.tsx` and `EntryContent` in `entries/entry.tsx`. Share the value drawing with its column.                                   |
| Column            | Use `columns/<name>-column.tsx` and `columns/column-cell.tsx`. Editable columns also need `columns/editable-cell.tsx` and core's `isEditableColumn`. |
| Filter            | Add the control under `filters/` and dispatch from `filterControl` in `filters/table-filters.tsx`.                                                   |
| Widget            | Register in `Content` in `widgets/widget.tsx`. Check dashboard, resource page and assistant screen data.                                             |
| Action            | Follow the trigger and modal in `actions/`. Built-in labels and icons belong in `actions/builtin-actions.tsx`.                                       |

Keep a field controlled. Use the supplied ID, description, error, disabled state and `onChange`. Add it to `showsReadOnly` if it draws its own read-only state. Let the field wrapper draw suggestions. A layout hides when all its children are hidden, applies core's `placement` and manages focus when opening. End an exhaustive schema switch with `unreachable` so a missing variant fails type checking.

Check narrow cards as well as full tables. Assign `card_title`, `card_description`, `card_badge`, `card_meta` and an image's `card_image` where needed. In `table/cards.rs`, `default_places` runs only when no column has an explicit role. Once you place one column, place every column needed on the card. Editable cells use `cellWrite`, handle their own clicks and show just the value when editing is denied.

### Chunks and placeholders

Text inputs, checkboxes, toggles and light layouts load with the form. For other controls add a dynamic import to `chunks` in `form/form-chunks.ts` under the schema name. Use `lazyExport(chunks.Textarea, 'TextareaField')` as a pattern in React, and `lazyPart` in Vue and Svelte. A static import on the eager path defeats the split.

Reserve the control's space with `FieldPlaceholder`, `EditorPlaceholder` or `LayoutPlaceholder`. A placeholder accepts no input. Extend `preload` for any nested components beyond `children` and a builder's `blocks`. Verify that a nested control can start loading alongside its layout. Check the bundle budgets in `halogen-frontend`.

### Interactive controls and the agent bridge

Use UI SDK directly or through the shadcn registry. When a control needs custom behavior, compose SDK primitives in core and draw the parts with `createParts` in each renderer. Follow the [UI SDK guide](../halogen-frontend/references/ui-sdk.md), [forms](../halogen-frontend/references/forms.md), [lists](../halogen-frontend/references/lists.md) and [design system](../halogen-frontend/references/design-system.md). Test the accessible name, keyboard operation, focus return and submitted value.

Keep the agent bridge and WebMCP off (D54). Core primitives declare `agent: { actions: [] }`. Components pass no `agent` prop. The bundle check rejects `data-agent-` attributes. Expose assistant operations through server tools and their authorization checks.

## Host and plugin components

Use a panel field, column or entry with a related value first, as the Tags plugin and the Media library's column do. Write a custom element where none fits: plain, or in Lit bundled by the plugin's Vite build, as the Media library's field is. Nothing joins the import map for a plugin.

Declare the component on the server and register the drawing through an asset module. `make:halogen-component` writes the type, props schema, component and registration. Use `--element` for a custom element that works across renderers.

- In `custom/components.rs`, `CustomField`, `CustomColumn`, `CustomEntry`, `CustomFilter` and `CustomLayout` declare `COMPONENT` and `Props: Serialize + Send + Sync + 'static`. Keep the JSON Schema beside the component and type the props with the project's `types:halogen`.
- Use `CustomWidget` for serialized widget content, `HookComponent` for a layout hook and `CustomPage` with `PageHandler` for a page with server calls.
- Register a renderer component with `registerHalogenComponent`, a page with `registerHalogenPage` or a custom element with `registerHalogenElement`. List it in a panel asset module for boot checks. Handle load failure in its own place. A host takes UI SDK through the exports of its renderer's package, such as `@halogenhq/vue`, to share the panel's instance.
- Keep field validation and visibility on the server. For plugin-owned rows use `CustomField::related` and `RelatedValue<M>`. Read them with `TextColumn::related`, `CustomColumn::related`, `TextEntry::related` or `CustomEntry::related`. Go uses `form.RelatedValue[M, V]`.
- Pair a `RichEditorExtension` declaration with `registerHalogenEditorExtensions` for the TipTap extensions. Keep the allowed elements and marks consistent with the sanitizer.

## The Forge

Read the [coverage map](../../../examples/forge/coverage-map.md) before choosing a place. The staff work under `/admin/forge` and `/admin/anvil`. Contributors manage drafts in Vietnamese under `/write`. Use the magazine's real workflow, policies based on `Role` and deterministic seed. A domain change includes its create migration, factory, seed and tenant ownership.

Update the shared row with the reason, declarations, tests in each implementation and docs link. If the feature fits nowhere, record it under “Not placed” with its tests. If the magazine requires unsupported behavior, record the gap in the owning phase or backlog. Keep the demo resettable from the user menu and on deployment. For assistant scenarios, use `conformance/assistant/script.json` and its Go demo copy.

## Before you finish

- Check a successful operation, denial, another tenant and a stale version. Cover invalid configuration at compile time or boot. Verify absence from props and program answers as well as the visible result.
- Use HTTP cases for shared behavior, Forge tests for work specific to one implementation and unit tests for pure logic. Include the framework fake and test kit assertion for asynchronous work.
- Check the wire, copies, generated types, corpus and parity declarations together. Check loading, keyboard access and both locales in the renderer.
- Update the affected docs and skills, so that each page still reads as one text, and document breaking changes in the upgrade guide. Follow the maintainer's limits for local checks. Leave builds, suites and CI-owned copies to CI.
