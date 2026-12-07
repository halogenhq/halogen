---
name: halogen
description: Builds Halogen admin panels for Laravel for Rust and ports Filament PHP code to Halogen's Rust - resources and their pages, forms with layouts, conditions and live fields, relationship selects and their option forms, repeaters and builders, file uploads and images, rich and Markdown editors with custom blocks, mentions and merge tags, tables with search, multi-level sorting, grouping, tabs, pagination modes and saved views, filters with custom forms and the query builder, tables over other data sources, infolists, actions and their outcomes, exports and imports, dashboards and widgets, custom fields and pages, the panel's renderer, colors, theme, icons, time zones and translated labels, and panel tests. Use when adding or changing a resource, field, repeater, builder, upload, editor, layout, column, filter, tab, group, saved view, entry, action, export, import, relation manager, dashboard, widget, page, custom component, theme or panel test, or when porting a Filament panel.
---

# Halogen

Halogen is an admin panel for Laravel for Rust in the spirit of Filament. A resource is an `impl` block under `#[halogen::resource]`, whose fluent builders take the model's typed columns. The builders produce a versioned schema, and a renderer draws that schema in the browser as a single-page app. The panel names its renderer as a type, `.renderer::<React>()`, from the `halogen-react` crate, which embeds the prebuilt React bundle and serves it from the application's own binary. A resource therefore needs no frontend code from the application.

Mistakes surface at three levels, the earliest first:

1. The compiler rejects most of them: a column of another model, a builder that doesn't suit its column's type, an action of a different resource, a file field's names on the wrong kind of column.
2. The panel's boot check catches what the types can't express, such as a panel without a renderer, a file field where nothing takes uploads or a tab that names a method the resource lacks. It runs before any page is served and reports every problem at once.
3. `laravel halogen:doctor` compares the database and the configuration with the panel.

## 1. Read the installed docs first

The `halogen` crate carries its Markdown docs, written for the very version that the project's `Cargo.lock` resolves. Never infer an API from Filament or recall one from memory: read the page, then the rustdoc in the same crate source. This script prints the docs' directory:

```sh
.agents/skills/halogen/scripts/docs-path.sh
```

| Topic | Page |
|---|---|
| Adding `halogen` and `halogen-react`, `halogen:install` and its options, a first resource, the generators and their templates | `installation.md` |
| Resources: the model and its policy, the pages, record and nested pages, simple, configured and clustered resources, records' titles and pages' headings, soft deletes, query scopes, hooks, changes to the form's data, locked forms, the form's sticky buttons and autosave, redirects and toasts after a save, links that fill the create page, View pages, widgets on a resource's pages, relation managers and their pickers, exports and imports with their dialogs and abilities | `resources.md` |
| Form fields and their validation; pickers, sliders and code editors; selects with their options, option forms and trees; values filled on create; file uploads and images; the rich editor with its toolbar, custom blocks, mentions, merge tags and rendering; the Markdown editor and its attachments; repeaters and builders, with their table, grid and simple modes, start items, item actions, reordering by drag or keyboard, distinct values and block options; tags and key-value pairs; layouts and the form's width; sections that save on their own; conditions and live fields | `fields.md` |
| Table columns and their look; search, column searches and search methods; sorting over several levels; grouping; tabs; pagination, cursor pages and infinite scroll; client-side tables; wide tables and cards; rows, their keyboard and selection; polling; each user's remembered query and column layout | `columns.md` |
| Table filters: ternary, select, date and query filters, custom filter forms, the query builder, the filters' layout and form, deferred filters, the active filters' chips, and the query that the list applied | `filters.md` |
| Record, resource, bulk, page, user menu, form and URL actions: where each shows, its modal and uploads, key bindings, results, each record's outcome, the record as the user saw it, and downloads | `actions.md` |
| Entries on View pages and in forms: their content, look, visibility and actions | `entries.md` |
| The panel: its renderer, branding and colors, the custom theme and icons, navigation and clusters, layout, languages and the application's catalogs, time zones, auth pages, transactions and the files disk, the exports' retention, dashboards with their filters, widgets (stats, charts, tables) and where they load, schema pages, notifications, saved views | `panel.md` |
| Plugins and asset modules; custom fields, columns, entries, widgets and pages, written for the panel's renderer or as custom elements that every renderer hosts; render hooks; a rich editor's plugins | `plugins.md` |
| What a renderer is, the bundle it serves and the contract it keeps | `renderers.md` |
| What the panel guards, such as uploads, exports and imports, and what stays the application's job | `security.md` |
| Feature tests; groups, custom filters, the query builder and saved views in tests; tables from other sources; exports and imports in tests; the boot check, smoke tests and schema snapshots | `testing.md` |
| Deploying, pruning uploads and old export files, and checking a release with `halogen:doctor` | `deployment.md` |
| Upgrading Halogen | `upgrade.md` |
| The supported Rust and Laravel for Rust versions, and the schema's version | `version-support.md` |
| How Halogen compares with Filament | `positioning.md` |
| Contributing to Halogen itself | `contributing.md` |

Models, queries, validation, policies and tests are the framework's own topics: for them, load the `writing-laravel-rust-apps` skill and read the framework's docs.

## 2. From Filament to Halogen

Halogen keeps Filament's names and writes them the Rust way. Port what the PHP means rather than how it is spelled:

- **Columns are typed.** Fields, columns, filters, groups, entries, and export and import columns take a column of the model, such as `Post::title`, never a string, and so does a resource's `record_title_attribute`. Every model with a resource needs one `halogen::columns!(Post);` line after its `#[model]` struct. A builder that doesn't suit its column's type, such as a `Toggle` on a `String` or a `NumberConstraint` on text, fails to compile.
- **Lists are tuples,** so that one list holds components of different types: `form.components((TextInput::new(Post::title), Toggle::new(Post::published)))`. A list of one component is `(component,)`. Where every element has one type, such as tabs or sorts, an array works too.
- **Resources, actions, dashboards, widgets, plugins and the renderer are types,** never strings or instances: the panel takes `.resource::<PostResource>()`, `.dashboard::<AdminDashboard>()`, `.plugin::<Redirects>()` and `.renderer::<React>()`, and an action is a type that implements `halogen::Action<PostResource>`, which the resource's lists and the tests name as `Publish`.
- **Enums describe themselves.** An enum's derives give it labels, colors, icons and descriptions, which builders take as `Stage::options()`, `Stage::colors()` and their siblings.
- **The policy guards everything.** A resource must name its `policy`, which every page, write, option, option form, upload, export, import, action and saved view consults. Filament's `canCreate()` and its siblings are the policy's `create` and its siblings.
- **The server has the last word.** A condition such as `visible_when` runs in the browser and again on the server, which validates and writes only the fields that the page shows the user. A live field's hook runs only on the server. A value that the user may not choose, such as a post's author, is set by the server through `Hidden::fill_on_create`. Colors, tooltips and icons that depend on a record are closures that the server runs for each row, and an uploaded file comes back as a token that only the place it was uploaded for accepts.
- **A query that no column holds is a named method.** A tab, a sort, a search, a ternary filter or a query filter that needs more than a column's value names a method of the resource: `Tab::query("scheduled")` runs `#[tab("scheduled")]`, `Sort::using(..)` runs `#[sort(..)]`, `search_using(..)` runs `#[search(..)]`, `TernaryFilter::query(..)` runs `#[ternary(..)]` and `QueryFilter::new(..)` runs `#[filter(..)]`. The boot check fails on a name without its method, and on a method that nothing names.
- **The list's query lives in its URL.** Search, column searches, filters, sort, group, tab and page travel in the query string (`search`, `search_columns[email]`, `filter[stage]`, `sort=-published_at,title`, `group=stage`, `tab=pending`, `page`, `per_page`), and the server keeps only what the table offers, so any list link can be shared.
- **Constructors are `new` and getters have no `get`,** and a condition is a typed expression rather than a closure over `$get`.

When a Filament feature is in neither these tables nor the docs, Halogen may not have it. Say so plainly, instead of inventing an API or working around the gap.

### Resources and pages

