---
name: halogen-components
description: Adds or changes a Halogen form field, layout, table column (editable cells included), filter, entry, widget, action (optimistic and undoable runs, restore and force delete) or resource feature (clusters, simple and nested resources, record and relation pages, soft deletes, search modes and count limits, tenant ownership, the resource's capability traits) end to end — the typed Rust builder over model columns, named by Halogen's vocabulary and setter grammar, the schema it emits and the contract that describes it, its labels from a catalog in the request's locale, its validation and boot checks, its place under a tenant and in each panel that shares it, its framework-free logic and types in @halogenhq/core and the entry they ship in, its layout by container size, its drawing in the React renderer on the registry's primitives and UI SDK's components and behaviours (with the ui-sdk skill for every interactive control), the chunk it loads from with its placeholder, its uploads and the places that take them, its conformance corpus, its place in The Forge, its tests and its docs — and decides where a host's or a plugin's own component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

A field, a layout, a column, a filter, an entry, a widget, an action or a resource feature runs through every layer of Halogen, and a lane delivers all of them together, in one commit:

- the typed Rust builder, named by Halogen's vocabulary and setter grammar, and the schema it emits;
- the contract's description of that schema, and the TypeScript types generated from it;
- what it does under a tenant, and in each panel that shows it;
- the logic that every renderer shares, in `@halogenhq/core`;
- the drawing in each renderer, and the chunk the drawing loads from;
- its cases in the conformance corpus;
- its place in The Forge, the reference app;
- its tests and its docs.

The frontend half obeys D57: no UI framework outside a renderer. A wire type comes from the contract, a rule over data lives in `@halogenhq/core`, and a renderer keeps only what draws. v1 has one renderer, React's, in `packages/react`, whose controls stand on UI SDK. A component with anything a person presses, types into, opens or moves with the keyboard is built with two skills loaded: this one for the layers, and `ui-sdk`, which `@ui-sdk/core` ships, for the control itself (see [Interactive controls on UI SDK](#interactive-controls-on-ui-sdk)).

## Where each layer lives

Use this map to locate the implementation, its generated contracts and its evidence. The crates and The Forge are members of the Cargo workspace in `rust/`, where every `cargo` command below runs; the npm packages sit in `packages/`, and npm runs at the repository's root. A module that outgrows one file becomes a directory of the same name, whose `mod.rs` holds what the others share, a file per concern beside it and its unit tests in `tests.rs`, so a path below that names a directory points at the concern's file inside it.

| Layer | Its place |
|---|---|
| The Rust builder | `rust/halogen/src/`: `form/fields/<name>.rs` (or a directory, as `form/fields/rich_editor/`), `form/layouts/<name>.rs`, `form/rules/` for a field's validation rules, `form/expr.rs` for the typed `Expression` over a form's values, `table/columns/`, `table/filters/` (with `table/builder.rs` for the `Table` builder, `to_schema.rs` for its schema, `query.rs`, `group.rs`, `sort.rs`, `search.rs`, `tab.rs`, `pagination.rs`, `count.rs`, `saved_view.rs` and `source.rs` for the rest of a table's query), `entries/`, `widgets/`, `export/`, `import/` or `action/`; a resource's structure in `resource/` (its capability traits in `capabilities.rs`, and in `mod.rs` the types that its pages, reads and writes exchange), `page.rs` (record pages and the sub-navigation), `cluster.rs` and `relation_manager.rs` |
| Typed columns | `rust/halogen/src/model_column.rs` for `ModelColumn`, `HasRelation`, the key and the bound traits, which every `laravel::model::Model` has; `model_database.rs` for what the generated code runs on the model's database (its connection, a write's transaction, a text search's condition by driver) |
| Tenancy | `rust/halogen/src/tenancy/`: `ownership.rs` for whose a resource's records are and the panel's checks of it, `mod.rs` for the tenant that a request identified, `billing.rs` for the subscription |
| Panels | `rust/halogen/src/panel_id.rs` for `PanelId`, `Admin` and `is_panel`; `panel/` for the builder, `mod.rs` holding `Panel` and its defaults and a file per concern configuring it (`auth.rs`, `branding.rs`, `layout.rs`, `locale.rs`, `pages.rs`, `tenants.rs`, `assets.rs`, `features.rs`, `http.rs`); `page.rs` for `PageOptions`; `navigation/` for the sidebar's items, badges, tenant menu and user menu |
| The macros | `rust/halogen-macros/src/`: `resource.rs`, which expands a resource, over its emitters in `resource/`, one file per feature (`list.rs`, `query.rs`, `search.rs`, `saving.rs`, `writes.rs`, `infolist.rs`, `tenancy.rs`, `doctor.rs`, `queued.rs`, `export.rs`, `soft_deleting.rs`, `nesting.rs`, `global_search.rs` and the rest), with `resource_impl.rs` sorting the generated methods into the impls of their capabilities, its arguments in `args.rs` and the columns that `form()` and `table()` bind in `columns.rs`; `page.rs`, `cluster.rs` and `relation_manager.rs` |
| The schema | `rust/halogen-schema/src/`: `components/<name>.rs` for a field, a layout, a content component, an entry or a column, `Filter` and `SearchMode` in `lib.rs`, the actions in `action.rs`, and each page's props in `props/` |
| The contract | `contract/v1/*.schema.json`, the JSON Schema of every part of the wire, one file per area (`schema`, `pages`, `shared`, `records`, `paginator`, `flash`, `errors`, `query`, `uploads`, `broadcast`, `catalog`, `icons`), whose rules `contract/README.md` states |
| The TypeScript types | `packages/core/src/contract.gen.ts`, which core's `contract:types` script generates from `contract/v1` with json-schema-to-typescript's `json2ts`, and which `npm run check` keeps up to date |
| The framework-free logic | `packages/core/src/`, each module beside its Vitest test: expressions in `expr.ts`, a value's encoding and decoding in `form-store.ts`, formats in `format.ts`, the built-ins' names in `components.ts`, the writes in flight and `withRecordPatch` in `writes.ts`, what the browser keeps per user and tenant in `user-storage.ts`, the UI SDK primitives that no renderer may write again, `sortable.ts`, `stepper.ts` and `rows.ts`, and the modules that only a lazy component or a page runs, each an entry of its own, among them the filters' rules in `filters.ts` and a table's query in `table.ts` (see [Core first](#the-frontend-core-first-then-the-renderer)) |
| The drawing | `packages/react/src/components/{fields,layouts,columns,filters,entries,actions,widgets}/<kebab-name>.tsx`, built on the primitives in `packages/react/src/components/ui/` and UI SDK's component entries, and the pages in `packages/react/src/pages/` |
| The chunk | For a form's controls, layouts and entries, the `chunks` map in `packages/react/src/components/form-chunks.ts`, with the `React.lazy` components that `form-field.tsx` declares for the controls and `form-renderer.tsx` for the layouts and entries; for an editable cell, `columns/editable-cell.tsx` behind `column-cell.tsx`'s `React.lazy`; for anything else that is heavy or rare, a `React.lazy` of its own beside the code that opens it |
| The messages | `rust/halogen/resources/lang/en.json`, which holds every text that a builder or the renderer shows |
| The schema corpus | `packages/conformance/corpus/v{VERSION}`, written from the real builders by `rust/halogen/tests/corpus.rs`, with cases for every built-in (D31) |
| The reference app | `rust/examples/demo/src/admin/**` for the staff's panel, `rust/examples/demo/src/write/**` for the contributors' portal, the tests of the feature's domain area, and the coverage map in `rust/examples/demo/README.md` |
| The compile-fail tests | `rust/halogen/tests/ui/*.rs` for the builders, `rust/halogen-macros/tests/ui/*.rs` for the macros, the tenant arguments among them (`tenant_*.rs`) |
| The user docs | The page of top-level `docs/` where a reader would look for the feature, following `writing-halogen-docs` |

## Words and setters

One concept has one word, in Rust, in Go, on the wire and in the docs. [`references/vocabulary.md`](references/vocabulary.md) lists Halogen's terms, the one meaning each has and the words never used for it: an `Expression` is never a condition, a record is never a row, a field is never an input, a callback is never a hook. A builder, a schema key, a test and a docs page that the lane adds name each concept by its word, and a type or a message that names it otherwise is renamed in the same change.

A builder's setter is named by what it takes, and one setter takes one kind of argument, with the same suffix for the same kind in every builder:

| Rust | Go | Takes | Runs |
|---|---|---|---|
| `x(value)`, `x()` for a flag | `X(value)`, `X()` | A fixed value | Nowhere: it is data |
| `without_x()` | `WithoutX()` | Nothing: turns off what is on by default | Nowhere |
| `x_on(Operation)` | `XOn(op)` | An operation | On the server, as the form builds |
| `x_when(Expression)` | `XWhen(expr)` | An expression over the form's state | In the browser and on the server |
| `x_using(callback)` | `XUsing(fn)` | A closure | On the server alone |
| `x_to(ability)`, `x_by(ability)` | `XTo(ability)`, `XBy(ability)` | A policy ability | On the server, under the user's policy |

A flag takes no `bool`, and no setter takes "a value or a closure" through one generic, since the name says what runs where. A closure that configures a builder once, as `add_with::<A>(|definition| ..)`, `page_with` and `custom_page_with` do, ends in `_with`; a hook is named for its moment (`after_state_updated`); Laravel's validation rules keep Laravel's spelling (`required_if`, `unique_where`); and a value computed from the record is a named constructor, `computed`, on a column and an entry alike. A setting that the lane gains takes its family's names from its first line, and a setting that another builder already offers takes that builder's name. The vocabulary's reference holds the grammar's reasons and its exceptions.

## The Rust builder

Model behavior in typed builders before emitting schema. Reuse shared setters and the resource write path so each entry point applies the same rules.

### Columns are typed, never strings

A constructor takes `C: ModelColumn<M>` and bounds `C::Value` by what the component accepts. The bounds are the traits of `rust/halogen/src/model_column.rs`, such as `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` and `Code`, or a trait of the component's own, as `Colors` is for a color column and entry and `EntryItems` for a repeatable entry over a `Json<Vec<T>>`. The same file implements `ModelColumn` for every `laravel::model::Column` and `HasRelation` for every relation that `#[model]` declares, with the key, the query and the unique and exists rules, for every `laravel::model::Model`: `halogen` enables laravel-rust's `database` feature and names no driver, which the host's driver feature completes, so a host's model needs nothing beside `#[model]`. `#[derive(halogen::Input)]` gives typed keys to the fields of a modal's input or a JSON item type such as `Speaker`, and `#[derive(halogen::Row)]` to the fields of a row that a `TableSource` fills. Each bound trait carries `#[diagnostic::on_unimplemented]`, so a mismatch fails to compile with a message that says how to fix it, as the query builder's `number_constraint_on_a_text_column` case shows, and a resource whose `model` is no model fails with the trait bound `Model` unsatisfied.

### Relations are typed (D21)

A read goes through the relation, as in `TextColumn::relationship(Meetup::venue, Venue::name)`. A written foreign key keeps its column, as in `Select::relationship(Post::user_id, User::name)`, or `Select::tree(Category::parent_id, Category::name, Category::parent_id)`, whose `parent` must hold a key of the related model. A macro argument that names a column or a relation is a path of the model's, such as `soft_deletes = Comment::deleted_at`, `parent_relationship = AgendaItem::meetup` or `tenant_ownership_relationship = Post::publication_id`, which the expansion reads back through the model, so a misspelt name fails to compile.

### Actions are typed (D26)

A component that shows an action names its type, as an entry's `suffix_action::<Publish>()` and a section's `header_actions(Actions::new().add::<PublishNow>())` do, or takes the `UrlAction` itself, as `suffix_url_action(open_original())` does. It never takes a string, and neither does a result that offers an action under its toast, as `ActionResult::undo::<RestoreAction>()` does.

### Panels are typed

A setting that differs by panel names the panel's ID type, as `in_panel::<Write>(..)`, `url_in::<Write>(..)` and `is_panel::<Write>()` do (see [Several panels](#several-panels)), never its ID string.

### Methods are named, never strings in disguise

What a resource computes in Rust, a tab's query, a ternary filter's query, a custom sort or a search, is a method marked `#[tab]`, `#[ternary]`, `#[sort(name)]` or `#[search(name)]` on the resource, which the builder names through `Tab::query`, `TernaryFilter::query`, `Sort::using` and `Table::search_using`, so the macro checks that the method exists.

### Sizes are typed

A setting that changes with the room it gets takes the width of its own region, never the window's: `impl Into<Responsive<T>>` keyed by `ContainerSize` (`Xs`, 20rem, to `Xl7`, 80rem), as a span, a start and `column_order` do, or a single `ContainerSize`, as `Flex::from`, `Split::from`, an action's `labeled_from` and a column's `visible_from` do. A grid's columns take `impl Into<Columns>`: a bare `n` becomes as many columns as keep `COLUMN_FLOOR_REM`, 14rem, each in the container, one below `md`, two from `md`, three from `2xl`, four from `4xl`, five from `6xl` and every one from `7xl`, while written steps (`Responsive::new(1).at(ContainerSize::Lg, 3)`) stay as written (`rust/halogen-schema/src/components/responsive.rs`). Only what the screen itself decides takes a window's `ScreenSize`, as `Sidebar::breakpoint` does. A component that the form gains takes the same types, so every grid follows one rule.

### Setters

Setters consume `self` and return `Self`, under the grammar of [Words and setters](#words-and-setters) and Filament 6.x's concept names in Rust form (`AGENTS.md`, Names): `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when(field(Post::stage).eq("ready"))`, `visible_to(PostPolicy::view_fee)`, `default_using(|user| ..)`, `searchable`, `sortable`. Shared setters come from macros, never from copies:

- a field type with a `field: Field` member and a `to_builtin` method gets every field's setters from `field!(Name<V>)` in `form/field/macros.rs`;
- a text field adds `derived!` and `trimmed!` from the same file, and a live field `modifiers!` from `form/live.rs`;
- a layout gets its visibility from `visibility!(Name, "..")` in `form/layouts/mod.rs`;
- a content component, such as a callout or a prime, gets its placement and expressions from `content!` in the same file as `visibility!`;
- a column gets its visibility, `visible_from` and its card place (`card_title`, `card_description`, `card_badge`, `card_meta`) from the `column!` macro in `table/column.rs`, and a table whose columns take no place gets the defaults of `table/cards.rs`: the record's title or first text column as the title, the first badge column as the badge, and the next two columns, images aside, as the meta.

An expression is built from `halogen::form::field(Post::stage)` into an `Expression<M>` over the form's model (`form/expr.rs`), whose comparisons a column's type bounds through `Ordered` and `TextOperand`, and which lowers into the schema's `Expr`, so the browser's evaluator and the server's read the same tree.

### Labels are worded per request

A builder's `label`, placeholder or title takes `impl Into<Label>` (`rust/halogen/src/i18n/catalog.rs`): words, or a key of a host's `#[derive(halogen::Catalog)]` enum, as `label(Portal::SubmitForReview)`. The builder keeps the `Label` and words it with `Label::text()` as each request's schema is built, in the request's locale. A schema built once, as the panel boots, would word a key in English for every request: an action's definition keeps its trigger's `Label` beside its schema for this reason, and words it into each page's schema, its queued run's label and its undo's toast (`definition::localized` in `action/definition.rs` and `RecordAction::label_text` in `action/record.rs`). `Panel::catalog::<C>()` registers the catalog, and the boot refuses a locale of the panel that lacks a key's message.

### Enum metadata comes from derives

A builder that maps an enum's values through `colors`, `icons`, `labels` or `descriptions` takes a list of pairs, which the host's enum supplies as `Stage::colors()`, `Stage::icons()`, `Stage::options()` or `Visibility::descriptions()` through `#[derive(HasColor, HasIcon, HasOptions, HasDescription)]` (the derives in `rust/halogen-macros/src/options.rs`, the traits in `rust/halogen/src/options.rs`). Rust has no specialization, so a builder never reads those traits itself.

### The server validates

A field adds `laravel::validation::Rule`s for its column (`form/rules/`) and puts hints such as `required` and `maxLength` in the schema, where they only help the user. A check that no rule can express runs in the save, as a tree's walk up its ancestors does, under row locks inside the save's transaction. A message names the field by its label, under every route that checks it: an upload's rules carry the field's attribute name, so a refused image reads "The cover field must be at least 640 pixels wide." as the save's would.

### One write path

Every write of a record goes through the resource's form and its generated update, with the policy, the fields' rules, the hooks, the tenant's checks, the write events and the record's version. Nothing writes a column on the side:

- an editable column, `ToggleColumn`, `CheckboxColumn`, `SelectColumn` or `TextInputColumn`, writes its cell through the form's field of the same name, the edit page's update of that field alone, at `PATCH {panel}/{resource}/{key}/columns/{name}` (`http/handlers/column_updates.rs`), with the row's version; the boot check (`editable_problems` in `table/columns/mod.rs`) refuses one whose form has no such field or whose edit page doesn't write it;
- an `undoable()` action's undo puts back what the run's `ActionRan` and `BulkActionRan` events report, through the same update of those fields alone (`action/undo.rs`), and a run undone by another action names that action with `ActionResult::undo::<A>()`;
- a soft-deleting resource's delete, restore and force delete are the built-in `DeleteAction`, `RestoreAction` and `ForceDeleteAction` and their bulk forms (`action/builtin.rs`, `restore.rs`, `force_delete.rs`), under the policy's `delete`, `restore` and `force_delete`.

### What a row shows at once comes from the server

`ActionDefinition::optimistic_using(|record| RowPatch::new().set(Comment::status, CommentStatus::Approved))` builds the patch over typed columns, for a record action without input, and turns on `requires_version`, so the patch never stands for a record that someone else changed. The renderer applies the patch as it is; it never works out an outcome itself.

### The server whitelists a table's query

A sort, a group, a search, a column search, a tab or a filter is looked up by name among what the table declares, a query builder's rule among its constraints, and anything else in the query string is dropped. The query's limits are the builder's, never the request's: at most five sort levels, a hundred query builder rules nested five deep, the page sizes that the table offers and its `max_selectable_records`. A saved view's query goes through the same whitelist when it is saved and each time it applies, and a view belongs to its panel and, in a panel with tenants, to its tenant. A page's `total` that a visit carries is only a hint that spares a count, and the server counts again whenever the query changed.

### Searching and counting are the table's to choose

`search_mode` picks `SearchMode::Contains`, `Trigram`, `FullText` or `Engine` (`table/search.rs`, D41). The resource macro's search and query emitters (`resource/search.rs`, `resource/query.rs`) build each one's database condition, which `text_matches` in `model_database.rs` words for the driver of the model's connection as the query runs. `Engine` needs the crate's `search` feature, laravel-rust's `search` feature and a `#[model(searchable)]` model, and its totals are approximate, which the list says as `searchCapped`. `count_limit(n)` counts at most `n` records (`table/count.rs`, D42), so the pager shows "n+" with no last page.

### A misconfiguration stops the boot

Whatever the types can't rule out, such as an option outside the column's values, a picker's step out of range, a template that doesn't match its columns, a cursor-paginated table with a group or a method sort, a count limit on a table that counts nothing, a client-side table that the browser can't sort or search, an editable column without its field, a record page whose slug is one of the record's own routes, a source that can't do what its table claims (`source_problems`), fields whose expressions read one another in a cycle, or a field, column or filter on what holds a record's tenant (`tenant_problems`), panics while the panel builds, under `#[track_caller]`, or joins the panel's boot report, with a message that names the resource and the field, the column or the filter, and the setter that fixes it by its name. What a macro can see, such as a nested resource with `soft_deletes` or `cluster`, or a tenant's column whose type is an `Option`, fails to compile with a message that says what to change.

### Writing

A field decodes its input through `FormValue` (`rust/halogen/src/form/input.rs`), which maps the column's type to the JSON it reads, and encodes it back for `halogen::testing::FormData`. A column type with no impl fails to compile where the field names it.

### Files go where a run takes them

A file field uploads to `{panel}/uploads` (`http/handlers/uploads.rs`), under the request's tenant in a panel with tenants, for a target that its token binds to, together with the field's path: a resource's form, the modal of a record or resource action, a schema page's form, or the modal of a page's header action, and in the items of a repeater or the blocks of a builder over a JSON list, a path such as `speakers.headshot` or `sections.sponsor.logo`, which every item shares (`form::located` finds the field at a path). `upload_rules` hands the route the field's `FileRules` with its label, so the upload's messages and the save's name the field alike. The places whose runs take no uploads refuse a file field at boot, with a message that names the action or the field: a bulk action's modal and a user menu action's (`assert_no_uploads` in `action/run.rs`), the items of a `Repeater::has_many`, which are records of their own (`form/fields/repeater.rs`), a record page's form, and a nested resource's form. A relation manager's forms and modals have no target, so their file fields show locked. A component that takes files reuses `FileUpload`'s rules and storage (`form/fields/file_upload.rs`, `has_uploads`) rather than writing its own, as the rich and Markdown editors' attachments do.

### The server decides what a user sees

A value the user may not see never reaches the browser. A field's or a layout's `visible_to` leaves it out of the form, inside a list's items too, and a layout whose components are all hidden leaves itself out. An infolist's `InfolistAccess` (`rust/halogen/src/entries/infolist.rs`) leaves out every entry that `visible_to` or `visible_using` hides, with its value and the layouts it empties, before the page's props are built. A column that the user may not see takes its sort, its search, its group and the query builder's constraint on it with it, and an editable column that the user may not write shows its value without a control. A form that another resource opens, such as a relationship select's option form, follows the same rules under that resource's policy, and its `resourceUrl` leads under the request's tenant. A sub-navigation and a cluster's pages list only what the user may open. The renderer never hides a value that the server sent.

### Markup is sanitized on the server

A value that renders as HTML, such as `TextEntry::html()`, `markdown()` or a field's Markdown hint, passes through the rich editor's allow-list (`form/fields/rich_editor/sanitize.rs`) before the page receives it, so a `<script>` that reached the database never runs under the panel's CSP. The allow-list widens only by what an editor declares: its plugins' elements, and its custom blocks, mentions and merge tags.

### Labels can't be empty

The panel's boot check refuses an empty label, naming the resource and the control that carry it (D37).

### Icons

Icons are the schema's `Icon`. `rust/halogen-schema/src/icon.rs` checks the list against the `lucide-static` release that `LUCIDE_VERSION` names, and the contract's `icons` file lists the same names, so every renderer's lucide package can draw each icon.

### Key bindings are typed

An action's `key_bindings` take `KeyBinding` and `Key` (`rust/halogen-schema/src/components/key_binding.rs`), never a string. The schema carries one action's bindings as a single string in UI SDK's shortcut syntax, such as `p mod+shift+p` or `alt+shift+/`, which the renderer registers as it arrives. The boot check (`rust/halogen/src/action/key_binding.rs`) refuses a binding that two actions of a page share, one that takes the panel's `mod+k`, `?` or a form's `mod+s`, and a bare Enter. UI SDK matches punctuation held with Alt or Shift by the key itself, so such a binding passes. An action that a page shows twice, such as an entry's suffix action, leaves its bindings to the first place it shows.

### Cargo features

A heavy dependency sits behind a default-on feature in `rust/halogen/Cargo.toml`, as `xlsx` and `generators` do, and CI's `--no-default-features` clippy run keeps the crate building without it. A feature that needs the host to opt in to something of the framework's stays off by default, as `search` does for `SearchMode::Engine`, and forwards to `halogen-macros` when the generated code differs. A feature that only tests need stays off and goes in a host's `[dev-dependencies]`, as `contract-checks` does, which validates every page, flash and JSON response that `halogen::testing` receives against the contract, so Cargo leaves it out of release builds.

### No framework in the crates

The code, comments, stubs and tests of `halogen`, `halogen-schema` and `halogen-macros` name no UI framework, as the root `npm run check` enforces, so test data that needs a word picks another one.

### No escape hatches

Nothing that the type system can express gets a string-typed API, and nothing reaches into the framework's internals (`writing-laravel-rust-packages`).

## The schema

Keep the schema's Rust types, the contract that describes them and the real-builder corpus cases together:

- Every built-in has a module of its own in `rust/halogen-schema/src/components/`, with its typed props, `builtin!(Name);` (`builtin_column!(Name);` for a column) and round-trip tests. `components/mod.rs` registers it with its `mod` and `pub use` lines and its `BuiltinComponent` or `BuiltinColumn` variant.
- The contract describes it in `contract/v1/schema.schema.json` (a page's props in `pages.schema.json`, and so on by area), exactly as serde writes it: each `rename_all`, `skip_serializing_if`, `untagged`, `flatten` and `default` becomes the schema's names, `required`, `type` and `oneOf`, objects are closed but at their named extension points, and a field that may be absent and may be `null` keeps the two apart, which `halogen-schema` holds as `Option<Option<T>>` with serde_with's `double_option`. A change to the wire changes its Rust type and its contract file in the same commit, under D31's rules for a released version, and core's `contract:types` regenerates `contract.gen.ts` from it; no TypeScript type is written by hand where the contract has it.
- A builder produces its typed built-in, such as `schema::TextInput` or `schema::TextColumn`, and converts it into the open `Component` or `Column`. A filter produces a `Filter`, whose `component` names what draws it, as `TrashedFilter` does for a soft-deleting resource's trash.
- Keys are camelCase, under Filament's names, and a renamed Rust setter never renames a key. An option that is off by default is skipped while off, so a component that doesn't use it keeps the schema it had. A setting that every renderer reads belongs to the schema object that owns it, as a form's width is `Form.maxWidth`, a table's search placeholder `Table.searchPlaceholder` and its count limit `Table.countLimit`. A value that changes with the container travels as a `Responsive` object, such as `{ "default": 1, "md": 2 }`, which the server resolves from a bare count, so a renderer draws what it reads and never works out a size itself.
- A page's prop is a field of its props type in `rust/halogen-schema/src/props/`, never a key that only a handler adds: `halogen::testing` reads every page into its type with unknown fields denied, the `contract-checks` feature validates it against the contract in every feature test, and `tsc` checks the renderer against the generated type. The list page's query state comes back typed in `TableQuery` (search, column searches, sort levels, group, page, cursor, page size and filters), its groups in `RecordGroup`, its tabs' badges in the deferred `tabCounts`, its views in `SavedViews`, an engine search's cap in `searchCapped`, a simple resource's modal in `recordModal` and the rows' versions in `recordVersions`. A resource's pages carry `heading` (`PageHeading`) and `subNavigation`, a record page and a relation page their `breadcrumbs`, and a nested resource's schema the `breadcrumbs` of its parent's list and record. A page that the panel gains adds its variant to `PageComponent`, as the relation page's `Halogen/Resources/Related` did.
- A built-in's cases go in `rust/halogen/tests/corpus.rs`. A released schema version's corpus is frozen (`rust/halogen-schema/src/corpus.rs`, whose `FROZEN` is 1), so renaming or removing a key breaks it, and a key that a frozen case's table would gain, such as `searchLabels` on a table that already searched, is sent only where the frozen cases can't hold it. An optional key or a built-in that the version gains adds its cases in a file of their own, such as `table-query.json`, `filter-forms.json`, `table-pagination.json`, `saved-views.json`, `editable-columns.json`, `soft-deletes.json` or `table-counts.json`, whose checksum joins `v{n}.sha256` (`shasum -a 256 *.json > ../v{n}.sha256` in the version's directory).

## The frontend: core first, then the renderer

**`@halogenhq/core`** holds everything that a second renderer would otherwise write again:

- the types, which come from `contract.gen.ts` and are never copied by hand, beside core's hand-written `FieldProps<C>` (`types.ts`) that every built-in field receives: `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled`, and `AnyComponent` and `isBuiltin` over the generated union (D1);
- the built-ins' names and predicates (`components.ts`), which every built-in joins, among them `isPresented`, which says which fields a View page shows as a value, `placement`, a built-in's place in its parent's grid, where a tab and a step have none, and `unreachable`, the end of every renderer's switch over the built-ins;
- the value a field starts with (`initialValue` in `form-store.ts`) and the JSON it writes, an expression's operator (`expr.ts`, whose cases in `rust/halogen-schema/fixtures/expr-cases.json` both evaluators run), a formatter, a URL check and a rule of the table's layout (`table-layout.ts`);
- what a record carries beside its attributes (`record.ts`): its title under `$title` (`recordTitle`), its cells' own tooltips, colors, icons and descriptions under `$cells` (`cellState`), and the server's breadcrumbs as the layout draws them (`breadcrumbItems`);
- what a write shows before the server answers (`withRecordPatch` in `writes.ts`), what a refused write shows while the page stays (`refusedWriteToasts` in `errors.ts`), and a toast's undo (`undoUrl` and `forgetUndo` in `undo.ts`);
- what a list runs over its query: the query string that each visit sends and the props it reloads, its sort levels, its groups, its search's placeholder and debounce, its pages, the total they carry or cap and the summary that a visit announces, its selection and its saved views (`table-*.ts` and `saved-views.ts`), the filters' rules (`filters.ts`, which words a trashed filter's three choices), a date filter's presets and range ends (`date-filter.ts`) and the query builder's rules (`query-builder.ts`);
- what the browser keeps for a user, a list's last query and its columns' layout among it, keyed by the user and the tenant (`user-storage.ts`), so that a user who switches tenants never meets the first one's last search;
- where the navigation goes and which item is current (`navigation.ts`);
- each schema `Color` in each of its roles, text, subtle, tint, surface, solid, outline, pressed, checked and chart, as the classes of its tokens (`COLOR_CLASSES` and `colorClass` in `color-map.ts`), which every component and pattern that draws a color reads;
- how a page's form or infolist falls into cards (`pageCards` in `page-cards.ts`), where a component that draws its own card, as the AI access does, stands alone;
- a keyboard or pointer behaviour that UI SDK doesn't ship as a component, written once as a primitive with `definePrimitive` over `@ui-sdk/core`'s blocks, as `sortable.ts` is over `createReorder`, `stepper.ts` and `rows.ts` over `createRovingFocus`, and `rows.ts` over `createFocusRecovery` too, so a second renderer only renders it (see [Interactive controls on UI SDK](#interactive-controls-on-ui-sdk));
- the rules of uploads, images, number input, the editors, charts, the import's dialog, discussions and the tenant menu.

Nothing in core draws, and of its adapter families it imports only `@inertiajs/core`, `@ui-sdk/core` and `@tanstack/table-core`; anything else fails the neutrality gate (`halogen-frontend`).

Where a module of core goes depends on who runs it. Every module that `src/index.ts` exports joins the panel's shell chunk, which every page loads under its budget of 132.4 kB (`size-limit` in `packages/react/package.json`). A module that only a lazy component or one page runs is therefore an entry of its own, which only those chunks import, so the shell leaves it out. Logic that knows no framework but runs in a single lazy chunk with no entry of core to join, such as the form renderer's visibility of a layout, stays beside its component in the renderer rather than growing the shell. Core has twenty such entries beside its index:

| Entry | What it holds | Who imports it |
|---|---|---|
| `@halogenhq/core/registry` | The registry of a host's components, pages, elements, icons and editor extensions, and `describeMissing`, which says why one of them can't show | Asset modules, the renderer's `lib/registry.ts` and `app.tsx` |
| `@halogenhq/core/upload` | `uploadFile` to `{panel}/uploads`, `UploadTarget` and `actionUploadTarget`, `storedFileName`, and `createUploadQueue` for `maxParallelUploads` | The file field, the editors' attachments and the action modal |
| `@halogenhq/core/image` | `prepareImage`, which turns an image upright, crops and scales it before it uploads, with `centeredCrop` and `preparesImages`, on UI SDK's image code | The file field |
| `@halogenhq/core/number-input` | A number typed in the page's formatting locale: `readNumber`, which keeps an unreadable text for the server to refuse and a large integer exact as digits, `numberInputText` and `currencyAffix` | The text input's number and money modes |
| `@halogenhq/core/rich-content` | The editors' routes: the mention search, a custom block's form, preview and stored preview, and a Markdown image's text | The rich and Markdown editors |
| `@halogenhq/core/collaboration` | How a collaborative field's Yjs document syncs through the panel's sync route, and the carets that travel as client events on the document's channel | The rich editor's collaboration (`fields/rich-editor/collaboration.ts`) |
| `@halogenhq/core/discussions` | What a page's discussion asks the server for, its threads one reply deep, the users a message mentions (`mentionedKeys`) and the unread count | The discussion's button, sheet and composer |
| `@halogenhq/core/chart` | `CHART_LABELS_HOOK`, `formatBucket`, `isPartialBucket`, `isChartEmpty` and `comparisonChange` | The chart widget and the stats overview |
| `@halogenhq/core/import` | `importHeaders`, which reads a CSV file's header as the server does, `guessHeader` and `importMapping` | The import's dialog |
| `@halogenhq/core/sortable` | The list fields' reordering, a primitive over UI SDK's `createReorder`, with each move's announcement | The repeater, the builder, the file upload's list and the tags input |
| `@halogenhq/core/stepper` | The wizard's steps, a primitive over `createRovingFocus`: one tab stop, the open step `aria-current="step"`, a step past the furthest reached `aria-disabled` | The wizard |
| `@halogenhq/core/rows` | A table's record rows, a primitive over `createRovingFocus` and `createFocusRecovery`, keyed by record, with `onRowToggle` for selection, and `ROW_KEYS`, the keys it answers | The table's grid (`data-table-row.tsx`) and the shortcut sheet |
| `@halogenhq/core/table` | `table.ts` over `table-query.ts` (`RECORD_PROPS`, the props that a list's visit reloads, `listParams`, the parameters that a visit sends, `querySearches`, `sameSearches` and `searchParams` for the searches, and `namespaced` and `withoutNamespace` for an embedded table's), `table-sort.ts` (`MAX_SORT_LEVELS`, `sortParam`, `sortLevels`, `sortChoices`, `levelParam`), `table-group.ts` (`groupParam`, `groupRows`, `joinGroups`, `groupTitle`), `table-search.ts` (`searchPlaceholder`, `searchDebounce`), `table-pagination.ts` (`extremePages`, `pageTurn`, `recordsTotal`, `cappedTotal`, `withoutCarriedTotal`, `isCursorPaginator` and `paginationSummary`, the range that a page shows, which a visit announces), `table-selection.ts` (`rangeKeys`, `exceptAfter`) and `saved-views.ts` | The list's table and its query (`hooks/use-list-query.ts`), and its lazy parts: the selection bar, the View menu, the cards, the group rows, the pagination, the export dialog and the Views menu |
| `@halogenhq/core/filters` | Where the filters show and whether they wait for Apply (`opensFilters`, `besideFrom`, the list's container size from which they sit beside the records, `sidebarSide`, `isCollapsible`, `defersFilters`), the filters that show (`shownFilters`, `isAlwaysOn`), the form's parts (`filtersFormParts`), each value's query string pairs (`filterParams`), options, summaries and chips | The list's table and every filter's control |
| `@halogenhq/core/date-filter` | A date filter's presets and range ends (`DATE_PRESETS`, `presetRange`, `toDateRange`, `splitEnd`, `joinEnd`) | The date filter |
| `@halogenhq/core/query-builder` | The query builder's rules and Or groups, as they travel in `filter[builder]` (`readGroup`, `writeGroup`), its limits (`countRules`, `canNest`, `canAddRule`) and its operators and value kinds | The query builder filter |
| `@halogenhq/core/heading` | `withHeading`, a resource page's layout under the title, heading, subheading and last breadcrumb of its `heading` prop | The resource pages |
| `@halogenhq/core/record-modal` | A simple resource's list modal: its prop (`RECORD_MODAL`), the partial visit that opens it (`RECORD_MODAL_VISIT`) and its URL (`recordModalUrl`) | The list page and the command palette |
| `@halogenhq/core/page-cards` | `pageCards`, a page's form or infolist in cards: a section, contained tabs, a flex or a group of components that each draw their own card, and a component that draws its own card stand alone, and each run of the components between them shares a card | The form and infolist renderers |
| `@halogenhq/core/tenant-menu` | The tenant menu's search above `TENANT_SEARCH_THRESHOLD` tenants (`isTenantSearchable`, `filterTenants`), and `isOtherOrigin`, which sends a switch to another tenant's host through a full page load | The tenant menu |

An entry that core gains is a key of the `exports` in `packages/core/package.json`, with its `@halogenhq/source` condition, and an entry of `vite.lib.config.ts`'s library build, and the comment at the top of `src/index.ts` names it among the others. A module goes in the main entry only when the shell needs it, as the navigation's place, a toast's undo and the colour map do.

**The React renderer** holds what draws the component:

### A field

A field is a controlled component over `FieldProps`, exported as `<Name>Field` from `fields/<kebab-name>.tsx`, whose `onChange` writes the JSON value that the server reads. It draws `Field`, `FieldHeading` (`fields/field-label.tsx`), `FieldDescription` and `FieldError`, and hands the last the `error` that the form store gives it. `form-field.tsx`'s `Control` renders it in the case of its `component`, with the props that `controlProps` builds. `showsReadOnly` lists the controls that show a read-only value themselves; every other control shows it disabled. A field whose file grows past about six hundred lines splits by concern into files beside it, which its own file imports, so they load in its chunk: the select's kinds sit in `fields/select.tsx`, its relationship search and option forms in `select-relationship.tsx` and the parts that every kind shares in `select-parts.tsx`, and the file upload's File Input drop zone and its items in `file-drop-zone.tsx` and `file-items.tsx`.

### A field on the View page

A View page without an infolist shows each field as its value, through `FieldValue` in `entries/field-value.tsx`, which `form-field.tsx` renders in view mode: text, the chosen option's label, a date, a swatch, code, or rendered Markdown and rich text, with no control, hint, placeholder or toolbar. A field adds its case there, or joins those that core's `isPresented` leaves out and that keep their read-only control on the View page: a hidden field, a file upload, a repeater, a builder, a slider, a rich editor on JSON and a field with affix actions.

### A layout

A layout is a case of `Layout` in `form-renderer.tsx` over its file in `layouts/`, or `fields/section.tsx` for a section. It places its children with the grid helpers of `fields/grid.tsx` and core's `placement`, which lay them out by the container at the sizes that the schema's `Responsive` columns, spans, starts and orders name, each size taking its own value or the one below it: the form's own grid, and a layout that keeps the form's columns, span each child across every column, while a layout with columns of its own gives each child one. A layout that changes its shape with the room, such as a flex that stacks below its `from` size or a section's aside from the form's `3xl` container, reads its container through Tailwind's `@` variants, never the window. It hides itself through `isHidden` once every child is hidden. A layout that moves the user between parts takes the focus where they need it: the wizard renders core's `stepper` through `createParts`, and a Next that fails its step's check hands the step's body to `useFocusFirstError`, as a failed save hands the form's.

### A column

A column is a case of `ColumnCell` in `columns/column-cell.tsx` over its file in `columns/`. An editable column, the toggle, checkbox, select and text input columns, renders through `columns/editable-cell.tsx`, a chunk that only a table with one loads, and writes through `cellWrite` (`columns/cell-write.tsx`): it waits with `afterRequests()`, patches the row through an Inertia optimistic visit unless the column is `withoutOptimistic`, and shows the field's error under the cell when the server refuses the value. Its cell holds no row link and takes its own clicks (`isEditableColumn`), and a cell whose record the user may not change gets no write and shows its value alone. An editable column reuses its field's control where they look alike, as the toggle column and the toggle field share `ToggleSwitch` (`fields/toggle.tsx`). On a card, which a list draws below the window's `sm`, a column shows at the place that its `card` names (`Placed` in `data-table-cards.tsx`), so a column that the table gains draws well at the title, the badge, the description or among the meta.

### The list

The list is `data-table.tsx`, which holds the table's state, its column definitions and the toolbar, over the files beside it: its query, which `hooks/use-list-query.ts` runs over core's `@halogenhq/core/table` (the visits, the searches as the inputs hold them, the announced summary and the query that the browser keeps), the scrolling of `hooks/use-table-scrolling.ts` (the sticky header, the scroll's shadows and the pinned columns' offsets), the grid of rows in `data-table-grid.tsx`, whose record rows are `RecordRows` and `RecordRow` from `data-table-row.tsx` over core's `rows`, and the cells and the rows' behavior that the grid and the cards share in `data-table-cells.tsx`, which `RowsContext` hands them, so that a visit renders fresh rows without rebuilding the columns. The posts list's first load sits close to its budget, and a part that moves out of `data-table.tsx` into a component of its own costs its props' names in that chunk, so the toolbar stays in it.

### An entry and its column look alike

An entry shows its value as the column of its kind does and reuses that column's pieces, such as `TEXT_SIZES` and `FONT_WEIGHTS` from `columns/text-column.tsx`, `ColorSwatches` from `columns/color-column.tsx` and `IconValue` from `columns/icon-column.tsx`. The value is in the foreground color, under a small, muted label.

### A filter

A filter is a control in `filters/`, which `filterControl` in `filters/table-filters.tsx` picks by the filter's `component`: a select filter (`select-filter.tsx`, with `filter-combobox.tsx` for one that searches), a ternary filter, which also draws a trashed filter's three choices from core, a query filter's checkbox or switch (`query-filter.tsx`), the date filter, the query builder and a custom filter's form (`form-filter.tsx`). The control writes the filter's value, which core's `filterParams` turns into `filter[name]` pairs, nested for a form's fields and a builder's rules. A filter's `component` is a plain string, so its case goes into `filterControl` by hand, and an unknown filter draws nothing. Its chip comes from core's `indicatorOf`, or from the server's `filterIndicators` for a custom filter (`filters/filter-indicators.tsx`), which `QueryFilter::indicators_using` builds.

### An action

An action is drawn by `components/actions/`: a built-in one, such as `restore` and `force-delete`, takes its label, its bulk label and its icon from `builtin-actions.tsx`, where `Panel::icons` can replace the icon through its `IconAlias`; a host's takes what the schema gives it, its label worded on the server in the request's locale. An action whose schema carries an `optimistic` patch runs through `runOptimistic` (`actions/action-runner.tsx`), and a toast's actions, an undo among them, through `notification-actions.tsx`. Its modal is `actions/action-modal.tsx`, whose heading, icon and alignment come from `action-modal-header.tsx`, and which loads a record's own modal through `hooks/use-record-modal.ts`. A queued action's progress is the `ProgressBar` pattern over UI SDK's Progress (`actions/action-progress.tsx`).

### Dispatch

`form-renderer.tsx` (`Layout` and `Content`), `form-field.tsx` (`Control`), `columns/column-cell.tsx` and `infolist-renderer.tsx` narrow with core's `isBuiltin` and switch on `component`, the form's and the infolist's switches ending in core's `unreachable`, so `tsc` flags a built-in until it has its case.

### File names

A file is kebab-case with named exports, a hook is a `use-*` file in `hooks/` unless it belongs to one component's folder, as the rich editor's `use-collaboration.ts` does, and `knip`, which the root `npm run check` runs, refuses a file, an export or a dependency that nothing uses.

### Patterns

A page part that the component shares with others is a pattern of `components/patterns/`, styled by its utility in core's `css/patterns/`: a heading is `PageHeader`, a group of fields `Section`, a row of controls `Toolbar`, an action's button `ActionButton`, a status `StatusBadge`, an empty list `EmptyState`, a notice `Banner`, label and value pairs `DescriptionList`, the selected records' actions `SelectionBar`, a bar of progress `ProgressBar` and a trigger character's options `MentionList`. A part that a second component would draw again becomes a pattern, with its utility, in the same change.

### Styling

Styling uses the utilities of the design tokens (core's `css/tokens.css` through `preset.css`) in light and dark mode and in both densities: shadcn's names, the semantic colors with their `-subtle` and `-text` slots, the type roles (`text-small`, `text-label`, `text-section-title`, `text-page-title`, `text-stat`), the layout tokens (`p-page`, `gap-sections`, `w-aside`, `--sticky-offset` for a layer that sticks below the shell's) and the density's sizes (`h-control`, `size-hit`). It writes no arbitrary value, which `values:check` refuses, a schema `Color` through core's colour map, logical sides (`ms-`, `pe-`, `start-`, `text-start`), and keeps a built-in's `data-halogen-*` hook where it has one. A focusable control draws the registry's ring, `focus-visible:ring-3 ring-ring/50`, and an invalid ring when it holds an error. UI SDK's state attributes are empty strings, so a state that shadcn's `tailwind.css` gives a custom variant matching only `"true"`, `data-selected` among them, is written in the bracket form: `data-[selected]:`, `in-data-[selected]:`, never `data-selected:`, which the renderer's `tree:check` refuses.

### Requests

A control that asks the server for anything, options, a preview, a count, a saved view, follows the session rule of `halogen-frontend` (Requests and the session): a background request waits with `afterWrites()` while a save runs, and a write waits with `afterRequests()`, or until `isRequesting()` turns false. Its URL comes from the server, built on the page's path, so under a tenant it stays under the tenant.

### Writes shown at once

A write that shows its outcome before the server answers, as an editable cell and an optimistic record action do, takes the one optimistic path of `halogen-frontend`: an Inertia optimistic visit whose callback patches `props.records`, or an embedded table's prop, with core's `withRecordPatch`, after `afterRequests()`. The values come from the server, as a cell's own value or the row's `optimistic` patch, and the write carries the row's version, so the server refuses one over a record that changed since, and Inertia puts the row back.

Everything else is `halogen-frontend`'s: the stack, UI SDK's docs and conventions (composition with `render`, the top layer, state attributes, logical sides), the requests in flight, toasts and shortcuts, the navigation and the resource pages' layout, the tenant menu, the Content Security Policy, the bundle's chunks and budgets, and the build.

### Interactive controls on UI SDK

Load the `ui-sdk` skill before a control that a component gains or changes: any primitive, any keyboard behaviour, and anything a person presses, types into, opens, drags or moves through with the keys. It ships in `@ui-sdk/core` and is linked into `.agents/skills/ui-sdk` from the installed package, so it describes the version the renderer runs on (`AGENTS.md`, Skills). Its paths map onto Halogen like this:

- **Use what UI SDK ships.** Before writing any `role`, a key handler, a focus move, a live region or a popup's position, find the job in the skill's table (`references/build-interface.md`) and use that component: the registry's wrapper in `src/components/ui` where it has one, which `ui:check` keeps exactly as shadcn writes it, or else the component's own entry, such as `@ui-sdk/react/trigger-menu` or `@ui-sdk/react/file-input`. Read its page in `node_modules/@ui-sdk/react/docs/components/` first, never from memory: its Composition says how the parts nest and its API what they take. A `role="listbox"`, `"menu"`, `"dialog"`, `"tablist"`, `"switch"`, `"slider"`, `"radiogroup"`, `"toolbar"` or `"tree"` written by hand beside UI SDK is almost always a bug. The renderer stands on them throughout:

  - the pickers on `date-picker`, `time-input` and the calendar of `ui/calendar.tsx`, whose `range` mode draws a date range; a slider of UI SDK's parts in `fields/slider.tsx`, one named thumb per end; a tree select on `@ui-sdk/react/tree`; a color picker on `@ui-sdk/react/color-picker` beside the field's swatches; a list of tags as a multiple `Combobox` with chips and free values; the image editor on UI SDK's cropper;
  - the file field's drop zone and the editors' attachments on File Input, a revealable password on Password Input, a progress bar on Progress, and the `@` mentions and merge tags of the rich editor and the discussion composer on Trigger Menu, through a TipTap `TextEditorAdapter` and `textFieldAdapter`;
  - a menu of choices, such as the Views menu or "Add filter", on `ui/dropdown-menu.tsx`; the top bar's navigation on `ui/navigation-menu.tsx`; a modal as `ResponsiveDialog`, a sheet below the window's `sm`, which it reads through `useIsBelow` (`hooks/use-breakpoint.ts`); a side panel on `ui/sheet.tsx`; options from the server through `useAsyncOptions`; and a shortcut through `useKeyBindings`.

  `roadmap/research/ui-sdk-conformance-2026-12-10.md` records each control and the UI SDK component it stands on. The number field is the one exception, recorded in P58's Gaps: UI SDK's Number Input reverts unreadable text, clamps and snaps on commit and holds a double, so the field stays a spinbutton over core's `number-input` until it can keep unreadable text for the server to refuse and large integers exact.

- **Build what it doesn't ship from its behaviours.** A control with no UI SDK component follows the skill's `references/create-component.md`: a spec of its WAI-ARIA pattern first, then one primitive with `definePrimitive` in a core entry, on the blocks it lists (`createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup`, `announce` and the rest), with each part's role on its slot, state as ARIA and `data-*` attributes, never an inline style, parts keyed by value or id, never an index, and the `agent` key that closes every definition. The renderer then only renders it, through `createParts` from `@ui-sdk/react/primitive`. Core's three are the models: `sortable` for the list fields' reordering, `stepper` for the wizard's steps and `rows` for a table's record rows. A behaviour that repeats across primitives becomes a `create<Thing>` of its own in core, shaped like UI SDK's. `references/patterns.md` has the tested snippets for what the blocks leave to you.
- **Compose, never fork.** What a registry file lacks, the component adds where it uses it, with the part's props, `render` and classes, or by rendering UI SDK's component inside its own primitive and controlling it from there, as the skill's "Compose ours" says. A registry file is never edited.
- **The agent bridge waits.** The skill ends every path with `references/agent-ready.md`. D53 puts the bridge after v1, and `bundle:check` refuses `data-agent-` in the bundle, so no `data-agent-*` attribute and no agent test lands before then, and a primitive's `agent` key declares no actions. The rest of that checklist applies, since it is also what a screen reader needs: every control named, UI SDK's parts rather than a bare `<button>`, `<input>` or `<textarea>`, and state through the change callbacks.
- **A suspected UI SDK bug.** When a component does what its docs page says it won't, follow the skill's `references/report-a-bug.md`: reproduce it in one test file that holds only UI SDK's parts, check the newest beta, and search vercel-labs/ui's issues, or shadcn-ui/ui's when the registry file is the cause. Never file or comment yourself: put the issue's text, its reproduction and the search you ran in your report for the maintainer. Keep the workaround at the caller with one comment line that links the issue, and record it under its phase spec's Gaps, so the upgrade that ships the fix takes it out.

### Accessibility and keyboard tests

Every control is labelled from the catalog and works from the keyboard, and a value shown only as an icon or a swatch carries its label, beside it, on hover and focus, or for screen readers. The tests follow the `ui-sdk` skill's `references/testing.md`, in the renderer's Vitest under jsdom with `__UI_SDK_STRICT__` on:

- **A composition of UI SDK's components** tests what Halogen wired, not what UI SDK already tests: each control's name in the page's own markup, its value, what its callback writes and what the form submits, Space on every switch and checkbox, every button of a dialog, Cancel included, where focus lands when a dialog or menu closes, a required field submitted empty, and state attributes that must be absent. `checkPattern` from `@ui-sdk/core/testing` runs on the composition where Halogen assembled the pattern from parts, as the combobox, tabs and dialog tests do.
- **A primitive of Halogen's own** gets `mount` with `keys`, `type`, `click` and `drag`, then `checkPattern`, `checkServer` and `checkDirection`, both arrow directions, exactly one tabbable item, Space and Enter, and every state attribute it sets; a vertical one, as `rows` is, proves instead that Left and Right change nothing in either direction. Then the skill's break-it check, each key behaviour broken on purpose until a test fails, with the count in the lane's report. A page that uses it is rendered too, with its keys pressed there through `@testing-library/user-event`.
- **What jsdom can't show,** top-layer placement, layout, focus moving so the next key lands in another field, a ring drawn over pinned cells, and contrast in each state and theme, gets an E2E step in the demo (`testing-halogen`).

### Loading a component by chunk

A page loads only the code that its schema draws, so the form holds few components itself:

- **With the form.** A text input, a textarea, a checkbox and a toggle are static imports of `form-field.tsx`, and the light layouts (section, grid, group, flex, fieldset and fused group) and the content components (callout, actions, empty state, text, icon, image and unordered list) static imports of `form-renderer.tsx`, which imports `form-field.tsx`, so all of them load with `FormRenderer`. The login form, which draws text inputs and a checkbox, loads no other control, and `rust/examples/demo/e2e/posts-table.spec.ts` holds the login page's first load under its budget (`halogen-frontend`, Build, loading and verification).
- **From a chunk of its own.** Every other control, the tabs and the wizard are keys of the `chunks` map in `form-chunks.ts`: the select, tree select, date-time, date range and time pickers, checkbox list, radio, toggle buttons, tags input, key-value, color picker, one-time code input, slider, file upload, repeater, builder, and the rich, Markdown and code editors. The entries that a form shows load from `entryChunk` (`entries/entry.tsx`), and a View page's values from `valueChunk` (`entries/field-value.tsx`).

A field or a layout that the form gains loads from its own chunk, unless nearly every form draws it, as the four controls above do. Registering it takes three steps:

1. Add its loader to `chunks` in `form-chunks.ts` under its schema name: `Name: () => import('@/components/fields/<kebab-name>')`. The map `satisfies Partial<Record<BuiltinComponent['component'], …>>`, so a key that names no built-in fails `tsc`.
2. Declare its lazy component with `lazyExport(chunks.Name, 'NameField')`, which wraps the module's named export in `React.lazy`, next to the others: a field's in `form-field.tsx`, rendered in its case of `Control`, and a layout's in `form-renderer.tsx`, rendered in its case of `Layout`. A static import of the module anywhere that the form's chunk reaches would pull it back into every form, so there is none.
3. Give it a placeholder that holds its place while the chunk loads:
   - a field gets `FieldPlaceholder` from `BuiltinField`'s `Suspense` in `form-field.tsx` without further work: its label, through `FieldHeading`, above a box of the registry input's height (`ControlPlaceholder`);
   - an editor that starts taller than a control joins the editors in `BuiltinField`'s `editor` test and gets `EditorPlaceholder`: its label, then a box with the toolbar's row and the editor's height, which tells assistive technology `forms.fields.editor.loading` as a `status`;
   - a layout wraps its case in `<Suspense fallback={<LayoutPlaceholder />}>`, a row as tall as its tabs or steps and a block below;
   - a field that a layout's case renders, such as a date range (`RangeField` in `form-field.tsx`), wraps itself in its own `Suspense`, whose fallback draws the field's label above `ControlPlaceholder`; for the range, that label is a `FieldLegend` in a `FieldSet`, with its two ends' labels.

   A placeholder draws no control: beside the label, its box is `aria-hidden`, or a `status` for an editor. It holds the layout, so the form doesn't jump as the chunk arrives, and it takes no input that the control would then lose. Every `Suspense` comes from `@/components/suspense`, so its fallback counts as loading (`halogen-frontend`).

As the form mounts, `preload` (`form-chunks.ts`) starts the loader of every component in its schema, so the chunks load side by side rather than one after another. It walks `children` and a builder's `blocks`, so a field inside tabs, a repeater or a block doesn't wait for its parent's chunk; a component that nests children under another key extends `preload` in the same change. On a View page, `preload` starts `valueChunk` rather than the control's chunk for a field that `isPresented` shows as its value, so the value of a field that the form gains is a case of `FieldValue`. A chunk that has loaded renders at once in the next form, with no placeholder.

The columns load with the table's chunk, except the editable ones: `column-cell.tsx` renders them through a `React.lazy` of `columns/editable-cell.tsx`, behind a skeleton of a small control's height, so a list whose cells only show their values loads none of the controls. An editable column that the table gains is a case of `EditableCell` and of `isEditableColumn`'s set.

Beyond those, a piece that brings a heavy library, or that opens rarely, loads through a `React.lazy` of its own beside the code that opens it:

- in forms: the code entry's CodeMirror (`entries/entry.tsx`), the rich text's Markdown renderer (`entries/field-value.tsx`), a relationship select's option form dialog (`fields/select-relationship.tsx`), the form actions' triggers (`fields/form-actions.tsx`), the image editor, which brings UI SDK's cropper and loads the first time a file field opens it while the file's row holds its place (`fields/file-upload.tsx`), a custom block's modal, which brings the form renderer (`fields/rich-editor/block-dialog.tsx`), and a schema page's AI access card, which `pages/Pages/Show.tsx` draws after the form's Save;
- in lists, from `data-table.tsx`: the filters beside the list and their chips, the View menu with its Sort by and Group by selects, the column manager and the Views menu (`data-table-view.tsx`), the selection bar (`data-table-bulk-bar.tsx`), the cards, the row expansion, the tabs, the group headings, the empty state, the live updates, the polling and its toggle, the infinite scroll, a client-side table's row models (`lib/client-table-features.ts`) and the View modal; from `data-table-grid.tsx`: a header's tooltip and the group rows (`data-table-group-row.tsx`); from `filters/`: the dropdown, modal or sheet behind the Filters button (`filters-button.tsx`), the date filter, the query builder, a custom filter's form and the "Add filter" menu (`table-filters.tsx`), and the searching combobox (`select-filter.tsx`); the export's and the import's dialogs (`actions/header-actions.tsx`); and a simple resource's create and edit modal, which `pages/Resources/Index.tsx` loads and which loads its form in turn (`record-modal.tsx`);
- in the shell: the navigation in the top bar (`top-navigation.tsx`), which only a panel with `topNavigation` loads, and the tenant menu (`tenant-menu.tsx`), which only a panel with tenants loads;
- in widgets: the chart widget, whose Recharts loads with the first chart (`widgets/widget.tsx`).

An entry that brings a heavy library loads it the same way, behind its own `React.lazy`, since the infolist's entries load with the View page's chunk. The posts list's first load sits close to its budget, so a list feature that the posts list doesn't draw at first loads from a chunk of its own, with a placeholder of its size, or the button that opens it disabled until it arrives, and what such a part works out for itself, such as the empty state's actions or the View menu's default sort and layout, it works out inside its own chunk from the table's schema. A UI SDK component that a control gains loads with that control's chunk, since UI SDK's parts split by component (`halogen-frontend`).

A test that renders a form with a lazy control, layout, entry or form action, or a list with a lazy part or an editable cell, waits for it with a `findBy*` query before reading it, so it passes alone and after another test has already loaded the chunk (`testing-halogen`).

### Files, lists, editors and widgets

Use the existing upload, item-list, editor and widget contracts rather than implementing parallel paths:

#### A form's uploads

`FormRenderer` takes `files`, the form's `UploadTarget` and the URLs of the files that the record holds: the resource form passes its resource and record, a schema page its slug, and the action modal the target that `actionUploadTarget` derives from the run's endpoint. A simple resource's modal shares the relation managers' form and passes its resource and record as the target, with the record's `fileUrls`. A form without `files`, such as a relation manager's, can't upload, so its file fields show locked. Inside a list's items, a field uploads under its path in the form, which the renderer's context (`FormContext` in `form-field.tsx`) builds as it descends: the list's name, a builder block's type, and the field's name, as `sections.sponsor.logo`, which every item shares; relationship selects in items search their options under the same path. An upload is a background request, so `uploadFile` starts it once no save is in flight, and the form doesn't save while a file uploads.

#### The file field

Its drop zone is UI SDK's File Input: it takes dropped, pasted and picked files, its trigger is the field's control so the label opens the picker, it refuses a file of another type or past the count with a message that names the file, and it announces how many files it took. Its hints state the size limit, the count and an image's ratio and pixel bounds before anything is picked. A single-file field that holds a file keeps a smaller zone whose **Replace** trigger the label names, and the next file replaces the held one. A grid's previews are square tiles, and each upload shows its progress on the `ProgressBar` pattern.

#### Lists

The repeater (`fields/repeater.tsx`) draws its items as cards (`RepeaterItem`), as the rows of its `table`, whose columns keep the column minimum on a phone and scroll, or as `simple` fields, and the item list (`fields/item-list.tsx`) holds what every list of items shares, which the repeater and the builder (`fields/builder.tsx`) import: `ItemList` and `ListItem`, which draw the items in the order that a move shows, `listAbilities` and `listEdits`, which say what the user may do and write a change with the items' keys, `ItemActions`, with the up and down buttons of `reorderableWithButtons`, clone, a delete that `requiresDeleteConfirmation` confirms in an alert dialog, and the list's `extraItemActions`, the add buttons, and `itemStore`, an item's own store, whose fields write the item back and whose client actions run through core's `runTransform`. The builder draws each block in the repeater's `RepeaterItem`, so both load in one chunk. A list reorders through `fields/sortable.tsx` (`SortableList`, `SortableItem`, `SortableHandle` and `SortableInstructions`), which renders core's `@halogenhq/core/sortable` primitive through `createParts`: a handle that a pointer drags, or that Space picks up for the arrow keys, Home and End, while each step is announced from the panel's catalog (`forms.fields.sortable.*`). The file upload's list and the tags input's chips use the same parts, so a list field that the form gains reorders through them rather than a drag library of its own. Core's `initialValues` starts a record's repeater on its create page with `max(defaultItems, minItems)` items of its children's defaults.

#### The rich editor

The rich editor lives in `fields/rich-editor/`: `index.tsx` holds the field; `toolbar.tsx` the toolbar on UI SDK's toolbar, its groups and overflow menu, its floating toolbars and its stickiness below `--sticky-offset`, `toolbar-menus.tsx` its dropdowns and the color and insert menus, `tools-context.tsx` the state that every tool reads and the link's popover, which takes the focus into its labelled URL field, and `tools.ts` the tools themselves; `extensions.ts` the TipTap extensions that the server's allow-list keeps, `custom-block.tsx` a custom block's node, which shows the server's preview of its stored config, `block-dialog.tsx` the block's modal, `mentions.ts` the mentions' and merge tags' triggers on UI SDK's Trigger Menu through a TipTap `TextEditorAdapter`, drawn with the `MentionList` pattern, and `collaboration.ts` and `use-collaboration.ts` a collaborative field's binding of core's `@halogenhq/core/collaboration`. The discussion composer takes its mentions from the same Trigger Menu through `textFieldAdapter`. A plugin's extensions load from the registry (`registerHalogenEditorExtensions`), on the panel's one `@tiptap/core`, which the renderer shares through the import map.

#### Widgets

Widgets draw in `widgets/widget.tsx`. Each widget's data is a page prop of its own, which `<Deferred>` holds behind a skeleton of the widget's height, or its `placeholderHeight`, until it arrives, and whose failure offers to load it again. A chart's prop waits, under `WhenShown` (`components/when-shown.tsx`), until the chart scrolls into view and no save is in flight, unless the widget is eager. The widgets lay out in the fields' `GridLayout` at the dashboard's `Columns`, two by default, and a widget's `visibleFrom` hides it in a grid narrower than its container size, so its chart never scrolls into view there and its data never loads. A chart puts the renderer contract's `data-halogen-chart-labels` hook (`CHART_LABELS_HOOK`) on each label of its category axis, which the conformance corpus and the screenshots' stylesheet find it by. A widget's cached data is keyed by its tenant, so two tenants never share it.

## A host's or a plugin's own component

A host's or a plugin's component has one Rust type per kind, whatever draws it: `CustomField`, `CustomColumn`, `CustomEntry` and `CustomPage` (`rust/halogen/src/custom.rs`), `CustomWidget` (`widgets/widget.rs`) and `HookComponent` (`render_hook.rs`), each with its `COMPONENT` name and its typed `Props`. The props' shape is a JSON Schema, `resources/js/halogen/<kebab>.schema.json`, which the generator writes with the component: json2ts generates the TypeScript props from it into `<kebab>.schema.d.ts`, as core's types are generated from the contract, and the component's module imports them from `../<kebab>.schema` (D15, D32). The asset module that registers the component decides what draws it, so a component moves between the two kinds below with no change in Rust:

| Kind | Its loader calls | Its module | Its generator |
|---|---|---|---|
| A component of the renderer, such as a React component | `registerHalogenComponent(name, () => import(..))` or `registerHalogenPage(name, load)` | `AssetModule::new::<React>(url)` or `embedded::<React>(..)`, which only that renderer loads | `make:halogen-component Name` (with `--column` or `--entry`) or `make:halogen-page Name --custom`, which write from the renderer's stubs in `rust/halogen-react/stubs/` |
| A custom element, which any renderer hosts | `registerHalogenElement(name, tag, load)` | `AssetModule::new::<CustomElements>(url)` or `embedded::<CustomElements>(..)`, which every renderer loads | The same commands with `--element`, and `--widget` or `--hook` besides, which write from Halogen's `element.*.js` stubs in `rust/halogen/src/console/stubs/` |

- A custom element suits what must run under any renderer, such as a plugin that other applications install, as the demo's Redirects notice is. A renderer's component suits the application's own pieces, which build on the renderer's exported primitives, as The Forge's map picker and Calendar do. A host module never imports `@ui-sdk/*` itself: the host's build leaves it external so a second UI SDK core can't load, and a host that needs a UI SDK component that `@halogenhq/react` doesn't export asks for its export.
- Either kind loads on first use. The React renderer wraps a registered loader in `React.lazy` (`lib/registry.ts`), and a host's field holds its place with its label and `ControlPlaceholder` while its module loads (`HostField` in `form-field.tsx`).
- What can't show says why. Core's `describeMissing` words it: the component's own code failed to load, the module that would register it failed, no module registers it, or the panel loads no module at all. A component in that state renders `UnknownComponent` with the text, and a page the renderer's error page inside the panel's layout, with the sidebar still mounted.
- The element's contract is core's `elements.ts` (`halogen-frontend`, Host registry and elements): the props arrive as properties, the element reports through `halogen-change` and `focusout`, and it renders into its light DOM. Three props take other names on an element: a field's `id` becomes `controlId` and its `ariaDescribedBy` `describedBy`, and a page's `title` becomes `pageTitle`.
- A custom page declares its header actions on the server, typed, through `CustomPage::header_actions` and `PageAction<P>`, alone or in a `PageActionGroup`'s menu; the renderer draws them the same way whether an element or a renderer's component draws the page. Its `Query` reads its parameters from the query string into its `props`, which the component reloads alone, and its `PageHandler`s take typed `POST`s at `{panel}/{slug}/{handler}`, inside the transaction of the panel that serves the request. Each panel that registers the page routes its handlers itself (`handle::<P, I>`, which finds the handler by name and answers `404` for one the page doesn't list), so `PageHandler::url()` is the handler's URL in `Admin` and `url_in::<W>()` in another panel, under the request's tenant.
- Each panel lists the modules it loads, with what each registers there: a page or a component that two panels show is listed by a module of each, as The Forge's portal lists the Calendar with `.pages([CalendarPage::COMPONENT])`.
- A rich editor's plugin is a `RichEditorPlugin` in Rust, naming the elements, nodes and marks that the sanitizers keep, and a module that registers its TipTap extensions with `registerHalogenEditorExtensions(name, load)`.
- A table whose rows come from elsewhere than a model, such as an API, is a `Table` of `#[derive(halogen::Row)]` rows that a `TableSource<U>` fills (`rust/halogen/src/table/source.rs`). Its `SORTABLE`, `SEARCHABLE` and `FILTERABLE` say what it can do, `SourceQuery` keeps only what the table offers and ends every sort of a paged table with the row's key, so no row repeats or goes missing between pages, and `source_problems` lists, for the boot, each claim of the table that the source can't keep.
- A plugin implements `Plugin<U, P>` for the panels `P` it installs in, `Admin` unless it names another, or every `P: PanelId` for a plugin crate; each resource it adds declares its tenant ownership as an application's does (see [Tenants](#tenants)). The view of a host's resource that a plugin builds on is its `ResourceIdentity`, the public, model-agnostic view of the resource's slug, labels and model (see [Capabilities](#capabilities)). A plugin's builders follow the same vocabulary and setter grammar as Halogen's own.
- The boot check refuses a host's module written for a renderer other than the panel's, and a plugin's component that neither a module for the panel's renderer nor a custom-element module lists (D32).

## Resources

Declare resource behavior through the macro, its builders and typed methods. Keep queries, policy checks, generated writes and background origin aligned:

### Declaration

A resource is an `impl` block under `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]`, with `form`, `table` and optional functions such as `query`, `rules`, `infolist`, `record_actions`, `view_header_actions`, `relation_managers`, `record_sub_navigation`, `record_title`, `page_heading`, `export`, `import`, `header_widgets` and `footer_widgets`, beside its marked methods (`#[tab]`, `#[ternary]`, `#[filter("name")]`, `#[sort(name)]`, `#[search(name)]`) (`rust/examples/demo/src/admin/resources/*.rs`). `model` is any `#[model]` struct, with nothing else declared for it. `record_title_attribute` is a typed column, such as `Post::title`, and the panel adds the resource by its type, `.resource::<PostResource>()`, or as a value of its own with `.configured_resource(..)`, under a slug of its own. A resource over a record store names `store = MediaStore` in place of `model`.

### Structure

The macro's arguments shape where a resource's pages live, each checked as it expands (`rust/halogen-macros/src/args.rs`):

- `simple` makes the list create and edit in its modal, with no create or edit page;
- `cluster = WebsiteCluster` puts the resource under a `#[halogen::cluster]`'s path and sub-navigation, and the panel adds the cluster with its first member, resource or schema page;
- `parent = MeetupResource, parent_relationship = AgendaItem::meetup` nests it under its parent's records, with no sidebar item; a nested resource takes neither `simple`, `cluster`, `soft_deletes` nor `navigation = true`, and the parts that would reach it by its slug alone fail to compile or to boot;
- `soft_deletes = Comment::deleted_at`, an `Option<Timestamp>`, sends deletes to the trash, and needs the policy's `restore` and `force_delete`;
- `tenant = Publication, tenant_ownership_relationship = ..` or `without_tenant_scope` says whose its records are in a panel with tenants (see [Tenants](#tenants)), and `requires_tenant_subscription = true` or `false` is its own say over the panel's subscription.

A macro's argument is data, so a flag argument takes `true` or `false`, as `split_global_search_terms = false` does, where a builder's setter would be `without_x()`.

A record's other pages are listed by `record_sub_navigation`: its View and edit pages, a record page (`#[halogen::page(resource = PostResource, record)]`, in `rust/halogen/src/page.rs` and `rust/halogen-macros/src/page.rs`), a relation page that shows one relation manager, and a nested resource's list. A feature that changes where a page lives, or what lists it, goes through these declarations, never through a route of the host's.

### Capabilities

What the panel calls on a resource is split by concern into traits of `rust/halogen/src/resource/capabilities.rs`, none of them past about twenty methods:

- `ResourceIdentity` (the slug, labels, model, relationships, record title, transaction, cluster and nesting, the public, model-agnostic view that plugins read), `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization` and `ResourceActions`, which every resource has;
- `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog` and `ResourceDiscussions`, which a resource has only when it has the feature.

`halogen::Resource<U>` holds no feature of its own: its accessors hand the panel one erased object per capability, such as `reads()` and `identity()`, those of the optional capabilities as an `Option`, beside `nest`, which binds a nested resource to its parent record. A handler, a boot check or a test helper asks for the capability it uses alone, as `resource.reads().view_record(..)` or `resource.writes()`, so a route or a check that needs a missing capability answers as the feature's absence does: a record store whose store neither creates, updates nor deletes registers no writes (`store/resource.rs`, which implements the same traits by hand for a store).

A method that a feature gains goes into the trait of its concern, and a concern that no trait holds becomes a trait of its own, with its accessor on `Resource<U>`, its `pub use` in `resource/mod.rs` and the crate's root, and its row in the macro's list of capabilities. A host's own test that calls a resource's method directly imports its capability, as `use halogen::ResourceImports;` does for `importer()`.

### Generated code

`rust/halogen-macros/src/resource.rs` reads the `impl` block and hands each feature to its emitter in `resource/`. A feature that the macro gains is an emitter of its own there, with unit tests of the tokens it emits, never a branch in `resource.rs`. `resource_impl.rs` joins the emitters' methods into the impls: its `CAPABILITIES` list names each trait, its accessor, whether it is optional and its methods, so every generated method lands in the impl of its capability on the resource's type, and the `impl Resource` hands out each capability that the expansion emitted. A nested resource emits the same impls again for the resource bound to its parent record. The emitters generate:

- the typed write path (`saving.rs` and `writes.rs`), one call of the model's setter per column of the form, so the model's hooks and events run, with its validation (`validation.rs`), transactions (`transactions.rs`) and the record's version (`version.rs`);
- the list's query (`list.rs`, `query.rs` and `search.rs`) from the table's whitelist: the search in the table's `SearchMode`, the column searches, the sort levels with the primary key last, the group first, the tab's and the filters' constraints, the trash left out unless the trashed filter asks for it (`soft_deleting.rs`), a nested list's parent record (`nesting.rs`), a keyset cursor or a page, and a count up to the table's limit, all of it inside the tenant's scope and the host's `query`, with an "every matching record but some" selection resolved in `matching_keys` under the same query;
- the View page's infolist for each record (`infolist.rs`), with what the user may see and the states of its entries' suffix actions, from the resource's `record_actions` and `view_header_actions`, and what a record carries to the browser (`projection.rs`);
- a queued export's plan, its batch's jobs and its callback (`export.rs`).

Generated code names what it needs from `::halogen::macro_support`, the documented module that exists for the macros alone, which re-exports the database helpers of `model_database.rs`. A type or a function that only generated code calls goes there, never in the crate's root or a builder's module, so the API that hosts name stays small.

### The doctor

The macro also generates `doctor` (`resource/doctor.rs`), which reads the model's table through laravel-rust's `schema()` inspection for `halogen:doctor` (`rust/halogen/src/console/doctor.rs`). A feature that needs an index, a unique constraint, a column's nullability or a table of its own, as saved views do, to work at scale adds its check there, so the doctor flags a database that lacks it. Its `Inspection` leads with the columns that every query of the list filters by: a nested list's parent key and a column-owned resource's tenant column, so a sort asks for an index that leads with them and `unique()` for a unique index on the column alone or on `(tenant, column)`.

### Authorization

No read or write skips the policy: `view_any`, `view`, `create`, `update`, `delete`, and for a soft-deleting resource `restore` and `force_delete`, each called as a `laravel::auth::Ability`, always within the resource's scope, and for `exports`, imports and shared views the `ResourceAbility::Export`, `Import` and `share_views` that fall back on them or deny by default. A nested resource checks its parent record first, within the parent's scope and under the parent's `view`. A write that one resource makes for another, as an option form does, goes through the other resource's policy and write path, and a relation page's write goes through the related resource's policy under the owner's `view`.

### Input

A sort, a group, a search, a tab or a filter is looked up in the builders' whitelist by name, and the request never names a column directly. A key parses as the model's route key type (`RouteModel::Key`), and one that fails to parse answers 404.

### Projection

A record reaches the browser as its route key, its title (`$title`), its cells' own states (`$cells`) and the table's columns, the form's fields or the infolist's entries, never with a password's value (D11), and a repeatable entry's items as the fields its entries show. The macro's `without_projection` argument opts out of it.

### Global search

`globally_searchable_attributes = [Post::title, (Post::user, User::name)]` opts a resource into the panel's search (`rust/halogen/src/global_search.rs`), with `global_search_results_limit`, `global_search_sort` and `split_global_search_terms`, and the `impl`'s optional `modify_global_search_query`, `global_search_result_title`, `global_search_result_details`, `global_search_result_url` and `global_search_result_actions`. The macro generates the resource's `ResourceGlobalSearch` capability (`resource/global_search.rs`), whose `search` runs as the list does: only under `view_any`, in the resource's scope, matching each term in the table's search mode over the columns that the user may see, through a full-text table's index only when its text columns are the index's (`GlobalSearch::full_text_columns`) and as `Contains` otherwise, then keeping the records the policy lets the user `view` or `update`. A resource that doesn't opt in has no such capability, and the panel's search passes it by. A result carries a title, details, a URL and URL actions, never the record.

### Queued jobs

A `Queueable` can't be generic, so for each resource the macro generates `{Resource}QueuedRun`, the job of a queued action's chunk, and `{Resource}QueuedRunFinished`, the batch's callback that notifies the user (`resource/queued.rs`), and names them in `QueuedActions` for `halogen::testing` (`rust/halogen/src/action/queued.rs`). Each job runs the same path as a run during the request: the panel's access rule, the input's validation and each record's authorization again, under the panel and tenant of the request that queued it, which the job carries as its `Origin` (`rust/halogen/src/origin.rs`) and enters as it starts. A durable import is likewise the `{Resource}Import` workflow that `rust/halogen-macros/src/import.rs` generates (`DurableImport`), and a queued export carries its origin the same way, so a feature that runs off the request adds a generated type in the host crate, never a driver in `halogen`, and carries the request's origin.

A queued export request dispatches a planning job, `{Resource}ExportPlan` (`resource/export.rs`), before its batch exists. Planning re-checks panel access, tenant membership and the policy's export ability (`view_any` followed by `export`), then freezes keys in list order. It runs for at most `halogen::export::PLAN_TIMEOUT` (30 minutes). On permanent failure, it notifies the initiator with **Export failed** and deletes the frozen keys. Under the queue fake, run `queued_export_plan` with `app.job` before `assert_export_queued` or `queued_export` can find the batch (`testing-halogen`).

### Realtime

A resource needs nothing of its own to be live: the panel's listeners (`rust/halogen/src/broadcast.rs`) hear its write events, `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`, once the write commits, and broadcast a `RecordsChanged` with the record's and the writer's IDs on `halogen.{panel}.{resource}` and the record's own channel, which a panel with tenants names after the write's tenant, as `halogen.admin.forge.posts`, and which `POST {panel}/broadcasting/auth`, or `{panel}/{tenant}/broadcasting/auth` under a tenant, authorizes under the resource's policy. A write path that skips those events is never live, so every write goes through them.

## Tenants

A panel with `Panel::tenant::<Publication>()` answers under `{panel}/{tenant}`, and every resource in it says whose its records are. `rust/halogen/src/tenancy/ownership.rs` names the four answers, `TenantOwnership`, which the resource reports through its `ResourceTenancy` capability:

- **Owned by a column**: `tenant = Publication, tenant_ownership_relationship = Post::publication_id`, a column whose type is `<Publication as Model>::Key`, never an `Option`, so every row has an owner;
- **Owned through a parent**: `tenant_ownership_relationship = Comment::post`, a `#[belongs_to]` relation to a model whose own resource in the panel a tenant owns;
- **Owned through a join table**: `tenant_ownership_relationship` names a `#[belongs_to_many]` relation to the tenants, such as a record's `publications`, whose join table links the record to each tenant that shares it;
- **Shared**: `without_tenant_scope`, Filament's `$isScopedToTenant = false`, for records that every tenant reaches, such as staff or events.

A resource over a record store is `TenantOwnership::Store`: its store reads the request's tenant with `halogen::tenancy::key` and keeps to it, or shares its records, as The Forge's Media does. The expansion tells the three owned forms apart by the path's type, through a local `TenantOwner<Marker>` trait whose `#[diagnostic::on_unimplemented]` says what the path must be; `rust/halogen-macros/tests/ui/tenant_*.rs` holds the compile-fail cases, such as an `Option` column.

The tenancy emitter in `rust/halogen-macros/src/resource/tenancy.rs` supplies these guarantees:

- `tenant_scope` puts the tenant's database condition in `narrow`, before the host's `query`, so every path that goes through `scoped` keeps to it: the list, `find`, `matching_keys`, `record_options` and `record_options_for`, `destroy_many`, the relation managers, the actions and bulk actions, the `exports`, the imports and the global search. A query with no tenant identified reaches nothing. A read or a write path that the resource gains goes through `scoped`, or its tenant is not kept.
- `tenant_fill` and `tenant_data` write the request's tenant into a create, whatever the input says; `tenant_created` and `tenant_saved` link a record owned through a join table and check, inside the save's transaction, that the tenant owns what it wrote.
- `tenant_unique` scopes `unique()` and `unique_where` to the tenant on a column-owned resource, as Filament's `scopedUnique()` does but always, since a cross-tenant check tells one tenant what another stores; a value unique across tenants takes the host's own `rule(Rule::unique(..))`. The doctor then asks for a unique index on `(tenant, column)`.
- A tenant-owned resource registers its model's owner (`register_owner`), whose database condition a resource owned through a parent, and whose fill a relation manager's or a shared resource's create of such a record, read back with `owner_of`. A model has one owner in every panel: two resources that own one model differently fail the boot.
- `PostResource::scoped_query(&user)` gives the host the records that the user reaches through the resource, in the tenant's scope and the `query` hook, outside the trash, for a navigation badge, a widget or a page's props.
- A widget's cache key holds the tenant's key and type (`cache_scope`), saved views are stored per panel and tenant, and what the browser keeps per user is keyed by the tenant.

**What the boot refuses**, naming the resource: in a panel with tenants, a resource that declares no ownership; a tenant-owned resource in a panel without tenants, or with tenants of another type; a resource owned through a parent whose model no tenant-owned resource of the panel holds; a form field, an editable or searchable column, or a filter on what holds the tenant (`tenant_problems`); `unique()` on a resource owned through its parent, whose table holds no tenant to scope the check by; and a relationship field or relation manager of a tenant-owned resource whose related model has no resource in the panel, since its `exists` check alone would accept another tenant's key.

**Outside a request.** The tenant lives in the request's hidden context (`halogen.tenant`), which `halogen::tenancy::key::<T>()` reads and the jobs that the request dispatches inherit. Halogen's own queued work carries the request's `Origin`, its panel and tenant, and enters it as it starts, so it reads them however the queue runs it, and a discussion's delivery enters the tenant that its message was posted under. Code that runs with no request at all, such as a test's own call of `PostResource::url(..)`, `create_url_with`, `NotificationAction::run` or a resource's capability methods, runs inside `app.halogen().tenant(&forge).scope(async || ..)`, which enters the panel and the tenant as a request would.

**Testing.** A tenant-owned resource gets `halogen::testing::assert_tenant_isolation::<R, _>(&app, &user, &own_tenant, &other_record)`, which sends every request the panel accepts for another tenant's record and asserts a `404`, or a list or an option set without it, and that nothing was written, and `assert_tenant_owns::<R, _>(..)`, which forges the ownership and another tenant's relationship values on a store, in the demo's `tests/tenancy`. The test kit's requests go under a tenant with `app.halogen().tenant(&forge)`, and `assert_resource_smoke` runs under its user's default tenant.

## Several panels

An application may mount several panels of one user type, each named by a type that implements `PanelId` (`rust/halogen/src/panel_id.rs`): `Panel::new(..)` is `Panel<U, Admin>`, and `.id::<Write>()` makes it `Panel<U, Write>`. A component is written once and shown in each panel that adds it, configured per panel where they differ:

- **A resource** registers in each panel that lists it, and `PostResource::url(page)` links into `Admin` while `PostResource::url_in::<Write>(page)` links into another panel. A panel that needs another list of the same model, as the portal's own drafts of the staff's posts, declares a resource of its own over the model, with `slug = "drafts"`, and the same ownership, since a model has one owner in every panel.
- **An action** is a type (D26), with its input, handler, authorization, confirmation and outcomes written once. `Actions::add_with::<A>(|action| ..)` adds it with a definition changed for this place, its label, icon, color, placement or visibility, as `Widgets::add_with` configures a widget per dashboard. `in_panel::<P>(|actions| ..)` on `Actions`, `BulkActions` and `PageActions` adds actions that show and run in the panel `P` alone, beside those that show in every panel, and a run posted to a panel that didn't add the action is a `404`.
- **A page** registers in several panels with `Panel::page_with::<P>(|page| ..)` and `custom_page_with::<P>(|page| ..)`, whose `PageOptions` set its slug, navigation label, group, sort and badge (`navigation_badge_using`) in that panel, or `without_navigation_group()` to place it among the items that lead the navigation. Each panel routes its own instantiation of the page's handlers, so `url_in::<Write>()` gives the page's URL there and its `authorize` runs in every panel that has it.
- **The panel in context.** `halogen::is_panel::<Write>()` says whether `Write` serves the request, or served the request that queued the current job, and a widget's `Context::is_panel::<Write>()` the same, so a shared definition that must differ by panel decides by a type, as The Forge's Calendar gives the portal its meetups alone.
- **Labels from a catalog.** A panel's own words are the keys of a `#[derive(halogen::Catalog)]` enum that the panel registers with `catalog::<Portal>()`, and a component that takes a label words it in each request's locale (see [The Rust builder](#the-rust-builder)), so one action shows "Submit for review" in `/admin` and the portal's Vietnamese in `/write`.
- **Tests** reach each panel through `app.halogen()` for `Admin` and `app.halogen().panel::<Write>()` for another, and run the same action in both.

## Placing the feature in the demo

The demo, The Forge, is the reference app (`AGENTS.md`, Demo): a feature lands where the magazine's own work calls for it, which these steps find:

1. Read the coverage map in `rust/examples/demo/README.md`, where a planned feature already has its row under "Planned phases". Otherwise, find the model whose work needs the feature: a moderation queue for tabs with counts, an infinite scroll, a status changed in its cell, optimistic and undoable approvals and a trash; posts grouped by their stage and searched by full text, with pages of their own for comments, tags and the SEO preview; a venue for a map and a grid of photos; a subscriber list for a large table, its trigram search, its count limit, its column searches, its segments and its workbook; a meetup's speakers for a running order and their headshots, and its agenda for a nested resource; a category's parent for a tree, and the tags and categories for simple resources; the website's redirects and settings for a cluster; the publisher's titles for tenancy, and the contributors' portal for a second panel.
2. Know where tenancy lands. The staff's panel at `/admin` has the tenants `Publication`, The Forge and its sister title The Anvil, under `/admin/forge` and `/admin/anvil`, with `RegisterPublicationPage` and `EditPublicationProfilePage` in the publication menu. Each title owns its Posts, Categories, Tags, Issues and Subscribers by `publication_id`, and its Comments through their post; Staff, Meetups, Venues, Agenda items and the Redirects plugin's resource are `without_tenant_scope`, and Media is a store that serves both titles. A reader's address, a top-level section's name, a section's slug, a tag's name and handle and an issue's number are unique per title. `ReindexPost`, `SyncPartnerFeed`, `ClearMyDrafts` and `RemoveBouncedReaders` read the title with `halogen::tenancy::key`, and the Comments badge and the Calendar's posts use `scoped_query`. The contributors' portal at `/write` is the panel `Write`, under the same titles, in Vietnamese with its `Portal` catalog, whose `DraftResource` holds a writer's own drafts, where `SubmitForReview` is the primary button that `add_with` labels from the catalog, and which shows the staff's Calendar through `custom_page_with`. A record that a title owns gets the owner's column in its migration, factory and seed, and The Anvil's own rows in the seed.
3. Prefer a column that the model already has. A column that the domain does need gets a doc comment that says what it means to the magazine, and goes into its table's `create` migration, its factory and the seed: until launch, each table keeps a single migration, so no `add_*` migration is written (D36).
4. Let a denial come from a `Role` through the policy, or from a rule on the record, as `PostPolicy::view_fee` keeps a post's fee to the admins, `PostPolicy::share_views` lets the editors share their views, and the comments' policy lets the moderators delete, the editors restore and the admins force delete.
5. Word the phase spec's acceptance and demo lines for that place, and fill in the map's row in the same commit: the feature, its place, why it belongs there, and the docs link.
6. A feature with no honest place goes into the map's "Not placed" list, as the slider, the extra filter layouts, tenant domains and the billing hooks do, with crate tests and corpus cases to cover it. A feature that the magazine needs and Halogen lacks is recorded as a task with its place in the demo, never faked or worked around.

Coordinate shared `mod.rs` and panel files with appended code lines so parallel lanes merge cleanly. This code convention doesn't exempt user documentation or skills from whole-page rewrites.

## Lane checklist

Complete each applicable item before the lane finishes:

1. A feature test in the demo, in the crate of the domain area where the coverage map places the feature. It goes through the panel's routes with the typed `halogen::testing` helpers, under The Forge with `.tenant(&forge().await?)` for a tenant's page, among them `update_column` for a cell, `under::<Parent>(key)` for a nested resource, `record_page` and `submit_record_page` for a record page, `undo_url()` for an undo, and `panel::<Write>()` for the portal, and asserts on the database and the error bag, or, for what a page shows, on the page's props, what they must leave out included (`testing-halogen`). The demo enables `contract-checks`, so every page that the test receives is also validated against the contract. Work that the test runs without a request goes inside `.scope(async || ..)`. A list's grouping, keyset or cursor paging, counts, searches, summaries and saved views hold on PostgreSQL, MySQL, MariaDB and SQLite, with a test under each engine's feature where their semantics differ.
2. For a tenant-owned resource or a read or write path that one gains, `assert_tenant_isolation` and `assert_tenant_owns` in `tests/tenancy`, against a record of The Anvil.
3. A `trybuild` compile-fail case for each type bound that the builder adds, and for each macro argument that the expansion refuses, and unit tests of a resource emitter's tokens for what the macro gains, the capability that each generated method lands in among them.
4. Every setter that the lane adds or renames read against [Words and setters](#words-and-setters), and a rename recorded in the release's upgrade guide with no alias (D36).
5. For a change to the wire, its Rust type and its contract file in `contract/v1` changed together, `cargo test -p halogen-schema` and `cargo test -p halogen --test corpus` in `rust/`, core's `npm run contract:types --workspace @halogenhq/core` and a review of the regenerated `contract.gen.ts`, and the corpus files with the checksum of any file that the version gains.
6. For an interactive control, the `ui-sdk` skill loaded and followed: UI SDK's component where it ships one, a core primitive on its behaviours where it doesn't, and the keyboard tests of [Accessibility and keyboard tests](#accessibility-and-keyboard-tests), with the break-it count of a primitive the lane adds in its report.
7. Build locally with root `npm run build`, then `npm --prefix rust/examples/demo run build:theme` and `npm --prefix rust/examples/demo run build:halogen`. Run root `npm run check`, `types:check` and `test` after building because the renderer's bundle and tree checks read `dist` (`halogen-frontend`, Stylesheets, public hooks and host API). Core's Vitest covers the logic that the feature adds there; the renderer's tests cover the component's `value` and `onChange` (`fields/fields.test.tsx` for a field, `columns/columns.test.tsx` for a column and an editable cell, `entries/entry.test.tsx` for an entry and a field's View presentation, `form-renderer.test.tsx` for a layout, `data-table.test.tsx`, `filters/query-builder.test.tsx` and the hooks' tests for a list's parts, `actions/record-actions.test.tsx` for an action's run, `widgets/widget.test.tsx` and `widgets/chart.test.tsx` for a widget); and `src/corpus.test.tsx` renders its corpus cases through `@halogenhq/conformance` under axe. `npm run size --workspace @halogenhq/react` checks the bundle's budgets (`halogen-frontend`, Build, loading and verification).
8. Keep the local build for feature tests and E2E, using a rebuilt demo binary or `APP_DEBUG=true` for disk reads. The phase integrator in `.claude/workflows/halogen-phase.js` keeps its build until E2E finishes. For behavior that the browser decides, add an E2E step in the demo, which finds its elements by role, label and text (`testing-halogen`). Visual baselines belong to each renderer project: update intended React changes with `npx playwright test --project=react visual --update-snapshots` in `rust/examples/demo/e2e`, in its Playwright Linux Docker image, and inspect the images. Hide or mask clock- and weekday-dependent content.
9. Rewrite every affected user docs page whole under AGENTS.md, including the coverage map, and for a breaking change write its entry in the upgrade guide of the minor that ships it (`docs/project/upgrade/`).
10. Immediately before committing, after all tests/E2E needing the local build, restore output as described below. Commit sources and reviewed generated contracts/baselines; pull requests and agent branches contain no build output.

### Build output

CI alone commits `rust/halogen-react/dist`, the renderer bundle embedded by `halogen-react` and shipped on crates.io, and The Forge's `rust/examples/demo/public/build`. The latter contains only theme `halogen/theme.css` from build:theme and asset module `halogen-extensions.js`/`halogen/*.js` from build:halogen. Restore local builds to `HEAD` and remove added chunks immediately before committing:

```shell
git restore --source=HEAD --staged --worktree -- rust/halogen-react/dist rust/examples/demo/public/build
git clean -fdq -- rust/halogen-react/dist rust/examples/demo/public/build
```

The `frontend` jobs of `.github/workflows/tests.yml` and `.github/workflows/bench.yml` install with npm ci, run npm run build, clear rust/examples/demo/public/build and build its theme and asset module into the empty directory. Demo Vite preserves outDir, so clearing prevents obsolete chunks surviving. They upload `frontend-build`. The rust, databases, skeleton, e2e and mcp-authorization-server jobs and bench replace committed output with this artifact. The assets workflow builds before check/types:check/npm test/size-limit; it doesn't compare committed output with sources.

On source-changing pushes to `main`, `.github/workflows/build.yml` builds `main`'s latest commit into the demo's cleared public/build and commits as github-actions[bot]. Source triggers cover packages/core/**, packages/react/**, the demo's resources/css/**, resources/js/**, vite.halogen.config.ts and package.json under rust/examples/demo, plus root package.json, package-lock.json and .node-version. GITHUB_TOKEN's push starts no workflow run. Bench pull requests cover the crates and the demo under rust/, the workspace's rust/Cargo.toml and rust/Cargo.lock, packages/core/**, packages/react/**, root package.json, package-lock.json, .node-version and its own workflow.
