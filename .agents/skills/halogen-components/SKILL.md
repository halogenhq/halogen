---
name: halogen-components
description: Adds or changes a Halogen form field, layout, table column (editable cells included), filter, entry, widget, action (optimistic and undoable runs, restore and force delete) or resource feature (clusters, simple and nested resources, record and relation pages, soft deletes, search modes and count limits, tenant ownership, the resource's capability traits) end to end, from the typed Rust builder over model columns, named by Halogen's vocabulary and setter grammar, the schema it emits and the contract that describes it, its labels from a catalog in the request's locale, its validation and boot checks, its place under a tenant and in each panel that shares it, its framework-free logic and types in @halogenhq/core and the entry they ship in, its layout by container size, its drawing in the React renderer on the registry's primitives and UI SDK's components and behaviours (with the ui-sdk skill for every interactive control), the chunk it loads from with its placeholder, its uploads and the places that take them, its conformance corpus and builder parity, its place in The Forge, to its tests and its docs, and decides where a host's or a plugin's own component goes, as a renderer's component or a custom element. Use for any roadmap lane that adds or changes one of them.
---

# Building Halogen components

Follow one field, layout, column, filter, entry, widget, action or resource feature from its declaration to the page a user sees. Deliver the change in one commit. Leave [build output](#build-output) to CI.

1. Name the typed Rust builder and its setters with Halogen's vocabulary. Decide how its rules apply in each panel and tenant.
2. Describe its schema in the contract. Generate the TypeScript types and write the corpus cases and parity declarations.
3. Put shared logic in `@halogenhq/core` and drawing in the renderer. Choose the chunk and placeholder together.
4. Place the feature in The Forge. Cover the behavior with tests and write the user docs.

D57 keeps UI frameworks inside renderers. React in `packages/react` is the v1 renderer. Load the packaged `ui-sdk` skill alongside this one for anything a person types into, presses, opens, drags or navigates by keyboard. See [Interactive controls on UI SDK](#interactive-controls-on-ui-sdk). For the Go builders use `writing-halogen-go-packages`. Both editions share vocabulary, contract, corpus and parity cases.

## Where each layer lives

Run Cargo from `rust/`, the workspace for the crates and The Forge. Run npm at the repository root for `packages/`. When a Rust module outgrows one file, give it a directory with the same name. Keep shared code in `mod.rs`, a file per concern beside it and unit tests in `tests.rs`. In the map below, follow directory paths to the relevant concern.

| Layer | Where to work |
|---|---|
| Form builders | Under `rust/halogen/src/form/` use `fields/<name>.rs` or a directory such as `fields/rich_editor/`, `layouts/<name>.rs`, `rules/` for validation and `expr.rs` for typed form expressions. |
| Table builders | Under `rust/halogen/src/table/` use `columns/`, `filters/`, `builder.rs` for `Table` and `to_schema.rs` for output. Follow the query through `query.rs`, `group.rs`, `sort.rs`, `search.rs`, `tab.rs`, `pagination.rs`, `count.rs`, `saved_view.rs` and `source.rs`. |
| Other builders | Under `rust/halogen/src/` use `entries/`, `widgets/`, `export/`, `import/` and `action/`. Resource capabilities live in `resource/capabilities.rs` and shared page, read and write types in `resource/mod.rs`. See `page.rs` for record pages and sub-navigation, `custom.rs` for custom pages, `dashboard.rs`, `cluster.rs` and `relation_manager.rs`. |
| Typed columns | `rust/halogen/src/model_column.rs` supplies `ModelColumn`, `HasRelation`, keys and bound traits for each `laravel::model::Model`. `model_database.rs` handles the connection, write transactions and driver-specific text search. |
| Tenancy | `rust/halogen/src/tenancy/ownership.rs` covers resource ownership and panel checks. `mod.rs` identifies the request tenant. `billing.rs` covers subscriptions. |
| Panels | `rust/halogen/src/panel_id.rs` defines `PanelId`, `Admin` and `is_panel`. See `panel/mod.rs` for defaults and `auth.rs`, `branding.rs`, `layout.rs`, `locale.rs`, `pages.rs`, `tenants.rs`, `assets.rs`, `features.rs` and `http.rs` for configuration. `page.rs` holds `PageOptions`. `navigation/` builds sidebar items, parents, badges and tenant and user menus. |
| Macros | In `rust/halogen-macros/src/` start at `resource.rs`. See `args.rs` for arguments, `columns.rs` for `form()` and `table()` bindings and `resource_impl.rs` for capability impls. Emitters in `resource/` include `list.rs`, `query.rs`, `search.rs`, `saving.rs`, `writes.rs`, `has_many.rs`, `infolist.rs`, `tenancy.rs`, `doctor.rs`, `queued.rs`, `export.rs`, `soft_deleting.rs`, `nesting.rs`, `navigation.rs` and `global_search.rs`. Other declarations use `page.rs`, `cluster.rs` and `relation_manager.rs`. |
| Schema | In `rust/halogen-schema/src/` use `components/<name>.rs` for fields, layouts, content, entries and columns, `lib.rs` for `Filter` and `SearchMode`, `action.rs` for actions and `props/` for pages. |
| Contract | Follow `contract/README.md` for `contract/v1/*.schema.json`. Areas are schema, pages, shared, records, paginator, flash, errors, query, uploads, broadcast, catalog and icons. Commit both embedded contract copies with changes. |
| TypeScript | Core's `contract:types` generates `packages/core/src/contract.gen.ts` with json-schema-to-typescript's `json2ts`. Root `npm run check` verifies it. |
| Shared logic | In `packages/core/src/` put expressions in `expr.ts`, value decoding and defaults in `form-values.ts`, the form session in `form-session.ts`, formats in `format.ts` and built-in names in `components.ts`. Use `writes.ts` for requests, patches and lock retries and `user-storage.ts` for user and tenant storage. Test each module beside its source in Vitest. |
| Core entries | Share primitives through `sortable.ts`, `stepper.ts` and `rows.ts`. Load page and control rules through entries such as `filters.ts` and `table.ts`. See [Core first](#the-frontend-core-first-then-the-renderer). |
| Renderer | Use `packages/react/src/components/{fields,layouts,columns,filters,entries,actions,widgets}/<kebab-name>.tsx`, registry primitives in `components/ui/` and UI SDK components. Pages live in `src/pages/`. |
| Chunks | Use `components/form-chunks.ts` with lazy controls in `form-field.tsx` and layouts and entries in `form-renderer.tsx`. Load `columns/editable-cell.tsx` from `column-cell.tsx`. Place other heavy or rare lazy imports near their triggers. |
| Messages | `packages/core/lang/en.json` holds builder and renderer text. CI copies it into `rust/halogen/resources/lang/en.json` and `go/lang/en.json`. |
| Corpus | Derive `conformance/corpus/v1/*.json` from the contract (D31). `conformance/corpus/v1.sha256` freezes them. See `rust/halogen-schema/src/corpus.rs`. |
| Parity | Map cases in `conformance/parity/cases.json`. Build declarations in `rust/halogen/tests/parity/declarations.rs` and `go/halogentest/parity`. Record missing cases by language and phase in `conformance/parity/known-missing.json`. |
| Vectors | Core, Rust and Go run `conformance/vectors/expr-cases.json`, `field-state-cases.json` and the name cases in `names.json`. |
| The Forge | See `rust/examples/demo/src/admin/**` for staff, `src/write/**` for contributors, the domain tests and the coverage map in `rust/examples/demo/README.md`. |
| HTTP | `rust/examples/demo/tests/conformance.rs` runs shared Forge cases in `conformance/http/<area>/*.json`. |
| Browser | `conformance/browser` runs Playwright scenarios, accessibility and visual checks against the Forge selected by `HALOGEN_BACKEND`. |
| Compile failures | Put builder cases in `rust/halogen/tests/ui/*.rs` and macro cases in `rust/halogen-macros/tests/ui/*.rs`, including `tenant_*.rs`. |
| Docs | Follow `writing-halogen-docs`. Write the relevant `docs/rust/` page, its `docs/go/` counterpart when implemented and server-free material in `docs/shared/`. |

## Words and setters

Use one word per concept in Rust, Go, schema keys, tests, messages and docs. Check [the vocabulary](references/vocabulary.md) for meanings, exceptions and naming evidence. Distinguish expression from condition, record from row, field from input and callback from hook. Spell out navigation parent. Rename inconsistent types and messages in the same change.

Take concept names from Filament 6.x and Laravel names from Laravel. Shape them with the Rust API Guidelines, standard library and laravel-rust, or Effective Go, the Go standard library and Laravel for Go. Reuse any existing setter for the concept. Choose each suffix by the argument and where it runs.

| Rust | Go | Takes | Runs | Example |
|---|---|---|---|---|
| `x(value)` or `x()` | `X(value)` or `X()` | A fixed value or a flag without arguments | Data only | `label("Title")`, `required()` |
| `without_x()` | `WithoutX()` | No argument. Turns off a default. | Data only | `without_inline()`, `without_split_search_terms()`, `without_grammarly()` |
| `x_on(operation)` | `XOn(operation)` | An `Operation` | On the server, as the form is built | `hidden_on(Operation::Edit)` |
| `x_when(expression)` | `XWhen(expression)` | An `Expression` over the form's state | In the browser and on the server | `visible_when(..)`, `required_when(..)` |
| `x_with(closure)` | `XFunc(func)` | A closure | On the server | `label_with(..)`, `default_with(..)`, `query_with(..)`, `add_with::<A>(..)` |
| `x_for(ability)` | `XFor(ability)` | A policy ability | On the server, per request, under the user's policy | `visible_for(PostPolicy::view_fee)`, `editable_for(..)`, `read_only_for(..)` |
| `x_from(size)` | `XFrom(size)` | A `ContainerSize` | In the browser, as the container's width crosses it | `visible_from(ContainerSize::Md)` |

Keep one argument kind per setter. Avoid generic overloads for values, closures and expressions. Flags take no `bool`. Macro arguments are data and can take `true` or `false`.

- Use `x_with` to compute a value per record, user or request. Examples include `icon_with(|post| ..)`, `optimistic_with(|post| ..)` and `query_with(|query, user| ..)`. The same suffix configures a supplied builder once during panel construction. See `add_with::<A>(|definition| ..)`, `create_option_form_with(|form| ..)`, `page_with`, `custom_page_with`, `render_hook_with` and `navigation_with`.
- Name hooks for their moment. Use `on_x`, `before_x` and `after_x`, as in `on_boot`, `before_create`, `after_state_updated` and a has-many repeater's `after_create`, `after_save`, `before_delete` and `after_delete`.
- Name replacement writes for the operation. Resources use `create_record`, `save_record` and `delete_record`. Actions use `CreateAction::create_with`, `EditAction::save_with` and `DeleteAction::delete_with`.
- Keep Laravel validation names such as `required_if`, `required_with` and `unique_where` without callback variants.
- Construct from a model column with the standard Rust constructor. Named constructors describe the source, such as `relationship` and `computed` on columns and entries. Reserve `with_` for constructors.
- Name getters for the result, without `get_` or a setter name. See `Table::for_user(user)`. Predicates start with `is_`, `has_`, `can_` or `should_`, as in `is_visible_for(user)`, `has_soft_deletes()` and `can_queue()`.
- Write Rust acronyms as one word (`UrlAction`, `PanelId`). Keep Go initialisms in one case (`URLAction`, `PanelID`).

## The Rust builder

Express behavior in types before generating schema. Share setters and use the resource write path at every entry point.

### Columns are typed, never strings

Take `C: ModelColumn<M>` and bound `C::Value` by what the component accepts. Use `Text`, `Boolean`, `DateTime`, `Time`, `Numeric`, `TextList`, `SliderValue` and `Code` from `rust/halogen/src/model_column.rs`. A component may define a bound such as `Colors` for colour columns and entries or `EntryItems` for a repeatable entry over `Json<Vec<T>>`.

That module implements `ModelColumn` for `laravel::model::Column` and `HasRelation` for relations declared by `#[model]`. It supplies keys, queries and unique and exists rules for every `laravel::model::Model`. Halogen enables laravel-rust's `database` feature. The host selects a driver. Models need only `#[model]`.

Derive `halogen::Input` for typed keys on action inputs or JSON items such as `Speaker`. Derive `halogen::Row` for a `TableSource` row. Give each bound `#[diagnostic::on_unimplemented]` with a specific fix. See `number_constraint_on_a_text_column`. A resource with an invalid `model` fails the `Model` bound.

### Relations are typed (D21)

Read through a relation with `TextColumn::relationship(Meetup::venue, Venue::name)`. For writes bind the foreign key, as in `Select::relationship(Post::user_id, User::name)`. In `Select::tree(Category::parent_id, Category::name, Category::parent_id)`, the parent must hold a related key.

Use `Repeater::has_many(Meetup::agenda_items)` for related records. Bind the item form and hooks to the related model. A field or hook from another model fails compilation. See `repeater_child_hook_of_another_model`.

Give macros paths they can check. Examples include `soft_deletes = Comment::deleted_at`, `parent_relationship = AgendaItem::meetup`, `tenant_ownership_relationship = Post::publication_id` and `navigation_parent_item = PostResource`. Expansion reads each declaration through its type so misspellings fail at compile time.

### Actions are typed (D26)

Supply the action type to `suffix_action::<Publish>()` and to `add::<PublishNow>()` on a form section's `Actions` or `add::<Publish>()` on an infolist section's `InfolistActions`. Pass those collections through `header_actions`. For URL actions supply `UrlAction` directly through `suffix_url_action(open_original())` or `InfolistActions::add_url`. Use typed `ActionResult::undo::<RestoreAction>()` for a toast action.

Register entry suffix and infolist section header actions with `record_actions` or `view_header_actions`. A missing registration fails View with a message naming the entry or section.

### Panels are typed

Pass the panel ID type to `in_panel::<Write>(..)`, `url_in::<Write>(..)` and `is_panel::<Write>()`. See [Several panels](#several-panels).

### Methods are named, never strings in disguise

Mark resource methods with `#[tab]`, `#[ternary]`, `#[sort(name)]` or `#[search(name)]`. Reference them through `Tab::query`, `TernaryFilter::query`, `Sort::named` and `Table::search_by` so the macro can verify each method.

### Sizes are typed

Choose sizes by available space. Spans, starts and `column_order` take `impl Into<Responsive<T>>` keyed by `ContainerSize` from `Xs` (20rem) to `Xl7` (80rem). Use one `ContainerSize` for `Flex::from`, `Split::from`, `labeled_from` and `visible_from`. Reserve `ScreenSize` for window decisions such as `Sidebar::breakpoint`.

Grids take `impl Into<Columns>`. For a bare count, keep `COLUMN_FLOOR_REM` (14rem) for each column. Use one below `md`, two from `md`, three from `2xl`, four from `4xl`, five from `6xl` and the full count from `7xl`. Honor explicit steps such as `.at(ContainerSize::Lg, 3)`. Apply the same rule to every grid. See `rust/halogen-schema/src/components/responsive.rs`.

### Setters

Consume `self` and return `Self`. Apply [Words and setters](#words-and-setters) to `label`, `helper_text`, `required`, `hidden_on(Operation::Edit)`, `visible_when(field(Post::stage).eq("ready"))`, `visible_for(PostPolicy::view_fee)`, `default_with`, `searchable` and `sortable`. Reuse the shared macros.

| Builder | Macro and requirements |
|---|---|
| Field | Provide `field: Field` and `to_builtin`. Use `field!(Name<V>)` in `form/field/macros.rs` for shared setters including `visible_for` and `editable_for`. |
| Text or live field | Use `derived!` and `trimmed!` from the field macros and `modifiers!` from `form/live.rs`. |
| Layout | Use `visibility!(Name, "..")` from `form/layouts/mod.rs`. |
| Content | Use `content!` in the same file for placement and expressions on a callout or prime. |
| Column | Use `column!` in `table/column.rs` for visibility, `visible_for`, `visible_from`, `card_title`, `card_description`, `card_badge` and `card_meta`. |

When no column claims a card position, `table/cards.rs` uses the record title or first text column as title, the first badge column for the badge and the next two non-image columns for meta.

Start an `Expression<M>` with `halogen::form::field(Post::stage)` in `form/expr.rs`. Bound comparisons with `Ordered` and `TextOperand`. Lower to schema `Expr` so browser and server evaluate the same tree.

Implement `Debug` for every public type, including builders, definitions and results, so test failures print them as the Rust API Guidelines recommend.

### Labels are worded per request

Accept `impl Into<Label>` for labels, placeholders and titles. See `rust/halogen/src/i18n/catalog.rs`. Store the words or a key of a host `#[derive(halogen::Catalog)]` enum, such as `label(Portal::SubmitForReview)`. Call `Label::text()` when building the request schema in its locale. Resolving keys at boot would freeze English text into every page.

Keep an action trigger's `Label` beside its schema. Resolve it for the page, queued run and undo toast. See `definition::localized` in `action/definition.rs` and `RecordAction::label_text` in `action/record.rs`. Register catalogs through `Panel::catalog::<C>()`. Boot rejects a missing message for any panel locale. Put Halogen's own messages in core's `lang/en.json` for CI to copy into the backends.

### Enum metadata comes from derives

Accept pairs in `colors`, `icons`, `labels` and `descriptions`. Derive `HasColor`, `HasIcon`, `HasOptions` and `HasDescription` on host enums. Pass `Stage::colors()`, `Stage::icons()`, `Stage::options()` and `Visibility::descriptions()` explicitly. Rust lacks specialization so the builder cannot infer the traits. Find derives in `rust/halogen-macros/src/options.rs` and traits in `rust/halogen/src/options.rs`.

### The server validates

Add `laravel::validation::Rule` values for the column in `form/rules/`. Schema `required` and `maxLength` guide the user. Run checks that need more than a rule during save. For example, lock records while walking a tree's ancestors inside the transaction.

Use `Form::check` to reject item-only flags such as `distinct()` on top-level fields at boot. In `check_item_form`, allow the flag and keep the other checks. Name fields by label in every validation path. Pass the same attribute name to upload rules so the user sees “The cover field must be at least 640 pixels wide.” on upload and save.

For Precognition, authorize and validate exactly as for the write and stop before writing. Cover resource store and update, record and schema page saves and action runs. The same rules serve modal steps and live validation.

### One write path

Route record changes through the resource form and generated write. Keep policy, field rules, hooks, tenant checks, write events and version checks together. Replacement resource writes and the corresponding action `create_with`, `save_with` or `delete_with` replace the model operation inside this path.

- `ToggleColumn`, `CheckboxColumn`, `SelectColumn` and `TextInputColumn` send the record version and one field to `PATCH {panel}/{resource}/{key}/columns/{name}`. Use the edit update in `http/handlers/column_updates.rs`. At boot, `editable_problems` in `table/columns/mod.rs` requires a matching form field that Edit writes.
- For `undoable()`, restore just the fields reported by `ActionRan` and `BulkActionRan` through the same update. See `action/undo.rs`. Name a separate inverse through `ActionResult::undo::<A>()`.
- For soft deletes use `DeleteAction`, `RestoreAction` and `ForceDeleteAction` and their bulk forms under `delete`, `restore` and `force_delete`. See `action/builtin.rs`, `restore.rs` and `force_delete.rs`.
- Save has-many repeater records after the owner. Use the related model setters under its resource policy. Walk nested lists depth first, saving each item before its children.
- `create_option_form()` and `edit_option_form()` open the related resource form under its policy. `create_option_form_with(|form| ..)` selects fields from the related model. Reject any field the related resource cannot save at boot. Use that resource's write path for both forms.

### What a row shows at once comes from the server

For an action without input, build a typed `RowPatch` on the server in `action/definition.rs`. Render the supplied values directly.

| Setter | Result before the reply | Version |
|---|---|---|
| `optimistic` with `.set(Comment::status, CommentStatus::Approved)` | Same patch for a record action or each selected record of a bulk action | Reads no record. Send a version only with `requires_version`. |
| `optimistic_with` using `\|post\|` and `.set(Post::featured, !post.featured)` | Compute from the displayed record for a record action only | Enables `requires_version` so a competing edit invalidates the patch. |

On refusal restore the rows and show a toast. On success show the saved records, including original values on records the bulk run skipped.

### The server whitelists a table's query

Resolve sort, group, global and column searches, tabs and filters against table declarations. Resolve query builder constraints against their own declarations. Drop unknown parameters. Limit sort to five levels and query builder constraints to a hundred nested five deep. Enforce offered page sizes and `max_selectable_records`.

Apply the same checks when saving and applying a view. Scope it to the panel and its tenant where applicable. A carried `total` only saves a count for an unchanged query. Count again after a query change.

### Searching and counting are the table's to choose

Pick `SearchMode::Contains`, `Trigram`, `FullText` or `Engine` through `search_mode` in `table/search.rs` (D41). Macro emitters `resource/search.rs` and `resource/query.rs` build clauses. `text_matches` in `model_database.rs` selects the SQL for the model connection at runtime.

Engine needs `search` on both the crate and laravel-rust and a `#[model(searchable)]` model. Report approximate totals through `searchCapped`. With `count_limit(n)`, count at most n records and show n+ without a last page. See `table/count.rs` and D42.

### A misconfiguration stops the boot

For problems types cannot catch, panic with `#[track_caller]` during construction or add the error to the boot report. Name the resource, field, column or filter and the setter that fixes it. Check these cases.

- Reject options outside column values, invalid picker steps and templates that disagree with their columns.
- Reject grouping or method sorting with cursor paging, count limits without counts, unsupported client search or sort and tables that exceed source capabilities (`source_problems`).
- Check editable column bindings, cycles in field expressions and the user type of has-many hooks (`HasMany::hook_problems`).
- Call `tenant_problems` for fields, columns and filters on tenant ownership.
- Reserve record route slugs. Require a submitting form for live fields and form actions on record and schema pages. Check upload targets as described in [Files go where a run takes them](#files-go-where-a-run-takes-them).
- Reject unregistered navigation parents and parents in other groups, clusters or nested navigation. Keep the home dashboard out of clusters.

Report errors visible to macros at compile time with a correction. Examples include nested resources with `soft_deletes` or `cluster`, an `Option` tenant column, a cluster member with `navigation_parent_item` or `navigation_active_icon`, navigation options beside `navigation = false` and navigation arguments on record pages.

### Writing

Decode state through `FormValue` in `rust/halogen/src/form/input.rs`. It maps the column type to JSON and encodes it for `halogen::testing::FormData`. Missing implementations fail compilation where the field names the column.

### Files go where a run takes them

Upload at `{panel}/uploads` through `http/handlers/uploads.rs` under the request tenant. Bind the token to the field path and an `UploadTarget` from `form/fields/file_upload.rs`.

| Target | Access |
|---|---|
| `Resource` | Require `create` or a scoped record with `update` for Edit. |
| `ResourceAction` | Check that the user can run the resource action or that the record offers the action. |
| `Page`, `PageAction` | Apply the schema page policy and the header action's `authorize` where applicable. |
| `RecordPage` | Use the path on the record, such as `posts/12/seo-preview`. Return 404 for records outside scope or denied by view. Require both `authorize` and `authorize_submit` on the page. |

Every item uses the same schema path. Locate it with `form::located`, including `speakers.headshot` or `sections.sponsor.logo`. Has-many items upload to related columns. Load related records into the stored record so an item can keep a path already held by its field. Preserve files on untouched fields and records through `keep_unwritten` in `form/fields/file_upload.rs`. Give `upload_rules` the field's `FileRules` and label.

Use `assert_no_uploads` in `action/run.rs` to reject file fields in bulk modals, actions added by `Panel::resources_with` and user menu actions. The boot error names the action. Lock file fields on relation manager forms and modals because they lack targets. Reuse FileUpload rules and storage for every file consumer, including rich and Markdown attachments. See `has_uploads`.

### The server decides what a user sees

Exclude inaccessible attributes before building props. Never rely on the renderer for access control.

- Apply `visible_for` to fields and layouts, including list items. Drop empty layouts. In `rust/halogen/src/entries/infolist.rs`, `InfolistAccess` removes entries and layouts hidden by `visible_for` or `visible_with`, their attributes and header actions and any emptied ancestors. Check absence with `assert_infolist_entry_hidden`.
- Remove sort, search, group and query builder constraints with a hidden column. Show a value alone for a visible cell the user cannot edit.
- Apply `read_only_for(ability)` to users granted the ability. Omit record, toolbar and column actions and selection. Refuse action runs with 403.
- Apply the related policy to forms opened from other resources. Keep `resourceUrl` under the current tenant.
- Restrict sub-navigation and cluster pages to authorized destinations. Promote a visible child to the place of a hidden navigation parent.

### Markup is sanitized on the server

Filter HTML before returning it, including `TextEntry::html()`, `markdown()` and Markdown hints. Use `form/fields/rich_editor/sanitize.rs` to keep stored scripts out of the page under the panel CSP. Extend the allow-list only for the editor's declared plugin elements, custom blocks, mentions and merge tags.

### Labels can't be empty

Reject empty labels at boot. Identify the resource and control in the error (D37).

### Icons

Use the schema's `Icon`. `contract/v1/icons.schema.json` defines `LucideIcon` names and `LucideVersion`. `packages/conformance/src/contract.test.ts` compares the sorted keys of `icon-nodes.json` and the package version from the root's pinned `node_modules/lucide-static` with those definitions. Pin each renderer's Lucide package to that release.

Rust's `rust/halogen-schema/src/icon.rs` checks `NAMES` and `LUCIDE_VERSION` against the embedded contract. Go generates `schema.Icon` constants such as `schema.IconEye` in `go/schema/icons.go` from its embedded `icons.schema.json`. Run `(cd go && go generate ./schema)` when the list changes. CI repeats generation and checks for differences.

### Key bindings are typed

Pass `KeyBinding` and `Key` from `rust/halogen-schema/src/components/key_binding.rs` to `key_bindings`. Each action sends a single UI SDK shortcut string such as `p mod+shift+p` or `alt+shift+/`. Register it directly. If the action appears twice, register only at its first appearance.

Boot checks in `rust/halogen/src/action/key_binding.rs` reject duplicate bindings across actions on a page, panel `mod+k` and `?`, form `mod+s` and bare Enter. Allow Alt or Shift with punctuation because UI SDK matches the physical key.

### Cargo features

Put heavy dependencies behind default-on features in `rust/halogen/Cargo.toml` like `xlsx` and `generators`. CI runs clippy with `--no-default-features`. Keep framework opt-ins off by default, as with `search` for `SearchMode::Engine`. Forward features to `halogen-macros` when expansion changes.

Enable test-only features in host `[dev-dependencies]`. For example, `contract-checks` validates every page, flash and JSON response received through `halogen::testing` and stays out of release builds.

### No framework in the crates

Keep UI framework names out of `halogen`, `halogen-schema` and `halogen-macros`, including comments, stubs, tests and sample data. Root `npm run check` enforces this rule.

### No escape hatches

Use typed APIs wherever the type system can express the constraint. Use only public framework APIs. See `writing-laravel-rust-packages`.

## The schema

Work from the wire contract and the builder rules. Keep the schema type, contract and corpus cases together.

1. Give each built-in a module in `rust/halogen-schema/src/components/`. Define typed props, invoke `builtin!(Name)` or `builtin_column!(Name)` and add round-trip tests. Register the module, `pub use` and `BuiltinComponent` or `BuiltinColumn` variant in `components/mod.rs`.
2. Match serde in `contract/v1/schema.schema.json`. Use `pages.schema.json` for page props and the relevant area file elsewhere. Translate `rename_all`, `skip_serializing_if`, `untagged`, `flatten` and `default` into wire names, `required`, `type` and `oneOf`. Close objects except at named extension points.
3. Keep absence distinct from null. Use `Option<Option<T>>` with serde_with `double_option` in Rust and `schema.Nullable[T]` in Go. Add a presence case in `conformance/contract` for optional or nullable members.
4. Follow D31 on released versions. Change the Rust type and contract in one commit. Copy `contract/v1` to `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` and regenerate `contract.gen.ts` with core `contract:types`. Avoid handwritten copies of wire types.
5. Return a typed built-in such as `schema::TextInput` or `schema::TextColumn` from the builder and convert to open `Component` or `Column`. For filters use `Filter.component` to name the control, as `TrashedFilter` does for soft deletes.

Use Filament names in camelCase. A setter rename leaves wire keys and bytes intact. Skip default-off options while disabled. Place settings on the object each renderer reads, such as `Form.maxWidth`, `Table.searchPlaceholder` and `Table.countLimit`. Resolve bare counts on the server. Send `Responsive` objects such as `{ "default": 1, "md": 2 }` so renderers use the same steps.

Declare each prop in `rust/halogen-schema/src/props/`. `halogen::testing` rejects unknown members, `contract-checks` validates feature test pages and tsc checks renderer usage against generated types. Add a `PageComponent` variant for each page, as for `Halogen/Resources/Related`.

| Page data | Wire member |
|---|---|
| List searches, column searches, sort levels, group, page, cursor, size and filters | `TableQuery` |
| Groups, deferred tab badges, views and engine cap | `RecordGroup`, `tabCounts`, `SavedViews`, `searchCapped` |
| Simple resource modal and record versions | `recordModal`, `recordVersions` |
| Resource pages | `heading` (`PageHeading`) and `subNavigation` |
| Record and relation pages | `breadcrumbs`. Nested resource schemas also carry parent list and record crumbs. |

Write built-in cases from the contract and Halogen rules independently of language output. Preserve the released `conformance/corpus/v1` cases. `FROZEN` and `a_frozen_corpus_is_read_only` in `rust/halogen-schema/src/corpus.rs` check each file against `v1.sha256`. Never change a frozen file to fit a builder. Avoid adding keys to existing cases. For instance, send `searchLabels` only where frozen searchable tables cannot acquire it.

Give optional keys and additional built-ins separate cases. See `table-query.json`, `filter-forms.json`, `table-pagination.json`, `saved-views.json`, `editable-columns.json` and `soft-deletes.json`. From `conformance/corpus/v1`, `shasum -a 256 *.json > ../v1.sha256` records checksums. Retain all existing hashes.

Map each file in `conformance/parity/cases.json`. Use real builders in Rust's `halogen/tests/parity/declarations.rs` and Go's `halogentest/parity`. List unimplemented declarations in `conformance/parity/known-missing.json` with their language and phase. Document intentional differences in a case's `rust` or `go` field with a note. See Builder parity in `testing-halogen`.

## The frontend: core first, then the renderer

Keep rules a second renderer would need in `@halogenhq/core`. Core draws nothing. Among adapter families it uses only `@inertiajs/core`, `@ui-sdk/core` and `@tanstack/table-core`. See the neutrality checks in `halogen-frontend`.

- Read wire types from `contract.gen.ts`. Use the generated `Component` union and `isBuiltin` (D1). In `types.ts`, `FieldProps<C>` supplies `component`, `value`, `onChange`, `onBlur`, `id`, `ariaDescribedBy`, `error` and `disabled` to built-in and host fields.
- Register built-in names and predicates in `components.ts`. `isPresented` selects fields that View can draw as values. `placement` gives grid positions except on tabs and steps. `unreachable` finishes exhaustive switches. `shownComponents` and `shownFields` select by operation.
- Use `FormValues` from `form-values.ts` throughout. Decode one field's JSON with `initialValue` and build the starting values with `initialValues`. Keep text conversion, derivation, locks and transforms there. Resolve submitted values and item patches in `form-patches.ts` and concurrent changes in `form-merge.ts`.
- Manage the session in `form-session.ts`. `createFormSession(options)` exposes `subscribe`, `getSnapshot` and `setOptions`. `FormStore` describes its snapshot. The renderer binds it through `hooks/use-form-store.ts`. In `field-text.ts`, use `descriptionId`, `hintId`, `errorId` and `hasError` for the control's text.
- Put expression operators in `expr.ts`. Run `conformance/vectors/expr-cases.json` in core and both backends. Keep formatting, URL checks and `table-layout.ts` rules in core too.
- In `record.ts`, `recordTitle` reads `$title`. `cellState` reads tooltips, colours, icons and descriptions from `$cells`. `breadcrumbItems` prepares server crumbs for the layout.
- In `writes.ts`, use `withRecordPatch` on one record, `withRecordsPatch` on selected records and `withRecordOrder` for a dropped order. Keep the page on refusal and use `refusedWriteToasts` from `errors.ts`. Use `undoUrl` and `forgetUndo` from `undo.ts` for Undo.
- Coordinate visits with `isWriting`, `isRequesting`, `afterWrites` and `afterRequests`. Hand Inertia `retryingLockedSession` from `writes.ts` for one retry after a session lock's 423 with `Retry-After`.
- Put visit parameters, props, sort levels, groups, search placeholders and debounce, pagination, carried or capped totals, announced summaries and selection in `table-*.ts`. Use `saved-views.ts`, `filters.ts` including the three trashed choices, `date-filter.ts` and `query-builder.ts` for those controls.
- Scope browser data through `user-storage.ts` by user and tenant, including last query and column layout. Keep navigation placement and current item in `navigation.ts`.
- Map each schema `Color` through `COLOR_CLASSES` and `colorClass` in `color-map.ts`. Use the text, subtle, tint, surface, solid, outline, pressed, checked and chart roles in components and patterns.
- Group form and infolist content with `pageCards` in `page-cards.ts`. A component with its own card, such as AI access, stands alone.
- Define missing pointer and keyboard behavior once over UI SDK blocks. See [Interactive controls on UI SDK](#interactive-controls-on-ui-sdk). Keep upload, image, number, editor, chart, import, discussion and tenant menu logic in core too.

Each page loads the shell. `packages/core/src/index.ts` lists main exports that count toward its `size-limit` budget in `packages/react/package.json`. Use that entry for shared needs such as navigation placement, Undo, request tracking and colours. Give page-specific or lazy code its own entry. Logic used in only one lazy chunk without a suitable core entry can stay beside its consumer, such as layout visibility in the form renderer.

Core ships twenty JavaScript entries beside the index. It also exports `./lang/en.json`, `./tokens.css`, `./preset.css`, `./fonts.css` and `./plugin.css`.

| Entry | What it provides | Consumers |
|---|---|---|
| `@halogenhq/core/registry` | Host component, page, element, icon and editor extension registration and `describeMissing` | Asset modules, `lib/registry.ts` and `app.tsx` |
| `@halogenhq/core/upload` | `uploadFile` to `{panel}/uploads`, `UploadTarget` for a resource with record and action or page with action, `actionUploadTarget`, `storedFileName` and `createUploadQueue` for `maxParallelUploads` | File fields, attachments and action modals |
| `@halogenhq/core/image` | UI SDK orientation, crop and scale through `prepareImage`, `centeredCrop` and `preparesImages` | File fields |
| `@halogenhq/core/number-input` | Locale-aware `readNumber`, `numberInputText` and `currencyAffix`. Preserve unreadable text for server validation and large integers as digits. | Number and money inputs |
| `@halogenhq/core/rich-content` | Mention search, custom block forms, current and stored previews and Markdown image text | Rich and Markdown editors |
| `@halogenhq/core/collaboration` | Yjs document sync through the panel route and caret client events on the document channel | `fields/rich-editor/collaboration.ts` |
| `@halogenhq/core/discussions` | Requests, threads one reply deep, `mentionedKeys` and unread counts | Discussion button, sheet and composer |
| `@halogenhq/core/chart` | `CHART_LABELS_HOOK`, `formatBucket`, `isPartialBucket`, `isChartEmpty` and `comparisonChange` | The chart widget and the stats overview |
| `@halogenhq/core/import` | `importHeaders` reads CSV headers as the server does. `guessHeader` and `importMapping` map fields. | Import dialog |
| `@halogenhq/core/sortable` | `createReorder` with announcements for each move | Repeater, builder, file list and tags |
| `@halogenhq/core/stepper` | `createRovingFocus` with one stop, `aria-current="step"` on the open step and `aria-disabled` beyond the furthest reached | Wizard |
| `@halogenhq/core/rows` | Record-keyed `createRovingFocus` and `createFocusRecovery`, `onRowToggle` and `ROW_KEYS` | `data-table-row.tsx` and shortcut sheet |
| `@halogenhq/core/table` | `table.ts` gathers queries, column predicates, row targets, sorting, grouping, search, paging, summaries, lazy state, selection and views. | List, `hooks/use-list-query.ts`, selection bar, View, cards, groups, pagination, export dialog and Views menu |
| `@halogenhq/core/filters` | `opensFilters`, `besideFrom`, `sidebarSide`, `isCollapsible`, `defersFilters`, `shownFilters`, `isAlwaysOn` for `alwaysOn` from `Filter::always_visible`, `filtersFormParts`, `filterParams`, options, summaries and chips | List and filter controls |
| `@halogenhq/core/date-filter` | A date filter's presets and range ends (`DATE_PRESETS`, `presetRange`, `toDateRange`, `splitEnd`, `joinEnd`) | The date filter |
| `@halogenhq/core/query-builder` | Encode constraints and Or groups in `filter[builder]` with `readGroup` and `writeGroup`. Check `countRules`, `canNest`, `canAddRule`, operators and value kinds. | Query builder filter |
| `@halogenhq/core/heading` | `withHeading` for title, heading, subheading and last crumb from `heading` | Resource pages |
| `@halogenhq/core/record-modal` | `RECORD_MODAL`, `RECORD_MODAL_VISIT` and `recordModalUrl` | Simple resource list and command palette |
| `@halogenhq/core/page-cards` | `pageCards` separates sections, contained tabs, flex or groups of self-carded children and standalone cards. Group each intervening run. | Forms and infolists |
| `@halogenhq/core/tenant-menu` | `isTenantSearchable` and `filterTenants` at `TENANT_SEARCH_THRESHOLD`. `isOtherOrigin` chooses full loads for a different tenant host. | Tenant menu |

Follow `./table` to the source of each rule.

- `table-query.ts` supplies `RECORD_PROPS`, `listParams`, `querySearches`, `sameSearches`, `searchParams`, `namespaced` and `withoutNamespace` for regular and embedded visits.
- `record.ts` provides `rowTarget` and `RowTarget`. `table-columns.ts` defines `isEditableColumn` and `isCustomColumn` beside `isLazyColumn`. The table entry exports the first two predicates.
- `table-sort.ts` supplies `MAX_SORT_LEVELS`, `sortParam`, `sortLevels`, `sortChoices` and `levelParam`. `table-group.ts` supplies `groupParam`, `groupRows`, `joinGroups` and `groupTitle`. `table-search.ts` handles `searchPlaceholder` and `searchDebounce`.
- `table-pagination.ts` supplies `extremePages`, `pageTurn`, `recordsTotal`, `cappedTotal`, `withoutCarriedTotal`, `isCursorPaginator` and `paginationSummary` for the announced range. `table-selection.ts` handles `rangeKeys` and `exceptAfter`. Keep saved query rules in `saved-views.ts`.

Register each additional entry in `packages/core/package.json` under `exports` with the `@halogenhq/source` condition. Include it in `vite.lib.config.ts` and the entry list in `src/index.ts`.

In the React renderer, use the following patterns for each component.

### A field

Export `<Name>Field` from `fields/<kebab-name>.tsx`. Control it with `FieldProps`. Write server-readable JSON through `onChange`. Use Field, FieldHeading from `fields/field-label.tsx`, FieldDescription and FieldError with the snapshot's `error`. In `form-field.tsx`, add a `Control` case for the schema name. Pass the props from `controlProps`. List controls that display their own read-only values in `showsReadOnly`. Disable the rest when read-only.

Split files beyond roughly six hundred lines into siblings. Static siblings load together. See `fields/select.tsx`, `select-relationship.tsx` for searches and option forms and `select-parts.tsx` for shared parts. FileUpload separates File Input and its items into `file-drop-zone.tsx` and `file-items.tsx`.

### A field on the View page

Without an infolist, View renders values through `FieldValue` in `entries/field-value.tsx` from `form-field.tsx`. Display text, chosen labels, dates, swatches, code, Markdown or rich text. Omit controls, hints, placeholders and toolbars for these values.

Add a case for the field or exclude it through core `isPresented`. Hidden fields, uploads, repeaters, builders, sliders, JSON rich editors and fields with affix actions retain their read-only controls.

### A layout

Add a `Layout` case in `form-renderer.tsx` backed by a module in `layouts/` or `fields/section.tsx`. Use `fields/grid.tsx` and core `placement` for responsive columns, spans, starts and order. Each size inherits from the one below. The form grid and layouts inheriting its columns span each child across all columns by default. A layout with its own columns defaults each child to one.

Use Tailwind container `@` variants for flex stacking below `from` and section asides from `3xl`. Let `isHidden` remove a layout when every child is hidden. Move focus with the task. The wizard renders core `stepper` through `createParts`. Pass its step body to `useFocusFirstError` when Next fails, just as a failed save passes the form.

### A column

Add a `ColumnCell` case in `columns/column-cell.tsx` backed by a module in `columns/`. Load editable toggle, checkbox, select and text input cells through `columns/editable-cell.tsx` only for tables that need them. An editable cell takes its own clicks and holds no row link. Use `isEditableColumn`. Give unauthorized records a value without a write control.

Share controls when the field and column look alike. The toggle field and column use `ToggleSwitch` from `fields/toggle.tsx`. Route edits through `cellWrite` in `columns/cell-write.tsx`. Wait for `afterRequests()`, use `withRecordPatch` in an optimistic visit unless `withoutOptimistic` applies and show refusal errors beneath the cell.

Check the column on cards below window `sm` too. `Placed` in `data-table-cards.tsx` reads `card` for title, badge, description or meta.

### The list

Start at `components/table/data-table.tsx`. It defines `DataTable`, `ClientDataTable` and `DataTableLoading` and composes `ListTable` from the files beside it. Put changes with their owners.

- `use-row-target.ts` supplies `useRowTarget` for keys, abilities, core `rowTarget`, selection rules and clicks beyond a link.
- `use-table-layout.ts` owns persistence, shown and link columns, title, pins and elements. It calls `hooks/use-table-scrolling.ts` for sticky headers, shadows and pin offsets.
- `use-row-expansion.tsx` holds expansion state and lazy `RowExpansion` and `ExpandToggle`. `use-list-table.tsx` builds columns, the TanStack table, deferred rows and collapsible groups.
- `use-rows-context.tsx` memoizes `RowsContext` for `data-table-cells.tsx`, grid and cards. Read input callbacks such as the action runner's `run` and selection toggle through a ref refreshed by a layout effect. Visits can refresh records without rebuilding columns.
- `list-toolbar.tsx` holds `ListToolbar`, the toolbar row, column searches and drafts. `hooks/use-list-query.ts` manages visits, persistence and announcements over core and returns `searched` and `commitSearch`. Reset drafts during render when `searched` changes. Commit after the debounce or on blur and Enter with `searchOnBlur`. Only the toolbar renders per keystroke.
- `view-popover.tsx` loads `DataTableView` from `ViewPopover`. `list-cards.tsx` supplies `ListCards` and `CardsLoading`. `list-frame.tsx` places the heading, tabs and filter sidebar in `ListFrame`.

Use `RecordRows` and `RecordRow` from `data-table-row.tsx` over core rows. In `data-table-grid.tsx`, pass each memoized `RecordTableRow` its row, visible cells, index, tint, `selected`, `canSelect`, `expanded` and the memoized cell layout. Methods on a stable row can hide changing state. Read the values above the memo boundary. See “Hiding builder reads” in `table-state`. Read `click`, `clicks` and expansion content from `RowsContext`. Render cells with `FlexRender` from `@tanstack/react-table` and headers with `table.FlexRender`.

Use `data-table-reorder.tsx` and core `withRecordOrder` to show a dropped order immediately. Measure added props and chunks against the posts list's tight first-load budget.

### An entry and its column look alike

Display values in the foreground colour under small muted labels. Reuse `TEXT_SIZES` and `FONT_WEIGHTS` from `columns/text-column.tsx`, `ColorSwatches` from `columns/color-column.tsx` and `IconValue` from `columns/icon-column.tsx`.

### A filter

Add controls under `filters/`. In `filters/table-filters.tsx`, register each plain string `component` in `filterControl`. Render nothing for unknown names. Use `select-filter.tsx` and `filter-combobox.tsx` for selects and search, the ternary control for core's three trashed choices, `query-filter.tsx` for checkboxes and switches and `form-filter.tsx` for custom forms. Dispatch dates and query builders there too.

Write the filter value and let `filterParams` encode `filter[name]` pairs including nested fields and constraints. `filters/filter-indicators.tsx` draws chips from `indicatorOf` or from server `filterIndicators` built by `QueryFilter::indicators_with` for custom forms.

### An action

Draw actions in `components/actions/`. For built-ins such as `restore` and `force-delete`, take labels, bulk labels and icons from `builtin-actions.tsx`. Allow `Panel::icons` overrides by `IconAlias`. For host actions use schema values and labels localized by the server.

Pass `optimistic` patches to `runOptimistic` in `actions/action-runner.tsx`. Its `optimisticRows` callback in `lib/optimistic-rows.ts` uses core `withRecordsPatch` on page `records` or the embedded table prop. Apply to the record in `record-actions.tsx` or selected records in `data-table-bulk-bar.tsx`.

Use `notification-actions.tsx` for toast actions including Undo. Use `actions/action-modal.tsx` with heading, icon and alignment from `action-modal-header.tsx`. Load record modals through `hooks/use-record-modal.ts`. Draw queued action progress with ProgressBar over UI SDK Progress in `components/action-progress.tsx`.

### Dispatch

Narrow with core `isBuiltin` and switch on `component`. Cover `Layout` and `Content` in `form-renderer.tsx`, `Control` in `form-field.tsx`, `columns/column-cell.tsx` and `infolist-renderer.tsx`. End form and infolist switches with `unreachable` so tsc flags missing cases.

### File names

Use named exports and kebab-case files. Put `use-*` hooks in `hooks/` or a component folder such as `fields/rich-editor/use-collaboration.ts`. Root `npm run check` runs Knip against unused files, exports and dependencies.

### Patterns

Extract the second use of a page part into `components/patterns/` with a utility in core `css/patterns/`. Use PageHeader for headings, Section for fields, Toolbar for controls, ActionButton for action triggers and StatusBadge for status. Use EmptyState for empty lists, Banner for notices, DescriptionList for label-value pairs, SelectionBar for selected actions, ProgressBar for progress and MentionList for trigger options.

### Styling

Use core `css/tokens.css` through `preset.css` for light and dark themes and both densities. Keep shadcn names and semantic `-subtle` and `-text` slots. Use core's colour map for schema `Color`. Choose `text-small`, `text-label`, `text-section-title`, `text-page-title` or `text-stat`. Use `p-page`, `gap-sections`, `w-aside`, `--sticky-offset`, `h-control` and `size-hit` for layout and density. Use logical `ms-`, `pe-`, `start-` and `text-start`. Preserve public `data-halogen-*` hooks. `values:check` rejects arbitrary values.

Use `focus-visible:ring-3 ring-ring/50` and an invalid ring for errors. UI SDK boolean state attributes are empty strings. Use `data-[selected]:` or `in-data-[selected]:`. The shadcn variant `data-selected:` requires `"true"` and fails `tree:check`.

### Requests

Use URLs supplied by the server under the current tenant. For options, previews, counts and other background requests wait on `afterWrites()`. For writes, including saved views, use `afterRequests()` or wait until `isRequesting()` is false. Beyond `session_lock_wait`, the server returns `423 Locked` with `Retry-After`. In `app.tsx`, `retryingLockedSession` retries once after that wait. A 423 without the header, such as password confirmation, passes through.

### Writes shown at once

Wait for `afterRequests()` and start an Inertia optimistic visit. Patch `props.records` or the embedded table prop using `withRecordPatch`, `withRecordsPatch` or `withRecordOrder`. Use the edited value or the action's server patch. Send the version for cells and `optimistic_with` runs. If another write changed the record, refusal rolls the visit back and restores the row.

See `halogen-frontend` for stack versions, UI SDK composition, top layer, attributes, logical sides, requests, toasts, shortcuts, navigation, page layout, tenant menu, CSP, build, chunks and budgets.

### Interactive controls on UI SDK

Load `ui-sdk` before building or changing a primitive, keyboard behavior or anything users press, type into, open, drag or navigate. The link in `.agents/skills/ui-sdk` points to the installed `@ui-sdk/core` package, as described in `AGENTS.md`.

Start with `references/build-interface.md` before adding roles, key handlers, focus movement, announcements or popup positioning. Read Composition and API for the relevant component in `node_modules/@ui-sdk/react/docs/components/`. Prefer registry output in `src/components/ui`. Use the component entry directly where necessary, including `@ui-sdk/react/trigger-menu` and `@ui-sdk/react/file-input`. `ui:check` keeps registry files exactly as shadcn wrote them.

Review hand-written listbox, menu, dialog, tablist, switch, slider, radiogroup, toolbar and tree roles carefully. Follow the existing component choices.

| Behavior | Composition |
|---|---|
| Dates, times and ranges | `date-picker`, `time-input` and `ui/calendar.tsx` in `range` mode |
| Slider | UI SDK parts in `fields/slider.tsx` with one named thumb per end |
| Tree, colour and tags | `@ui-sdk/react/tree`, `@ui-sdk/react/color-picker` beside swatches and multiple Combobox with chips and free values |
| Images and uploads | Cropper in the image editor. File Input for drop zones and editor attachments. |
| Password and progress | Password Input for revealable passwords. Progress for bars. |
| Mentions and merge tags | Trigger Menu through TipTap `TextEditorAdapter` or discussion `textFieldAdapter` |
| Choices and navigation | `ui/dropdown-menu.tsx` for Views and Add filter. `ui/navigation-menu.tsx` for top navigation. |
| Modals and side panels | ResponsiveDialog becomes a sheet below window `sm` through `useIsBelow` in `hooks/use-breakpoint.ts`. Use `ui/sheet.tsx` for side panels. |
| Options and shortcuts | `useAsyncOptions` and `useKeyBindings` |

See `roadmap/research/ui-sdk-conformance-2026-12-10.md` for the control inventory. P58's Gaps covers numbers. UI SDK Number Input holds a double, reverts unreadable input and clamps and snaps on commit. Keep the spinbutton over core `number-input` for exact large integers and server validation of unreadable text.

When UI SDK lacks a component, follow `references/create-component.md`. Specify its WAI-ARIA pattern first. Use `definePrimitive` in a core entry. Pick public blocks such as `createRovingFocus`, `createListbox`, `createGridFocus`, `createSelection`, `createTypeahead`, `createFocusRecovery`, `createReorder`, `createPopup` and `announce`. See `references/patterns.md` for tested combinations.

Assign roles to slots. Expose state through ARIA and `data-*` attributes. Style slots in CSS. Key parts by stable id or value. Include `agent` and render through `createParts` from `@ui-sdk/react/primitive`. Follow `sortable` for lists, `stepper` for wizard steps and `rows` for tables. Extract shared behavior into a core `create<Thing>` shaped like the UI SDK blocks.

Compose in the caller using props, `render` and classes. A primitive can render a UI SDK component inside it and control it as in “Compose ours”. Leave registry files intact.

Follow `references/agent-ready.md` for names, UI SDK parts and change callbacks. Avoid bare `<button>`, `<input>` and `<textarea>`. D53 defers the bridge until after v1. Leave `agent` actions empty and omit bridge tests and `data-agent-*`. `bundle:check` rejects `data-agent-`.

For suspected defects follow `references/report-a-bug.md`. Reproduce with UI SDK parts alone in one test file. Check the latest beta and search vercel-labs/ui issues or shadcn-ui/ui for registry problems. Give the maintainer the proposed issue, reproduction and search. Leave filing and comments to them. Link the issue in one comment beside a caller workaround. Record it in the phase's Gaps for removal when fixed.

### Accessibility and keyboard tests

Label each control from the catalog and support the keyboard. Provide text for icon-only and swatch values beside the value, on hover and focus or for screen readers. Follow `references/testing.md` under renderer Vitest and jsdom with `__UI_SDK_STRICT__` enabled.

- Test the surrounding markup of shipped components. Check accessible names, values, callback results, submitted data, Space on switches and checkboxes and all dialog buttons including Cancel. Verify focus after menus and dialogs, required fields submitted empty and attributes that should be absent. Use `checkPattern` from `@ui-sdk/core/testing` for assembled comboboxes, tabs and dialogs. Leave component internals to library tests.
- For core primitives use `mount`, `keys`, `type`, `click` and `drag`. Run `checkPattern`, `checkServer` and `checkDirection` where applicable. Check both arrow directions, one tab stop, Space, Enter and every state attribute. For vertical `rows`, verify Left and Right leave focus alone in both directions. Break each key behavior deliberately until a test fails. Report the break-it count. Exercise the rendered page too with `@testing-library/user-event`.
- Use `conformance/browser` and `testing-halogen` for top-layer placement, layout, focus movement followed by typing, rings over pinned cells and contrast in each state and theme.

### Loading a component by chunk

Keep common controls in the form chunk. `form-field.tsx` imports text input, textarea, checkbox and toggle directly. `form-renderer.tsx` imports those bindings, section, grid, group, flex, fieldset and fused group and the callout, actions, empty state, text, icon, image and unordered list content. Login uses only text inputs and a checkbox. `conformance/browser/posts-table.spec.ts` checks its first load.

In `form-chunks.ts`, `chunks` covers tabs, wizard, select, tree select, date-time, date range and time pickers, checkbox list, radio, toggle buttons, tags input, key-value, colour picker, one-time code input, slider, file upload, repeater, builder and rich, Markdown and code editors. Use `entryChunk` for `entries/entry.tsx` and `valueChunk` for `entries/field-value.tsx`.

Unless nearly every form uses it, give a field or layout its own chunk.

1. Register `Name: () => import('@/components/fields/<kebab-name>')` in `chunks` using the schema name. The map satisfies `Partial<Record<BuiltinComponent['component'], …>>` so tsc catches invalid keys.
2. Wrap the named export through `lazyExport(chunks.Name, 'NameField')`. Use `Control` in `form-field.tsx` or `Layout` in `form-renderer.tsx`. Avoid static imports anywhere on the form's eager path.
3. Reserve the space with the right placeholder. Import Suspense from `@/components/suspense` for loading counts.

| Case | Fallback |
|---|---|
| Ordinary field | `BuiltinField` supplies `FieldPlaceholder` with `FieldHeading` above a registry-height `ControlPlaceholder`. |
| Tall editor | Include it in `BuiltinField`'s `editor` check. `EditorPlaceholder` reserves the label, toolbar and body and announces `forms.fields.editor.loading` as a `status`. |
| Layout | Wrap its case in `<Suspense fallback={<LayoutPlaceholder />}>` for a tab or step row with a block below. |
| Control inside a layout | Supply its own Suspense and label above `ControlPlaceholder`. For `RangeField` in `form-field.tsx`, use `FieldLegend` in `FieldSet` with labels for both ends. |

Use `aria-hidden` on placeholder boxes except editor status. Avoid interactive fallbacks that could lose keystrokes. On mount, `preload` starts loaders together. Traverse `children` and builder `blocks` so nested controls never wait for a parent chunk. Extend that traversal whenever a component uses another child key. View uses `valueChunk` for `isPresented` fields. Cover each in `FieldValue`. Render cached chunks immediately on subsequent forms.

Load ordinary columns with the table. `column-cell.tsx` lazily imports `columns/editable-cell.tsx` behind a small control skeleton. A value-only list skips editing controls. Register editable kinds in both `EditableCell` and `isEditableColumn`.

Place heavy or rarely opened pieces behind `React.lazy` by the code that opens them.

- Forms defer CodeMirror in `entries/entry.tsx`, Markdown in `entries/field-value.tsx`, option dialogs in `fields/select-relationship.tsx` and triggers in `fields/form-actions.tsx`. Load the image editor and cropper from `fields/file-upload.tsx` on first open with the row reserved. Load the form renderer for a custom block in `fields/rich-editor/block-dialog.tsx`. `pages/Pages/Show.tsx` draws AI access after Save.
- Lists defer filter panels, indicators, empty state, View modal and client models in `lib/client-table-features.ts`. `list-toolbar.tsx` defers the selection bar in `data-table-bulk-bar.tsx`, live updates and polling controls. `view-popover.tsx` defers `data-table-view.tsx` with Sort by, Group by, column manager and Views. `list-cards.tsx` defers cards and group headings. `list-frame.tsx` defers tabs and saved view layout. `use-row-expansion.tsx` keeps infolists off the static path. Defer infinite scroll where used.
- `data-table-grid.tsx` loads header tooltips and `data-table-group-row.tsx` lazily. In `filters/` defer dropdown, modal and sheet from `filters-button.tsx`, dates, query builder, custom form and Add filter from `table-filters.tsx` and searching combobox from `select-filter.tsx`.
- `actions/header-actions.tsx` loads export and import dialogs. `pages/Resources/Index.tsx` loads a simple resource's `record-modal.tsx`, then the create or edit form.
- The shell loads `top-navigation.tsx` only for `topNavigation` and `tenant-menu.tsx` only for tenants. `widgets/widget.tsx` loads Recharts at the first chart.

Entries load with View so isolate any heavy library they use. Defer list features absent on the initial posts page. Reserve their space or disable triggers until ready. Derive empty-state actions, View defaults and layout inside the consuming chunk from schema. UI SDK parts follow the control's chunk. See `halogen-frontend` for budgets.

Wait with `findBy*` in tests for lazy controls, layouts, entries, form actions, list parts and editable cells. Tests must pass in isolation and after another test loaded the chunk.

### Files, lists, editors and widgets

Use the existing contracts for compound controls and their loading states.

#### A form's uploads

Pass `files` to `FormRenderer` with the `UploadTarget` and stored URLs. Resource forms and View pass the resource and record where applicable. Schema pages pass their slug. Record pages supply their path through `page.slug`. Action modals derive targets from the run endpoint with `actionUploadTarget`. Relationship option forms supply the related resource and record.

A simple resource modal uses the relation manager form with its resource, record and `fileUrls`. A relation manager itself lacks `files`. Lock uploads whenever that prop is absent.

As `FormContext` in `form-field.tsx` descends, build paths from list name, builder block type and field name, as in `sections.sponsor.logo`. Share the path among items including has-many items. Use it for relationship option searches too. `uploadFile` waits for saves. The form waits for uploads before saving.

#### The file field

Use File Input for dropped, pasted and picked files. Its trigger is the labelled control. Name each file rejected by type or count and announce the accepted count. Show size, count, ratio and pixel limits before selection. For a held single file use a smaller zone and a labelled Replace trigger. Replace on the next choice. Use square grid tiles and ProgressBar for each transfer.

#### Lists

In `fields/repeater.tsx`, use `RepeaterItem` cards, `table` rows with scrolling and minimum column widths on phones or `simple` fields. On create, `initialValues` in `form-values.ts` starts a record repeater with `max(defaultItems, minItems)` copies of child defaults.

Share `fields/item-list.tsx` between repeater and `fields/builder.tsx`.

- `ItemList` and `ListItem` display items in their moved order. `listAbilities` and `listEdits` determine permissions and preserve keys with edits.
- `ItemActions` provides up and down for `reorderableWithButtons`, clone, delete with an alert dialog for `requiresDeleteConfirmation` and `extraItemActions`. Share the add controls too.
- `itemStore` writes field changes back to the item. Use core `runTransform` for client actions and `toast(copyNotification(t, done))` for copy feedback. Nested has-many repeaters use that item store. Builder uses `RepeaterItem` per block so both load together.

Bind `@halogenhq/core/sortable` through `createParts` in `fields/sortable.tsx`. Share `SortableList`, `SortableItem`, `SortableHandle` and `SortableInstructions` with file lists and tag chips. Drag by pointer or pick up with Space and move by arrows, Home or End. Announce each step with `forms.fields.sortable.*`. Reuse this behavior for other list fields.

#### The rich editor

Start at `fields/rich-editor/index.tsx`. Keep the UI SDK toolbar, groups, overflow, floating tools and sticky position below `--sticky-offset` in `toolbar.tsx`. Use `toolbar-menus.tsx` for dropdowns and colour and insert menus. `tools-context.tsx` shares state and focuses the link popover's labelled URL input. Define tools in `tools.ts`.

Keep `extensions.ts` aligned with the server allow-list. `custom-block.tsx` draws the stored configuration's server preview and `block-dialog.tsx` handles the modal. In `mentions.ts`, connect Trigger Menu to TipTap through `TextEditorAdapter` and render MentionList for mentions and merge tags. Discussions use `textFieldAdapter`.

Bind `@halogenhq/core/collaboration` through `collaboration.ts` and `use-collaboration.ts`. Load plugins with `registerHalogenEditorExtensions` and share one `@tiptap/core` through the import map.

#### Widgets

Render widgets in `widgets/widget.tsx`. Give each a page prop, a `<Deferred>` skeleton using its height or `placeholderHeight` and independent retry. For charts use `WhenShown` in `components/when-shown.tsx`. Unless eager, wait for visibility and for saves to finish.

Use the fields' `GridLayout` with dashboard `Columns`, two by default. A `visible_from` widget hidden in a narrow container stays out of view and skips the lazy chart request. Omit widgets denied through `visible_for`. Apply `data-halogen-chart-labels` (`CHART_LABELS_HOOK`) to each category-axis label for corpus and screenshot styles. Include the tenant in cache keys.

## A host's or a plugin's own component

Choose the Rust type by purpose. Use `CustomField`, `CustomColumn`, `CustomEntry` or `CustomPage` from `rust/halogen/src/custom.rs`, `CustomWidget` from `widgets/widget.rs` and `HookComponent` from `render_hook.rs`. Each declares `COMPONENT` and typed `Props`.

The generator writes `resources/js/halogen/<kebab>.schema.json` beside the component. Generate `<kebab>.schema.d.ts` with json2ts and import types from `../<kebab>.schema` (D15, D32). Choose how to draw it in the registering asset module. This keeps Rust declarations independent of the renderer.

| Target | Registration and asset module | Generator |
|---|---|---|
| Renderer component | `registerHalogenComponent(name, () => import(..))` or `registerHalogenPage(name, load)`. Choose a renderer-specific `AssetModule` for the URL or `embedded::<React>(..)`. Only the selected renderer loads it. | `make:halogen-component Name` with optional `--column` or `--entry`, or `make:halogen-page Name --custom`. Use `rust/halogen-react/stubs/`. |
| Custom element | `registerHalogenElement(name, tag, load)` with a `CustomElements` asset module or `embedded::<CustomElements>(..)`. Every renderer loads it. | Add `--element`. Use `--widget` or `--hook` as needed. Use `element.*.js` in `rust/halogen/src/console/stubs/`. |

Choose elements for portable plugins, as with the Redirects notice. Use renderer components for app-specific work like the Forge map picker and Calendar. Compose primitives from `@halogenhq/react`. Request missing exports there. Host builds externalize `@ui-sdk/*` to avoid a second instance, so keep direct imports out of host modules.

Register modules and their contents on each panel that uses them. For example, the portal lists `.pages([CalendarPage::COMPONENT])`. At boot reject a host module targeting another renderer and a plugin component absent from both the panel renderer's modules and its custom-element modules (D32).

Load on first use. In `lib/registry.ts`, keep one `React.lazy` for a pending loader and draw an already loaded component directly. In `form-field.tsx`, `HostField` reserves its label and `ControlPlaceholder`. Use core `describeMissing` to distinguish failed component code, failed registration modules, absent registration and a panel with no modules. Show `UnknownComponent` for missing components and the renderer error page inside the mounted shell for missing pages.

Follow core `elements.ts` and Host registry and elements in `halogen-frontend`. Set properties and render in light DOM. Use `halogen-change` and `focusout`. Map field `id` to `controlId`, `ariaDescribedBy` to `describedBy` and page `title` to `pageTitle`.

Declare typed header actions on the server with `CustomPage::header_actions` and `PageAction<P>`. Group them with `PageActionGroup`. Let the renderer draw them for either target. Use the page `Query` to turn query parameters into `props` and reload those alone. Send typed POST requests to `{panel}/{slug}/{handler}`. Run `PageHandler` inside the serving panel's transaction. Each panel registers its own `handle::<P, I>`, looks up handlers by name and returns 404 for unlisted names. Use `PageHandler::url()` in Admin and `url_in::<W>()` elsewhere under the current tenant.

For a rich editor plugin, name allowed elements, nodes and marks in `RichEditorPlugin` and register TipTap extensions through `registerHalogenEditorExtensions(name, load)`.

For external records such as API data, fill a `Table` with `#[derive(halogen::Row)]` rows through `TableSource<U>` in `rust/halogen/src/table/source.rs`. Specify `SORTABLE`, `SEARCHABLE` and `FILTERABLE`. `SourceQuery` retains only offered options and ends paged sorts with the row key to avoid repeats and gaps. Report unsupported claims through `source_problems` at boot.

Implement `Plugin<U, P>` for the target panel, Admin by default, or for every `P: PanelId` in a plugin crate. Declare ownership on every resource as in [Tenants](#tenants). Use `ResourceIdentity` for a host resource's public slug, labels and model without coupling to a model type. See [Capabilities](#capabilities). Follow the same vocabulary and setter grammar in plugin builders.

## Resources

Keep resource declarations, query scope, policy, writes and the context carried by background jobs consistent.

### Declaration

Place `#[halogen::resource(model = …, policy = …, record_title_attribute = …)]` on an `impl`. Provide `form` and `table`. Use a `#[model]` struct directly and a typed title column such as `Post::title`. For a record store replace the model argument with `store = MediaStore`.

Register by type with `.resource::<PostResource>()` or give a configured value its own slug through `.configured_resource(..)`. See `rust/examples/demo/src/admin/resources/*.rs` for the optional methods.

- Adjust reads and forms with `query`, `rules` and `infolist`. Add `record_actions`, `view_header_actions`, `relation_managers` and `record_sub_navigation`.
- Configure `record_title`, `page_heading`, `export`, `import`, `header_widgets` and `footer_widgets`.
- Replace operations through `create_record`, `save_record` and `delete_record`.
- Mark query methods with `#[tab]`, `#[ternary]`, `#[filter("name")]`, `#[sort(name)]` or `#[search(name)]`.

### Structure

Set page structure through arguments checked by `rust/halogen-macros/src/args.rs`.

- Use `simple` to create and edit in a list modal. Omit separate create and edit pages.
- Use `cluster = WebsiteCluster` for resources or schema pages under a `#[halogen::cluster]` path and sub-navigation. Custom pages and dashboards use `CLUSTER` with `Some(ClusterInfo::of::<WebsiteCluster>())`. A dashboard needs its own slug because home occupies the panel path. The first member adds the cluster to the panel.
- Use `parent = MeetupResource, parent_relationship = AgendaItem::meetup` for one level under parent records. Omit the sidebar item. Nested resources exclude `simple`, `cluster`, `soft_deletes` and `navigation = true`. Give `navigation_badge` both parent record and user for `subNavigationBadges`.
- Use `soft_deletes = Comment::deleted_at` with an `Option<Timestamp>` to send deletes to trash. Supply `restore` and `force_delete` in the policy.
- Under tenants declare `tenant = Publication, tenant_ownership_relationship = ..` or `without_tenant_scope`. Override panel subscription rules with `requires_tenant_subscription = true` or `false`. See [Tenants](#tenants).

Flags in macro data may take booleans, as in `split_global_search_terms = false`. Use `without_x()` for the equivalent builder flag.

Declare routes once in `routes.rs`. Resource routes also run under `/{parent}/{parent_key}`. In handlers, `reach` and queued jobs resolve slugs through `AnyPanel::resource_at`. It checks parent `view` and binds that record.

List record destinations in `record_sub_navigation`. Include View, Edit, record pages, single-manager relation pages and nested lists where applicable. Declare a record page with `#[halogen::page(resource = PostResource, record)]`. See `rust/halogen/src/page.rs` and `rust/halogen-macros/src/page.rs`. Upload for the page on that record. Fetch select choices at `{panel}/{resource}/{key}/{page}/fields/{field}/options`. Keep placement in the declarations without host routes.

### Navigation

Set `navigation_icon`, `navigation_group`, `navigation_sort` and `navigation_label` on resource and page declarations. Compute counts in `navigation_badge`. See `rust/halogen-macros/src/args.rs` and `rust/halogen/src/navigation/`.

For Filament's `navigationParentItem`, use `navigation_parent_item = PostResource`. A custom page or dashboard sets `NAVIGATION_PARENT_ITEM` to `Some(NavigationParent::of::<PostResource>())`. Override at panel level with `NavigationItem::parent_item::<T>()`. Require a registered resource or page in the same group, outside clusters and at the top level. A child has no children of its own. Promote it when the user cannot see the parent.

For `activeNavigationIcon`, set `navigation_active_icon = Icon::FilePenLine` while the page is open. Pages and panels use `NAVIGATION_ACTIVE_ICON` and `NavigationItem::active_icon`.

Cluster sub-navigation has neither nesting nor changing icons. Reject parent and active icon arguments with `cluster` at compile time. Boot rejects a declared parent on a member. Omit item settings on `navigation = false` and nested resources. Record pages appear in record sub-navigation and take no navigation arguments.

### Capabilities

Group methods by concern in `rust/halogen/src/resource/capabilities.rs`. Keep each trait to about twenty methods or fewer.

- Every resource implements `ResourceIdentity`, `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization` and `ResourceActions`. Identity exposes slug, labels, model, relationships, record title, transaction, cluster and nesting to plugins independently of model type.
- Provide `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog` and `ResourceDiscussions` only for supported features.

`halogen::Resource<U>` supplies an erased object per capability through accessors such as `identity()` and `reads()`. Optional accessors return `Option`. `nest` binds a parent record. Leave feature logic in the traits.

In handlers, boot checks and test helpers ask for only the relevant capability. Use `resource.reads().view_record(..)` or handle absence from `resource.writes()` as an unavailable feature. For example, `store/resource.rs` implements these traits directly and omits writes for stores without create, update or delete. Use predicate names such as `ResourceWrites::has_soft_deletes()`.

Add methods to the corresponding trait. For a separate concern, add its trait and accessor on `Resource<U>`, re-export through `resource/mod.rs` and the crate root and register in the macro capability list. A host test calling `importer()` directly imports `halogen::ResourceImports`.

### Generated code

`rust/halogen-macros/src/resource.rs` reads the implementation and passes features to emitters in `resource/`. Give each feature an emitter and unit tests for its tokens. In `resource_impl.rs`, `CAPABILITIES` lists each trait, accessor, optionality and methods. Assemble the generated methods into the matching impls and expose them through `impl Resource`. For nested resources repeat the impls on the parent-bound type.

| Emitter | Generated behavior |
|---|---|
| `saving.rs`, `writes.rs` | Call one model setter per form column so hooks and events run, or call the replacement write. Include `validation.rs`, `transactions.rs` and `version.rs`. |
| `has_many.rs` | Find repeaters recursively in `schema` closure paths. Generate loads for Edit and version checks. Lock on update and match items to records depth first under related policies and typed hooks. |
| `list.rs`, `query.rs`, `search.rs` | Start inside tenant scope and host `query`. Use the table whitelist for `SearchMode`, column searches, group first, sort levels, primary key last, tab and filters. Use page or keyset cursor and bounded counts. Resolve all matching except exclusions through `matching_keys` over that query. |
| `soft_deleting.rs`, `nesting.rs` | Exclude trash unless requested by the trashed filter. Restrict nested lists to the parent record. |
| `infolist.rs`, `projection.rs` | Project visible record attributes and entries. Compute suffix and header action states from `record_actions` and `view_header_actions`. In `find_viewed`, use subqueries for visible count, existence, sum and average entries, excluding related trash. |
| `navigation.rs` | Supply the item, parent and active icon. |
| `export.rs` | Generate the plan, jobs and callback for a queued export. |

Use `::halogen::macro_support` for generated-code helpers. This Halogen `#[doc(hidden)]` module changes with the macros outside the public stability promise. It re-exports `model_database.rs` helpers and exposes private builder information such as `search_mode(&table)`. Keep macro-only functions and types there and out of public builders and the crate root.

### The doctor

Generate `doctor` in `resource/doctor.rs`. Inspect model tables through laravel-rust `schema()` for `halogen:doctor` in `rust/halogen/src/console/doctor.rs`. Check required indexes, unique constraints, nullability and supporting tables such as saved views.

Start `Inspection` with the columns every list query filters on. These include nested parent keys and tenant columns on column-owned resources. Sort indexes lead with them. For `unique()` expect a unique index on the column or on `(tenant, column)`.

### Authorization

Check every read and write inside resource scope with `laravel::auth::Ability`. Apply `view_any`, `view`, `create`, `update`, `delete` and, for soft deletes, `restore` and `force_delete`. For exports, imports and shared views apply `ResourceAbility::Export`, `Import` and `share_views` with their policy fallbacks or default denial.

Check the scoped parent's `view` before a nested operation. Use the related policy and write path for option forms and has-many items. Require owner `view` and the related policy on relation page writes. On record page submissions and uploads require a viewable record and both `authorize` and `authorize_submit`. Express component access through `visible_for`, `editable_for` or `read_only_for` and answer with predicates such as `is_visible_for(user)`.

### Input

Look up sort, group, search, tab and filter names in the builder whitelist. Never take a column directly from input. Parse route keys as `RouteModel::Key` and return 404 on parse failure.

### Projection

Send the route key, `$title`, `$cells` and the attributes needed by columns, fields or entries. Project repeatable items to their displayed entry fields. Never send password values (D11). The macro argument `without_projection` opts out of projection.

### Global search

Opt in with `globally_searchable_attributes = [Post::title, (Post::user, User::name)]`. See `rust/halogen/src/global_search.rs`. Set `global_search_results_limit`, `global_search_sort` and `split_global_search_terms` as needed. The panel `GlobalSearch` splits terms unless `without_split_search_terms()` is set. Customize results through `modify_global_search_query`, `global_search_result_title`, `global_search_result_details`, `global_search_result_url` and `global_search_result_actions`.

`resource/global_search.rs` emits `ResourceGlobalSearch` only for participating resources. Skip others. Require `view_any` and search within resource scope. Match each term over visible columns in the table search mode. Use a full-text index only when its text columns match `GlobalSearch::full_text_columns`. Otherwise fall back to `Contains`. Keep records permitted by `view` or `update`. Return title, details, URL and URL actions without the record itself.

### Queued jobs

`Queueable` requires concrete types. Generate `{Resource}QueuedRun` for a chunk and `{Resource}QueuedRunFinished` for the notifying batch callback in `resource/queued.rs`. Register both in `QueuedActions` for `halogen::testing`. See `rust/halogen/src/action/queued.rs`.

Carry the originating panel, tenant and write origin in `Workplace` from `rust/halogen/src/workplace.rs`. Enter it at job start and repeat panel access, input validation and per-record authorization. The durable `{Resource}Import` workflow generated by `rust/halogen-macros/src/import.rs` (`DurableImport`) and queued exports carry the same context. Generate background types in the host crate. Keep drivers out of Halogen. Ship fake-based assertions in `halogen::testing` with the feature (D35). Follow `queued_run` and `queued_relation_manager_run`.

Dispatch `{Resource}ExportPlan` from `resource/export.rs` before creating the batch. Check panel access, tenant membership, `view_any` and then `export`. Freeze keys in list order. Bound planning by `halogen::export::PLAN_TIMEOUT` (30 minutes). On permanent failure delete frozen keys and notify the initiator with **Export failed**.

Use `ExportAction::can_queue()` to detect possible queue batches at any list size, including `queued` exports and formats without streaming. Under the queue fake, run `queued_export_plan` through `app.job` before `assert_export_queued` or `queued_export` looks for the batch. See `testing-halogen`.

### Realtime

Route writes through `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. The panel listeners in `rust/halogen/src/broadcast.rs` receive committed events and broadcast `RecordsChanged` with record and writer IDs. A resource needs no separate live implementation. Writes that skip events cannot update live pages.

Use `halogen.{panel}.{resource}` and the record channel. Include the originating tenant where applicable, as in `halogen.admin.forge.posts`. Authorize under the resource policy at `POST {panel}/broadcasting/auth` or `{panel}/{tenant}/broadcasting/auth`.

## Tenants

`Panel::tenant::<Publication>()` serves `{panel}/{tenant}`. Declare ownership on every resource. Report `TenantOwnership` through `ResourceTenancy`. See `rust/halogen/src/tenancy/ownership.rs`.

| Ownership | Declaration and rule |
|---|---|
| Column | `tenant = Publication, tenant_ownership_relationship = Post::publication_id`. Require `<Publication as Model>::Key` without `Option` so every record has an owner. |
| Parent | `tenant_ownership_relationship = Comment::post`. Use a `#[belongs_to]` relation to a model with a tenant-owned resource on this panel. |
| Join table | Point `tenant_ownership_relationship` at a `#[belongs_to_many]` relation such as `publications`. The join links each record to the tenants sharing it. |
| Shared | `without_tenant_scope` corresponds to Filament's `$isScopedToTenant = false`. Staff and events can span tenants. |

Record stores use `TenantOwnership::Store`. Read `halogen::tenancy::key` in the store to restrict records or share them as The Forge's Media does. Expansion distinguishes the three owned paths by type through a local `TenantOwner<Marker>` trait. Use `#[diagnostic::on_unimplemented]` to explain the expected path. See `rust/halogen-macros/tests/ui/tenant_*.rs` for compile failures including optional owner columns.

Follow the guarantees in `rust/halogen-macros/src/resource/tenancy.rs`.

- `tenant_scope` places the tenant clause in `narrow` before the host `query`. Without an identified tenant, match nothing. Route reads and writes through `scoped`. Cover lists, `find`, `matching_keys`, `record_options`, `record_options_for`, `destroy_many`, relation managers, record and bulk actions, exports, imports and global search.
- `tenant_fill` and `tenant_data` set the current tenant on creation independently of submitted values. `tenant_created` and `tenant_saved` link join-owned records and check ownership inside the transaction.
- On column-owned resources, `tenant_unique` always scopes `unique()` and `unique_where` like Filament's `scopedUnique()`. Global checks can disclose another tenant's data. Require explicit host `rule(Rule::unique(..))` for cross-tenant uniqueness. The doctor expects a unique index on `(tenant, column)` for scoped checks.
- Use `register_owner` for the model owner and `owner_of` to retrieve its clause for parent ownership or its fill for creates through a relation manager or shared resource. Require the same ownership for a model in every panel.
- Use `PostResource::scoped_query(&user)` for badges, widgets and page props. Keep tenant and host query restrictions and exclude trash.
- Include tenant type and key in `cache_scope` for widgets. Scope saved views by panel and tenant and browser data by user and tenant.

Name the resource in boot errors. Reject missing ownership on tenant panels, ownership on panels without tenants or with another tenant type, and parent ownership without a tenant-owned parent resource. Reject inconsistent ownership across resources. Check `tenant_problems` for fields, editable or searchable columns and filters bound to the owner.

Reject `unique()` under parent ownership because the table lacks the tenant column. For relationship fields and relation managers on tenant-owned resources require the related model's resource on the panel. An `exists` rule alone can accept another tenant's key.

Read hidden request context `halogen.tenant` through `halogen::tenancy::key::<T>()`. Dispatched jobs inherit that context. Halogen jobs enter their `Workplace` with panel, tenant and write origin at startup. Deliver discussions in the tenant where the message was posted. Outside requests, scope calls such as `PostResource::url(..)`, `create_url_with`, `NotificationAction::run` and direct capability calls with `app.halogen().tenant(&forge).scope(async || ..)`.

In demo `tests/tenancy`, run `halogen::testing::assert_tenant_isolation::<R, _>(&app, &user, &own_tenant, &other_record)`. Exercise all supported requests for the other tenant's record. Require 404 or absence from lists and options and verify no writes. Use `assert_tenant_owns::<R, _>(..)` to submit forged ownership and other-tenant relationships on store. Scope requests with `app.halogen().tenant(&forge)`. `assert_resource_smoke` uses the user's default tenant.

## Several panels

Mount panels for one user type with distinct `PanelId` types from `rust/halogen/src/panel_id.rs`. The default builder yields `Panel<U, Admin>`. Calling `.id::<Write>()` yields `Panel<U, Write>`. Share declarations and configure differences at registration.

- List a resource in each panel that uses it. `PostResource::url(page)` targets Admin. `PostResource::url_in::<Write>(page)` targets Write. For another list of the same model, declare a separate resource such as the portal's `slug = "drafts"`. Preserve ownership.
- Define an action's input, handler, authorization, confirmation and outcomes once on its type (D26). Use `Actions::add_with::<A>(|action| ..)` for local label, icon, colour, placement and visibility. `Widgets::add_with` does the same per dashboard.
- Scope actions through `in_panel::<P>(|actions| ..)` on `Actions`, `BulkActions` and `PageActions` beside shared actions. Return 404 for runs on panels without the action. `Panel::resources_with` adds actions across a panel. Their modals take no uploads.
- Register pages with `Panel::page_with::<P>(|page| ..)` or `custom_page_with::<P>(|page| ..)`. Set slug, navigation label, group, sort and `navigation_badge_with` in `PageOptions`. Use `without_navigation_group()` for leading items. Each panel instantiates handlers, resolves `url_in::<Write>()` and runs page `authorize`.
- Use `halogen::is_panel::<Write>()` for the serving or queuing panel. Widgets use `Context::is_panel::<Write>()`. The Forge Calendar shows only meetups in the portal.
- Register a `#[derive(halogen::Catalog)]` enum through `catalog::<Portal>()`. Resolve labels per request as described in [The Rust builder](#the-rust-builder). One action can display “Submit for review” under `/admin` and the portal's Vietnamese label under `/write`.
- Run shared actions in both panels with `app.halogen()` for Admin and `app.halogen().panel::<Write>()` for Write.

## Placing the feature in the demo

Read the coverage map in `rust/examples/demo/README.md` and the Demo rules in `AGENTS.md`. Check Planned phases first. Pick work the magazine needs.

| Area | Place for the feature |
|---|---|
| Moderation queue | Tabs with counts, infinite scrolling, cell status changes, optimistic and undoable approvals and trash |
| Posts | Stage grouping, full-text search and record destinations for comments, tags and SEO preview |
| Venues | Maps and photo grids |
| Subscribers | Large lists, trigram search, count limits, column searches, segments and workbook |
| Meetups | Speaker order and headshots, nested agenda and has-many repeater |
| Categories and tags | Parent tree and simple resources |
| Website | Redirects and settings cluster |
| Publisher | Title ownership and contributors' portal |

The staff panel at `/admin` uses `Publication` tenants The Forge and The Anvil at `/admin/forge` and `/admin/anvil`. The publication menu includes `RegisterPublicationPage` and `EditPublicationProfilePage`. Each title owns Posts, Categories, Tags, Issues and Subscribers through `publication_id` and Comments through their post. Staff, Meetups, Venues, Agenda items and the Redirects resource use `without_tenant_scope`. Media serves both titles from a store.

Keep reader addresses, top-level section names, section slugs, tag names and handles and issue numbers unique per title. `ReindexPost`, `SyncPartnerFeed`, `ClearMyDrafts` and `RemoveBouncedReaders` use `halogen::tenancy::key`. The Comments badge and Calendar posts use `scoped_query`.

The contributors' `Write` panel at `/write` uses the same titles and Vietnamese `Portal` catalog. `DraftResource` limits the list to each writer's drafts. `add_with` labels the primary `SubmitForReview` button from the catalog. Register the shared Calendar with `custom_page_with`.

Prefer existing columns. Give required domain additions a doc comment explaining their meaning. Change the table's single create migration, factory and seed. Before launch avoid `add_*` migrations (D36). Include owner columns for tenant records and give The Anvil its own seed data.

Base denials on `Role` through the policy or a record rule. `PostPolicy::view_fee` restricts fees to admins. `PostPolicy::share_views` allows editors to share views. Moderators delete comments, editors restore them and admins force delete.

Write phase acceptance and demo criteria for that place. Include feature, location, reason and docs link in the coverage map in the same commit. Use “Not placed” for features without an honest use, with crate tests and corpus cases. Examples include slider, extra filter layouts, nested lists and hooks on has-many repeaters, tenant domains and billing hooks. Record missing capabilities with their intended place in the relevant phase. Avoid demo workarounds.

Coordinate additions at the ends of shared `mod.rs` and panel code so parallel lanes merge cleanly. Always rewrite user docs and skills as whole pages.

## Lane checklist

Check each applicable item before finishing.

1. Add a feature test in the demo domain crate from the coverage map. Use typed `halogen::testing` requests under `.tenant(&forge().await?)` for tenant pages. Test database changes and error bags or page props including required omissions. The demo enables `contract-checks` for every returned page. Wrap direct calls in `.scope(async || ..)`.
2. Use `update_column` for cells, `under::<Parent>(key)` for nested resources, `record_page`, `submit_record_page`, `record_page_options` and `record_page_upload` for record pages. Use `precognitive()` for steps and live validation, `undo_url()` for Undo and `panel::<Write>()` for the portal. See `testing-halogen`.
3. Cover grouping, keyset and cursor paging, counts, searches, summaries and saved views across PostgreSQL, MySQL, MariaDB and SQLite. Add tests under engine features where semantics differ.
4. Write shared panel responses as `conformance/http` cases against The Forge. Rust runs `cargo test -p halogen-demo --test conformance`. Record known missing language cases. For tenant resources and added access paths use `assert_tenant_isolation` and `assert_tenant_owns` against The Anvil in `tests/tenancy`.
5. Add `trybuild` failures for each added bound and rejected macro argument. Unit-test emitter tokens including method placement by capability. Review names against [Words and setters](#words-and-setters) and the vocabulary. Implement `Debug` for all public types. Record renames in the release upgrade guide without aliases (D36).
6. Commit wire changes with Rust types, contract files and both copies. Review regenerated `contract.gen.ts` from `npm run contract:types --workspace @halogenhq/core`. Include additional corpus files with checksums, parity mappings and declarations or known-missing entries. Check `cargo test -p halogen-schema` and `cargo test -p halogen --test parity` in `rust/`, `go test ./schema` in `go/` and `npm test --workspace @halogenhq/conformance`.
7. For controls, follow the installed `ui-sdk` skill. Use shipped components where available and core primitives over UI SDK blocks for missing behavior. Apply [Accessibility and keyboard tests](#accessibility-and-keyboard-tests) and report each added primitive's break-it count.
8. Verify the local build with root `npm run copies` before `npm run check`, `npm run types:check` and `npm test`. Bundle and tree checks read `dist`. Run `npm run size --workspace @halogenhq/react` for budgets. See `halogen-frontend`.
9. Test rules in core Vitest. Check renderer `value` and `onChange` behavior and render corpus cases through `@halogenhq/conformance` under axe in `src/corpus.test.tsx`. Choose suites from the table below.
10. Retain local copies for feature tests. Rebuild the demo binary or set `APP_DEBUG=true` for disk reads. Use role, label and text in `conformance/browser` scenarios. The `e2e` label runs the browser suite. For intended visual changes use `update snapshots` to retake baselines in Playwright's Linux image and commit them through CI. Review images per renderer. Mask clock and weekday dependencies.
11. Rewrite affected docs whole under `AGENTS.md`, including the coverage map. For breaking changes update the shipping minor's guide under `docs/rust/upgrade/`. Keep reviewed generated contracts and baselines with their sources. Restore build output after the last test.

| Behavior | Renderer suites |
|---|---|
| Fields, columns and editable cells | `fields/fields.test.tsx`, `columns/columns.test.tsx` |
| Entries and View values | `entries/entry.test.tsx` |
| Layouts | `form-renderer.test.tsx` |
| Lists | `data-table.test.tsx`, `filters/query-builder.test.tsx` and hook tests |
| Action runs | `actions/record-actions.test.tsx` |
| Widgets | `widgets/widget.test.tsx` and `widgets/chart.test.tsx` |

### Build output

Change renderer, catalog and generator stubs at the source. Root `npm run copies` builds workspaces, including the demo theme and asset module in `rust/examples/demo/public/build`, and writes the embedded files for local testing. CI alone commits those outputs.

| Source | Rust copy | Go copy |
|---|---|---|
| `packages/react/dist/panel` | `rust/halogen-react/dist` | `go/react/dist` |
| `packages/core/lang/en.json` | `rust/halogen/resources/lang/en.json` | `go/lang/en.json` |
| `rust/halogen-react/stubs` | | `go/react/stubs` |
| `rust/examples/demo/resources/lang/halogen` | | `go/examples/demo/resources/lang/halogen` |

Commit `rust/halogen-schema/contract/v1` and `go/schema/contract/v1` with every change to `contract/v1`. CI's `frontend` job builds once for all backend jobs. `npm run copies:check` compares each copy, including the contract. Run `npm run copies:restore` before committing to restore tracked output and remove added chunks. Keep build output off agent branches and pull requests.

After merges to main affecting sources or The Forge binary, `build.yml` commits copies as Halogen Bot with `[skip ci]`. That push starts no workflow. On successful builds `deploy.yml` deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev) even when copies stayed unchanged. Both workflows accept manual runs on main. The [halogenhq.dev](https://halogenhq.dev) site builds and deploys manually outside this repository.