| Filament 6 | Halogen |
|---|---|
| `protected static ?string $model = Post::class;`, `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel` | `#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title, navigation_icon = Icon::Newspaper, navigation_group = Desk::Newsroom, navigation_sort = 1, slug = "articles", model_label = "article")]` on `impl PostResource` |
| `getRecordTitle(?Model $record)` | `fn record_title(record: &Post) -> String`, which the panel sends with each record as `$title` and names it by in headings, breadcrumbs, toasts and pickers |
| A resource page's `getTitle()`, `getHeading()`, `getSubheading()` and `getBreadcrumb()` | The resource's `fn page_heading(user: &User, page: HeadingPage) -> PageHeading`, which may be `async`, for `HeadingPage::Index`, `Create`, `Edit(record)` or `View(record)`; each of its `title`, `heading`, `subheading` and `breadcrumb` replaces its default when set |
| `php artisan make:filament-resource Tag --simple`, whose `ManageRecords` page creates and edits in modals | `#[halogen::resource(.., simple)]`, which `laravel make:halogen-resource Tag --simple` writes: the list opens its create and edit modal at `?create=1` and `?edit={key}`, its saves keep the version check, and the resource has no create or edit page |
| `$cluster = SettingsCluster::class` on a resource or page, and `php artisan make:filament-cluster Settings` | `#[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)] pub struct WebsiteCluster;`, which `laravel make:halogen-cluster Website` writes, and `cluster = WebsiteCluster` in the resource's or schema page's attribute. The members live under `/admin/website`, start their breadcrumbs with the cluster's and share its sub-navigation, and the cluster's one navigation item stands for them |
| `OrderResource::make('archived')` with a `ResourceConfiguration`, and `getUrl(configuration: 'archived')` | `.configured_resource(PostResource::with(config))` on the panel, each registration with its own slug, labels, scope and pages, and `PostResource::url_for(config, page)` |
| `getEloquentQuery()` | `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, which scopes every read and write |
| `getRelations()` | `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`, as `managers.add::<CommentsRelationManager>()` |
| The pages' `beforeCreate()`, `afterCreate()`, `beforeSave()` and `afterSave()`, and `DeleteAction`'s `before()` and `after()` | The resource's `before_create(user)`, `after_create(record, user)`, `before_save(record, user)`, `after_save(record, user)`, `before_delete(record, user)` and `after_delete(record, user)`; a bulk delete runs the delete hooks too |
| `mutateFormDataBeforeCreate(array $data)`, `mutateFormDataBeforeSave`, `mutateFormDataBeforeFill` | `fn mutate_before_create(data: &mut FormData<Post>, user: &User) -> laravel::Result<()>`, `mutate_before_save(data, record, user)` and `mutate_before_fill(data, record, user)`, which read through `data.get(Post::title)` and write through `data.set(Post::title, ..)` |
| `$panel->resourceCreatePageRedirect('index')`, `resourceEditPageRedirect('view')` | `.resource_create_page_redirect(RedirectPage::Index)`, `.resource_edit_page_redirect(RedirectPage::View)` |
| A page's `getRedirectUrl()` | The resource's `fn create_page_redirect(post: &Post) -> ResourcePage<'_, i64>` and `fn edit_page_redirect`, each returning a page such as `ResourcePage::Index` |
| `getCreatedNotification()`, `getSavedNotification()` | The resource's `fn created_notification(post: &Post) -> Option<Notification>` and `fn saved_notification`. Without them, the toast names the model and the record's title, as "Post saved", with a View link |
| `EditRecord::stickyFormActions()` | Halogen's default: the create and edit forms keep Save and Cancel in a bar at the bottom of the window, and ⌘S or Ctrl+S saves. `#[halogen::resource(.., without_sticky_form_actions)]` moves them below the form, and `autosave = Duration::from_secs(5)` saves the edit page by itself after a pause |
| A create page URL that fills the form, `CreateAction::make()->fillForm([...])` | `CommentResource::create_url_with(\|data\| data.set(Comment::post_id, post.id))`, which writes `?fill[post_id]=..`; a value for a field that the user may not see or change is ignored |
| A custom `Page` with a form (`InteractsWithForms`), its `getTitle()` and `getSubheading()`, `getHeaderWidgets()` and `getFooterWidgets()`, a table (`InteractsWithTable`), and an `ActionGroup` in `getHeaderActions()` | A schema page: `#[halogen::page(policy = AdminPolicy::view_settings)]` on an `impl SettingsPage` with `components`, `mount` and `submit`. `authorize_submit(user)` lets only some of the users who open it save it, and shows the others the form read-only under the denial's message; `title(user, data)` and `subheading(user, data)` word its heading; `header_widgets` and `footer_widgets` take widgets; `table()` returns a `PageTable::resource(TableWidget::<CommentResource>::new())` or a `PageTable::source(source, table)` under the form; `header_actions` takes `PageAction`s and `PageActionGroup`s. `SettingsPage::url()` is its URL. `laravel make:halogen-page Settings --form` writes one that saves its data, and `--read-only` one that shows it |
| A custom `Page` with its own Blade or Livewire view, its query string parameters, its Livewire methods, and its `getHeaderActions()` | A `CustomPage`: the application's asset module registers its component, which receives the typed `Props` that `props(user, query)` computes from the page's typed `Query`, a `laravel::http::Query` of a `#[laravel::query]` struct, and which a partial reload of `props` computes again alone. Its `handlers` list `PageHandler`s, typed POST requests at `{page}/{NAME}` with a validated `Input` and a JSON `Output`, under the page's `authorize`, their own, and the page's `transaction`; `MoveMeetup::url()` is the URL that the component posts to. Its `header_actions` lists `PageAction`s, the types that a schema page's header takes, which the panel authorizes and runs on the server. `laravel make:halogen-page Calendar --custom` writes one |
| `getHeaderWidgets()` and `getFooterWidgets()` on a resource's List, Edit or View page | The resource's `fn header_widgets(widgets: Widgets<User>) -> Widgets<User>` and `fn footer_widgets`, above and below its list and record pages. A widget shows on all three unless `add_with::<PostsPerWeek>(\|widget\| widget.on(WidgetPage::Index))` places it on one; the others neither show it nor compute its data |

### Forms

| Filament 6 | Halogen |
|---|---|
| `public static function form(Schema $schema): Schema` | `fn form(form: Form<Post>) -> Form<Post>` |
| `public static function infolist(Schema $schema): Schema` | `fn infolist(infolist: Infolist<Post>) -> Infolist<Post>`, with entries such as `TextEntry::new(Post::title)` |
| `TextInput::make('title')` | `TextInput::new(Post::title)` |
| `->maxLength(255)`, `->hiddenOn(Operation::Edit)` | `.max_length(255)`, `.hidden_on(Operation::Edit)` |
| `->components([...])`, `->schema([...])` | `.components((...))`, `.schema((...))`, each taking a tuple |
| `Select::make('user_id')->relationship('user', 'name')` | `Select::relationship(Post::user_id, User::name)` |
| `->createOptionForm([...])`, `->editOptionForm([...])` on a relationship select | `.create_option_form()` and `.edit_option_form()`, which open the related resource's own form in a modal, under that resource's policy, validation and write path, and select the saved record |
| A tree select plugin over a nested model | `Select::tree(Category::parent_id, Category::name, Category::parent_id)`: the foreign key, the related title and the related parent column. `ignore_record()` keeps out the edited record and those under it, and the server enforces it |
| `Select::make('stage')->options(Stage::class)` | `Select::new(Post::stage).enum_options()`, when the enum derives `halogen::HasLabel` and `halogen::HasOptions` |
| An enum that implements `HasColor`, `HasIcon` and `HasDescription` | `#[derive(halogen::HasColor, halogen::HasIcon, halogen::HasDescription)]`, with `#[color(Success)]`, `#[icon(CircleCheck)]` and `#[description("..")]` on each variant, which builders take as `.colors(Stage::colors())`, `.icons(Stage::icons())` and `.descriptions(Visibility::descriptions())` |
| `DatePicker::make(..)->native(false)` | Halogen's default: the pickers draw their own calendar and time input, and `.native()` switches to the browser's. `DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` picks a range into two columns |
| `Slider::make('rating')`, `CodeEditor::make('data')->language(Language::Json)` | `Slider::new(column).max_value(50).step(5)` on a number column, whose bounds the server checks; `CodeEditor::new(Settings::structured_data).language(Language::Json)`, which loads its editor from a chunk of its own and has the server refuse text that isn't JSON |
| `ColorPicker::make('color')->swatches([...])` | `ColorPicker::new(Category::color).swatches(["#1d4ed8", ..])` |
| `Hidden::make('user_id')->default(auth()->id())` plus a check on the server | `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)`, which the server writes on create, whatever the input holds |
| `->visible(fn (Get $get): bool => $get('published'))` | `.visible_when(field(Post::published).is_true())` |
| `->visible(fn (Get $get): bool => $get('reserved_seats') >= $get('capacity'))` | `.visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))`, beside the operators `eq`, `is_in`, `filled`, `blank`, `gt`, `lt`, `contains`, `starts_with`, `count_gt`, `and`, `or` and `not` |
| `->live()->afterStateUpdated(fn (Set $set, $state) => $set('capacity', ...))` | `.after_state_updated(fill_capacity)`, where `async fn fill_capacity(state: &mut FormState<Meetup>, user: &User) -> laravel::Result<()>` runs on the server: it reads with `state.get(Meetup::venue_id)`, writes with `state.set(Meetup::capacity, ..)`, and reshapes other fields with `set_options`, `set_hidden`, `set_required` and `set_disabled` |
| `->live(onBlur: true)`, `->live(debounce: 500)` | `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))` |
| `->hintAction(..)`, `->prefixAction(..)`, `->suffixAction(Action::make('regenerate')->action(fn (Set $set) => $set('api_token', Str::random(40))))`, `Actions::make([...])` | `.hint_action::<A>()`, `.prefix_action::<A>()`, `.suffix_action::<RegenerateApiToken>()` and `halogen::form::Actions::new().add::<A>()`. The `handle` of `impl FormAction<User> for RegenerateApiToken` changes the unsaved form through `state.set(User::api_token, ..)`, and saving the form writes the value |
| `Flex::make([...])->from('xl')`, `FusedGroup::make([...])` | `Flex::new().from(Breakpoint::Xl).schema((..))`, in which a `Section` or `Group` marked `without_grow()` holds an aside at its own width; `FusedGroup::new("Postal code and city").columns(3).schema((..))` |
| A page's `$maxContentWidth` for a short form | `form.max_width(Width::FourExtraLarge)`; otherwise a form fills the content width, and `form.table_of_contents()` lists the headings of its sections |
| `Section::make()->footerActions([Action::make('save')->action(fn ($livewire, $component) => $livewire->saveFormComponentOnly($component))])` | `Section::new("Password").footer_actions([SaveSectionAction])` |
| `__('newsroom.headline')` as a label | `.label(Newsroom::Title)`, a key of the application's catalog: an enum that derives `halogen::i18n::Catalog`, registered with `Panel::catalog::<Newsroom>()`, whose every locale the boot checks |
| A custom field with its own view, or a `JsField` that a JavaScript framework renders | A type implementing `CustomField`, with its `COMPONENT` name and typed `Props`, built as `MapPicker::new(Venue::location, props)`. The application's asset module registers the control, either as a component of the panel's renderer with `registerHalogenComponent` or as a standard custom element, which every renderer hosts, with `registerHalogenElement`. `laravel make:halogen-component MapPicker` writes one, and `--element` writes the custom element. `CustomColumn`, `CustomEntry` and `CustomWidget` work alike |

