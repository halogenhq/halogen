---
name: halogen
description: Builds Halogen admin panels for Laravel for Rust, and translates Filament PHP resources, forms, live fields, tables, actions, custom fields and pages, panel configuration (renderer, colors, themes, icons, time zones, translated labels) and tests into Halogen's Rust. Use when adding or changing a resource, field, column, filter, action, relation manager, page, widget, custom component, theme or panel test, or when porting a Filament panel.
---

# Halogen

Halogen is an admin panel for Laravel for Rust, in the spirit of Filament. A resource is Rust code: an `impl` block under `#[halogen::resource]` whose fluent builders take the model's typed columns. The builders produce a versioned schema, and a renderer draws it in the browser as a single-page app. The panel names its renderer, `.renderer::<React>()` from the `halogen-react` crate, which embeds the prebuilt React bundle and serves it from the application's binary, so the application writes no frontend code for a resource.

Three layers catch mistakes, in this order:

1. The compiler catches most of them: a column of another model, a builder that doesn't fit the column's type, an action that isn't the resource's.
2. The panel's boot check catches the rest of the code's before the panel serves a page, and reports every problem at once: a missing renderer among them.
3. `laravel halogen:doctor` checks the database and the configuration against the panel.

## 1. Read the installed docs first

The `halogen` crate ships its Markdown docs for the exact version that this project's `Cargo.lock` resolves. Never guess an API from Filament or from memory: read the page, then the rustdoc in the same crate source. This prints the docs' directory:

```sh
.agents/skills/halogen/scripts/docs-path.sh
```

| Topic | Page |
|---|---|
| Installing `halogen` and `halogen-react`, `halogen:install`, the first resource, and the generators with their templates | `installation.md` |
| Resources: the model, the policy, pages, query scopes, hooks, changes to the form's data, the form's sticky buttons and autosave, redirects and toasts after a save, links that fill the create page, View pages, relation managers, imports and exports | `resources.md` |
| Form fields, their validation, values filled on create, layouts and sections that save alone, conditions and live fields | `fields.md` |
| Table columns, search, sorting, pagination, tabs, rows and their keyboard, selection, and each user's column layout | `columns.md` |
| Table filters | `filters.md` |
| Record, resource, bulk, page, user menu, form and URL actions: where each shows, their modals, key bindings, results and downloads | `actions.md` |
| The entries of View pages and forms | `entries.md` |
| The panel: its renderer, branding and colors, the custom theme and icons, navigation, layout, languages and the application's catalogs, time zones, auth pages, transactions, the dashboard and widgets, schema pages, notifications | `panel.md` |
| Plugins, asset modules, custom fields, columns, entries, widgets and pages, written for the panel's renderer or as custom elements that any renderer hosts, and render hooks | `plugins.md` |
| What a renderer is, the bundle it serves, and the contract it keeps | `renderers.md` |
| What the panel guards, and what stays the application's job | `security.md` |
| Feature tests and the boot check | `testing.md` |
| Deploying, and checking a release with `halogen:doctor` | `deployment.md` |
| Upgrading Halogen | `upgrade.md` |
| Supported Rust and Laravel for Rust versions, and the schema's version | `version-support.md` |
| How Halogen compares with Filament | `positioning.md` |
| Contributing to Halogen itself | `contributing.md` |

For the framework itself, such as models, queries, validation, policies and tests, load the `writing-laravel-rust-apps` skill and read the framework's docs.

## 2. From Filament to Halogen

Halogen reuses Filament's names in Rust's form. Translate the concept, not the PHP:

- **Columns are typed.** A field, column, filter or entry takes the model's column, such as `Post::title`, never a string, and so does the resource's `record_title_attribute`. Each model with a resource needs a `halogen::columns!(Post);` line after its `#[model]` struct. A builder that doesn't fit the column's type, such as a `Toggle` on a `String`, fails to compile.
- **Lists are tuples,** which mix components of different types, as `form.components((TextInput::new(Post::title), Toggle::new(Post::published)))`. A list of one is `(component,)`.
- **Resources, actions, plugins and the renderer are types,** not strings or instances. The panel adds `.resource::<PostResource>()`, `.plugin::<Redirects>()` and `.renderer::<React>()`; an action implements `halogen::Action<PostResource>`, and the resource's lists and the tests name it as `Publish`.
- **Enums carry their metadata.** Derives on an enum give its labels, colors, icons and descriptions, which builders take as `Stage::options()`, `Stage::colors()` and their kin.
- **The policy guards everything.** A resource can't omit `policy`, and every page, write, option and action asks it. Filament's `canCreate()` and its kin are the policy's `create` and its kin.
- **The server is the source of truth.** Conditions such as `visible_when` run in the browser and again on the server, which validates and writes only what the page shows the user. A live field's hook runs on the server only, and a value that the user may not choose, such as a post's author, is set on the server with `Hidden::fill_on_create`.
- **Constructors are `new`, and getters drop the `get` prefix.** A condition is a typed expression, never a closure over `$get`.

