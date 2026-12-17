# Resources, pages and the code that the macros write

How a resource and its neighbours are declared in Rust, what the macros generate for them, and where a new capability goes. Tenants and several panels are in [tenants-and-panels.md](tenants-and-panels.md). Go's shape of each declaration is in [vocabulary.md](vocabulary.md#where-gos-shape-differs).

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
| A cluster | `#[derive(halogen::Cluster)]` with `#[cluster(navigation_icon = .., navigation_group = ..)]` |
| A widget | `#[derive(Widget)]` beside `impl Widget`, whose `Content` is the stats, the chart, the table or a `CustomWidget` |
| An action | `#[derive(Action)]` for its name, beside `impl Action<R>`, `BulkAction<R>`, `BulkCollectionAction<R>`, `ResourceAction<R>`, `FormAction<M>`, `PageAction<P>` or `PanelAction<U>` |
| A model's optional store | A derive on the host's model, such as `#[derive(halogen::SavedViewStore)]` |

The panel registers each by type: `.resource::<PostResource>()`, `.page::<P>()`, `.custom_page::<P>()`, `.dashboard::<D>()`, `.widget::<W>()`. A cluster joins with its first member.

`rust/examples/demo/src/admin/` has one of each in real use.

## A resource's arguments

`rust/halogen-macros/src/args/resource.rs` lists them, and darling reads them, so an unknown or a doubled argument is a compile error at its place. The module says what excludes what. An argument is data: it may be `true` or `false`, where a builder's flag takes none.

- **Paths are checked.** `record_title_attribute = Post::title`, `soft_deletes = Comment::deleted_at`, `parent_relationship = AgendaItem::meetup` and `navigation_parent_item = PostResource` are read through their types.
- **`simple`** creates and edits in a modal of the list, without pages of their own.
- **`parent` with `parent_relationship`** nests the resource one level under a parent's records. It has no sidebar item, and it excludes `simple`, `cluster`, `configuration` and `soft_deletes`.
- **`soft_deletes`** takes an `Option<Timestamp>` column, and asks the policy for `restore` and `force_delete`.
- **`configuration = Shelf`** lets the panel register the resource again under another slug, with `PostResource::with_configuration(..)` and `.configured_resource(..)`. `query` then takes the configuration last.
- **`version`** names the column that versions a record, and `without_version_check` turns the check off.
- **`input`** is a struct for what the form sends beside its model's columns.
- **A store** has none of the arguments that need a model. `MODEL_ARGUMENTS` in `args/store.rs` gives the reason for each. Its hooks are `StoreHooks`, which the macro hands over as the function pointers of `WrittenHooks`, only those that the `impl` writes. A new hook of a model's resource goes to a store's too, in Rust and in Go's `StoreResource`, unless it reads a model's table: P65 T65.39 lists those that do.

A new argument gets its field, its exclusions with a message that says what to write instead, and a case in `rust/halogen-macros/tests/ui/`.

## Hooks

`rust/halogen/src/hooks.rs` has the three traits, with each hook's default beside its signature.

