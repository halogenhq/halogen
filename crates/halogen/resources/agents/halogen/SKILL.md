---
name: halogen
description: Builds Halogen admin panels for Laravel for Rust and ports Filament PHP code to Halogen's Rust - resources, forms, layouts and live fields, relationship selects and their option forms, file uploads and images, rich and Markdown editors with custom blocks, mentions and merge tags, repeaters and builders, tables with grouping, the query builder, filters and their layouts, infolists, actions and their outcomes, exports and imports, dashboards and widgets, custom fields and pages, panel configuration (the renderer, colors, themes, icons, time zones, translated labels) and tests. Use when adding or changing a resource, field, upload, editor, layout, column, filter, entry, action, export, import, relation manager, dashboard, widget, page, custom component, theme or panel test, or when porting a Filament panel.
---

# Halogen

Halogen is an admin panel for Laravel for Rust, built in Filament's spirit. You write a resource in Rust, as an `impl` block under `#[halogen::resource]`, whose fluent builders take the model's typed columns. The builders emit a versioned schema, and a renderer draws that schema in the browser as a single-page app. The panel names its renderer as a type, `.renderer::<React>()`, from the `halogen-react` crate: the crate carries the prebuilt React bundle and serves it from the application's own binary, so a resource needs no frontend code from the application.

A mistake shows up at one of three levels, in this order:

1. The compiler catches most: a column of another model, a builder that doesn't fit its column's type, an action that belongs to a different resource, a file field's names on the wrong kind of column.
2. The panel's boot check catches what the code still holds, such as a missing renderer or a file field where nothing takes uploads, before any page is served, and lists every problem in one report.
3. `laravel halogen:doctor` checks the database and the configuration against the panel.

## 1. Read the installed docs first

The `halogen` crate ships its Markdown docs for the exact version that the project's `Cargo.lock` resolves. Don't infer an API from Filament or recall it from memory: read the page, then the rustdoc in the same crate source. This script prints the docs' directory:

```sh
.agents/skills/halogen/scripts/docs-path.sh
```

| Topic | Page |
|---|---|
| Adding `halogen` and `halogen-react`, `halogen:install`, a first resource, the generators and their templates | `installation.md` |
| Resources: the model and its policy, the pages, query scopes, hooks, changes to the form's data, locked forms, the form's sticky buttons and autosave, redirects and toasts after a save, links that fill the create page, View pages, widgets on a resource's pages, relation managers and their pickers, exports and imports with their dialogs and abilities | `resources.md` |
| Form fields and their validation, pickers, sliders and code editors, selects with their options, option forms and trees, values filled on create, file uploads and images, the rich editor with its toolbar, custom blocks, mentions, merge tags and rendering, the Markdown editor and its attachments, repeaters and builders with their table, grid and simple modes, start items, item actions and reordering by drag or keyboard, tags and key-value lists, layouts and the form's width, sections that save on their own, conditions and live fields | `fields.md` |
| Table columns and how they look, grouping, search, sorting and multi-sort, pagination, tabs, wide tables and cards, rows and their keyboard, selection, each user's column layout | `columns.md` |
| Table filters, the query builder, custom filter forms, deferred filters, their layout and the query that the list applied | `filters.md` |
| Record, resource, bulk, page, user menu, form and URL actions: where each shows, its modal and uploads, key bindings, results, each record's outcome, the record as the user saw it, and downloads | `actions.md` |
| Entries on View pages and in forms: their content, look, visibility and actions | `entries.md` |
| The panel: its renderer, branding and colors, the custom theme and icons, navigation, layout, languages and the application's catalogs, time zones, auth pages, transactions and the files disk, the exports' retention, dashboards with their filters, widgets (stats, charts, tables) and where they load, schema pages, notifications | `panel.md` |
| Plugins and asset modules; custom fields, columns, entries, widgets and pages, written for the panel's renderer or as custom elements that every renderer hosts; render hooks; a rich editor's plugins | `plugins.md` |
| What a renderer is, the bundle it serves and the contract it keeps | `renderers.md` |
| What the panel guards, such as uploads, exports and imports, and what stays the application's job | `security.md` |
| Feature tests, exports and imports in tests, the boot check, smoke tests and schema snapshots | `testing.md` |
| Deploying, pruning uploads and old export files, and checking a release with `halogen:doctor` | `deployment.md` |
| Upgrading Halogen | `upgrade.md` |
| The supported Rust and Laravel for Rust versions, and the schema's version | `version-support.md` |
| How Halogen compares with Filament | `positioning.md` |
| Contributing to Halogen itself | `contributing.md` |

Models, queries, validation, policies and tests are the framework's topics: for those, load the `writing-laravel-rust-apps` skill and read the framework's docs.

## 2. From Filament to Halogen

Halogen keeps Filament's names and spells them the Rust way. Port what the PHP means, not how it is written:

