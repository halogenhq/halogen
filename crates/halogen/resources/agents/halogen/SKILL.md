---
name: halogen
description: Builds Halogen admin panels for Laravel for Rust, and translates Filament PHP resources, forms, tables, actions and tests into Halogen's Rust. Use when adding or changing a resource, field, column, filter, action, relation manager, page, widget or panel test, or when porting a Filament panel.
---

# Halogen

Halogen is an admin panel for Laravel for Rust in the spirit of Filament. A resource is Rust: fluent builders bound to the model's typed columns, under `#[halogen::resource]`. The compiler catches most mistakes, the panel's boot check catches the rest of the code's before it serves a page, and `halogen:doctor` checks the database and the configuration against the panel.

## 1. Read the installed docs first

The `halogen` crate ships its Markdown docs for the exact version this project's `Cargo.lock` resolves. Never guess an API from Filament or from memory: read the page, then the rustdoc in the same crate source. Print the docs directory with:

```sh
.agents/skills/halogen/scripts/docs-path.sh
```

| Topic | Page |
|---|---|
| Installing, `halogen:install`, the first resource, and the generators with their templates | `installation.md` |
| Resources: the model, the policy, pages, query scopes, hooks, View pages, relation managers, imports and exports | `resources.md` |
| Form fields, their validation, layouts, conditions and live fields | `fields.md` |
| Table columns, search, sorting, pagination and tabs | `columns.md` |
| Table filters | `filters.md` |
| Record, bulk, page, user menu and URL actions, their modals and their results | `actions.md` |
| The entries of View pages and forms | `entries.md` |
| The panel: branding and colors, the custom theme and icons, navigation, layout, languages and the application's catalogs, time zones, auth pages, the dashboard and widgets, schema pages, notifications | `panel.md` |
| Plugins, asset modules, custom components and pages, render hooks | `plugins.md` |
| What the panel guards, and what stays the application's job | `security.md` |
| Feature tests and the boot check | `testing.md` |
| Deploying, and checking a release with `halogen:doctor` | `deployment.md` |
| Upgrading Halogen | `upgrade.md` |
| Supported Rust and Laravel for Rust versions, and the schema's version | `version-support.md` |
| How Halogen compares with Filament | `positioning.md` |
| Contributing to Halogen itself | `contributing.md` |

For the framework itself (models, queries, validation, policies, tests), load the `writing-laravel-rust-apps` skill and read the framework's docs.

## 2. From Filament to Halogen

Halogen reuses Filament's names in Rust's form. Translate the concept, not the PHP:

- **Columns are typed.** A field, column, filter or entry takes the model's column, such as `Post::title`, never a string, and so does the resource's `record_title_attribute`. Each model with a resource needs one `halogen::columns!(Post);` line after its `#[model]` struct. A builder that doesn't fit the column's type, such as a `Toggle` on a `String`, fails to compile.
- **Lists are tuples,** so that components of different types mix: `form.components((TextInput::new(Post::title), Toggle::new(Post::published)))`. A single component is `(component,)`.
- **Resources, actions and plugins are types,** not strings or instances: the panel adds `.resource::<PostResource>()` and `.plugin::<Redirects>()`, an action implements `halogen::Action<PostResource>`, and lists and tests name it as `Publish`.
- **Enums carry their metadata.** An enum's labels, colors, icons and descriptions come from derives on the enum, and a builder takes them as `Stage::options()`, `Stage::colors()` and their kin.
- **The policy guards everything.** `policy` is required, and every page, write, option and action checks it: Filament's `canCreate()` and its kin are the policy's `create` and its kin.
- **The server is the source of truth.** Conditions such as `visible_when` run in the browser and again on the server, which validates and writes only what the page shows.
- **Constructors are `new`, getters have no `get` prefix,** and conditions are typed expressions rather than closures over `$get`.