When a Filament feature appears neither in these tables nor in the docs, Halogen may lack it. Say so, rather than invent an API or work around the gap.

### Resources and pages

| Filament 6 | Halogen |
|---|---|
| `protected static ?string $model = Post::class;`, `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel` | `#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title, navigation_icon = Icon::Newspaper, navigation_group = Desk::Newsroom, navigation_sort = 1, slug = "articles", model_label = "article")]` on `impl PostResource` |
| `getEloquentQuery()` | `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, which scopes every read and write |
| `getRelations()` | `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`, with `managers.add::<CommentsRelationManager>()` |
| The pages' `beforeCreate()`, `afterCreate()`, `beforeSave()`, `afterSave()`, and `DeleteAction`'s `before()` and `after()` | The resource's `before_create(user)`, `after_create(record, user)`, `before_save(record, user)`, `after_save(record, user)`, `before_delete(record, user)` and `after_delete(record, user)`, which a bulk delete runs too |
| `mutateFormDataBeforeCreate(array $data)`, `mutateFormDataBeforeSave`, `mutateFormDataBeforeFill` | `fn mutate_before_create(data: &mut FormData<Post>, user: &User) -> laravel::Result<()>`, `mutate_before_save(data, record, user)` and `mutate_before_fill(data, record, user)`, which read with `data.get(Post::title)` and write with `data.set(Post::title, ..)` |
| `$panel->resourceCreatePageRedirect('index')`, `resourceEditPageRedirect('view')` | `.resource_create_page_redirect(RedirectPage::Index)`, `.resource_edit_page_redirect(RedirectPage::View)` |
| A page's `getRedirectUrl()` | The resource's `fn create_page_redirect(post: &Post) -> ResourcePage<'_, i64>` and `fn edit_page_redirect`, returning such as `ResourcePage::Index` |
| `getCreatedNotification()`, `getSavedNotification()` | The resource's `fn created_notification(post: &Post) -> Option<Notification>` and `fn saved_notification`. Without them, a toast names the model and the record's title, as "Post saved", with a View link |
| `EditRecord::stickyFormActions()` | On by default: the create and edit forms keep Save and Cancel in a bar at the bottom of the window, and ⌘S or Ctrl+S saves. `#[halogen::resource(.., without_sticky_form_actions)]` keeps them below the form. `autosave = Duration::from_secs(5)` saves the edit page on its own after a pause |
| A create page's URL that fills its form, `CreateAction::make()->fillForm([...])` | `CommentResource::create_url_with(\|data\| data.set(Comment::post_id, post.id))`, which writes `?fill[post_id]=..`. The page ignores a value for a field that the user may not see or change |
| A custom `Page` with its own Blade or Livewire view, and its `getHeaderActions()` | A `CustomPage`, whose component the application's asset module registers and which receives the typed `Props` that its `props(user)` computes. `header_actions` lists `PageAction`s, the same types a schema page's header takes, which the panel authorizes and runs on the server. `laravel make:halogen-page Calendar --custom` writes one |

### Forms

