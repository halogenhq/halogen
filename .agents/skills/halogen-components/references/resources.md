# Resources, pages and the code that the macros write

How a resource and its neighbours are declared in Rust, what the macros generate for them, and where a capability that you add goes. Tenants and several panels are in [tenants-and-panels.md](tenants-and-panels.md). Go's shape of each declaration is in [vocabulary.md](vocabulary.md#where-gos-shape-differs).

## Declarations

An attribute or a derive goes on a trait's `impl`, so the compiler refuses a misspelt hook or a wrong signature. A method that isn't a hook goes in an `impl` of its own.

| Declares | Form |
|---|---|
| A resource over a model | `#[halogen::resource(model = Post, policy = PostPolicy)]` on `impl halogen::ResourceHooks for PostResource` |
| A resource over a record store | `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` on `impl halogen::StoreHooks for MediaResource` |
| A relation manager | `#[halogen::relation_manager(relationship = Post::comments)]` on `impl halogen::RelationManagerHooks` |
| A schema page | `#[halogen::page(policy = SettingsPolicy::view)]` on `impl halogen::Page` |
| A record page | `#[halogen::page(resource = PostResource)]` on `impl halogen::RecordPage` |
| A custom page, a dashboard | `impl halogen::PanelPage` for what every page declares, beside `impl halogen::CustomPage` or `impl halogen::Dashboard` |
| A cluster | `#[derive(halogen::Cluster)]` with `#[cluster(title = .., navigation_icon = .., navigation_group = ..)]` |
| A widget | `#[derive(Widget)]` beside `impl Widget`, whose `Content` is the stats, the chart, the table or a `CustomWidget` |
| An action | `#[derive(Action)]` for its name, beside `impl Action`, `BulkAction` or `BulkCollectionAction`, whose `type Model` and `type User` say which resources can add it, or `ResourceAction<R>`, `FormAction<M>`, `PageAction<P>` or `PanelAction<U>` |
| An action's or a page's input | `#[derive(halogen::Input)]`, and `#[derive(halogen::Blocks)]` for a builder's blocks |
| A table's rows from elsewhere | `#[derive(halogen::Row)]` for a `TableSource` |
| A model's optional store | A derive on the host's model: `SavedViewStore`, `DashboardLayoutStore`, `ActivityLogStore`, `DatabaseNotificationStore`, `DiscussionStore`, `DiscussionMuteStore`, `CollaborationDraftStore`, `AccessTokenStore` or `OauthStore`. One that holds a user's ID implements `forget_user`, in Go `halogen.UserForgetter`, and in PHP its table joins `Accounts\PersonalData` |

The panel registers each by type: `.resource::<PostResource>()`, `.page::<P>()`, `.custom_page::<P>()`, `.dashboard::<D>()`, `.widget::<W>()`. A cluster joins with its first member.

`rust/examples/demo/src/admin/` has one of each in real use.

## A resource's arguments

`rust/halogen-macros/src/args/resource.rs` lists them, and darling reads them, so an unknown or a doubled argument is a compile error at its place. The module says what excludes what. An argument is data: it may be `true` or `false`, where a builder's flag takes none.