- **Columns are typed.** Fields, columns, filters, entries, export and import columns take a column of the model, such as `Post::title`, never a string, and so does a resource's `record_title_attribute`. Every model with a resource needs one `halogen::columns!(Post);` line after its `#[model]` struct. A builder that doesn't suit its column's type, such as a `Toggle` on a `String`, fails to compile.
- **Lists are tuples,** so one list can hold components of different types: `form.components((TextInput::new(Post::title), Toggle::new(Post::published)))`. A list of one component is `(component,)`.
- **Resources, actions, dashboards, widgets, plugins and the renderer are types,** not strings or instances. The panel takes `.resource::<PostResource>()`, `.dashboard::<AdminDashboard>()`, `.plugin::<Redirects>()` and `.renderer::<React>()`; an action implements `halogen::Action<PostResource>`, and the resource's lists and the tests name it as `Publish`.
- **Enums carry their own metadata.** Derives on an enum supply its labels, colors, icons and descriptions, which the builders take as `Stage::options()`, `Stage::colors()` and the like.
- **The policy guards everything.** A resource must name its `policy`, which every page, write, option, option form, upload, export, import and action consults. Filament's `canCreate()` and its siblings are the policy's `create` and its siblings.
- **The server decides.** Conditions such as `visible_when` run in the browser and again on the server, which validates and writes only the fields that the page shows the user. A live field's hook runs on the server alone, and a value the user may not choose, such as a post's author, is set on the server through `Hidden::fill_on_create`. Colors, tooltips and icons that follow a record are closures that the server runs for each row. An uploaded file comes back as a token that only the place it was uploaded for accepts.
- **Constructors are `new`, and getters drop `get`.** A condition is a typed expression, not a closure over `$get`.

When a Filament feature is neither in these tables nor in the docs, Halogen may lack it. Say so, rather than inventing an API or working around the gap.

### Resources and pages