| Filament 6 | Halogen |
|---|---|
| `public static function form(Schema $schema): Schema` | `fn form(form: Form<Post>) -> Form<Post>` |
| `public static function infolist(Schema $schema): Schema` | `fn infolist(infolist: Infolist<Post>) -> Infolist<Post>`, with `TextEntry::new(Post::title)` |
| `TextInput::make('title')` | `TextInput::new(Post::title)` |
| `->maxLength(255)`, `->hiddenOn(Operation::Edit)` | `.max_length(255)`, `.hidden_on(Operation::Edit)` |
| `->components([...])`, `->schema([...])` | `.components((...))`, `.schema((...))`, with a tuple |
| `Select::make('user_id')->relationship('user', 'name')` | `Select::relationship(Post::user_id, User::name)` |
| `Select::make('stage')->options(Stage::class)` | `Select::new(Post::stage).enum_options()`, on an enum that derives `halogen::HasLabel` and `halogen::HasOptions` |
| An enum that implements `HasColor`, `HasIcon` and `HasDescription` | `#[derive(halogen::HasColor, halogen::HasIcon, halogen::HasDescription)]` with `#[color(Success)]`, `#[icon(CircleCheck)]` and `#[description("..")]` on each variant, passed on as `.colors(Stage::colors())`, `.icons(Stage::icons())` and `.descriptions(Visibility::descriptions())` |
| `Hidden::make('user_id')->default(auth()->id())` with a check on the server | `Hidden::fill_on_create(Post::user_id, \|user: &User\| user.id)`, which the server writes on create whatever the input holds |
| `->visible(fn (Get $get): bool => $get('published'))` | `.visible_when(field(Post::published).is_true())` |
| `->visible(fn (Get $get): bool => $get('reserved_seats') >= $get('capacity'))` | `.visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity)))`, with `eq`, `is_in`, `filled`, `blank`, `gt`, `lt`, `contains`, `starts_with`, `count_gt`, `and`, `or` and `not` |
| `->live()->afterStateUpdated(fn (Set $set, $state) => $set('capacity', ...))` | `.after_state_updated(fill_capacity)`, with `async fn fill_capacity(state: &mut FormState<Meetup>, user: &User) -> laravel::Result<()>`, which reads with `state.get(Meetup::venue_id)`, writes with `state.set(Meetup::capacity, ..)`, and changes other fields with `set_options`, `set_hidden`, `set_required` and `set_disabled`, on the server |
| `->live(onBlur: true)`, `->live(debounce: 500)` | `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))` |
| `->hintAction(..)`, `->prefixAction(..)`, `->suffixAction(Action::make('regenerate')->action(fn (Set $set) => $set('api_token', Str::random(40))))`, `Actions::make([...])` | `.hint_action::<A>()`, `.prefix_action::<A>()`, `.suffix_action::<RegenerateApiToken>()` and `halogen::form::Actions::new().add::<A>()`, where `impl FormAction<User> for RegenerateApiToken` changes the unsaved form with `state.set(User::api_token, ..)` in its `handle`, and the save writes it |
| `Section::make()->footerActions([Action::make('save')->action(fn ($livewire, $component) => $livewire->saveFormComponentOnly($component))])` | `Section::new("Password").footer_actions([SaveSectionAction])` |
| `__('newsroom.headline')` as a label | `.label(Newsroom::Title)`, a key of the application's catalog: an enum that derives `halogen::i18n::Catalog`, registered with `Panel::catalog::<Newsroom>()`, whose every locale the boot checks |
| A custom field with its own view, or a `JsField` rendered by a JavaScript framework | A type that implements `CustomField`, with its `COMPONENT` name and typed `Props`, built as `MapPicker::new(Venue::location, props)`. The application's asset module registers its control: a component of the panel's renderer with `registerHalogenComponent`, or a standard custom element with `registerHalogenElement`, which any renderer hosts. `laravel make:halogen-component MapPicker` writes one, and `--element` writes the custom element; `CustomColumn`, `CustomEntry` and `CustomWidget` work the same way |

### Tables and filters

| Filament 6 | Halogen |
|---|---|
| `public static function table(Table $table): Table` | `fn table(table: Table<Post>) -> Table<Post>` |
| `TextColumn::make('user.name')` | `TextColumn::relationship(Post::user, User::name)` |
| `SelectFilter::make('user')->relationship('user', 'name')` | `SelectFilter::relationship(Post::user, User::name)` |
| `Filter::make('mine')->query(fn (Builder $query) => ...)` | `QueryFilter::new("mine")`, with a `#[filter("mine")] fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` in the resource |
| `->persistSearchInSession()`, `->persistFiltersInSession()`, `->persistSortInSession()` | On by default: the browser keeps each user's last query of each list, and forgets it at logout. `.without_query_persistence()` keeps none |
| `->columnManagerLayout(ColumnManagerLayout::Modal)`, `->columnManagerColumns(2)` | `.column_manager_layout(ColumnManagerLayout::Modal)`, `.column_manager_columns(2)`. Each user also pins, moves and sizes the columns and chooses the rows' density, which `.density(TableDensity::Comfortable)` starts |
| `->selectable()` | `.selectable()`, for the record actions that read the selection |
| `->recordUrl(null)` | `.without_record_url()` |