- A hook has one signature. It is `async` when it may do I/O, and a create, save or delete hook runs inside the write's transaction, where an error stops the write.
- `query` receives an `Option` of the user, since a panel may have guests. Every read and write starts from it.
- `form`, `table`, `lenses`, `infolist`, `export` and `rules` are read by the macro for the columns and relations that they name. A column that another function adds can't be seen there: name it in the hook, or the boot refuses it.
- **`page_heading`** heads a page without a record, and **`record_heading`** one with a record.
- **`lenses`** gives the resource other lists (`resource/lens.rs`, Go's `resource_lenses.go`). Each is the resource again with a table, a query and a schema key of its own, so a handler of the list takes it from `Resource::lens(name)` and reads it as any resource. What a list asks for goes under the lens's path: a new request of the list registers there too, and the renderer builds its URL from core's `listUrl`.
- **A replaced write** is `create_record`, `save_record` or `delete_record`. Halogen keeps the authorization, the validation, the version, the events and the files around it.

## Pages

- **`PanelPage`** gives the user type, `SLUG`, `CLUSTER`, the title, the navigation's label, group, icon, sort and parent, and whether the sidebar shows the page. Labels are functions that return a `Label`, since a label can't be a constant.
- **A schema page** is a form over a `Data` struct that derives `halogen::Input`, with `mount`, `submit`, `version`, header actions, widgets and an optional table. `submit` in the `impl` sets `HAS_SUBMIT`. A save that changes a field dispatches `PageSaved`, whose entry in the activity log each reader sees as the page would show it to them.
- **A record page** lives at `{panel}/{resource}/{key}/{slug}`. Reading needs the record's `view` and the page's `authorize`. Saving and uploading need `authorize_submit` too.
- **A custom page** names its `COMPONENT`, its `Props` and its `Query`, which is `()` or `Query<T>`. Its `PageHandler`s answer `POST {panel}/{slug}/{NAME}` as JSON, in the panel's transaction, after the page's policy and their own.
- **`record_sub_navigation`** lists a record's pages: View, Edit, its record pages, a relation manager on a page of its own, a nested resource's list. The renderer shows those that the user may open.
- **A panel's options.** `.page_with::<P>(|page| ..)` and `.custom_page_with::<P>(..)` change the slug, the title, the cluster and the navigation for one panel.

## Navigation

- A group is a `Label`. Two items share a group when their labels have the same catalog key, or the same words.
- An item nests one level: its parent is registered in the panel, in the same group, and in no cluster. The user who can't open the parent sees the child in its place.
- A cluster's sub-navigation has no nesting and no active icon.
- `navigation = false` and a nested resource leave out every navigation argument.
- The macro refuses what it can see, and `problems` in `navigation/build.rs` the rest.

## Capabilities

`halogen::Resource<U>` is what a host reaches: its `identity()` gives a `ResourceIdentity`, the slug, the labels and the model. Its supertrait `ResourceCapabilities<U>`, which `macro_support` alone exports, gives the panel an erased object per capability, defined in `rust/halogen/src/resource/capabilities.rs`:

- **Every resource:** `ResourceNavigation`, `ResourceSchema`, `ResourceReads`, `ResourceAuthorization`, `ResourceActions`.
- **Only where it applies,** behind an accessor that returns an `Option`: `ResourceWrites`, `ResourceExports`, `ResourceImports`, `ResourceGlobalSearch`, `ResourceTenancy`, `ResourceActivityLog`, `ResourceDiscussions`.

A handler, a boot check or a test helper asks for the one that it needs, as `resource.reads().view_record(..)`, and treats `None` as a feature that the resource doesn't have. A record crosses a capability as an `ErasedRecord`, whose downcast names the resource and both types when it fails. A plugin reads another's resource through `ResourceIdentity` alone.

A method joins the trait of its concern in three places: `capabilities.rs`, the trait's impl under `rust/halogen/src/resource/declared/`, and `rust/halogen/src/store/resource.rs`, which implements the same traits for a store. `resource/additions.rs` then hands it to the resource that it wraps. A separate concern is a trait with its accessor in `ResourceCapabilities`, which `delegated` in `rust/halogen-macros/src/resource/resource_impl.rs` forwards, exported from `resource/mod.rs` and `macro_support`.

A name that generated code alone calls is exported from `macro_support`, never from a public module. `ResourceIdentity` takes a method only when a host or a plugin asks for it.

## What the macro writes

`rust/halogen-macros/src/resource/mod.rs` reads the `impl`, and each feature has an emitter beside it:

| Emitters | Generate |
|---|---|
| `schema.rs`, `infolist.rs`, `projection.rs`, `labels.rs`, `navigation.rs` | What a page shows of the resource, and the attributes that it sends |
| `query.rs`, `list.rs`, `search.rs`, `conditions.rs`, `relation_filters.rs`, `finders.rs`, `global_search.rs` | The reads, all from the scoped query |
| `saving.rs`, `writes.rs`, `has_many.rs`, `validation.rs`, `version.rs`, `transactions.rs`, `changes.rs` | The write path, one model setter per column, so that the model's hooks and events run |
| `actions.rs`, `bulk.rs`, `notify.rs`, `export.rs` | The runs, and the export's jobs and callbacks, which need a concrete type |
| `tenancy.rs`, `nesting.rs`, `soft_deleting.rs` | What narrows every query |
| `doctor.rs`, `exposure.rs` | What `halogen:doctor` inspects, and what the HTTP API and MCP may reach |

- **Generate only what needs the type.** Logic that is the same for every model is a generic function in `rust/halogen/src/resource/`, such as `list.rs`'s pages and `conditions.rs`'s filters, with unit tests of its own. The emitter calls it.
- **`halogen::macro_support`** holds everything that generated code names. Nothing there is for an application, and no public doc links it.
- **Spans.** An error about a declaration points at the argument or the method (`quote_spanned!`), and a trait bound explains itself with `#[diagnostic::on_unimplemented]`.
- Unit-test an emitter's decision beside it. What the generated code does is tested against a database, in The Forge.

## Reads

- **One query.** A list, a record, the matching keys of a bulk run, an export, a relationship's options and a global search all start from the tenant's scope, then the resource's `query`, then the trash's. `PostResource::scoped_query(&user)` gives it to a badge, a widget or a page's props.
- **Projection.** A page receives the route key, `$title`, `$cells` and the attributes that its columns, fields or entries show, and never a password (D11). `without_projection` sends the whole record.
- **A column that the user doesn't see** takes its sort, its search, its group and its query builder constraint with it, in the global search too. Which records match would otherwise tell its value.
- **Global search** is on with `globally_searchable_attributes = [Post::title, (Post::user, User::name)]`. It uses the table's search mode, and the full-text index only when its own text columns are exactly the index's (`GlobalSearch::full_text_columns`).
- **A route key** is parsed as the model's key type, and one that doesn't parse is a `404`.

## Authorization

The policy answers `view_any`, `view` (or `update` when it has no `view`), `create`, `update`, `delete`, and for a resource with soft deletes `restore` and `force_delete`. `export` falls back to `view_any`, `import` to `create`, and `share_views` to nobody.

- A nested operation asks the parent's `view` first.
- A relation manager, an option form and a has-many repeater ask the related resource's policy and use its write path.
- A queued job asks again, for the panel, the tenant and each record.
- `fn ai` and `fn api` open the resource beyond the panel's pages: reads to AI and nothing to the HTTP API until the resource says more (D49). Neither widens what the policy allows.

## Queued work

A `Queueable` can't be generic, so the macros write the jobs in the host's crate, over its user model, which the queue stores by its key: `#[derive(halogen::DatabaseNotificationStore)]` writes the queued actions' `{Store}QueuedRun` with its `Finished` callback, for every resource, manager and page of the panel, a plugin's generic ones included, and `#[halogen::resource]` the export's plan, chunks and callback.

- **`Workplace`** (`rust/halogen/src/workplace.rs`) carries the panel, the tenant and the write's origin. A job enters it first, then validates and authorizes as a request does.
- **An export** freezes the keys of its records in a plan before it queues the batch, within `PLAN_TIMEOUT` (`export/queued.rs`), so that the file holds each record once.
- **An import** is a durable workflow, which `#[halogen::resource]` generates with the resource (`rust/halogen-macros/src/import.rs`).
- **A queued action's run** (`action/queued.rs`) holds its action's `queue`, its `timeout`, which Halogen applies around the run since laravel-rust gives a job's timeout by its type alone (laravel/rust-framework#1292), and the cache lock of `without_overlapping`, which the batch's callback releases.
- A feature with queued work ships its assertion in `halogen::testing` in the same change (D35).

## Realtime

The panel's listeners hear `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan` once the write commits, and broadcast the keys of the record and of its writer. The module doc of `rust/halogen/src/broadcast.rs` names each channel and who may join it.

A write outside the write path sends no event, so no open page, activity log or undo learns of it. That is one more reason to have one path.

## Records from elsewhere

- **A record store** (`rust/halogen/src/store/`) backs a whole resource over files or an API, with the same pages and policy.
- **A `TableSource`** (`rust/halogen/src/table/source.rs`) gives a page's table rows that derive `halogen::Row`. It declares what it can sort, search and filter, and the boot refuses a table that asks for more. The query that it receives holds only what the table offers, ordered by the row's key last.