| Filament 6 | Halogen |
|---|---|
| `protected static ?string $model = Post::class;`, `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel` | `#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title, navigation_icon = Icon::Newspaper, navigation_group = Desk::Newsroom, navigation_sort = 1, slug = "articles", model_label = "article")]` on `impl PostResource` |
| `getEloquentQuery()` | `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, which scopes every read and write |
| `getRelations()` | `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`, as `managers.add::<CommentsRelationManager>()` |
| The pages' `beforeCreate()`, `afterCreate()`, `beforeSave()` and `afterSave()`, and the `before()` and `after()` of `DeleteAction` | The resource's `before_create(user)`, `after_create(record, user)`, `before_save(record, user)`, `after_save(record, user)`, `before_delete(record, user)` and `after_delete(record, user)`; a bulk delete runs the delete hooks as well |
| `mutateFormDataBeforeCreate(array $data)`, `mutateFormDataBeforeSave`, `mutateFormDataBeforeFill` | `fn mutate_before_create(data: &mut FormData<Post>, user: &User) -> laravel::Result<()>`, `mutate_before_save(data, record, user)` and `mutate_before_fill(data, record, user)`, reading through `data.get(Post::title)` and writing through `data.set(Post::title, ..)` |
| `$panel->resourceCreatePageRedirect('index')`, `resourceEditPageRedirect('view')` | `.resource_create_page_redirect(RedirectPage::Index)`, `.resource_edit_page_redirect(RedirectPage::View)` |
| A page's `getRedirectUrl()` | The resource's `fn create_page_redirect(post: &Post) -> ResourcePage<'_, i64>` and `fn edit_page_redirect`, each returning a page such as `ResourcePage::Index` |
| `getCreatedNotification()`, `getSavedNotification()` | The resource's `fn created_notification(post: &Post) -> Option<Notification>` and `fn saved_notification`. Without them, the toast names the model and the record's title, as "Post saved", with a View link |
| `EditRecord::stickyFormActions()` | Halogen's default: the create and edit forms keep Save and Cancel in a bar at the bottom of the window, and ⌘S or Ctrl+S saves. `#[halogen::resource(.., without_sticky_form_actions)]` moves them below the form, and `autosave = Duration::from_secs(5)` saves the edit page on its own after a pause |
| A create page URL that fills the form, `CreateAction::make()->fillForm([...])` | `CommentResource::create_url_with(\|data\| data.set(Comment::post_id, post.id))`, which writes `?fill[post_id]=..`; a value for a field that the user may not see or change is ignored |
| A custom `Page` with its own Blade or Livewire view, and its `getHeaderActions()` | A `CustomPage`: the application's asset module registers its component, which receives the typed `Props` that `props(user)` computes. Its `header_actions` lists `PageAction`s, the types a schema page's header takes, which the panel authorizes and runs on the server. `laravel make:halogen-page Calendar --custom` writes one |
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
| An enum that implements `HasColor`, `HasIcon` and `HasDescription` | `#[derive(halogen::HasColor, halogen::HasIcon, halogen::HasDescription)]`, with `#[color(Success)]`, `#[icon(CircleCheck)]` and `#[description("..")]` on each variant, handed to builders as `.colors(Stage::colors())`, `.icons(Stage::icons())` and `.descriptions(Visibility::descriptions())` |
| `DatePicker::make(..)->native(false)` | Halogen's default: the pickers draw their own calendar and time input, and `.native()` switches to the browser's. `DateRangePicker::new(Meetup::starts_at, Meetup::ends_at)` picks a range into two columns |
| `Slider::make('rating')`, `CodeEditor::make('data')->language(Language::Json)` | `Slider::new(column).max_value(50).step(5)` on a number column, whose bounds the server checks; `CodeEditor::new(Settings::structured_data).language(Language::Json)`, which loads its editor from a chunk of its own and has the server refuse text that isn't JSON |
| `ColorPicker::make('color')->swatches([...])` | `ColorPicker::new(Category::color).swatches(["#1d4ed8", ..])` |
| `Hidden::make('user_id')->default(auth()->id())` plus a check on the server | `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)`, which the server writes on create whatever the input holds |
| `->visible(fn (Get $get): bool => $get('published'))` | `.visible_when(field(Post::published).is_true())` |
| `->visible(fn (Get $get): bool => $get('reserved_seats') >= $get('capacity'))` | `.visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))`, beside the operators `eq`, `is_in`, `filled`, `blank`, `gt`, `lt`, `contains`, `starts_with`, `count_gt`, `and`, `or` and `not` |
| `->live()->afterStateUpdated(fn (Set $set, $state) => $set('capacity', ...))` | `.after_state_updated(fill_capacity)`, where `async fn fill_capacity(state: &mut FormState<Meetup>, user: &User) -> laravel::Result<()>` runs on the server: it reads with `state.get(Meetup::venue_id)`, writes with `state.set(Meetup::capacity, ..)`, and reshapes other fields with `set_options`, `set_hidden`, `set_required` and `set_disabled` |
| `->live(onBlur: true)`, `->live(debounce: 500)` | `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))` |
| `->hintAction(..)`, `->prefixAction(..)`, `->suffixAction(Action::make('regenerate')->action(fn (Set $set) => $set('api_token', Str::random(40))))`, `Actions::make([...])` | `.hint_action::<A>()`, `.prefix_action::<A>()`, `.suffix_action::<RegenerateApiToken>()` and `halogen::form::Actions::new().add::<A>()`. The `handle` of `impl FormAction<User> for RegenerateApiToken` changes the unsaved form through `state.set(User::api_token, ..)`, and saving the form writes the value |
| `Flex::make([...])->from('xl')`, `FusedGroup::make([...])` | `Flex::new().from(Breakpoint::Xl).schema((..))`, in which a `Section` or `Group` marked `without_grow()` holds an aside at its own width; `FusedGroup::new("Postal code and city").columns(3).schema((..))` |
| A page's `$maxContentWidth` for a short form | `form.max_width(Width::FourExtraLarge)`; otherwise a form fills the content width, and `form.table_of_contents()` lists the headings of its sections |
| `Repeater::make('members')->schema([...])` over a JSON column | `Repeater::new(Meetup::speakers).schema(\|speaker: Form<Speaker>\| speaker.components((..)))`, over a `Json<Vec<Speaker>>` whose struct derives `halogen::Input`, so the item form's fields take the struct's typed keys (`Speaker::name`). The server validates each item by its form and reports errors under its path (`speakers.1.name`), and an item field that is `unique`, live, a form action or an option form fails the boot |
| `Repeater::make('agendaItems')->relationship()->orderColumn('position')` | `Repeater::has_many(Meetup::agenda_items).order_column(AgendaItem::position)`, over a `#[has_many]` relation: the save writes the related records in its transaction, each under the related resource's policy |
| `->table([TableColumn::make('Title')->markAsRequired()])`, `->compact()`, `->simple(TextInput::make('url'))`, `->grid(2)`, `->itemNumbers()`, `->truncateItemLabel(false)` | `.table([TableColumn::new("Title").mark_as_required()])`, which must head every component of the item form, `.compact()`, `.simple(TextInput::new(Link::url))`, whose items stay objects of the struct, `.grid(2)`, `.item_numbers()` and `.without_item_label_truncation()`; `TableColumn` here is `halogen::form::TableColumn`, apart from the infolist's |
| `->reorderable()`, `->reorderableWithDragAndDrop()`, `->reorderableWithButtons()` | Halogen's default: an item drags by its handle and moves from the keyboard (Space, the arrows, Home, End, Escape), each step announced. `.without_reordering()` turns it off and `.reorderable_with_buttons()` adds up and down buttons. A builder, a list `FileUpload` with `.reorderable()` and a `TagsInput` with `.reorderable()` move the same way; a `KeyValue`'s pairs are a map and keep no order |
| `->defaultItems(1)`, `->minItems(1)`, `->maxItems(8)` | `.default_items(1)`, `.min_items(1)` and `.max_items(8)`: a form without a value starts with the larger of the first two, so a modal that needs one item opens with it, and a start past `max_items` fails the boot |
| `->addBetweenAction(..)`, `->addActionAlignment(Alignment::End)`, `->deleteAction(fn (Action $action) => $action->requiresConfirmation())`, `->cloneable()`, `->collapsed()` | `.add_between()`, `.add_action_alignment(Alignment::End)`, `.requires_delete_confirmation()`, `.cloneable()`, `.collapsible()` and `.collapsed()`, on a repeater and a builder alike |
| `->extraItemActions([Action::make('sendEmail')->action(..)])` | `.extra_item_actions([ClientAction::copy("Copy email", Speaker::email)])`, typed `ClientAction`s of the item struct that the browser runs on the item's values (`copy`, or `set` from another field); an action on a field the items lack fails the boot |
| `->distinct()`, `->disableOptionsWhenSelectedInSiblingRepeaterItems()` | `.distinct()` and `.disable_options_when_selected_in_sibling_repeater_items()` on an item field, checked across the items on the server |
| `Builder::make('content')->blocks([Block::make('heading')->schema([...])])` | `Builder::new(Issue::sections).block(IssueSection::heading.icon(Icon::Heading2), \|heading\| heading.components((..)))`, over a `Json<Vec<E>>` of an enum that derives `halogen::Blocks` with `#[serde(tag = "type", content = "data")]`; a block type takes `label`, `icon`, `group` and its own `max_items`, and the builder `block_picker_columns`, `block_picker_width`, `searchable`, `block_icons`, `without_block_numbers` and `block_previews` |
| `Section::make()->footerActions([Action::make('save')->action(fn ($livewire, $component) => $livewire->saveFormComponentOnly($component))])` | `Section::new("Password").footer_actions([SaveSectionAction])` |
| `__('newsroom.headline')` as a label | `.label(Newsroom::Title)`, a key of the application's catalog: an enum that derives `halogen::i18n::Catalog`, registered with `Panel::catalog::<Newsroom>()`, whose every locale the boot checks |
| A custom field with its own view, or a `JsField` that a JavaScript framework renders | A type implementing `CustomField`, with its `COMPONENT` name and typed `Props`, built as `MapPicker::new(Venue::location, props)`. The application's asset module registers the control, either as a component of the panel's renderer with `registerHalogenComponent` or as a standard custom element, which every renderer hosts, with `registerHalogenElement`. `laravel make:halogen-component MapPicker` writes one, and `--element` writes the custom element. `CustomColumn`, `CustomEntry` and `CustomWidget` work alike |