### Repeaters, builders and other lists

A repeater or a builder writes a JSON list of items, or the related records of a `#[has_many]` relation. Its items take every field type, files, relationship selects and `options_from` included, each named by its path in the form, such as `speakers.headshot`, and each under its own `visible_to` and `editable_by`. A few fields need a form of their own and fail the boot in an item: one that is `unique` or live, a form action, a select with an option form, a has-many repeater, and item conditions that read one another in a cycle.

| Filament 6 | Halogen |
|---|---|
| `Repeater::make('members')->schema([...])` over a JSON column, `->itemLabel(..)`, `->addActionLabel(..)` | `Repeater::new(Meetup::speakers).schema(\|speaker: Form<Speaker>\| speaker.components((..)))`, over a `Json<Vec<Speaker>>` whose struct derives `halogen::Input`, so that the item form's fields take the struct's typed keys (`Speaker::name`); `.item_label(Speaker::name)` and `.add_action_label("Add speaker")`. The server validates each item by its form and reports its errors under its path (`speakers.1.name`). A list past `max_items_for_processing`, 500 unless set, is refused with a `413` before any item is read |
| `Repeater::make('agendaItems')->relationship()->orderColumn('position')` | `Repeater::has_many(Meetup::agenda_items).order_column(AgendaItem::position)`, over a `#[has_many]` relation: the save writes the related records in its transaction, each under the related resource's policy, and deletes those that no item names unless `.without_deleting()`. Without an order column its items keep their keys' order and don't move. Its items are records of their own, so a file field there fails the boot |
| `->table([TableColumn::make('Title')->markAsRequired()])`, `->compact()`, `->simple(TextInput::make('url'))`, `->grid(2)`, `->itemNumbers()`, `->truncateItemLabel(false)` | `.table([TableColumn::new("Title").mark_as_required()])`, one column heading each component of the item form, or the boot fails; `.compact()`; `.simple(TextInput::new(Link::url))`, whose items stay objects of the struct; `.grid(2)`; `.item_numbers()`; and `.without_item_label_truncation()`. This `TableColumn` is `halogen::form::TableColumn`, apart from the infolist's |
| `->reorderable()`, `->reorderableWithDragAndDrop()`, `->reorderableWithButtons()` | Halogen's default: an item drags by its handle and moves from the keyboard (Space or Enter, the arrows, Home, End, Escape), each step announced. `.without_reordering()` turns it off and `.reorderable_with_buttons()` adds up and down buttons. A builder's blocks, a list `FileUpload` with `.reorderable()` and a `TagsInput` with `.reorderable()` move the same way; a `KeyValue`'s pairs are a map and keep no order |
| `->defaultItems(1)`, `->minItems(1)`, `->maxItems(8)` | `.default_items(1)`, `.min_items(1)` and `.max_items(8)`: a form without a value starts with the larger of the first two, so that a modal that needs one item opens with it, and a start past `max_items` fails the boot |
| `->addBetweenAction(..)`, `->addActionAlignment(Alignment::End)`, `->deleteAction(fn (Action $action) => $action->requiresConfirmation())`, `->cloneable()`, `->collapsed()`, `->addable(false)`, `->deletable(false)` | `.add_between()`, `.add_action_alignment(Alignment::End)`, `.requires_delete_confirmation()`, `.cloneable()`, `.collapsible()`, `.collapsed()`, `.without_adding()` and `.without_deleting()`, on a repeater and a builder alike |
| `->extraItemActions([Action::make('sendEmail')->action(..)])` | `.extra_item_actions([ClientAction::copy("Copy email", Speaker::email)])` on a repeater: typed `ClientAction`s of the item struct, which the browser runs on the item's values (`copy`, or `set` from another field). An action on a field that the items lack fails the boot, and a builder's blocks take none |
| `->distinct()`, `->disableOptionsWhenSelectedInSiblingRepeaterItems()` | `.distinct()` on an item field, and `.disable_options_when_selected_in_sibling_repeater_items()` on an item's select, both checked across the items on the server |
| `Builder::make('content')->blocks([Block::make('heading')->schema([...])])` | `Builder::new(Issue::sections).block(IssueSection::heading.icon(Icon::Heading2), \|heading\| heading.components((..)))`, over a `Json<Vec<E>>` of an enum that derives `halogen::Blocks` with `#[serde(tag = "type", content = "data")]`. A block type takes `label`, `icon`, `group` and its own `max_items`, and the builder takes `block_picker_columns`, `block_picker_width`, `searchable`, `block_icons`, `without_block_numbers`, `without_block_label_truncation` and `block_previews` |

### Files and rich content