### Actions

| Filament 6 | Halogen |
|---|---|
| `Action::make('publish')->schema([...])->action(fn (Post $record) => ...)` | `#[derive(Action)] struct Publish;` and `impl Action<PostResource> for Publish`, with `definition`, `authorize` and `handle` |
| `->recordActions([...])`, `->toolbarActions([...])` | `fn record_actions(actions: Actions<Self>) -> Actions<Self>`, with `actions.add::<Publish>()`, and `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` |
| `getHeaderActions()` of `ListPosts`, `CreatePost`, `EditPost` and `ViewPost` | The resource's `fn index_header_actions`, `create_header_actions`, `edit_header_actions` and `view_header_actions`, each taking and returning `Actions<Self>` |
| A header action without a record, such as `Action::make('sync')` on `ListPosts` | `impl ResourceAction<PostResource> for SyncPartnerFeed`, whose `authorize` and `handle` take the user alone, listed with `actions.add_resource_action::<SyncPartnerFeed>()` in a header or the toolbar |
| `BulkAction::make('publish')->authorizeIndividualRecords('publish')->action(fn (Collection $records) => $records->each(...))` | `impl BulkAction<PostResource> for PublishSelected`, whose `handle` takes one record; the panel authorizes and runs each, and `.atomic()` runs all or none |
| `BulkAction::make('email')->action(fn (Collection $records) => ...)` that handles the records together | `impl BulkCollectionAction<SubscriberResource>`, listed with `actions.add_collection::<EmailSelectedSubscribers>()` |
| `$action->reportBulkProcessingFailure(..)` | `Err(Skip("not ready".into()).into())` or `Err(Fail("..".into()).into())` from a bulk action's `handle`, which the toast counts by reason |
| `->accessSelectedRecords()`, `->deselectRecordsAfterCompletion()` | `.access_selected_records(CopyCategoryInput::posts)`, `.deselect_records_after_completion()` |
| `->keyBindings(['mod+p'])` | `.key_bindings([KeyBinding::primary(Key::P)])`, or `KeyBinding::new(Key::A)` for a single key. The boot rejects bindings that clash on a page or take the panel's own |
| `Notification::make()->title('Published.')->success()->send()` | `ActionResult::success("Published.")`, or `ActionResult::danger(..)`, `ActionResult::notify(notification)` and `ActionResult::none()` |
| `->successRedirectUrl(..)`, `$action->redirect(..)` | `.redirect(url)` on the result, `.redirect_external(url)` for another site, and `.open_in_new_tab()` |
| `->action(fn (Post $record) => response()->streamDownload(...))` | `.downloads()` in the definition, and `ActionResult::download(Download::try_stream(..))` from `handle` |
| `Action::make('original')->url(fn (Post $record) => ...)->openUrlInNewTab()` | `UrlAction::new("Open original").url(\|post: &Post\| ..).open_url_in_new_tab()`, listed with `add_url` |
| `ReplicateAction::make()->excludeAttributes([...])->mutateRecordDataUsing(...)` | `add_with::<ReplicateAction>(\|definition\| definition.excluded_attributes((Meetup::slides,)).mutate_record_data_using(\|data, meetup\| ..))` |

### The panel and its look