### Files and rich content

| Filament 6 | Halogen |
|---|---|
| `FileUpload::make('cover')->image()->disk('local')->directory('covers')->visibility('private')` | `FileUpload::new(Post::cover).image().disk("local").directory("covers")`, on a column that holds a path. A disk named `public` is public and any other private, unless `.visibility(FileVisibility::Public)` says otherwise; a private file's preview and link are signed. Each file uploads as the user picks it and comes back as a token, which only the form, page or action it was uploaded for accepts |
| `->multiple()->maxFiles(10)->reorderable()->appendFiles()->panelLayout('grid')` | A `FileUpload` on a list column, such as `Json<Vec<String>>`, takes several files: `.max_files(10)`, `.min_files(..)`, `.reorderable()`, `.append_files()` and `.panel_layout(PanelLayout::Grid)` |
| `->acceptedFileTypes([...])`, `->minSize(..)`, `->maxSize(2048)`, `->imageAspectRatio('16:9')`, the image dimension rules | `.accepted_file_types(["image/jpeg", "image/png"])`, `.min_size_kb(..)`, `.max_size_kb(2_048)`, `.image_aspect_ratio(AspectRatio::new(16, 9))` and `.image_dimensions(ImageDimensions::new().min_width(640))`, checked by the file's content when it uploads and again on save |
| `->avatar()`, `->imageEditor()`, `->circleCropper()`, `->imageEditorAspectRatioOptions([...])`, `->automaticallyResizeImagesToWidth('1600')` | `.avatar()`, `.image_editor()`, `.circle_cropper()`, `.image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])`, `.automatically_crop_to(..)` and `.automatically_resize_to_width(1600)`; the browser crops, turns and scales the image before it uploads |
| `->downloadable()`, `->openable()`, `->storeFileNamesIn('attachment_file_names')`, `->getUploadedFileNameForStorageUsing(..)` | `.downloadable()`, `.openable()`, `.store_file_names_in(Meetup::slide_names)`, which a `Hidden` field of the same form holds (a `Json<BTreeMap<String, String>>` for a list, an `Option<String>` for one file), and `.file_name_using(\|name\| ..)` |
| A `FileUpload` in an action's `->schema([...])` or on a custom page's form | A `FileUpload` on the action's input, as `FileUpload::new(UploadSlidesInput::slides)`, uploads for that action alone, and a schema page's form, the profile's included, takes one as a resource's does. A repeater's items and a builder's blocks over a JSON list upload under the item field's path, such as `speakers.headshot`, while a bulk action's modal, a user menu action's and a `Repeater::has_many`'s items take no uploads, so a file field there fails the boot; a relation manager shows its file fields locked |
| `RichEditor::make('content')->toolbarButtons([['bold', 'italic'], ['h2', 'h3']])`, `->floatingToolbars([...])` | `RichEditor::new(Post::content).toolbar_buttons(&[&[RichEditorTool::Bold, RichEditorTool::Italic], &[RichEditorTool::H2, RichEditorTool::H3]])`, with `ToolbarButtonGroup::new("Heading", [..])` for a dropdown and `floating_toolbars([(RichEditorNode::Table, &[..][..])])`. On a `Json<Value>` column the editor writes TipTap's JSON instead of HTML; the server sanitizes every save against what the editor declares |
| `->fileAttachmentsDisk('local')->fileAttachmentsDirectory('posts')`, `->resizableImages()`, `->textColors([...])`, `->linkProtocols([...])` | `.file_attachments_disk("local").file_attachments_directory("posts")`, `.file_attachments_accepted_file_types(..)`, `.file_attachments_max_size_kb(..)`, `.resizable_images()`, `.text_colors([TextColor::new(..)])` and `.link_protocols(["webcal"])`; the attached images upload as a file field's do |
| `->customBlocks([MeetupCardBlock::class])`, a `RichContentCustomBlock` | `.custom_block::<MeetupCard>()` with `RichEditorTool::CustomBlocks`, where `MeetupCard` derives `halogen::Input`, `Serialize` and `Deserialize` and implements `halogen::rich_content::CustomBlock`: `ID`, `LABEL`, `icon()`, its `form` and its `render`, which the editor previews and the application renders |
| `->mentions([MentionProvider::make('@')->items(..)])`, `->mergeTags([...])` | `.mentions(Mentions::new(User::name).searchable_columns([User::name, User::email]))`, which searches the records of the mentioned model's resource under its policy, and `.merge_tags(SubscriberTag::options())` with `RichEditorTool::MergeTags` |
| `->plugins([...])` with a TipTap extension | `.plugin::<Callouts>()`, a `RichEditorPlugin` naming the elements, nodes and marks it keeps, whose extensions the asset module registers with `registerHalogenEditorExtensions` |
| `RichContentRenderer::make($post->content)->customBlocks([...])->mergeTags([...])->toHtml()` | `halogen::rich_content::render(&post.content).custom_block::<MeetupCard>().merge_tags(\|tag: SubscriberTag\| ..).file_attachments_disk("local").to_html().await?` |
| `MarkdownEditor::make('body')->fileAttachmentsDirectory('comments')` | `MarkdownEditor::new(Comment::body).toolbar_buttons(&[&[MarkdownEditorTool::Bold], &[MarkdownEditorTool::AttachFiles]]).file_attachments_directory("comments")`: an attached image goes in as `![name](token)`, and the save writes its public URL |