| Filament 6 | Halogen |
|---|---|
| `FileUpload::make('cover')->image()->disk('local')->directory('covers')->visibility('private')` | `FileUpload::new(Post::cover).image().disk("local").directory("covers")`, on a column that holds a path. A disk named `public` is public and any other private, unless `.visibility(FileVisibility::Public)` says otherwise; a private file's preview and link are signed. Each file uploads as the user picks it and comes back as a token, which only the form, page or action it was uploaded for accepts |
| `->multiple()->maxFiles(10)->reorderable()->appendFiles()->panelLayout('grid')` | A `FileUpload` on a list column, such as `Json<Vec<String>>`, takes several files: `.max_files(10)`, `.min_files(..)`, `.reorderable()`, `.append_files()` and `.panel_layout(PanelLayout::Grid)` |
| `->acceptedFileTypes([...])`, `->minSize(..)`, `->maxSize(2048)`, `->imageAspectRatio('16:9')`, the image dimension rules | `.accepted_file_types(["image/jpeg", "image/png"])`, `.min_size_kb(..)`, `.max_size_kb(2_048)`, `.image_aspect_ratio(AspectRatio::new(16, 9))` and `.image_dimensions(ImageDimensions::new().min_width(640))`, checked against the file's content as it uploads and again on save |
| `->avatar()`, `->imageEditor()`, `->circleCropper()`, `->imageEditorAspectRatioOptions([...])`, `->automaticallyResizeImagesToWidth('1600')` | `.avatar()`, `.image_editor()`, `.circle_cropper()`, `.image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])`, `.automatically_crop_to(..)` and `.automatically_resize_to_width(1600)`; the browser crops, turns and scales the image before it uploads |
| `->downloadable()`, `->openable()`, `->storeFileNamesIn('attachment_file_names')`, `->getUploadedFileNameForStorageUsing(..)` | `.downloadable()`, `.openable()`, `.store_file_names_in(Meetup::slide_names)`, which a `Hidden` field of the same form holds (a `Json<BTreeMap<String, String>>` for a list, an `Option<String>` for one file), and `.file_name_using(\|name\| ..)` |
| A `FileUpload` in an action's `->schema([...])`, on a custom page's form or in a repeater's items | A `FileUpload` on the action's input, as `FileUpload::new(UploadSlidesInput::slides)`, uploads for that action alone, and a schema page's form, the profile's included, takes one as a resource's does. A repeater's items and a builder's blocks over a JSON list upload under the item field's path, such as `speakers.headshot`. A bulk action's modal, a user menu action's and a `Repeater::has_many`'s items take no uploads, so a file field there fails the boot, and a relation manager shows its file fields locked |
| `RichEditor::make('content')->toolbarButtons([['bold', 'italic'], ['h2', 'h3']])`, `->floatingToolbars([...])` | `RichEditor::new(Post::content).toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::H2, RichEditorTool::H3]])`, with `ToolbarButtonGroup::new("Heading", [..])` for a dropdown and `floating_toolbars([(RichEditorNode::Table, &[..][..])])`. On a `Json<Value>` column the editor writes TipTap's JSON instead of HTML; the server sanitizes every save against what the editor declares |
| `->fileAttachmentsDisk('local')->fileAttachmentsDirectory('posts')`, `->resizableImages()`, `->textColors([...])`, `->linkProtocols([...])` | `.file_attachments_disk("local").file_attachments_directory("posts")`, `.file_attachments_accepted_file_types(..)`, `.file_attachments_max_size_kb(..)`, `.resizable_images()`, `.text_colors([TextColor::new(..)])` and `.link_protocols(["webcal"])`; the attached images upload as a file field's do |
| `->customBlocks([MeetupCardBlock::class])`, a `RichContentCustomBlock` | `.custom_block::<MeetupCard>()` with `RichEditorTool::CustomBlocks`, where `MeetupCard` derives `halogen::Input`, `Serialize` and `Deserialize` and implements `halogen::rich_content::CustomBlock`: `ID`, `LABEL`, `icon()`, its `form` and its `render`, which the editor previews and the application renders |
| `->mentions([MentionProvider::make('@')->items(..)])`, `->mergeTags([...])` | `.mentions(Mentions::new(User::name).searchable_columns([User::name, User::email]))`, which searches the records of the mentioned model's resource under its policy, and `.merge_tags(SubscriberTag::options())` with `RichEditorTool::MergeTags` |
| `->plugins([...])` with a TipTap extension | `.plugin::<Callouts>()`, a `RichEditorPlugin` that names the elements, nodes and marks it keeps, whose extensions the asset module registers with `registerHalogenEditorExtensions` |
| `RichContentRenderer::make($post->content)->customBlocks([...])->mergeTags([...])->toHtml()` | `halogen::rich_content::render(&post.content).custom_block::<MeetupCard>().merge_tags(\|tag: SubscriberTag\| ..).file_attachments_disk("local").to_html().await?` |
| `MarkdownEditor::make('body')->fileAttachmentsDirectory('comments')` | `MarkdownEditor::new(Comment::body).toolbar_buttons(&[&[MarkdownEditorTool::Bold], &[MarkdownEditorTool::AttachFiles]]).file_attachments_directory("comments")`: an attached image goes in as `![name](token)`, and the save writes its public URL |

### Tables

| Filament 6 | Halogen |
|---|---|
| `public static function table(Table $table): Table` | `fn table(table: Table<Post>) -> Table<Post>` |
| `TextColumn::make('user.name')` | `TextColumn::relationship(Post::user, User::name)` |
| `->color(fn (Post $record) => ..)`, `->tooltip(fn ..)`, `->description(fn ..)` on a column | `.color_using(..)`, `.tooltip_using(..)`, `.description_using(..)` and `.icon_using(..)`: closures over the record that the server runs for each row, returning typed colors and icons |
| `ColorColumn::make('color')` | `ColorColumn::new(Category::color)` |
| `->columnManagerLayout(ColumnManagerLayout::Modal)`, `->columnManagerColumns(2)` | `.column_manager_layout(ColumnManagerLayout::Modal)`, `.column_manager_columns(2)`. Each user can also pin, move and resize the columns and pick the rows' density, which starts at what `.density(TableDensity::Comfortable)` sets |
| `->stackedOnMobile()` | Halogen's default: below `sm`, every table shows each record as a card, and `.without_stacked_on_mobile()` keeps the rows |
| `Split::make([...])->from('md')`, `Stack::make([...])`, `Panel::make([...])->collapsible()`, `->contentGrid(['md' => 2, 'xl' => 3])` | `.columns_layout((Split::new((..)).from(Breakpoint::Md), ..))` with `Stack::new((..))` and `Panel::new((..)).collapsible()`, and `.content_grid(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })` |
| `->recordActionsPosition(RecordActionsPosition::BeforeColumns)` | `.record_actions_position(RecordActionsPosition::BeforeColumns)`; when a wide table scrolls sideways, its checkboxes, title column and row actions stay in place |
| `->striped()`, `->recordClasses(fn (Comment $record) => ..)` | `.striped()`, and `.record_color(\|comment: &Comment\| ..)`, which returns an `Option<Color>` instead of CSS classes |
| `->selectable()` | `.selectable()`, when record actions read the selection |
| `->recordUrl(null)` | `.without_record_url()` |
| `->poll('10s')` | `.poll(Duration::from_secs(10))`, and `.with_polling_toggle()` puts a switch above the list with which each viewer pauses it, which the browser remembers for them |
| A table whose `->records(fn (..) => ..)` reads an API | A `#[derive(halogen::Row)]` struct with a `#[row(key)]` field, whose fields the columns take as `TextColumn::new(CrawlError::url)`, and a `TableSource<User>` whose `records(&SourceQuery, &User)` reads one `SourcePage` of rows, every sort ending with the key. Its `SORTABLE`, `SEARCHABLE` and `FILTERABLE` say what it can do, and `source_problems::<User, S>(owner, &table)` lists a column, search or filter that claims more. A resource's list, a relation manager and a table widget read a model's query, and no page of the panel shows a source's table, so such a table has no place in the panel |

### Search, sorting, groups and tabs

| Filament 6 | Halogen |
|---|---|
| `->searchable()` on columns, a search of columns that the table doesn't show, `->splitSearchTerms(false)` | `.searchable()` on a column, `Table::searchable((Post::id, Post::slug))` for model columns that no column shows, and `.split_search_terms(false)`; `TextColumn::computed("name", ..).searchable_by([Subscriber::first_name])` searches the columns that a computed value comes from |
| `TextColumn::make('email')->searchable(isIndividual: true, isGlobal: false)`, `->searchPlaceholder(..)`, `->searchDebounce('750ms')`, `->searchOnBlur()` | `.searchable_individually()` and `.without_global_search()` on a column, read from `search_columns[email]`; `.search_placeholder(..)`, `.search_debounce(Duration::from_millis(750))` (500 ms unless set) and `.search_on_blur()` on the table, whose placeholder names the searched columns unless set |
| `->searchUsing(fn (Builder $query, string $search) => ..)` | `.search_using("full_text")` with a `#[search("full_text")] fn full_text(query: Builder<Post>, user: &User, search: &str) -> Builder<Post>` method in the resource, such as a full-text index |
| `->defaultSort(..)` on several columns, `->sortable(query: fn (..) => ..)`, the user's sort by several columns | `.default_sort_by([Sort::asc(Post::stage), Sort::desc(Post::published_at)])`, and `Sort::using("next_occurrence", SortDirection::Asc)` with a `#[sort("next_occurrence")] fn next_occurrence(query: Builder<Meetup>, direction: Direction) -> Builder<Meetup>` method for an order that no column holds. The user sorts by up to five levels, `sort=-published_at,title`, and the server drops a level that the table doesn't offer |
| `->groups([Group::make('stage')->collapsible()])`, `Group::make('created_at')->date()`, `->defaultGroup('stage')` | `.groups((Group::new(Post::stage).labels(Stage::options()).collapsible(), Group::date(Post::published_at)))`, a tuple to mix column types, and `.default_group(Group::date(Post::published_at).descending())`. The server orders by the group before the sort, so that a group's rows stay together across pages, and each page carries its groups' headings; the user picks one as `group=stage`, and an empty `group=` lists the records ungrouped. `labels` orders the groups as the labels are, and `descending` runs them from the highest value down |
| `Tab::make()->modifyQueryUsing(..)->badge(..)->badgeColor(..)`, `getDefaultActiveTab()` | `.tabs([Tab::new("needs_review").filter(Post::stage, Stage::InReview).constraint(Post::reviewer_id, Is::Null), Tab::new("scheduled").query("scheduled")])`, the second with a `#[tab("scheduled")]` method; `.badge_count()`, `.badge_color(Color::Warning)`, `.icon(..)`, and `Table::default_tab("scheduled")` |

### Pages, selection and remembered lists