| Filament 6 | Halogen |
|---|---|
| `$panel->path('admin')->resources([...])`, `->plugin(...)` | `Panel::new(AdminPolicy::view_panel).renderer::<React>().path("/admin").resource::<PostResource>()`, `.plugin::<Redirects>()`. The renderer comes from the `halogen-react` crate, and a panel without one fails to boot |
| `->colors(['primary' => Color::Indigo])` | `.colors(Colors::new().primary("#1447e6"))`, with any opaque CSS color, such as `royalblue` or `oklch(0.505 0.2 268)`. The panel derives the shades that keep their contrast in light and dark mode |
| `->font('Lexend')` | `.font(Font::new("Lexend").url("/fonts/lexend.css"))`, with `mono_font` and `serif_font` |
| `php artisan make:filament-theme`, `->viteTheme('resources/css/filament/admin/theme.css')` | `laravel make:halogen-theme`, which writes `resources/css/halogen/theme.css` and adds `.theme("/build/halogen/theme.css")`. The entry imports the renderer's stylesheet (`@halogenhq/react/app.css`) and adds the application's components with `@source`; the Tailwind CLI compiles both in one pass into `public`, and the panel loads the result in place of its own stylesheet. Rebuild the theme whenever Halogen is updated |
| The `fi-` classes that a theme targets | The `data-halogen-layout`, `data-halogen-navigation`, `data-halogen-page-header`, `data-halogen-table` and `data-halogen-form` attributes, which every renderer renders |
| `Heroicon::OutlinedNewspaper` | `Icon::Newspaper`, a [lucide](https://lucide.dev/icons) icon |
| `FilamentIcon::register([TablesIconAlias::SEARCH_FIELD => ..])` | `Panel::icons([(IconAlias::TablesSearchField, Icon::TextSearch)])`, with `Icon::custom("forge-anvil")` for an icon that an asset module registers with `registerHalogenIcon`, as lucide's icon node |
| `FilamentAsset::register([Js::make(..)])` for a plugin's or the application's scripts | `.asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))`, an ES module typed by the renderer it is written for, or `AssetModule::new::<CustomElements>(..)` for custom elements, which every renderer loads. A plugin embeds its module with `AssetModule::embedded::<T>(..)` |
| `FilamentTimezone::set('Asia/Ho_Chi_Minh')` | `Panel::timezone("Asia/Ho_Chi_Minh")`, with `timezone_using(\|user: &User\| user.timezone.clone())` for each user's own zone. Columns, entries, pickers, date filters and exports follow it, and the application's code reads it with `halogen::i18n::timezone()` |
| `php artisan make:filament-resource Post --generate` | `laravel make:halogen-resource Post --generate`. The other generators are `make:halogen-relation-manager`, `make:halogen-exporter`, `make:halogen-importer`, `make:halogen-page`, `make:halogen-widget`, `make:halogen-component`, `make:halogen-action`, `make:halogen-theme` and `make:halogen-plugin`. They share the flags `--model`, `--path`, `--generate` (`-G`) and `--force` (`-F`), and refuse the ones they have no use for |
| A `ClassGenerator` of yours that changes what a `make:filament-*` command writes | `laravel halogen:stubs`, which copies the generators' templates, Halogen's and the renderer's, to `stubs/halogen/` for you to edit |

### Tests

| Filament 6 | Halogen |
|---|---|
| `livewire(ListPosts::class)->assertCanSeeTableRecords($posts)` | `app.halogen().index::<PostResource>().acting_as(&user).await.assert_halogen().assert_can_see_table_records([post.id])` |
| `->searchTable('rust')`, `->sortTable('title', 'desc')`, `->filterTable('published')` | `.search("rust")`, `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, before `.index::<PostResource>()` |
| `->assertTableColumnExists('title')`, `->assertHasFormErrors(['title'])` | `.resource::<PostResource>()`, which types the page by the resource, then `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])` |
| `->fillForm([...])->call('create')` | `.store::<PostResource>(FormData::new().set(Post::title, "Hello"))` |
| `->fillForm(['venue_id' => $venue->id])->assertSchemaStateSet(['capacity' => 120])` | `.form_state::<MeetupResource>(FormData::new()).set(Meetup::venue_id, venue.id)`, then `.assert_set(Meetup::capacity, 120)` |
| `->callAction('publish')` | `.call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })` |
| `->callAction('sync')` on the list, `->selectTableRecords($posts)->callAction(TestAction::make('publish')->table()->bulk())` | `.call_resource_action::<PostResource, SyncPartnerFeed>(())`, `.call_bulk_action::<PostResource, PublishSelected>([first.id, second.id], ())` |
| `->callAction(TestAction::make('regenerate')->schemaComponent('api_token'))` | `.call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())` |
| `livewire(Settings::class)->callAction('purge')`, on a page's header | `.call_page_action::<SettingsPage, PurgeCache>(())`, for a schema page or a custom page |
| `->assertActionDisabled(TestAction::make('publish')->table($post))`, `->assertActionHasLabel('publish', 'Publish')`, `->assertActionVisible(DeleteAction::class)` on the edit page | `.assert_record_action_disabled::<Publish>(post.id, Some("tooltip"))`, `.assert_action_has_label::<Publish>("Publish")`, `.assert_header_action_visible::<DeleteAction>()` |
| `->assertNotified()`, `->assertNotified(Notification::make()->...)`, `->assertNotNotified()`, `->assertActionHalted('publish')` | `.assert_notified(Status::Success, "Post saved")` for the status and title, `.assert_notification(Notification::new("Post saved").status(..).body(..))` for the whole toast, `.assert_not_notified()`, `.assert_action_halted()` |
| `livewire(AudienceOverview::class)`, a widget tested as a Livewire component | `.assert_widget_visible::<AudienceOverview>()` on the page that shows it, and `.widget_data::<AudienceOverview>().await`, the widget's data typed by its content |

## 3. A resource

A resource lives in `src/admin/resources/` and is registered on the panel in `src/admin/mod.rs`. `laravel make:halogen-resource Post --generate` writes one from the model's columns, with a policy when the model has none. Its `impl` block holds `form` and `table`, and the optional functions that the tables above name:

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

- `Stage::colors()` comes from the `HasColor` derive on `Stage`, which is why the trait is imported, and `Stage::options()` from `HasOptions`.
- `.renderer::<React>()` is the panel's renderer, which `halogen:install` writes. The panel serves its bundle at `/vendor/halogen-react/`.
- The author select and filter offer the users that the panel's resource for `User`, here `StaffResource`, shows the acting user, within its query scope and policy. Without such a resource the panel fails to boot.
- A create opens the post's edit page with a "Post created" toast. `create_page_redirect`, `created_notification` and the panel's `resource_create_page_redirect` change that.
- The browser keeps each user's last search, filters and sort of the list, and each user's arrangement of its columns, until they log out. `.without_query_persistence()` keeps no query for a list whose searches are private, as `columns.md` describes.
- After each change, run the `panel_boots` test that `halogen:install` wrote, which reports all of the panel's problems in one run.

## 4. An action

An action is a type that bundles its input, the modal that collects it, who may run it and what it does. When the panel wraps its writes in `database_transactions()`, the action runs inside the write's transaction, so an error rolls back what it wrote. `handle` returns the `ActionResult` that the user sees: a success or danger toast, a notification of your own, or none, each of which may lead elsewhere with `.redirect(url)`.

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

- List it with `actions.add::<Publish>()` in the resource's `record_actions` for its rows, and in `edit_header_actions` or `view_header_actions` for a record page's header. Naming an action that isn't the resource's fails to compile wherever it is named, and placing one where it can't run, such as a record action in the list's header, fails the boot.
- Its key binding runs it where its trigger shows, on the focused row of the list or in a record page's header, and the shortcut sheet that `?` opens lists it.
- `laravel make:halogen-action Publish --resource PostResource --input` writes an action like this one, authorized by the resource's policy, and its test. `--bulk` writes one that runs on the selected records, and `--page Settings` one for the header of a page, a schema page or a custom page.

## 5. Tests

Feature tests go in `tests/`, as the framework's do. `halogen::testing` adds request helpers named after the resource's pages, and `assert_halogen()` with Filament's assertion names in snake case. Like the builders, they take the model's columns, the resource, the actions and the widgets as typed values, so a test that names another model's column fails to compile. A failed assertion starts with the page's status, message, component and URL.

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

## 6. Before you finish

- Run `cargo clippy --all-targets -- -D warnings` and `cargo test`, which runs the `panel_boots` test.
- An application with a theme rebuilds it whenever a component's classes change or Halogen is updated, with the command at the top of `resources/css/halogen/theme.css`: `npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify`. An application with an asset module written in TypeScript rebuilds it with its Vite config, which leaves the panel's shared modules external.
- After a migration, run `laravel halogen:doctor`. It reports a table or a column that the database lacks, a field whose nullability differs from its column's, a missing index under a unique field, a relation's key or a sortable column, and the panel's defaults that are unsafe outside local development.
- Read a compile error to its end, where Halogen names the column type, the policy method or the builder that would fit.