### Tables and filters

| Filament 6 | Halogen |
|---|---|
| `public static function table(Table $table): Table` | `fn table(table: Table<Post>) -> Table<Post>` |
| `TextColumn::make('user.name')` | `TextColumn::relationship(Post::user, User::name)` |
| `->color(fn (Post $record) => ..)`, `->tooltip(fn ..)`, `->description(fn ..)` on a column | `.color_using(..)`, `.tooltip_using(..)`, `.description_using(..)` and `.icon_using(..)`: closures over the record that the server runs for each row, returning typed colors and icons |
| `ColorColumn::make('color')` | `ColorColumn::new(Category::color)` |
| `TextColumn::make('email')->searchable(isIndividual: true, isGlobal: false)`, `->searchPlaceholder(..)`, `->searchDebounce('750ms')`, `->searchOnBlur()` | `.searchable_individually()` and `.without_global_search()` on a column, and `.search_placeholder(..)`, `.search_debounce(Duration::from_millis(750))` and `.search_on_blur()` on the table; `.search_using("name")` with a `#[search("name")]` method in the resource searches another way |
| `->defaultSort(..)` on several columns, a sort by a query | `.default_sort_by([..])`; the user's sort of several levels travels as `sort=-published_at,title`, each level whitelisted by the table, and a `#[sort("name")]` method sorts by a query |
| `->groups([Group::make('stage')->collapsible()])`, `->defaultGroup('stage')` | `.groups((Group::new(Post::stage).label("Stage").collapsible(), Group::date(Comment::created_at)))` and `.default_group(Group::new(Post::stage))`: the server orders by the group's key first and each page carries its group headings, which the user picks as `group=stage` in the URL |
| `Tab::make()->modifyQueryUsing(..)->badgeColor(..)`, `getDefaultActiveTab()` | `Tab::new("mine").query("mine")` with a `#[tab("mine")]` method, or `.constraint(..)` and `.filter(..)`; `.badge_count()`, `.badge_color(Color::Warning)`, and `Table::default_tab("mine")` |
| `SelectFilter::make('user')->relationship('user', 'name')`, `->multiple()` | `SelectFilter::relationship(Post::user, User::name)`, and `.multiple()` |
| A date range filter built from `Filter::make('created_at')->schema([DatePicker::make('from'), ..])` | `DateFilter::new(Subscriber::created_at)`, a range on one calendar with presets, and `.time()` for a time at each end |
| `Filter::make('mine')->query(fn (Builder $query) => ...)` | `QueryFilter::new("mine")`, with `#[filter("mine")] fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` in the resource |
| `Filter::make('reading_time')->schema([...])->query(fn (Builder $query, array $data) => ..)->indicateUsing(..)` | `QueryFilter::new("reading_time").schema(\|form: Form<ReadingTime>\| ..).indicators(..)`, with `#[filter("reading_time")]` on a resource method that receives the validated input |
| `QueryBuilder::make()->constraints([TextConstraint::make('email'), ..])` | `QueryBuilder::new().constraints((TextConstraint::new(Subscriber::email), SelectConstraint::new(..), DateConstraint::new(..), NumberConstraint::new(..), BooleanConstraint::new(..), RelationshipConstraint::new(..)))`, whose operators follow the column's type; the rule tree travels as `filter[..]` and the server checks it against `max_rules` and `max_depth` |
| `->filtersLayout(FiltersLayout::AboveContent)`, `->filtersFormColumns(3)` | `.filters_layout(FiltersLayout::AboveContent)` or `FiltersLayout::Dropdown`, and `.filters_form_columns(Breakpoints { sm: Some(2), lg: Some(3), ..Breakpoints::default() })` |
| `->deferFilters()`, `->filtersFormSchema(fn (array $filters) => [...])`, `Filter::make(..)->alwaysOn()` | Filters wait for Apply in the dropdown and modal layouts, which `.without_deferred_filters()` turns off and `.defer_filters()` turns on for the inline layouts; `.filters_form_schema((FiltersGrid::new(2).filters([..]), FiltersSection::new("..")))`, `.filters_form_width(..)`, `.filters_form_max_height(..)`, and `.always_on()` on a filter, beside an "Add filter" menu for the others |
| `->persistSearchInSession()`, `->persistFiltersInSession()`, `->persistSortInSession()` | Halogen's default: the browser remembers each user's last query of each list until logout, and `.without_query_persistence()` remembers none |
| Saved table views from a plugin | `Panel::saved_views::<SavedView>()`, with `#[halogen::saved_view(user = User)]` on the model that `halogen:install --saved-views` writes: each user saves, renames and deletes a list's query and column layout under a name and marks one as their default, sharing a view needs the policy's `share_views`, and `Table::without_saved_views()` keeps a list without the Views menu |
| `->paginated([10, 25, 50])`, `->defaultPaginationPageOption(25)`, `->paginated(false)`, `->extremePaginationLinks()`, `->paginationMode(PaginationMode::Simple)` | `.paginated([10, 25, 50])`, `.default_pagination_page_option(25)`, `.without_pagination()`, `.extreme_pagination_links()`, `.simple_paginate()` and `.cursor_paginate()`; `.infinite_scroll()` pages by cursor and loads the next page as the list's end scrolls into view |
| A bounded table sorted and searched in the browser | `.client_side()`, which sends every record at once and sorts and searches them without a request, under a row cap that the boot checks; its filters and tabs still ask the server |
| `->maxSelectableRecords(..)`, `->selectCurrentPageOnly()`, selecting every record | `.max_selectable_records(..)` and `.select_current_page_only()`; shift-click selects a range, and selecting every matching record sends the query with the records unchecked since, which the server honours under the selection cap |
| A table over an API through `->records(fn (..) => ..)` | A `#[derive(halogen::Row)]` struct with a `#[row(key)]` field, and a `TableSource<User>` whose `records(&SourceQuery, &User)` reads one `SourcePage` of rows; its `SORTABLE`, `SEARCHABLE` and `FILTERABLE` say what it can do, and the boot refuses a column or filter that claims more |
| `->poll('10s')` | `.poll(Duration::from_secs(10))`, and `.with_polling_toggle()` lets each viewer pause it, which the browser remembers for them |
| `->columnManagerLayout(ColumnManagerLayout::Modal)`, `->columnManagerColumns(2)` | `.column_manager_layout(ColumnManagerLayout::Modal)`, `.column_manager_columns(2)`. Each user can also pin, move and resize the columns and pick the rows' density, which starts at what `.density(TableDensity::Comfortable)` sets |
| `->stackedOnMobile()` | Halogen's default: below `sm`, every table shows each record as a card, and `.without_stacked_on_mobile()` keeps the rows |
| `Split::make([...])->from('md')`, `Stack::make([...])`, `Panel::make([...])->collapsible()`, `->contentGrid(['md' => 2, 'xl' => 3])` | `.columns_layout((Split::new((..)).from(Breakpoint::Md), ..))` with `Stack::new((..))` and `Panel::new((..)).collapsible()`, and `.content_grid(Breakpoints { md: Some(2), xl: Some(3), ..Breakpoints::default() })` |
| `->recordActionsPosition(RecordActionsPosition::BeforeColumns)` | `.record_actions_position(RecordActionsPosition::BeforeColumns)`; when a wide table scrolls sideways, its checkboxes, title column and row actions stay in place |
| `->striped()`, `->recordClasses(fn (Comment $record) => ..)` | `.striped()`, and `.record_color(\|comment: &Comment\| ..)`, which returns an `Option<Color>` instead of CSS classes |
| `->selectable()` | `.selectable()`, when record actions read the selection |
| `->recordUrl(null)` | `.without_record_url()` |