| Filament 6 | Halogen |
|---|---|
| `->paginated([10, 25, 50])`, `->defaultPaginationPageOption(25)`, `->paginated([10, 25, 'all'])`, `->paginated(false)`, `->extremePaginationLinks()` | `.paginated([10, 25, 50])`, `.default_pagination_page_option(25)`, `.all_pagination_page_option()`, whose page holds at most the selection cap, `.without_pagination()` for a table whose records stay few, and `.extreme_pagination_links()` |
| `->paginationMode(PaginationMode::Simple)`, `PaginationMode::Cursor` | `.simple_paginate()` and `.cursor_paginate()`, neither of which counts the records. A cursor holds the sorted columns' values, so a cursor-paginated table sorts only by columns that never hold null, and the boot refuses one that sorts through a method, groups by a nullable column or orders its groups by labels. `.infinite_scroll()` pages by cursor and loads the next page as the list's end scrolls into view |
| A bounded table sorted and searched in the browser | `.client_side()`, which sends every record at once and sorts and searches them with no request; its filters and tabs still ask the server. The boot refuses a client-side table with a group, a sort or search through a method, or a selection cap above its row cap |
| `->maxSelectableRecords(..)`, `->selectCurrentPageOnly()`, selecting every record | `.max_selectable_records(..)`, 1,000 unless set, and `.select_current_page_only()`; shift-click on the checkboxes selects a range, and selecting every matching record sends the list's query with the records unchecked since, which the server honours under the selection cap |
| `->persistSearchInSession()`, `->persistFiltersInSession()`, `->persistSortInSession()` | Halogen's default: the browser remembers each user's last query of each list until logout, and `.without_query_persistence()` remembers none |
| Saved table views from a plugin | `Panel::saved_views::<SavedView>()`, with `#[halogen::saved_view(user = User)]` on the model that `halogen:install --saved-views` writes with its migration. From a list's Views menu each user saves its query and column layout under a name, renames, updates or deletes their views and marks one as the default, which a visit without a query applies. Sharing a view with the team takes the resource policy's optional `share_views(user)`; others apply a shared view or copy it, and only its owner changes it. `Table::without_saved_views()` keeps a list without the menu |

### Filters

| Filament 6 | Halogen |
|---|---|
| `TernaryFilter::make('published')`, `TernaryFilter::make('has_comments')->queries(..)` | `TernaryFilter::new(Post::published)`, with `.placeholder(..)`, `.true_label(..)` and `.false_label(..)`, and `TernaryFilter::query("has_comments")` with a `#[ternary("has_comments")] fn has_comments(query: Builder<Post>, user: &User, value: Option<bool>) -> Builder<Post>` method |
| `SelectFilter::make('user')->relationship('user', 'name')`, `->multiple()` | `SelectFilter::relationship(Post::user, User::name)`, and `.multiple()`, `.preload()`, `.searchable()` and `.has_empty_option()`; `SelectFilter::new(Post::stage).options(Stage::options())` for a column's values |
| A date range filter built from `Filter::make('created_at')->schema([DatePicker::make('from'), ..])` | `DateFilter::new(Subscriber::created_at)`, a range on one calendar with presets, and `.time()` for a time at each end |
| `Filter::make('mine')->query(fn (Builder $query) => ...)` | `QueryFilter::new("mine")`, with `#[filter("mine")] fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` in the resource, and `.toggle()` and `.default()` |
| `Filter::make('reading_time')->schema([...])->query(fn (Builder $query, array $data) => ..)->indicateUsing(..)` | `QueryFilter::new("reading_time").schema(\|form: Form<ReadingTime>\| ..)`, over a struct that derives `halogen::Input`, whose `#[filter("reading_time")]` method receives `&ReadingTime` once the form's rules accept it, and `.indicators(\|input: &ReadingTime\| ..)`, which returns the chips as `Indicator::new(..).removing(ReadingTime::min)` |
| `QueryBuilder::make()->constraints([TextConstraint::make('email'), ..])` | `QueryBuilder::new().constraints((TextConstraint::new(Subscriber::email), SelectConstraint::new(..).options(..), DateConstraint::new(..), NumberConstraint::new(..), BooleanConstraint::new(..), RelationshipConstraint::new(..)))`, whose operators follow the column's type. The rules travel as `filter[builder][..]` with "or" blocks, and the server drops a tree that names anything the builder lacks or passes `max_rules` (100) or `max_depth` (5) |
| `->filtersLayout(FiltersLayout::AboveContent)`, `->filtersFormColumns(3)` | `.filters_layout(FiltersLayout::AboveContent)`, or `Dropdown`, `Modal`, `AboveContentCollapsible`, `BelowContent`, `BeforeContent`, `AfterContent`, `BeforeContentCollapsible` and `AfterContentCollapsible`, and `.filters_form_columns(Breakpoints { sm: Some(2), lg: Some(3), ..Breakpoints::default() })`. Below `md` every layout becomes a Filters button that opens a sheet |
| `->deferFilters()`, `->filtersFormSchema(fn (array $filters) => [...])`, `->filtersFormWidth(..)`, `Filter::make(..)->alwaysOn()` | Filters wait for Apply in the dropdown and modal layouts, which `.without_deferred_filters()` turns off and `.defer_filters()` turns on for the layouts beside the list; `.filters_form_schema((FiltersGrid::new(2).filters(["stage", "user"]), FiltersSection::new("Audience").filters([..])))`, `.filters_form_width(..)` and `.filters_form_max_height(..)`; `.always_on()` on a filter, beside an "Add filter" menu for the others |

### Exports and imports

| Filament 6 | Halogen |
|---|---|
| `ExportAction::make()->exporter(PostExporter::class)` in the list's header | The resource's `fn export(action: ExportAction<Post>) -> ExportAction<Post>`, which the list's header shows unless `add_export()` places it in `index_header_actions` or `toolbar_actions`. It writes the table's columns as the user sees them, and its dialog lets the user check columns, pick a format and see how many records the file holds. `laravel make:halogen-exporter Post` writes one |
| `ExportColumn::make('canonical_url')->label(..)`, `ExportColumn::make('tags.name')`, `->counts('comments')`, `->state(fn ..)`, `->formatStateUsing(fn ..)`, `->prefix()`, `->suffix()`, `->limit()` | `.columns((ExportColumn::new(Post::canonical_url).label("Original URL"), ExportColumn::relationship(Post::tags, Tag::name).separator("; ")))`, `ExportColumn::count(Post::comments)`, `.state(\|post: &Post\| ..)`, `.format(\|stage: Stage\| ..)`, `.prefix(..)`, `.suffix(..)` and `.limit(n)` |
| `->formats([ExportFormat::Xlsx, ExportFormat::Csv])`, `->enableVisibilityByDefault` and the column selection's defaults | `.formats([ExportFormat::Xlsx, ExportFormat::Csv])`, the first chosen until the user picks another, and `.without_default_selection()`. A CSV file streams up to `max_rows`; a larger list, `queued()` or a workbook runs over a queue batch and notifies the user, which needs the panel's `database_notifications` |
| `ExportBulkAction::make()` | `actions.add::<ExportBulkAction>()` in `toolbar_actions`, the same dialog over the selected records |
| `ImportAction::make()->importer(PostImporter::class)` | The resource's `fn import(action: ImportAction<Post>) -> ImportAction<Post>`. It reads a CSV file, whatever its separator and encoding, or an Excel workbook's first sheet, and writes each row through the resource's form, rules, policy, scope and hooks, over a queue batch. `laravel make:halogen-importer Post` writes one |
| `ImportColumn::make('email')->requiredMapping()->guess([...])->castStateUsing(fn ..)->example(..)`, `ImportColumn::make('category')->relationship(resolveUsing: 'name')` | `.columns([ImportColumn::new(Subscriber::email).required_mapping().guess(["E-mail"]).example("ann@example.com")])`, `.cast(\|cell\| ..)`, `.ignore_blank_state()`, `.separator(..)`, `.sensitive()`, and `ImportColumn::relationship(Post::category_id, Category::name).fallback("News")` |
| An importer's `resolveRecord()` | `.resolve_record(Post::canonical_url)`, which updates the record that holds the row's value or creates one; `.update_only()` creates none, `.fill_on_create(Subscriber::source, "import")` sets a column on the records it creates, and `.header_offset(n)` skips rows above the header |
| An importer's example CSV | Each column's `.example(..)` fills the dialog's "Download example CSV", at `{panel}/{resource}/import/example` |
| Authorizing who may export or import a resource's records | The policy's optional `export(user)` and `import(user)`, asked through `ResourceAbility::Export` and `Import`. An export needs `view_any` and then `export`, which allows when the policy has none; an import asks `import`, or else `create`, or `view_any` for an `update_only()` import. The list leaves out the buttons for a user whom the ability refuses, and the panel asks again on every request and in every job |
| Pruning old export and import files | `Panel::exports_retention(2.days())`, a week unless set; an expired file's link answers `410` with a page that says so, and `halogen:prune` deletes the files |

### Infolists