- **Paths are checked.** `record_title_attribute = Post::title`, `soft_deletes = Comment::deleted_at`, `parent_relationship = AgendaItem::meetup` and `navigation_parent_item = PostResource` are read through their types.
- **`simple`** creates and edits in a modal of the list, without pages of their own.
- **`parent` with `parent_relationship`** nests the resource one level under a parent's records. It has no sidebar item, and it excludes `simple`, `cluster` and `configuration`. With `soft_deletes`, the trash is the nested list's: a manager over the resource leaves out its trash filter.
- **`soft_deletes`** takes an `Option<Timestamp>` column, and asks the policy for `restore` and `force_delete`.
- **`configuration = Shelf`** lets the panel register the resource again under another slug, with `PostResource::with_configuration(..)` and `.configured_resource(..)`. `query`, `configured_table`, `index_header_actions` and the headings then take the configuration last, and another registration than the default may leave out the import and the export. Of these hooks, a store's resource has `configured_table`.
- **`version`** names the column that counts a record's saves, which no field of the form may write, and `without_version_check` turns the check off. The pages carry the version as `record.$version`, and a write names it in `If-Match`.
- **`input`** is a struct for what the form sends beside its model's columns.
- **`database_transactions = false`** takes the resource's writes out of the panel's transaction.
- **A store** has none of the arguments that need a model. `MODEL_ARGUMENTS` in `args/store.rs` gives the reason for each. Its hooks are `StoreHooks`, which the macro hands over as the function pointers of `WrittenHooks`, only those that the `impl` writes. A hook that you add to a model's resource goes to a store's too, in Rust and in Go's `StoreResource`, unless it reads a model's table: P65 T65.39 lists those that do.
- **A resource generic over the user,** as `impl<U: AnnouncementsUser> ResourceHooks for AnnouncementResource<U>`, takes its user from the parameter. An action of it carries the parameter too, as `Dismiss<U>(PhantomData<fn() -> U>)` with `type User = U`. `generics.rs` refuses its `export` and `import`, since a queue restores a job by its type.
- **A resource over the application's model,** as `model = T` on `impl<U: TagManagerUser, T: TagModel> ResourceHooks for TagResource<U, T>`, takes the model after the user. Each generated item takes only the parameters that it names, and its calls, struct literals and macro arguments name them, so a generated local must not share a generated function's name. `facts_of` keeps the facts for each model. The plugin's trait gives the columns as constants and `query` and `delete` by those names. A type parameter has no setter for each column, so `generics.rs` requires `create_record` and `save_record` and refuses `version`, `soft_deletes` and `parent`.

An argument that you add gets its field, its exclusions with a message that says what to write instead, and a case in `rust/halogen-macros/tests/ui/`.

## Hooks

`rust/halogen/src/hooks.rs` has the three traits, with each hook's default beside its signature.