### Exports and imports

| Filament 6 | Halogen |
|---|---|
| `ExportAction::make()->exporter(PostExporter::class)` in the list's header | The resource's `fn export(action: ExportAction<Post>) -> ExportAction<Post>`, which the list's header shows unless `add_export()` places it in `index_header_actions` or `toolbar_actions`. It writes the table's columns as the user sees them, and its dialog lets the user check columns, pick a format and see how many records the file holds. `laravel make:halogen-exporter Post` writes one |
| `ExportColumn::make('canonical_url')->label(..)`, `ExportColumn::make('tags.name')`, `->counts('comments')`, `->state(fn ..)`, `->formatStateUsing(fn ..)`, `->prefix()`, `->suffix()`, `->limit()` | `.columns((ExportColumn::new(Post::canonical_url).label("Original URL"), ExportColumn::relationship(Post::tags, Tag::name).separator("; ")))`, `ExportColumn::count(Post::comments)`, `.state(\|post: &Post\| ..)`, `.format(\|stage: Stage\| ..)`, `.prefix(..)`, `.suffix(..)` and `.limit(n)` |
| `->formats([ExportFormat::Xlsx, ExportFormat::Csv])`, `->enableVisibilityByDefault` and the column selection's defaults | `.formats([ExportFormat::Xlsx, ExportFormat::Csv])`, the first chosen until the user picks another, and `.without_default_selection()`. A CSV file streams up to `max_rows`; a larger list, `queued()` or a workbook runs over a queue batch and notifies the user, which needs the panel's `database_notifications` |
| `ExportBulkAction::make()` | `actions.add::<ExportBulkAction>()` in `toolbar_actions`, the same dialog over the selected records |
| `ImportAction::make()->importer(PostImporter::class)` | The resource's `fn import(action: ImportAction<Post>) -> ImportAction<Post>`. It reads a CSV file, whatever its separator and encoding, or an Excel workbook's first sheet, then writes each row through the resource's form, rules, policy, scope and hooks, over a queue batch. `laravel make:halogen-importer Post` writes one |
| `ImportColumn::make('email')->requiredMapping()->guess([...])->castStateUsing(fn ..)->example(..)`, `ImportColumn::make('category')->relationship(resolveUsing: 'name')` | `.columns([ImportColumn::new(Subscriber::email).required_mapping().guess(["E-mail"]).example("ann@example.com")])`, `.cast(\|cell\| ..)`, `.ignore_blank_state()`, `.separator(..)`, `.sensitive()`, and `ImportColumn::relationship(Post::category_id, Category::name).fallback("News")` |
| An importer's `resolveRecord()` | `.resolve_record(Post::canonical_url)`, which updates the record that holds the row's value or creates one; `.update_only()` creates none, `.fill_on_create(Subscriber::source, "import")` sets a column on the records it creates, and `.header_offset(n)` skips rows above the header |
| An importer's example CSV | Each column's `.example(..)` fills the dialog's "Download example CSV", at `{panel}/{resource}/import/example` |
| Authorizing who may export or import a resource's records | The policy's optional `export(user)` and `import(user)`, asked through `ResourceAbility::Export` and `Import`. An export needs `view_any` and then `export`, which allows when the policy has none; an import asks `import`, or else `create`, or `view_any` for an `update_only()` import. The list leaves out the buttons for a user the ability refuses, and the panel asks again on every request and in every job |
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
| `class Dashboard extends \Filament\Pages\Dashboard`, and more dashboards in the panel's pages | A type implementing `PanelPage` (its `User` and `SLUG`) and `Dashboard` (its `widgets`), registered with `.dashboard::<AdminDashboard>()`. The dashboard whose `SLUG` is empty is the panel's home page; another lives at `{panel}/{slug}` with `TITLE`, `NAVIGATION_LABEL`, `NAVIGATION_ICON`, `NAVIGATION_GROUP` and `NAVIGATION_SORT`, `fn authorize(user)` and `fn header_actions`. `Panel::home_url(..)` sends the panel's path elsewhere instead |
| `use HasFiltersForm;` with `filtersForm(Schema $schema)`, `HasFiltersAction` with `FilterAction`, `$persistsFiltersInSession` | `type Filters = DashboardFilters`, a struct that derives `halogen::Input`, laid out by `fn filters(form: Form<DashboardFilters>)`. Its values travel in the query string and the server validates them before any widget runs. `const HAS_FILTERS_IN_MODAL: bool = true` puts the form behind a Filters button in the header, and `const SHOULD_PERSIST_FILTERS: bool = true` has the browser remember each user's last filters |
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
| `FilamentTimezone::set('Asia/Ho_Chi_Minh')` | `Panel::timezone("Asia/Ho_Chi_Minh")`, and `timezone_using(\|user: &User\| user.timezone.clone())` to give each user their own zone. Columns, entries, pickers, date filters and exports all use it, and the application's code reads it with `halogen::i18n::timezone()` |
| `php artisan make:filament-resource Post --generate` | `laravel make:halogen-resource Post --generate`. The other generators are `make:halogen-relation-manager`, `make:halogen-exporter`, `make:halogen-importer`, `make:halogen-page`, `make:halogen-widget`, `make:halogen-component`, `make:halogen-action`, `make:halogen-theme` and `make:halogen-plugin`. They share the flags `--model`, `--path`, `--generate` (`-G`) and `--force` (`-F`), and refuse the ones they can't use |
| A `ClassGenerator` of your own that changes what a `make:filament-*` command writes | `laravel halogen:stubs`, which copies the generators' templates, both Halogen's and the renderer's, into `stubs/halogen/`, where you edit them |