| Filament 6 | Halogen |
|---|---|
| `TextEntry::make('content')->html()`, `->markdown()` | `TextEntry::new(Post::content).html()` and `.markdown()`, which the server sanitizes |
| `->visible(fn (Post $record) => ..)` on an entry | `.visible(\|post\| ..)` or `.visible_to(PostPolicy::view_fee)`; a hidden entry never reaches the page, and neither does its value |
| `TextEntry::make(..)->suffixAction(Action::make('publish'))` | `.suffix_action::<Publish>()`: a record action of the resource, which shows and runs there as it does in the page's header |
| `RepeatableEntry::make('speakers')->schema([...])` | `RepeatableEntry::new(Meetup::speakers).schema((TextEntry::new(Speaker::name),))`, for a `Json<Vec<T>>` column |
| `ColorEntry::make('color')`, `CodeEntry::make('data')` | `ColorEntry` and `CodeEntry`, the second with `.language(Language::Json)` |

### Actions

| Filament 6 | Halogen |
|---|---|
| `Action::make('publish')->schema([...])->action(fn (Post $record) => ...)` | `#[derive(Action)] struct Publish;` with `impl Action<PostResource> for Publish`, which holds `definition`, `authorize` and `handle` |
| `->recordActions([...])`, `->toolbarActions([...])` | `fn record_actions(actions: Actions<Self>) -> Actions<Self>`, as `actions.add::<Publish>()`, and `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` |
| The `getHeaderActions()` of `ListPosts`, `CreatePost`, `EditPost` and `ViewPost` | The resource's `fn index_header_actions`, `create_header_actions`, `edit_header_actions` and `view_header_actions`, each of which takes and returns `Actions<Self>` |
| A header action with no record, such as `Action::make('sync')` on `ListPosts` | `impl ResourceAction<PostResource> for SyncPartnerFeed`, whose `authorize` and `handle` receive the user alone; `actions.add_resource_action::<SyncPartnerFeed>()` lists it in a header or the toolbar |
| `BulkAction::make('publish')->authorizeIndividualRecords('publish')->action(fn (Collection $records) => $records->each(...))` | `impl BulkAction<PostResource> for PublishSelected`, whose `handle` takes one record; the panel authorizes and runs the records one by one, and `.atomic()` runs all of them or none |
| `BulkAction::make('email')->action(fn (Collection $records) => ...)` handling the records together | `impl BulkCollectionAction<SubscriberResource>`, which `actions.add_collection::<EmailSelectedSubscribers>()` lists |
| `$action->reportBulkProcessingFailure(..)` | `Err(Skip("not ready".into()).into())` or `Err(Fail("..".into()).into())` from a bulk action's `handle`. The run's `BulkOutcome` holds a `RecordOutcome` for every selected key, `Succeeded`, `Rejected`, `Failed` or `NotAttempted`, and the toast names the records by title and reason |
| A record action that must act on the record as the user saw it | `.requires_version()` in the definition. When the record changed after the page showed it, the run is refused with "The post changed since you opened it", and a bulk run rejects that record as "changed since you selected it" |
| `->accessSelectedRecords()`, `->deselectRecordsAfterCompletion()` | `.access_selected_records(CopyCategoryInput::posts)`, `.deselect_records_after_completion()` |
| `->keyBindings(['mod+p'])` | `.key_bindings([KeyBinding::primary(Key::P)])`, or `KeyBinding::new(Key::A)` for a single key. The boot refuses bindings that clash on one page or take one of the panel's own |
| `Notification::make()->title('Published.')->success()->send()` | `ActionResult::success("Published.")`; besides it, `ActionResult::danger(..)`, `ActionResult::notify(notification)`, `ActionResult::partial(completed, incomplete)` for a run that did part of its work, and `ActionResult::none()`. `.data(value)` carries the application's data beside the toast |
| `->successRedirectUrl(..)`, `$action->redirect(..)` | `.redirect(url)` on the result, or `.redirect_external(url)` to leave for another site, plus `.open_in_new_tab()` |
| `->action(fn (Post $record) => response()->streamDownload(...))` | `.downloads()` in the definition, and `ActionResult::download(Download::try_stream(..))` from `handle` |
| `Action::make('original')->url(fn (Post $record) => ...)->openUrlInNewTab()` | `UrlAction::new("Open original").url(\|post: &Post\| ..).open_url_in_new_tab()`, which `add_url` lists |
| `ReplicateAction::make()->excludeAttributes([...])->mutateRecordDataUsing(...)` | `add_with::<ReplicateAction>(\|definition\| definition.excluded_attributes((Meetup::slides,)).mutate_record_data_using(\|data, meetup\| ..))` |

### Dashboards and widgets

| Filament 6 | Halogen |
|---|---|
| `class Dashboard extends \Filament\Pages\Dashboard`, and more dashboards among the panel's pages | A type implementing `PanelPage` (its `User` and `SLUG`) and `Dashboard` (its `widgets`), registered with `.dashboard::<AdminDashboard>()`. The dashboard whose `SLUG` is empty is the panel's home page; another lives at `{panel}/{slug}` with `TITLE`, `NAVIGATION_LABEL`, `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT`, `fn authorize(user)` and `fn header_actions`. `Panel::home_url(..)` sends the panel's path elsewhere instead |
| `use HasFiltersForm;` with `filtersForm(Schema $schema)`, `HasFiltersAction` with `FilterAction`, `$persistsFiltersInSession` | `type Filters = DashboardFilters`, a struct that derives `halogen::Input`, laid out by `fn filters(form: Form<DashboardFilters>)`. Its values travel in the query string, and the server validates them before any widget runs. `const HAS_FILTERS_IN_MODAL: bool = true` puts the form behind a Filters button in the header, and `const SHOULD_PERSIST_FILTERS: bool = true` has the browser remember each user's last filters |
| `use InteractsWithPageFilters;` and `$this->pageFilters['startDate']` in a widget | `type Filters = DashboardFilters` on the widget, read through `context.filters()`; a widget with `type Filters = ()` ignores them |
| `class StatsOverview extends StatsOverviewWidget`, `Stat::make('Unique views', '192.1k')->description(..)->descriptionIcon(..)->chart([...])->color('success')` | `impl Widget for MorningFigures { type Content = StatsOverviewWidget; .. }` returning `StatsOverviewWidget::new([Stat::new("Unique views", "192.1k").description(..).description_icon(..).chart([..]).color(Color::Success)])`. `Stat::count::<Subscriber>()`, `Stat::sum(Post::fee)`, `avg`, `min` and `max` compute a figure, `compare_previous(Subscriber::created_at, 30)` shows its change, `money("VND")` writes it as money, and `url(ListUrl::<CommentResource>::new().tab("pending").url()?)` links it |
| `class PostsChart extends ChartWidget` with `getData()` and `getType()`, and `Flowframe\Trend\Trend` | `type Content = ChartWidget`, built by `ChartWidget::line()`, `bar()`, `area()`, `pie()`, `doughnut()`, `polar_area()`, `radar()`, `scatter()` or `bubble()`, from `Dataset::new(..)`, `.trend("Posts", &Trend::count(query, Post::published_at).per(Interval::Week).last(8).await?)` or `.partition("Posts", &Partition::count(posts, Post::category_id).labels(Category::name).await?)`, with `stacked()`, `horizontal()`, `y_axis(..)`, `curve(..)` and `collapsible()` |
| A chart's `public ?string $filter` and `getFilters()` | `context.chart_filter::<Period>()` reads the viewer's choice from an enum that derives `HasLabel` and `HasOptions` with a `Default`, and `.filter(&period)` offers the options |
| `class LatestComments extends TableWidget` | `type Content = TableWidget<CommentResource>`, with `TableWidget::new().filter(TAB, "pending").default_sort(Comment::created_at, SortDirection::Desc).with_actions()`, under the resource's `view_any` and scope |
| `public static function canView()`, `$columnSpan`, `protected static bool $isLazy = false`, `$pollingInterval` | `.add_with::<WriterFees>(\|widget\| widget.can_view(PostPolicy::view_fee))`, `.column_span(2)` or `.column_span_full()`, `.eager()` and `.poll(Duration::from_secs(30))`, besides `.cache(10.minutes(), 1.hour())`, `.placeholder_height(320)` and `.visible_from(Breakpoint::Md)`, which leaves the widget out below that breakpoint. A chart loads its data once it scrolls into view, unless it is eager |
| `php artisan make:filament-widget` | `laravel make:halogen-widget PostsOverview`, with `--chart`, `--table --resource PostResource` or `--model Post` |

### The panel and its look