| Filament 6 | Halogen |
|---|---|
| `TextInput::make('title')` | `TextInput::new(Post::title)` |
| `->maxLength(255)`, `->hiddenOn(Operation::Edit)` | `.max_length(255)`, `.hidden_on(Operation::Edit)` |
| `->components([...])`, `->schema([...])` | `.components((...))`, `.schema((...))`, with a tuple |
| `protected static ?string $model = Post::class;`, `$recordTitleAttribute`, `$navigationIcon`, `$navigationGroup`, `$navigationSort`, `$slug`, `$modelLabel` | `#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title, navigation_icon = Icon::Newspaper, navigation_group = Desk::Newsroom, navigation_sort = 1, slug = "articles", model_label = "article")]` on `impl PostResource` |
| `Heroicon::OutlinedNewspaper` | `Icon::Newspaper`, a [lucide](https://lucide.dev/icons) icon |
| `FilamentIcon::register([TablesIconAlias::SEARCH_FIELD => ..])` | `Panel::icons([(IconAlias::TablesSearchField, Icon::TextSearch)])`, with `Icon::custom("forge-anvil")` for an icon that the asset module registers with `registerHalogenIcon` |
| `->colors(['primary' => Color::Indigo])` | `.colors(Colors::new().primary("#1447e6"))`, with any opaque CSS color, such as `royalblue` or `oklch(0.505 0.2 268)`, from which the panel derives the shades that keep their contrast in light and dark mode |
| `php artisan make:filament-theme`, `->viteTheme('resources/css/filament/admin/theme.css')` | `laravel make:halogen-theme`, which writes `resources/css/halogen/theme.css` and adds `.theme("/build/halogen/theme.css")`. The entry imports Halogen's stylesheet (`@halogenhq/react/app.css`) and adds the application's components with `@source`; the Tailwind CLI compiles both in one pass into `public`, and the panel loads the result in place of its own stylesheet. Rebuild it whenever Halogen is updated |
| The `fi-` classes that a theme targets | The `data-halogen-layout`, `data-halogen-navigation`, `data-halogen-page-header`, `data-halogen-table` and `data-halogen-form` attributes |
| `public static function form(Schema $schema): Schema` | `fn form(form: Form<Post>) -> Form<Post>` |
| `public static function table(Table $table): Table` | `fn table(table: Table<Post>) -> Table<Post>` |
| `public static function infolist(Schema $schema): Schema` | `fn infolist(infolist: Infolist<Post>) -> Infolist<Post>`, with `TextEntry::new(Post::title)` |
| `getEloquentQuery()` | `fn query(query: Builder<Post>, user: &User) -> Builder<Post>`, which scopes every read and write |
| `getRelations()` | `fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>`, with `managers.add::<CommentsRelationManager>()` |
| The create and edit pages' `beforeCreate()`, `afterCreate()`, `beforeSave()`, `afterSave()` | The resource's `before_create(user)`, `after_create(record, user)`, `before_save(record, user)`, `after_save(record, user)` |
| `->live()->afterStateUpdated(fn (Set $set, $state) => $set('capacity', ...))`, `->live(onBlur: true)`, `->live(debounce: 500)` | `.after_state_updated(fill_capacity)`, an `async fn fill_capacity(state: &mut FormState<Meetup>, user: &User) -> laravel::Result<()>` that reads with `state.get(Meetup::venue_id)` and writes with `state.set(Meetup::capacity, ..)` on the server; `.live_on_blur()`, `.live_debounced(Duration::from_millis(500))` |
| `FilamentTimezone::set('Asia/Ho_Chi_Minh')` | `Panel::timezone("Asia/Ho_Chi_Minh")`, with `timezone_using(\|user: &User\| user.timezone.clone())` for a user's own zone, which the columns, entries, pickers, date filters and exports follow |
| `__('forge.starts_at')` as a label | `.label(Forge::StartsAt)`, a key of the application's catalog, an enum that derives `halogen::i18n::Catalog`, registered with `Panel::catalog::<Forge>()`, whose every locale the boot checks |
| `Select::make('user_id')->relationship('user', 'name')` | `Select::relationship(Post::user_id, User::name)` |
| `Select::make('stage')->options(Stage::class)` | `Select::new(Post::stage).enum_options()`, on an enum that derives `halogen::HasLabel` and `halogen::HasOptions` |
| An enum that implements `HasColor`, `HasIcon` and `HasDescription` | `#[derive(halogen::HasColor, halogen::HasIcon, halogen::HasDescription)]` with `#[color(Success)]`, `#[icon(CircleCheck)]` and `#[description("..")]` on each variant, passed on as `.colors(Stage::colors())`, `.icons(Stage::icons())` and `.descriptions(Visibility::descriptions())` |
| `->visible(fn (Get $get): bool => $get('published'))` | `.visible_when(field(Post::published).is_true())` |
| `TextColumn::make('user.name')` | `TextColumn::relationship(Post::user, User::name)` |
| `SelectFilter::make('user')->relationship('user', 'name')` | `SelectFilter::relationship(Post::user, User::name)` |
| `Filter::make('mine')->query(fn (Builder $query) => ...)` | `QueryFilter::new("mine")`, with a `#[filter("mine")] fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>` in the resource |
| `->recordActions([...])` | `fn record_actions(actions: Actions<Self>) -> Actions<Self>`, with `actions.add::<Publish>()` |
| `->toolbarActions([...])` | `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` |
| `Action::make('publish')->schema([...])->action(fn (Post $record) => ...)` | `#[derive(Action)] struct Publish;` and `impl Action<PostResource> for Publish`, with `definition`, `authorize` and `handle` |
| `Notification::make()->title('Published.')->success()->send()` | `ActionResult::success("Published.")`, or `ActionResult::danger(..)`, `ActionResult::notify(notification)` and `ActionResult::none()`, each with `.redirect(url)` |
| `$panel->path('admin')->resources([...])`, `->plugin(...)` | `Panel::new(AdminPolicy::view_panel).path("/admin").resource::<PostResource>()`, `.plugin::<Redirects>()` |
| `php artisan make:filament-resource Post --generate` | `laravel make:halogen-resource Post --generate`. The other generators are `make:halogen-relation-manager`, `make:halogen-exporter`, `make:halogen-importer`, `make:halogen-page`, `make:halogen-widget`, `make:halogen-component`, `make:halogen-action`, `make:halogen-theme` and `make:halogen-plugin`, which share the flags `--model`, `--path`, `--generate` (`-G`) and `--force` (`-F`) and refuse the ones they have no use for |
| A `ClassGenerator` of yours that changes what a `make:filament-*` command writes | `laravel halogen:stubs`, which copies the generators' templates to `stubs/halogen/` for you to edit |
| `livewire(ListPosts::class)->assertCanSeeTableRecords($posts)` | `app.halogen().index::<PostResource>().acting_as(&user).await.assert_halogen().assert_can_see_table_records([post.id])` |
| `->searchTable('rust')`, `->sortTable('title', 'desc')`, `->filterTable('published')` | `.search("rust")`, `.sort(Post::title, SortDirection::Desc)`, `.filter(Post::published, true)`, before `.index::<PostResource>()` |
| `->assertTableColumnExists('title')`, `->assertHasFormErrors(['title'])` | `.resource::<PostResource>()`, which types the page by the resource, then `.assert_table_column_exists(Post::title)` and `.assert_has_form_errors([Post::title])` |
| `->fillForm([...])->call('create')` | `.store::<PostResource>(FormData::new().set(Post::title, "Hello"))` |
| `->callAction('publish')` | `.call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })` |
| `->assertActionDisabled(TestAction::make('publish')->table($post))`, `->assertActionHasLabel('publish', 'Publish')` | `.assert_record_action_disabled::<Publish>(post.id, Some("tooltip"))`, `.assert_action_has_label::<Publish>("Publish")` |
| `->assertNotified()`, `->assertNotNotified()`, `->assertActionHalted('publish')` | `.assert_notified(Status::Success, "Published.")`, `.assert_not_notified()`, `.assert_action_halted()` |
| `->fillForm(['venue_id' => $venue->id])->assertSchemaStateSet(['capacity' => 120])` | `.form_state::<MeetupResource>(FormData::new()).set(Meetup::venue_id, venue.id)`, then `.assert_set(Meetup::capacity, 120)` |
| `livewire(AudienceOverview::class)`, a widget tested as a Livewire component | `.assert_widget_visible::<AudienceOverview>()` on the page that shows it, and `.widget_data::<AudienceOverview>().await`, the widget's data typed by its content |

A Filament feature that is in neither the table nor the docs may not exist in Halogen. Say so rather than invent an API or work around it.

## 3. A resource

A resource is an `impl` block with `form` and `table` in `src/admin/resources/`, registered on the panel in `src/admin/mod.rs`. `laravel make:halogen-resource Post --generate` writes one from the model's columns, with its policy when the model has none.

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
use halogen::form::{DateTimePicker, Form, Operation, Section, Select, TextInput, Toggle, field};
use halogen::table::{FilterValue, IconColumn, QueryFilter, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{HasColor, HasOptions, Icon, Panel};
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
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .hidden_on(Operation::Edit),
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
        .resource::<StaffResource>()
        .resource::<PostResource>()
}
```

`Stage::colors()` comes from the `HasColor` derive on `Stage`, which is why the trait is imported. The author select and filter offer the users that the panel's resource for `User`, here `StaffResource`, shows the acting user, within its query scope and policy, so the panel fails to boot without that resource. Run the `panel_boots` test that `halogen:install` wrote after each change: it reports every problem of the panel's resources at once.

## 4. An action

An action is a type with its input, the modal that collects it, who may run it and what it does. When the panel has `database_transactions()`, it runs inside the write's transaction. `handle` returns the `ActionResult` that the user sees: a success or danger toast, a notification of your own, or none, with a redirect when the action leads elsewhere.

```rust
# // The samples compile against the demo app, The Forge, as if they were its own code.
# mod models { pub use app::models::*; }
# mod policies { pub use app::policies::*; }
# mod admin { pub mod resources { pub use app::admin::resources::*; } }
# fn main() {}
use halogen::form::DateTimePicker;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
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

List it in the resource's `record_actions` with `actions.add::<Publish>()`. An action that isn't one of the resource's fails to compile wherever it's named. `laravel make:halogen-action Publish --resource PostResource --input` writes such an action, authorized by the resource's policy, with its test; `--bulk` writes a bulk action of the selected records, and `--page Settings` an action of a page's header.

## 5. Tests

Write feature tests in `tests/`, as the framework's tests are. `halogen::testing` adds request helpers named after the resource's pages, and `assert_halogen()` with Filament's assertion names in snake case. Like the builders, they take the model's columns, the resource, the actions and the widgets as typed values, so a test that names another model's column fails to compile; a failed assertion starts with the page's status, message, component and URL:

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
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Hello"))
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Created.");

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
- After a migration, run `laravel halogen:doctor`. It reports a table or a column that the database lacks, a field whose nullability isn't its column's, a missing index under a unique field, a relation's key or a sortable column, and the panel's defaults that are unsafe outside local development.
- Read each compile error to the end: Halogen's errors name the column type, the policy method or the builder that fits.