### Tests

| Filament 6 | Halogen |
|---|---|
| `livewire(ListPosts::class)->assertCanSeeTableRecords($posts)` | `app.halogen().index::<PostResource>().acting_as(&user).await.assert_halogen().assert_can_see_table_records([post.id])` |
| `->searchTable('rust')`, `->sortTable('title', 'desc')`, `->filterTable('published')` | `.search("rust")`, `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, each called before `.index::<PostResource>()` |
| `->assertTableColumnExists('title')`, `->assertHasFormErrors(['title'])` | `.resource::<PostResource>()` types the page by its resource, and then `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])` take its columns |
| `->fillForm([...])->call('create')` | `.store::<PostResource>(FormData::new().set(Post::title, "Hello"))` |
| `->fillForm(['venue_id' => $venue->id])->assertSchemaStateSet(['capacity' => 120])` | `.form_state::<MeetupResource>(FormData::new()).set(Meetup::venue_id, venue.id)`, followed by `.assert_set(Meetup::capacity, 120)` |
| Creating or editing an option through a select's `createOptionForm` or `editOptionForm` | `.create_option::<MeetupResource, Venue>("venue_id", FormData::new().set(Venue::name, ..))` and `.update_option::<MeetupResource, Venue>("venue_id", venue.id, input)`, and `.option_form::<R>(field)` and `.edit_option_form::<R>(field, key)` read the modals' forms; a save flashes the record it chose as `option` |
| The options of a relationship select on a dashboard's filters | `.page_options::<AdminDashboard>("category_id")` |
| `->callAction('publish')` | `.call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })` |
| `->callAction('sync')` on the list, `->selectTableRecords($posts)->callAction(TestAction::make('publish')->table()->bulk())` | `.call_resource_action::<PostResource, SyncPartnerFeed>(())`, `.call_bulk_action::<PostResource, PublishSelected>([first.id, second.id], ())` |
| What a bulk run did with each record | `.assert_outcome(post.id, Outcome::Rejected)` on the page the run leads to, `.bulk_outcome()` for every record's, and `.assert_partial()`; `.versions([(post.id, version)])` before the run sends the versions that `requires_version()` checks |
| `->callAction(TestAction::make('regenerate')->schemaComponent('api_token'))` | `.call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())` |
| `livewire(Settings::class)->callAction('purge')` on a page's header | `.call_page_action::<SettingsPage, PurgeCache>(())`, for a schema page, a custom page and a dashboard alike |
| `->assertActionDisabled(TestAction::make('publish')->table($post))`, `->assertActionHasLabel('publish', 'Publish')`, `->assertActionVisible(DeleteAction::class)` on the edit page | `.assert_record_action_disabled::<Publish>(post.id, Some("tooltip"))`, `.assert_action_has_label::<Publish>("Publish")`, `.assert_header_action_visible::<DeleteAction>()` |
| `->assertNotified()`, `->assertNotified(Notification::make()->...)`, `->assertNotNotified()`, `->assertActionHalted('publish')` | `.assert_notified(Status::Success, "Post saved")` checks a toast's status and title, `.assert_notification(Notification::new("Post saved").status(..).body(..))` the whole toast; then `.assert_not_notified()` and `.assert_action_halted()` |
| Calling an `ExportAction` or an `ImportAction` | `.export::<PostResource>()`, `.export_with::<SubscriberResource>(ExportChoice::new().columns(["email"]).format(ExportFormat::Xlsx).keys([ann.id]))` and `.import::<SubscriberResource>(sheet, ImportMapping::new().column(Subscriber::first_name, "Name"))`, then `queue.assert_export_queued::<R, _>(jobs)` or `assert_import_queued` under the queue fake |
| Checking an exporter's rows or an importer's handling of a row | `.export_rows::<PostResource>(&user).await?` and `.export_rows_with::<R>(&user, choice).await?`, the CSV's rows as cells, and `.import_row::<SubscriberResource>(&user, [("Email", "ann@example.com")], ImportMapping::new()).await?`, an `ImportOutcome` |
| `livewire(AudienceOverview::class)`, testing a widget as a Livewire component | `.assert_widget_visible::<AudienceOverview>()` on a page that shows the widget, and `.widget_data::<AudienceOverview>().await`, which returns its data typed by its content |

## 3. A resource

A resource lives in `src/admin/resources/`, and the panel in `src/admin/mod.rs` registers it. `laravel make:halogen-resource Post --generate` writes one from the model's columns, together with a policy when the model has none. The `impl` block holds `form` and `table`, plus whichever optional functions from the tables above the resource needs:

```rust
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
use halogen::table::{FilterValue, IconColumn, QueryFilter, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{HasColor, HasOptions, Icon, Panel};
use halogen_react::React;
use laravel::db::Builder;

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
    }

    /// Authors reach only their own posts.
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    #[filter("mine")]
    fn mine(query: Builder<Post>, user: &User, _value: &FilterValue) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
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