| Filament 6 | Halogen |
|---|---|
| `$panel->path('admin')->resources([...])`, `->plugin(...)` | `Panel::new(AdminPolicy::view_panel).renderer::<React>().path("/admin").resource::<PostResource>()`, `.plugin::<Redirects>()`. The `halogen-react` crate provides `React`, and a panel that names no renderer doesn't boot |
| `->colors(['primary' => Color::Indigo])` | `.colors(Colors::new().primary("#1447e6"))`, which accepts any opaque CSS color, such as `royalblue` or `oklch(0.505 0.2 268)`, and derives shades whose contrast holds in light and dark mode |
| `->font('Lexend')` | `.font(Font::new("Lexend").url("/fonts/lexend.css"))`, and `mono_font` and `serif_font` likewise |
| `php artisan make:filament-theme`, `->viteTheme('resources/css/filament/admin/theme.css')` | `laravel make:halogen-theme`, which writes `resources/css/halogen/theme.css` and adds `.theme("/build/halogen/theme.css")`. The entry imports the renderer's stylesheet (`@halogenhq/react/app.css`) and adds the application's components with `@source`; the Tailwind CLI compiles both in one pass into `public`, and the panel loads the result instead of its own stylesheet. Rebuild the theme after every Halogen update |
| The `fi-` classes that a theme targets | The `data-halogen-layout`, `data-halogen-navigation`, `data-halogen-page-header`, `data-halogen-table` and `data-halogen-form` attributes, and `data-halogen-chart-labels` on a chart's axis labels, which every renderer renders |
| `Heroicon::OutlinedNewspaper` | `Icon::Newspaper`, one of the [lucide](https://lucide.dev/icons) icons |
| `FilamentIcon::register([TablesIconAlias::SEARCH_FIELD => ..])` | `Panel::icons([(IconAlias::TablesSearchField, Icon::TextSearch)])`, and `Icon::custom("forge-anvil")` for an icon of the application's, which an asset module registers as a lucide icon node with `registerHalogenIcon` |
| `FilamentAsset::register([Js::make(..)])` for the application's or a plugin's scripts | `.asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))`, an ES module typed by the renderer it targets, or `AssetModule::new::<CustomElements>(..)` for custom elements, which load under every renderer. A plugin ships its module inside its crate with `AssetModule::embedded::<T>(..)` |
| `FilamentTimezone::set('Asia/Ho_Chi_Minh')` | `Panel::timezone("Asia/Ho_Chi_Minh")`, and `timezone_using(\|user: &User\| user.timezone.clone())` to give each user their own zone. Columns, entries, pickers, date filters, day groups and exports all use it, and the application's code reads it with `halogen::i18n::timezone()` |
| `php artisan make:filament-resource Post --generate` | `laravel make:halogen-resource Post --generate`. `--simple` writes a simple resource. The other generators are `make:halogen-relation-manager`, `make:halogen-exporter`, `make:halogen-importer`, `make:halogen-page`, `make:halogen-cluster`, `make:halogen-widget`, `make:halogen-component`, `make:halogen-action`, `make:halogen-theme` and `make:halogen-plugin`. They share the flags `--model`, `--path`, `--generate` (`-G`) and `--force` (`-F`), and refuse the ones they can't use |
| A `ClassGenerator` of your own that changes what a `make:filament-*` command writes | `laravel halogen:stubs`, which copies the generators' templates, both Halogen's and the renderer's, into `stubs/halogen/`, where you edit them |

### Tests

| Filament 6 | Halogen |
|---|---|
| `livewire(ListPosts::class)->assertCanSeeTableRecords($posts)` | `app.halogen().index::<PostResource>().acting_as(&user).await.assert_halogen().assert_can_see_table_records([post.id])` |
| `->searchTable('rust')`, `->sortTable('title', 'desc')`, `->filterTable('published')` | `.search("rust")`, `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, each called before `.index::<PostResource>()` |
| `->searchTableColumns(['email' => 'ann'])`, a grouped list, a sort by several columns | `.query([("search_columns[email]", "ann")])`, `.query([("group", "stage"), ("sort", "-stage,title")])`, and then `.equals("query.group", json!(..))` or `.equals("groups.0", json!(..))` on the page, which holds the query that the list applied and each group's `key`, `title`, `start` and `count` |
| `->filterTable('reading_time', ['min' => 5])`, a query builder's rules | `.filter_named("reading_time", json!({ "min": 5 }))`, and `.filter_named("builder", rules)` with the rules keyed by position, as the browser sends them |
| `->assertTableColumnExists('title')`, `->assertHasFormErrors(['title'])` | `.resource::<PostResource>()` types the page by its resource, after which `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])` take its columns |
| `->fillForm([...])->call('create')` | `.store::<PostResource>(FormData::new().set(Post::title, "Hello"))` |
| `->fillForm(['venue_id' => $venue->id])->assertSchemaStateSet(['capacity' => 120])` | `.form_state::<MeetupResource>(FormData::new()).set(Meetup::venue_id, venue.id)`, followed by `.assert_set(Meetup::capacity, 120)` |
| Creating or editing an option through a select's `createOptionForm` or `editOptionForm` | `.create_option::<MeetupResource, Venue>("venue_id", FormData::new().set(Venue::name, ..))` and `.update_option::<MeetupResource, Venue>("venue_id", venue.id, input)`, while `.option_form::<R>(field)` and `.edit_option_form::<R>(field, key)` read the modals' forms; a save flashes the record it chose as `option` |
| The options of a relationship select on a dashboard's filters | `.page_options::<AdminDashboard>("category_id")` |
| `->callAction('publish')` | `.call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })` |
| `->callAction('sync')` on the list, `->selectTableRecords($posts)->callAction(TestAction::make('publish')->table()->bulk())` | `.call_resource_action::<PostResource, SyncPartnerFeed>(())`, `.call_bulk_action::<PostResource, PublishSelected>([first.id, second.id], ())` |
| What a bulk run did with each record | `.assert_outcome(post.id, Outcome::Rejected)` on the page that the run leads to, `.bulk_outcome()` for every record's, and `.assert_partial()`; `.versions([(post.id, version)])` before the run sends the versions that `requires_version()` checks |
| `->callAction(TestAction::make('regenerate')->schemaComponent('api_token'))` | `.call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())` |
| `livewire(Settings::class)->callAction('purge')` on a page's header | `.call_page_action::<SettingsPage, PurgeCache>(())`, for a schema page, a custom page and a dashboard alike |
| `->assertActionDisabled(TestAction::make('publish')->table($post))`, `->assertActionHasLabel('publish', 'Publish')`, `->assertActionVisible(DeleteAction::class)` on the edit page | `.assert_record_action_disabled::<Publish>(post.id, Some("tooltip"))`, `.assert_action_has_label::<Publish>("Publish")`, `.assert_header_action_visible::<DeleteAction>()` |
| `->assertNotified()`, `->assertNotified(Notification::make()->...)`, `->assertNotNotified()`, `->assertActionHalted('publish')` | `.assert_notified(Status::Success, "Post saved")` checks a toast's status and title, `.assert_notification(Notification::new("Post saved").status(..).body(..))` the whole toast; then `.assert_not_notified()` and `.assert_action_halted()` |
| A user's saved views of a list | `.save_view::<PostResource>(SavedViewChoice::new("This week's tutorials").shared())` after the query it keeps, `.update_view::<R>(&id, SavedViewChanges { .. })` and `.delete_view::<R>(&id)`, each redirecting back; on the list's page, `.saved_views()`, `.saved_view(name)` and `.assert_saved_view_missing(name)` |
| A table whose rows come from an API | A unit test of the `TableSource`: `source_problems::<User, S>(owner, &table)` is empty when the source keeps the table's claims, and `records(&query, &user)` reads a page for a `SourceQuery` |
| Calling an `ExportAction` or an `ImportAction` | `.export::<PostResource>()`, `.export_with::<SubscriberResource>(ExportChoice::new().columns(["email"]).format(ExportFormat::Xlsx).keys([ann.id]))` and `.import::<SubscriberResource>(sheet, ImportMapping::new().column(Subscriber::first_name, "Name"))`, then `queue.assert_export_queued::<R, _>(jobs)` or `assert_import_queued` under the queue fake |
| Checking an exporter's rows or an importer's handling of a row | `.export_rows::<PostResource>(&user).await?` and `.export_rows_with::<R>(&user, choice).await?`, the CSV's rows as cells, and `.import_row::<SubscriberResource>(&user, [("Email", "ann@example.com")], ImportMapping::new()).await?`, an `ImportOutcome` |
| `livewire(AudienceOverview::class)`, testing a widget as a Livewire component | `.assert_widget_visible::<AudienceOverview>()` on a page that shows the widget, and `.widget_data::<AudienceOverview>().await`, which returns its data typed by its content |

## 3. A resource

A resource lives in `src/admin/resources/`, and the panel in `src/admin/mod.rs` registers it. `laravel make:halogen-resource Post --generate` writes one from the model's columns, along with a policy when the model has none. The `impl` block holds `form` and `table`, and whichever optional functions from the tables above the resource needs:

```rust,standalone_crate
# // The samples compile against the demo app, The Forge, as if they were its own code.
# mod models { pub use app::models::*; }
# mod policies { pub use app::policies::*; }
# mod admin {
#     pub mod navigation { pub use app::admin::navigation::*; }
#     pub mod resources { pub use app::admin::resources::*; }
# }
# fn main() {}
use halogen::action::{ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction};
use halogen::form::{DateTimePicker, Form, Hidden, Operation, Section, Select, TextInput, Toggle, field};
use halogen::table::{
    FilterValue, Group, IconColumn, QueryFilter, SelectFilter, Sort, Tab, Table, TernaryFilter, TextColumn,
};
use halogen::{HasColor, HasOptions, Icon, Panel};
use halogen_react::React;
use laravel::db::Builder;
use laravel::time::Timestamp;