- A hook has one signature. It is `async` when it may do I/O, and a create, save or delete hook runs inside the write's transaction, where an error stops the write.
- `query` receives an `Option` of the user, since a panel may have guests. Every read and write starts from it.
- `form`, `table`, `configured_table`, `lenses`, `infolist`, `export` and `rules` are read by the macro for the columns and relations that they name. A column that another function adds can't be seen there: name it in the hook, or the boot refuses it.
- **`page_heading`** heads a page without a record, and **`record_heading`** one with a record.
- **`lenses`** gives the resource other lists (`resource/lens.rs`, Go's `resource_lenses.go`). Each is the resource again with a table, a query and a schema key of its own, so a handler of the list takes it from `ResourceCapabilities::lens(name)` and reads it as any resource. What a list asks for goes under the lens's path: a request that you add to the list registers there too, and the renderer builds its URL from core's `listUrl`.
- **`ai`** and **`api`** open the resource beyond the panel's pages, as [Authorization](#authorization) says.
- **A replaced write** is `create_record`, `save_record` or `delete_record`. Halogen keeps the authorization, the validation, the version, the events and the files around it.

## Pages

- **`PanelPage`** gives the user type, `SLUG`, `CLUSTER`, the title, the navigation's label, group, icon, sort and parent, and whether the sidebar shows the page. Labels are functions that return a `Label`, since a label can't be a constant.
- **A schema page** is a form over a `Data` struct that derives `halogen::Input`, with `mount`, `submit`, `version`, header actions, widgets and an optional table. `submit` in the `impl` sets `HAS_SUBMIT`. A save that changes a field dispatches `PageSaved`, whose entry in the activity log each reader sees as the page would show it to them.
- **A record page** lives at `{panel}/{resource}/{key}/{slug}`. Reading needs the record's `view` and the page's `authorize`. Saving and uploading need `authorize_submit` too.
- **A custom page** names its `COMPONENT`, its `Props` and its `Query`, which is `()` or `Query<T>`. Its `PageHandler`s answer `POST {panel}/{slug}/{NAME}` as JSON, in the panel's transaction, after the page's policy and their own.
- **`record_sub_navigation`** lists a record's pages: View, Edit, its record pages, a relation manager on a page of its own, a nested resource's list. The renderer shows those that the user may open.
- **A panel's options.** `.page_with::<P>(|page| ..)` and `.custom_page_with::<P>(..)` change the slug, the title, the cluster and the navigation for one panel.

## Navigation

- A group is a `Label`. Two items share a group when their labels have the same English text.
- An item nests one level: its parent is registered in the panel, in the same group, and in no cluster. The user who can't open the parent sees the child in its place.
- A cluster's sub-navigation has no nesting and no active icon.
- `navigation = false` and a nested resource leave out every navigation argument.
- The macro refuses what it can see, and `problems` in `navigation/build.rs` the rest.

## Capabilities

`halogen::Resource<U>` is what a host reaches: its `identity()` gives a `ResourceIdentity`, the slug, the labels and the model. A host's or a plugin's code reaches the records themselves through `AnyPanel::records(&user, slug)`, the `UserRecords` of `rust/halogen/src/records/`, which lists, reads, writes and runs actions as that user through the same policies, scope, hooks and events. The HTTP API and the tools for AI use it too.

`Resource<U>`'s supertrait `ResourceCapabilities<U>`, which `macro_support` alone exports, gives the panel an erased object per capability, defined in `rust/halogen/src/resource/capabilities.rs`:

- **Every resource:** `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, `ResourceActions`.
- **Only where it applies,** behind an accessor that returns an `Option`: `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog`, `ResourceDiscussions`, and with `dev-mcp`, `ResourceDevelopment`.
- **Another place of the same resource:** `lens(name)` for a lens, and `nest(parent)` for a nested resource bound to its parent record.

A handler, a boot check or a test helper asks for the one that it needs, as `resource.reads().view_record(..)`, and treats `None` as a feature that the resource doesn't have. A record crosses a capability as an `ErasedRecord`, whose downcast names the resource and both types when it fails. A plugin reads another's resource through `ResourceIdentity` alone.

A declared resource is a `DeclaredResource` (`rust/halogen/src/resource/declared/`): the `ResourceParts` that the declaration built, and the `TypedResource` that the macro writes, which reads the model. The capabilities are implemented once, over every declared resource, under `resource/declared/`.

A method joins the trait of its concern in two places: `capabilities.rs` and the trait's impl under `resource/declared/`. What it reads of a model or a store joins `TypedResource`, which the macro writes for a model and `rust/halogen/src/store/typed.rs` implements for a store. `resource/additions.rs` then hands it to the resource that it wraps. A separate concern is a trait with its accessor in `ResourceCapabilities`, which `delegated` in `rust/halogen-macros/src/resource/resource_impl.rs` forwards, exported from `resource/mod.rs` and `macro_support`.

A name that generated code alone calls is exported from `macro_support`, never from a public module. `ResourceIdentity` takes a method only when a host or a plugin asks for it.

## What the macro writes

`rust/halogen-macros/src/resource/mod.rs` reads the `impl`, and each feature has an emitter beside it. Most write a part of two types: the `ResourceEngine` (`rust/halogen/src/resource/engine/`), which reads and writes the model's records for one request, and the `TypedResource` that the capabilities reach.

| Emitters | Generate |
|---|---|
| `engine.rs`, `resource_impl.rs`, `capabilities.rs`, `construct.rs`, `kind.rs`, `generics.rs` | The resource's type and constructor, its `ResourceFacts`, the model's facts, the engine, the `TypedResource` impl, the `Resource` impl that `delegated` forwards, and what a resource and a relation manager write apart |
| `labels.rs`, `navigation.rs`, `page_methods.rs`, `lenses.rs`, `projection.rs`, `infolist.rs`, `relations.rs`, `columns.rs`, `column_types.rs` | What a page shows of the resource: its labels, navigation and headings, its lenses, the attributes that it sends, and the relations that its columns and entries load |
| `query.rs`, `finders.rs`, `relation_filters.rs`, `global_search.rs` | The reads, all from the scoped query |
| `tenancy.rs`, `nesting.rs`, `soft_deleting.rs` | What narrows every query |
| `saving.rs`, `writes.rs`, `records.rs`, `form_records.rs`, `has_many.rs`, `links.rs`, `validation.rs`, `version.rs`, `lifecycle.rs`, `changes.rs`, `reordering.rs`, `database.rs` | The write path, one model setter per column, so that the model's hooks and events run, inside the panel's transaction |
| `actions.rs`, `export.rs`, `notify.rs` | The action lists, and the export's jobs and callbacks, which need a concrete type. `rust/halogen-macros/src/import.rs` writes the import's workflow |
| `doctor.rs`, `exposure.rs`, `development.rs`, `view_policy.rs` | What `halogen:doctor` inspects, what the HTTP API and MCP may reach, what `halogen:mcp` describes, and the policy's view |

- **Generate only what needs the type.** Logic that is the same for every model is a function of `rust/halogen/src/resource/engine/`, such as `list.rs`'s pages and `conditions.rs`'s filters, compiled once and unit-tested there. The generated engine calls it.
- **`halogen::macro_support`** holds everything that generated code names. Nothing there is for an application, and no public doc links it.
- **Spans.** An error about a declaration points at the argument or the method (`quote_spanned!`), and a trait bound explains itself with `#[diagnostic::on_unimplemented]`.
- Unit-test an emitter's decision beside it. What the generated code does is tested against a database, in The Forge.

## Reads

- **One query.** A list, a record, the matching keys of a bulk run, an export, a relationship's options and a global search all start from the tenant's scope, then the resource's `query`, then the trash's. `PostResource::scoped_query(&user)` gives it to a badge, a widget or a page's props.
- **Projection.** A page receives the route key, `$title`, `$cells`, `$maxValues` and the attributes that its columns, fields or entries show, and never a password (D11). A maximum read from a column that the page withholds stays out of `$maxValues`. `without_projection` sends the whole record.
- **A column that the user doesn't see** takes its sort, its search, its group and its query builder constraint with it, in the global search too. Which records match would otherwise tell its value.
- **Global search** is on with `globally_searchable_attributes = [Post::title, (Post::user, User::name)]`. It uses the table's search mode, and the full-text index only when its own text columns are exactly the index's (`GlobalSearch::full_text_columns`).
- **A route key** is parsed as the model's key type, and one that doesn't parse is a `404`.

## Authorization

The policy answers `view_any`, `view` (or `update` when it has no `view`), `create`, `update`, `delete`, and for a resource with soft deletes `restore` and `force_delete`. `export` falls back to `view_any`, `import` to `create`, and `share_views` to nobody. `replicate` only narrows a copy, which always asks `view` and `create`.

- A nested operation asks the parent's `view` first.
- A relation manager, an option form and a has-many repeater ask the related resource's policy and use its write path.
- A queued job asks again, for the panel, the tenant and each record.
- `fn ai` and `fn api` open the resource beyond the panel's pages, to the assistant and MCP clients and to the HTTP API: nothing until the resource says so (D49). The host opens many at once, a plugin's among them, with `open_to_ai` of its `resources_with`. Neither widens what the policy allows.

## Queued work

A `Queueable` can't be generic, so the macros write the jobs in the host's crate, over its user model, which the queue stores by its key. `#[derive(halogen::DatabaseNotificationStore)]` writes the queued actions' `{Store}QueuedRun` with its `Finished` callback and `Finish` job, for every resource, manager and page of the panel, a plugin's generic ones included. `#[halogen::resource]` writes the export's plan, chunks, callback and last job.

- **`Workplace`** (`rust/halogen/src/workplace.rs`) carries the panel, the tenant and the write's origin. A job enters it first, then validates and authorizes as a request does.
- **An export** freezes the keys of its records in a plan before it queues the batch, within `PLAN_TIMEOUT` (`export/queued.rs`), so that the file holds each record once.
- **An import** is a durable workflow, which `#[halogen::resource]` generates with the resource (`rust/halogen-macros/src/import.rs`).
- **A queued action's run** (`action/queued.rs`) holds its action's `queue`, its `timeout`, which Halogen applies around the run since laravel-rust gives a job's timeout by its type alone (laravel/rust-framework#1292), and the cache lock of `without_overlapping`, which the run's last job releases.
- **The end of a run or an export** is a job of its own that the batch's callback queues, since a callback runs once. The queue tries it three times, and it does nothing once the user is told.
- A feature with queued work ships its assertion in `halogen::testing` in the same change (D35).

## Realtime

The panel's listeners hear `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` once the write commits, and broadcast the keys of the record and of its writer. The module doc of `rust/halogen/src/broadcast.rs` names each channel and who may join it.

A write outside the write path sends no event, so no open page, activity log or undo learns of it. That is one more reason to have one path.

## Records from elsewhere

- **A record store** (`rust/halogen/src/store/`) backs a whole resource over files or an API, with the same pages and policy.
- **A `TableSource`** (`rust/halogen/src/table/source.rs`) gives a page's table rows that derive `halogen::Row`. It declares what it can sort, search and filter, and the boot refuses a table that asks for more. The query that it receives holds only what the table offers, ordered by the row's key last.
- **A plugin's related value** (`RelatedValue`, `rust/halogen/src/form/related.rs`) keeps a field's value in the plugin's own tables, which the engine loads beside a page's records and saves inside the record's write (`resource/engine/plugin_values.rs`).

## Find the declaration

Paths in this section start at `rust/halogen/src/`. `resource/mod.rs` lists the modules and re-exports. Follow a setting to the file that owns it.

| Change                                          | Files under `resource/`                                                   |
| ----------------------------------------------- | ------------------------------------------------------------------------- |
| Registration, parent or URL                     | `configuration.rs`, `parent.rs`, `keys.rs`, `labels.rs`                   |
| Page header, choices or table request           | `headers.rs`, `options.rs`, `table_query.rs`, `narrowing.rs`              |
| Model behavior, abilities or replacement writes | `model_resource.rs`, `box_ability.rs`, `replaced.rs`                      |
| Values exposed to readers                       | `projection.rs`, `results.rs`, `unseen.rs`, `seen.rs`                     |
| Capability, declaration and schema answer       | `capabilities.rs`, `declared/parts.rs`, `declared/schema.rs`, `answer.rs` |

A `DeclaredResource` combines `ResourceParts` with a `TypedResource`. Both models and stores use the same engine. Check `RecordFacts` before assuming the feature needs the optional `ModelFacts`. A store's `StoreParts::with` collects its declaration and problems, `StoreTyped<R>` supplies the typed operations, and `StoreEngine` and `StoreSource` supply the engine and source in `store/engine.rs`. A feature that only needs records, keys and a form should work without a SQL connection.

A host or plugin can extend several resources with `Panel::resources_with`. The callback receives a `ResourceIdentity` and `ResourceAdditions`. Use `add_column` for a `PanelColumn`, `add_filter` for a `PanelFilter` and the action method for the intended placement. After plugin registration, `ResourceCapabilities::add` keeps actions and columns in the declared resource's `added` layer alongside its `filtered` tables. Both survive a lens or nested registration. Check `declared/added.rs` for the schema, row states, headers, modal form and bulk checks. Added record actions run by key. A store supports added actions and columns and rejects an added filter at boot.