- The `HasColor` derive on `Stage` gives `Stage::colors()`, which is why the trait is in scope, and `HasOptions` gives `Stage::options()`.
- `.renderer::<React>()`, which `halogen:install` writes, picks the renderer that draws the panel; the panel serves its bundle under `/vendor/halogen-react/`.
- The author select and the author filter list the users that the panel's resource for `User`, `StaffResource` here, shows the acting user, under that resource's query scope and policy. Without such a resource the panel doesn't boot.
- After a create, the post's edit page opens with a "Post created" toast; `create_page_redirect`, `created_notification` and the panel's `resource_create_page_redirect` change that.
- The browser remembers each user's last search, filters and sort of the list, and how they arranged its columns, until they log out. A list whose searches are private takes `.without_query_persistence()` and remembers no query, as `columns.md` explains.
- A phone sees each post of the list as a card with its actions, unless the table calls `.without_stacked_on_mobile()`.
- A cover image is one more field, `FileUpload::new(Post::cover).image().disk("local").directory("covers")`, and a list of export columns one more function, `fn export`, as `fields.md` and `resources.md` show.
- After every change, run the `panel_boots` test that `halogen:install` wrote, which reports all of the panel's problems in a single run.

## 4. An action

An action is a type that ties together its input, the modal that asks for it, who may run it and what it does. When the panel wraps its writes in `database_transactions()`, the action runs inside the write's transaction, so an error undoes what it wrote. `handle` returns the `ActionResult` that the user sees: a success or danger toast, a partial result, a notification of the application's own, or nothing, any of which can lead elsewhere through `.redirect(url)`.

```rust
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

- `actions.add::<Publish>()` lists the action: in the resource's `record_actions` for its rows, and in `edit_header_actions` or `view_header_actions` for a record page's header. An entry's `suffix_action::<Publish>()` shows it beside a value on the View page. Naming another resource's action fails to compile wherever it is named, and listing an action where it can't run, such as a record action in the list's header, fails the boot.
- For an action that must act on what the user saw, `.requires_version()` in the definition refuses a run on a post that changed after the page showed it.
- The key binding runs the action wherever its trigger appears, on the list's focused row or in a record page's header, and `?` opens a sheet of shortcuts that includes it.
- A `FileUpload` on the input, such as `FileUpload::new(UploadSlidesInput::slides)` over a `Json<Vec<String>>` field, uploads its files for this action alone. The run keeps them once `handle` succeeds and deletes them when it fails.
- `laravel make:halogen-action Publish --resource PostResource --input` writes an action like this one, authorized by the resource's policy, with its test. `--bulk` writes one that runs on the selected records, and `--page Settings` one for a page's header, a schema page's or a custom page's.

## 5. Tests

Feature tests live in `tests/`, as the framework's do. `halogen::testing` adds request helpers named after the resource's pages, and `assert_halogen()`, whose assertions are Filament's in snake case. Like the builders, the helpers take the model's columns, the resource, the actions and the widgets as typed values, so a test that names a column of another model fails to compile. A failed assertion begins with the page's status, message, component and URL.

```rust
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

`halogen:install` writes the `panel_boots` test, and `make:halogen-resource --generate` a smoke test and a schema snapshot for the resource. `testing.md` covers both, along with option forms, bulk outcomes, exports and imports, and every other helper.

## 6. Before you finish

- Run `cargo clippy --all-targets -- -D warnings` and `cargo test`, which includes the `panel_boots` test.
- An application with a theme rebuilds it whenever its components' classes change or Halogen is updated, with the command at the top of `resources/css/halogen/theme.css`: `npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify`. An application whose asset module is written in TypeScript rebuilds it with its Vite config, which keeps the panel's shared modules external.
- After a migration, run `laravel halogen:doctor`. It reports a table or column that the database lacks, a field whose nullability differs from its column's, a unique field, a relation's key or a sortable column without an index, and the panel defaults that aren't safe outside local development.
- Schedule `halogen:prune`, which deletes the uploads that no save took and the export and import files past the panel's `exports_retention`.
- Read a compile error to the end, where Halogen names the column type, the policy method or the builder that would fit.