use crate::admin::navigation::Desk;
use crate::admin::resources::StaffResource;
use crate::models::{Post, PostPolicy, Stage, User};
use crate::policies::AdminPolicy;

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    navigation_icon = Icon::Newspaper,
    navigation_group = Desk::Newsroom,
    record_title_attribute = Post::title
)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            // A post's author is whoever creates it, and the edit page shows whose it is.
            Hidden::fill_on_create(Post::user_id, |user: &User| user.id),
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .hidden_on(Operation::Create)
                .read_only(),
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::stage).enum_options(),
            Section::new("Publishing").schema((
                Toggle::new(Post::published),
                DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true()),
            )),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).sortable().searchable(),
                TextColumn::new(Post::stage)
                    .badge()
                    .labels(Stage::options())
                    .colors(Stage::colors()),
                TextColumn::relationship(Post::user, User::name).label("Author"),
                IconColumn::new(Post::published).boolean(),
                TextColumn::new(Post::published_at).date_time().sortable(),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                SelectFilter::new(Post::stage).options(Stage::options()),
                SelectFilter::relationship(Post::user, User::name).label("Author"),
                QueryFilter::new("mine").label("My posts").toggle(),
            ))
            .tabs([
                Tab::new("all"),
                Tab::new("scheduled").icon(Icon::Clock).query("scheduled").badge_count(),
            ])
            .groups([Group::new(Post::stage).labels(Stage::options()).collapsible()])
            .default_sort_by([Sort::desc(Post::published_at)])
    }

    /// Authors reach only their own posts.
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    #[filter("mine")]
    fn mine(query: Builder<Post>, user: &User, _value: &FilterValue) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    /// The posts whose publication waits for a time still to come.
    #[tab("scheduled")]
    fn scheduled(query: Builder<Post>, _user: &User) -> Builder<Post> {
        query.filter(Post::published_at.gt(Timestamp::now()))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(ActionGroup::new().add::<EditAction>().add::<DeleteAction>())
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DeleteBulkAction>()
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<StaffResource>()
        .resource::<PostResource>()
}
```

- `HasColor` is in scope because its derive on `Stage` gives `Stage::colors()`, and `HasOptions` gives `Stage::options()`.
- `.renderer::<React>()`, which `halogen:install` writes, picks the renderer that draws the panel, whose bundle the panel serves under `/vendor/halogen-react/`.
- The author select and the author filter offer the users that the panel's resource for `User`, here `StaffResource`, shows the acting user, under that resource's scope and policy; a panel without such a resource doesn't boot.
- The "Scheduled" tab keeps the posts that the `#[tab("scheduled")]` method keeps and counts them in its badge, the user may group the list by stage, in the order of `Stage::options()`, and the list sorts by publication date, newest first, until the user picks another sort. Each of these is in the list's URL, as `tab=scheduled&group=stage`.
- Once a post is created, its edit page opens with a "Post created" toast, which `create_page_redirect`, `created_notification` and the panel's `resource_create_page_redirect` change.
- The browser remembers each user's last search, filters, sort, group and tab of the list, and how they arranged its columns, until they log out, and a panel with `saved_views` lets them keep a list under a name. A list whose searches are private takes `.without_query_persistence()` and remembers no query, as `columns.md` explains.
- A phone shows each post of the list as a card with its actions, unless the table calls `.without_stacked_on_mobile()`.
- A cover image takes one more field, `FileUpload::new(Post::cover).image().disk("local").directory("covers")`, and an export one more function, `fn export`, as `fields.md` and `resources.md` show.
- After every change, run the `panel_boots` test that `halogen:install` wrote, which reports all of the panel's problems in one run.

## 4. An action

An action is a type that ties together its input, the modal that asks for it, who may run it and what it does. When the panel wraps its writes in `database_transactions()`, the action runs inside the write's transaction, so an error undoes what it wrote. `handle` returns the `ActionResult` that the user sees: a success or danger toast, a partial result, a notification of the application's own, or nothing, any of which may lead elsewhere through `.redirect(url)`.

```rust,standalone_crate
# // The samples compile against the demo app, The Forge, as if they were its own code.
# mod models { pub use app::models::*; }
# mod policies { pub use app::policies::*; }
# mod admin { pub mod resources { pub use app::admin::resources::*; } }
# fn main() {}
use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Key, KeyBinding};
use laravel::auth::Access;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Publishes a post, at once or at the time its modal sets.
#[derive(Action)]
pub struct Publish;

#[derive(Input, Serialize, Deserialize)]
pub struct PublishInput {
    pub published_at: Option<Timestamp>,
}

impl Action<PostResource> for Publish {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        definition
            .icon(Icon::Send)
            .requires_confirmation()
            .schema((DateTimePicker::new(PublishInput::published_at).label("Publish at"),))
            .visible(|post| !post.published)
            .key_bindings([KeyBinding::new(Key::P).alt().shift()])
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::publish(user, post))
    }

    async fn handle(post: &mut Post, _user: &User, input: PublishInput) -> laravel::Result<ActionResult> {
        let published_at = input.published_at.unwrap_or_else(Timestamp::now);
        post.update().published(true).published_at(published_at).await?;
        Ok(ActionResult::success("Published."))
    }
}
```

- `actions.add::<Publish>()` lists the action in the resource's `record_actions`, for its rows, or in `edit_header_actions` or `view_header_actions`, for a record page's header, and an entry's `suffix_action::<Publish>()` shows it beside a value on the View page. Naming another resource's action anywhere fails to compile, and listing an action where it can't run, such as a record action in the list's header, fails the boot.
- `.requires_version()` in the definition makes the action act only on what the user saw: it refuses a run on a post that changed after the page showed it.
- The key binding runs the action wherever its trigger shows, on the list's focused row or in a record page's header, and `?` opens a sheet of shortcuts that lists it.
- A `FileUpload` on the input, such as `FileUpload::new(UploadSlidesInput::slides)` over a `Json<Vec<String>>` field, uploads files for this action alone, which the run keeps when `handle` succeeds and deletes when it fails.
- `laravel make:halogen-action Publish --resource PostResource --input` writes an action like this one, with its test, authorized by the resource's policy; `--bulk` writes one that runs on the selected records, and `--page Settings` one for the header of a schema page or a custom page.

## 5. Tests

Feature tests live in `tests/`, as the framework's do. `halogen::testing` adds request helpers named after the resource's pages, and `assert_halogen()`, whose assertions are Filament's in snake case. Like the builders, the helpers take the model's columns, the resource, the actions and the widgets as typed values, so a test that names a column of another model fails to compile. A failed assertion starts with the page's status, message, component and URL.

```rust,standalone_crate
# // The samples compile against the demo app, The Forge. A doctest leaves `#[test]` functions out.
# macro_rules! compiled_test { (#[laravel::test] $($test:tt)*) => { $($test)* }; }
# fn main() {}
use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

# compiled_test! {
#[laravel::test]
async fn an_author_writes_and_publishes_a_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &author }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_table_column_exists(Post::title)
        .assert_can_see_table_records([draft.id]);

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::title, "Hello"))
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Post created");

    app.halogen()
        .call_action::<PostResource, Publish>(draft.id, PublishInput { published_at: None })
        .acting_as(&author)
        .await
        .assert_redirect();
    assert!(Post::find_or_fail(draft.id).await?.published);
    Ok(())
}
# }
```

`halogen:install` writes the `panel_boots` test, and `make:halogen-resource --generate` a smoke test and a schema snapshot for the resource. `testing.md` covers both, together with option forms, bulk outcomes, groups and filters, saved views, table sources, exports and imports, and every other helper.

## 6. Before you finish

- Run `cargo clippy --all-targets -- -D warnings` and `cargo test`, which runs the `panel_boots` test.
- After a change to its components' classes or an update of Halogen, an application with a theme rebuilds it with the command at the top of `resources/css/halogen/theme.css`: `npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify`. An asset module written in TypeScript is rebuilt with `npm run build:halogen`, the script that `make:halogen-component` and `make:halogen-page --custom` add with `vite.halogen.config.ts`, which keeps the panel's shared modules external.
- After a migration, the saved views' included, run `laravel halogen:doctor`. It reports a table or column that the database lacks, a field whose nullability differs from its column's, a unique field, a relation's key or a sortable column without an index, and the panel defaults that aren't safe outside local development.
- Schedule `halogen:prune`: it deletes the uploads that no save took and the export and import files older than the panel's `exports_retention`.
- Read a compile error to its end, where Halogen names the column type, the policy method or the builder that would fit.
