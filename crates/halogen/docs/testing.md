# Testing

- [Introduction](#introduction)
- [Setting up](#setting-up)
- [The boot check](#the-boot-check)
- [Visiting pages](#visiting-pages)
- [Asserting on pages](#asserting-on-pages)
- [Widgets](#widgets)
- [Relationship select options](#relationship-select-options)
- [Writing records](#writing-records)
- [Form input](#form-input)
- [Validation errors](#validation-errors)
- [Notifications and denied writes](#notifications-and-denied-writes)
- [Stale saves](#stale-saves)
- [Actions](#actions)
- [Live fields](#live-fields)
- [Form actions](#form-actions)
- [Relation managers](#relation-managers)
- [Schema pages](#schema-pages)
- [Smoke tests](#smoke-tests)
- [Schema snapshots](#schema-snapshots)
- [Write events](#write-events)
- [Security events](#security-events)
- [Database notifications](#database-notifications)
- [Exports and imports](#exports-and-imports)
- [Reference](#reference)

## Introduction

A Halogen page is an ordinary Inertia response, so a panel is tested with the feature tests that a Laravel for Rust application already has: send a request, then assert on the response. `halogen::testing` adds what a panel needs on top of them, and types it by your models, resources, actions and widgets. A test that names a column of another model, an action that the resource doesn't have or a widget whose data has no type fails to compile instead of failing when it runs.

It gives you:

- request helpers named after a resource's handlers, such as `app.halogen().edit::<PostResource>(post.id)`, so that a test never spells out the panel's URLs, with the table's search, sort and filters named by the model's columns;
- `FormData`, the input of a create, an update, a live field's change or a form action's run, typed by the model's columns;
- `assert_halogen()`, which reads a Halogen page and asserts on what it shows, under Filament's assertion names in snake case, such as `assert_can_see_table_records` and `assert_notified`;
- `assert_panel_boots` and `assert_plugin_conforms`, which run the panel's boot checks in a test;
- `assert_resource_smoke`, which walks a resource through its list, its pages and its writes, and checks that the panel refuses what the policy denies;
- `assert_schema_snapshot`, which keeps what each role sees of a resource in a file of its own;
- assertions over the framework's event, notification and queue fakes, for write and security events, database notifications, and queued exports and imports;
- `import_row` and `export_rows`, which write one row of an import and read the rows of an export with no file and no queue.

Test authorization end to end: sign in a user of each role and send the request through the panel's routes, as The Forge's feature tests do.

## Setting up

The helpers come with the `halogen` dependency. In a test under `tests/`, import their prelude beside the framework's:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_open_the_posts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource::<PostResource>();
    Ok(())
}
```

Each `#[laravel::test]` runs in an application of its own, and with `refresh_database()` in `src/testing.rs`, on a database of its own. The [Laravel for Rust testing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/testing.md) covers the factories, `acting_as` and the database assertions that this page uses.

The generators write the first tests of what they generate, each in a file under `tests/` that grows with the code:

| Command | Test file |
|---|---|
| `halogen:install` | `tests/panel_boots.rs`, the panel's [boot check](#the-boot-check) |
| `make:halogen-resource --generate` | `tests/<records>_resource.rs`, such as `tests/posts_resource.rs`: the resource's [smoke test](#smoke-tests) and [schema snapshot](#schema-snapshots) |
| `make:halogen-action` | `tests/<action>_action.rs`, which runs the action on a record, on selected records with `--bulk`, or from a schema page's header with `--page`, and asserts on what it answers |
| `make:halogen-plugin` | `tests/<plugin>_plugin.rs`, which checks that the plugin [conforms](#the-boot-check) |

A generated resource or action test signs in a user that the user model's factory makes, and runs on records that the resource model's factory makes. The command warns when a model it needs has no factory yet.

## The boot check

When the application boots, the panel checks its resources, pages and plugins, and fails the boot once, listing every problem it found:

- two resources or pages with one slug, or a slug that one of the panel's own routes takes, such as `login`;
- an empty label or title;
- a relationship field, filter or relation manager whose related model has no resource in the panel;
- what a resource's builder found wrong, such as a form field whose column isn't written as `Post::title`, a create that could leave a required column out, an invalid `regex`, or a cursor-paginated table sorted by a nullable column;
- a live field outside a resource's create and edit forms, or a form action outside those and a submitting schema page's form, such as in an action's modal;
- a plugin built for another schema version, two plugins with one ID, or a component that a plugin renders and none of its asset modules lists;
- a panel locale without messages, messages for a key that Halogen doesn't have, a time zone outside the IANA database, and an application catalog that lacks a locale of the panel or a message of one of its keys;
- with the application's configuration: a files disk that the configuration doesn't have or that is public, and an asset module or a host theme whose file isn't in the public directory.

```text
the panel at `/admin` can't boot:
- PostResource and ArticleResource share the slug `posts`, so only the first would be reachable: give each its own
- the `posts` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

`assert_panel_boots(&panel)` runs every check that the code decides alone, all but the configuration's, and panics with the same list. It registers the panel's plugins with their default config sections. `halogen:install` writes it into `tests/panel_boots.rs`, so that `cargo test` catches the mistake before a deploy does.

`assert_plugin_conforms::<User, P>()` checks the plugin `P` on its own, in a panel of its own for the user model `User`. The plugin must be built for this Halogen's schema version, boot with its default config section, list every component that it renders in one of its asset modules, and give each of its resources and render hooks a schema that reads back unchanged as the schema types that the renderer is generated from.

```rust,no_run,test_harness
#[test]
fn panel_boots() {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}

#[test]
fn the_redirects_plugin_conforms() {
    halogen::testing::assert_plugin_conforms::<app::models::User, app::admin::plugins::Redirects>();
}
```

The boot check reads the code alone. [`halogen:doctor`](deployment.md#checking-a-release) checks the resources against the database: a test runs it with `app.command("halogen:doctor --strict").await.assert_successful()`, which fails on any problem it finds.

## Visiting pages

`app.halogen()` returns a `TestPanel`, the panel mounted at `/admin`. Its request helpers take the resource as a type parameter and return the framework's `TestRequest`, which you authenticate and send as any other. A panel mounted elsewhere, with `Panel::path("/backoffice")`, takes the same path in its tests: `app.halogen().path("/backoffice")`.

Before the request, the table's state is set as its controls set it, as Filament's `searchTable`, `sortTable` and `filterTable` do:

| Helper | Query string |
|---|---|
| `search("rust")` | `search=rust` |
| `sort(Post::title, SortDirection::Desc)` | `sort=-title` |
| `sort_relationship(Post::user, User::name, SortDirection::Asc)` | `sort=user__name`, the relation column that shows the author's name |
| `filter(Post::published, true)` | `filter[published]=true`; a list sets each of its values, as `filter[stage][]=draft`, and a date filter takes its range as text, as `"2026-01-01..2026-01-31"` |
| `filter_relationship(Post::category, news.id)` | `filter[category]=…`, the related record that the relationship filter selects |
| `sort_computed("name", SortDirection::Asc)` | `sort=name`, the computed column that `TextColumn::computed` names |
| `filter_named("mine", true)` | `filter[mine]=true`, a query filter that the resource's `#[filter("mine")]` method applies, or a filter that the resource renamed with `name` |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2`, any other pairs, each encoded, brackets included |

`sort`, `sort_relationship`, `filter` and `filter_relationship` take the columns and relations of the resource's model. A query that names another model's column, or mixes the columns of two models, fails to compile, and so does the list of another model's resource after it. `SortDirection` comes with the prelude. What no column names, a computed column or a query filter, is named by text.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authors_see_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let tips = create!(Post::factory().published() { user: &author, title: "Rust tips" }).await?;
    let traps = create!(Post::factory() { user: &author, title: "Rust traps" }).await?;
    let theirs = create!(Post::factory() { title: "Rust news" }).await?;

    app.halogen()
        .search("rust")
        .sort(Post::title, SortDirection::Desc)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_table_column_exists(Post::title)
        .assert_table_filter_exists("published")
        .assert_count_table_records(2)
        .assert_can_see_table_records([tips.id, traps.id])
        .assert_can_not_see_table_records([theirs.id])
        .equals("records.data.0.title", "Rust traps");

    app.halogen()
        .filter(Post::published, true)
        .filter(Post::stage, Stage::Ready)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_can_see_table_records([tips.id]);

    app.halogen()
        .filter_named("mine", true)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_can_not_see_table_records([theirs.id]);

    app.halogen()
        .edit::<PostResource>(traps.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_form_field_exists("title")
        .equals("record.title", "Rust traps");
    Ok(())
}
```

`index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the URLs of the pages, for the framework's `from` and for `submitted_from`. A resource's own `create_url_with` builds a create page's URL with the [values that start its fields](resources.md#linking-to-a-resources-pages), which `app.get(&url)` visits and `form_field(name)["default"]` reads.

## Asserting on pages

`response.assert_halogen()` reads the response's Inertia page, as the framework's `assert_inertia()` does, and returns an `AssertableHalogenPage`. Use it in place of `assert_inertia().component("Halogen/…")`: the framework's `component` assertion looks for a page file in your application's `resources/js/pages`, and Halogen's pages live in its own bundle. A redirect isn't a page, so `assert_halogen()` panics on one, naming its status and where it leads: send the request with `follow_redirects()` to assert on the page it leads to.

`resource::<PostResource>()` asserts that the page is the resource's, by its slug, and types the page by the resource from there on. The assertions that name the model's columns then take them typed, as `assert_table_column_exists(Post::title)` and `assert_has_form_errors([Post::title])`, and a column of another model fails to compile there. Fields, filters and entries are named by text, because a field may be virtual, a filter may be a query filter or a relation's, and an entry may show a relation's column, as `user__name`, or a computed state.

| Assertion | Checks |
|---|---|
| `component("Halogen/Resources/Index")` | The page component, without looking for a page file. |
| `resource::<PostResource>()` | The page belongs to the resource, and is typed by it from there on. |
| `assert_can_see_table_records([keys])`, `assert_can_not_see_table_records([keys])` | The table's rows have, or don't have, those route keys: ids, or slugs when the model's route key is a slug. |
| `assert_count_table_records(2)` | The number of records that the table matches: the paginator's `total`, or the rows of the page with simple and cursor pagination, which don't count. |
| `assert_table_column_exists(Post::title)` | The table has the column of that model column. It needs the page typed by `resource`. |
| `assert_computed_column_exists("name")` | The table has the computed column that `TextColumn::computed` names. It needs the page typed by `resource`. |
| `assert_table_filter_exists("published")` | The table has the filter: a column's, named after the column, a relation's, named after the relation, a query filter, or one that `name` renamed. |
| `assert_form_field_exists("title")`, `assert_form_field_does_not_exist("featured")` | The form has the field, inside a layout component or not, or doesn't: a field that `visible_to` hides from the user is left out of their pages. |
| `assert_form_field_hidden("published_at")`, `assert_form_field_visible(..)` | The page hides the field, or shows it (see [Field states](#field-states)). |
| `assert_form_field_disabled("canonical_url")`, `assert_form_field_enabled(..)` | The page shows the field disabled, or enabled. |
| `assert_form_field_read_only("reviewer_id")` | The page shows the field read-only: `read_only`, or `editable_by` for a user whom the policy doesn't let change it. |
| `form_field("title")` | Returns the field's props, to assert on, as `form_field("title")["maxLength"]`. |
| `assert_has_form_errors([Post::title])`, `assert_has_no_form_errors()` | The page shows validation errors on the fields of those columns, or none (see [Validation errors](#validation-errors)). A tuple mixes columns of several types. The first needs the page typed by `resource`. |
| `assert_infolist_entry_exists("word_count")`, `assert_infolist_entry_hidden("created_at")`, `assert_infolist_entry_state("title", "Hello")` | The page has the entry, hides it, or shows it with that state (see [Entries](#entries)). |
| `assert_record_allowed(RecordAbility::Update, key)`, `assert_record_forbidden(RecordAbility::Delete, key)` | The list lets the user view, update or delete the record, or doesn't, as the policy decides. |
| `assert_record_action_visible::<Publish>(key)`, `assert_record_action_hidden::<DeleteAction>(key)` | The record shows the action, or hides it (see [Actions on the page](#actions-on-the-page)). |
| `assert_record_action_enabled::<Approve>(key)`, `assert_record_action_disabled::<MarkAsSpam>(key, tooltip)` | The record shows the action enabled, or disabled with that tooltip. |
| `assert_record_action_has_url(&open_original(), key, url)` | The record's URL action opens `url`. |
| `assert_bulk_action_visible::<PublishSelected>()`, `assert_bulk_action_hidden::<..>()` | The list offers the bulk action on its selected records, or doesn't. |
| `assert_header_action_visible::<EditAction>()`, `assert_header_action_hidden::<..>()` | The header of an edit or View page shows the action, or hides it. |
| `assert_page_action_visible::<PurgeCache>()`, `assert_page_action_hidden::<..>()` | The header of a schema page shows the action, or hides it. |
| `assert_action_has_label::<ChangeAuthor>("Change author")`, `assert_action_has_color::<MarkAsSpam>(Color::Danger)` | The action's label or color, wherever the page lists it. |
| `assert_notified(Status::Success, "Post saved")`, `assert_notification(notification)`, `assert_not_notified()` | The toast that the page shows: its status and title, whatever its body and actions, or the whole toast, or that it shows none (see [Notifications and denied writes](#notifications-and-denied-writes)). |
| `assert_action_halted()` | The action that the page followed halted, with a danger toast (see [Actions](#actions)). |
| `assert_widget_visible::<WriterFees>()`, `assert_widget_hidden::<..>()`, `widget_data::<W>().await` | The page shows the widget or hides it, and what the widget shows, typed by its content (see [Widgets](#widgets)). |

Each assertion returns the page, so they chain. The page also has the framework's `equals`, `has`, `has_count` and `missing`, which chain with Halogen's, as `equals("record.title", ..)` does on an edit page's record. For the rest, such as `prop` and `flash`, it dereferences to the framework's `AssertablePage`. `reload_only(&["…"])` reloads some props alone, as a lazy section, a widget or a poll does, and returns the page that the reload gives.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_title_is_required_and_short(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    let page = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let title = page.form_field("title");
    assert_eq!(title["required"], true);
    assert_eq!(title["maxLength"], 255);
    Ok(())
}
```

### Readable failures

A failed assertion panics with what the response was before what it expected. The first line is the status, followed by the message of an error page or else the title of the page's toast. The component and the URL come next, then the expectation, and last the page's props, without `translations`, `panel` and `head`, which every page shares, so that what the page holds for itself shows. A page that the policy refuses reads as such from its first line:

```text
403 Forbidden: Only editors change the settings.
`Halogen/Error` at /admin/settings

expected the Halogen page `Halogen/Pages/Show`, but it's `Halogen/Error`

props, without translations, panel, head:
{
  "auth": { … },
  "error": { "message": "Only editors change the settings.", "status": 403 },
  …
}
```

A missing column, field, entry, action or widget is reported with those that the page has, as "expected the page to show the widget `writer-fees`, but it shows [\"audience-overview\", \"posts-by-category\"]".

### Field states

The field assertions read the form as the browser starts it. `hidden_on` and `visible_on` hide a field, or a layout around it, on the page's operation: create, edit or View, where the list carries the form as the create page shows it. `disabled` and `disabled_on` disable a field the same way. `visible_when`, `hidden_when` and `disabled_when` are evaluated over the values that the form starts with, the record's on the edit and View pages and the fields' defaults on the create page, as the browser evaluates them: a field that is hidden, disabled or read-only submits nothing, so it reads as `null` in the other fields' conditions.

A field that `visible_to` hides from the user isn't on their page at all. `assert_form_field_does_not_exist` asserts that, while `assert_form_field_hidden` needs the field on the page.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_publication_date_follows_the_toggle(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let published = create!(Post::factory().published() { user: &author }).await?;

    app.halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_form_field_hidden("published_at")
        .assert_form_field_disabled("canonical_url");

    app.halogen()
        .edit::<PostResource>(published.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_form_field_visible("published_at");
    Ok(())
}
```

### Entries

The entry assertions read the page's [entries](entries.md): a View page's infolist, and the entries of the form on the other pages, inside layout components or not. An entry is named by its column, as `title`, by its relation's column, as `user__name`, or by its `TextEntry::state`, as `word_count`. `assert_infolist_entry_hidden` holds when `hidden_on` or `visible_on` leaves the entry, or a layout around it, out of the page's operation. `assert_infolist_entry_state` compares the value that the entry shows, the record's value of its column or its `state`, with the value given.

The entries of a lazy section load once the section shows, apart from the page, so `assert_infolist_entry_state` refuses them and names where their state is: reload the section's prop with `reload_only(&["lazyEntries.activity"])` and assert on `lazyEntries.activity.values.word_count`.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::action::EditAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_view_page_shows_the_post(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Hello", content: Some("<p>One two three</p>") }).await?;

    let view = app
        .halogen()
        .show::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen();
    view.assert_infolist_entry_state("title", "Hello")
        .assert_infolist_entry_exists("word_count")
        .assert_header_action_visible::<EditAction>();
    view.reload_only(&["lazyEntries.activity"])
        .await
        .equals("lazyEntries.activity.values.word_count", 3);

    app.halogen()
        .create::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_infolist_entry_hidden("created_at");
    Ok(())
}
```

### Actions on the page

The list tells its table what the user may do to each row, as the resource's policy decides, and `assert_record_allowed` and `assert_record_forbidden` assert on it. The record action assertions take the action as a type and the record by its route key. On the list, they read the record's row; on an edit or View page, the record's header. An action is visible, hidden by its `visible` closure or its policy, or disabled: by its `disabled` closure, or by its policy once `authorization_tooltip` shows the denial's message. `assert_record_action_disabled` takes the tooltip that the disabled action shows, or `None` for none. A URL action, such as "Open original", is a value rather than a type, so `assert_record_action_has_url` takes it as the resource's `record_actions` adds it.

A bulk action is visible when the table's toolbar lists it, in a group or not, and a record of the page allows it, as the selection's menu offers it. `assert_header_action_visible` reads the header of an edit or View page, which shows the actions that the user may run on its record. `assert_page_action_visible` reads the header of a schema page, which shows the actions that their `authorize` allows and their `visible` keeps. `assert_action_has_label` and `assert_action_has_color` find the action wherever the page lists it: a row, the toolbar, the table's header or the page's, inside a group or not.

```rust,no_run,test_harness
use app::admin::actions::{Approve, ApproveSelected, MarkAsSpam};
use app::admin::resources::CommentResource;
use app::models::{Comment, Post, User};
use halogen::Color;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_see_why_they_moderate_nothing(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let author = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;
    let comment = create!(Comment::factory() { post: &post }).await?;

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .assert_record_action_enabled::<MarkAsSpam>(comment.id)
        .assert_action_has_label::<MarkAsSpam>("Mark as spam")
        .assert_action_has_color::<MarkAsSpam>(Color::Danger)
        .assert_bulk_action_visible::<ApproveSelected>();

    app.halogen()
        .index::<CommentResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<Approve>(comment.id)
        .assert_record_action_disabled::<MarkAsSpam>(comment.id, Some("Only moderators and editors moderate comments."));
    Ok(())
}
```

## Widgets

The widget assertions take the [widget](panel.md#widgets) as a type. `assert_widget_visible::<WriterFees>()` asserts that the page shows it: the dashboard, or a resource page in its header or footer. `assert_widget_hidden::<WriterFees>()` asserts that its `can_view` hides it from the user, who then receives nothing of it.

`widget_data::<W>().await` returns what the widget shows, typed by its content: a `schema::StatsOverview` for a `StatsOverviewWidget`, a `schema::Chart` for a `ChartWidget`, and a custom widget's own props. A widget's data loads right after its page, so `widget_data` reloads it, unless the widget is eager and its data came with the page. A table widget's records are a resource's table, so its resource's list asserts on them, and `widget_data` of a table widget fails to compile.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::admin::widgets::{AudienceOverview, PostsPerWeek, WriterFees};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_see_no_pay(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let author = User::factory().author().create().await?;
    create!(Post::factory().published() { user: &author, fee: 1_500_000 }).await?;

    let dashboard = app.get("/admin").acting_as(&author).await.assert_halogen();
    dashboard.assert_widget_hidden::<WriterFees>();
    assert_eq!(dashboard.widget_data::<AudienceOverview>().await.stats[0].label, "Pending comments");

    let fees = app.get("/admin").acting_as(&admin).await.assert_halogen().widget_data::<WriterFees>().await;
    assert_eq!(fees.stats[0].value, 1_500_000);

    let posts = app.halogen().index::<PostResource>().acting_as(&author).await.assert_halogen();
    let chart = posts.assert_widget_visible::<PostsPerWeek>().widget_data::<PostsPerWeek>().await;
    assert_eq!(chart.datasets[0].data.iter().sum::<f64>(), 1.0);
    Ok(())
}
```

## Relationship select options

A relationship select fetches its options as the user types. `options::<R>(field)` sends that request for the select on `field`, filtered by the panel's `search`, and answers a JSON list of `value` and `label` pairs. `filter_options::<R>(filter)` does the same for a relationship filter, or, with `query([("values[]", key)])`, fetches the options of the records whose keys it names, as the list does for the chips of its active filters.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_reviewer_is_found_by_name(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let ann = create!(User::factory() { name: "Ann", email: "ann@theforge.example", role: Role::Editor }).await?;

    let options = app
        .halogen()
        .search("ann")
        .options::<PostResource>("reviewer_id")
        .acting_as(&editor)
        .await
        .json();
    assert_eq!(options, json!([{ "value": ann.id.to_string(), "label": "Ann (ann@theforge.example)" }]));
    Ok(())
}
```

## Writing records

`store` and `update` send what the panel's forms send: the form's input as JSON, which a `FormData` builds (see [Form input](#form-input)). A successful create or save redirects to the record's edit page, unless the panel or the resource [chooses another page](resources.md#after-a-save). When the policy doesn't let the user update the record they saved, it redirects to the record's View page if they may view it, and to the list if not.

A delete runs the built-in `DeleteAction` with `call_action` (see [Actions](#actions)) and redirects to the list. Sent from the list, as with `.from("/admin/posts?page=2")`, it goes back to the list with its search, filters and page.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_author_writes_a_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::title, "Hello"))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Hello", "user_id": author.id })).await;

    let post = create!(Post::factory() { user: &author }).await?;
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Renamed"))
        .acting_as(&author)
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));

    app.halogen()
        .call_action::<PostResource, DeleteAction>(post.id, ())
        .acting_as(&author)
        .await
        .assert_redirect_to("/admin/posts");
    Ok(())
}
```

A post's author is filled on create (see [Fields](fields.md#who-sees-and-changes-a-field)), so the create needs no `user_id`, and the database holds the author who created it.

## Form input

`FormData::<Post>::new()` is the input of a post's create or update, as its form sends it. `set` sets the field of a column to a value of the type that the column's field writes: a `bool` for a `bool` column, a `civil::Date` for a date, text for a `String` and for the plaintext of a `PasswordHash`, a `T` for a JSON column of `T`, and for an `Option` column, a value or `None`, which clears it. On an update, a field that the input leaves out isn't written; on a create, it takes its default.

```rust
# use app::*;
use halogen::testing::FormData;
use laravel::time::civil;

use crate::models::{Post, Tag};

/// The input of a post's edit that tags it, and clears its reviewer.
pub fn tagged(title: &str, tags: &[Tag]) -> FormData<Post> {
    FormData::<Post>::new()
        .set(Post::title, title)
        .set(Post::excerpt, "What this post is about.")
        .set(Post::published, true)
        .set(Post::expires_on, civil::date(2026, 12, 31))
        .set(Post::reviewer_id, None)
        .set_relationship(Post::tags, tags.iter().map(|tag| tag.id))
}
# fn main() {}
```

`set_relationship` sets the field of a `#[belongs_to_many]` relation to the keys of the records that the write links, and no others. `set_virtual` sets a field that no column holds, such as the `password_confirmation` of a `TextInput::virtual_field`. `version` sends the record's version that the edit page opened with (see [Stale saves](#stale-saves)). `store` and `update` infer the model from the resource, so a `FormData::new()` passed to them needs no type.

A value of the wrong type, such as `.set(Post::published, "yes")`, or a column of another model fails to compile. To send what the form never sends, such as a value that its column can't take or a key that the form doesn't have, `store_raw` and `update_raw` take any JSON.

## Validation errors

Sent as JSON, invalid input answers `422` with its errors. The panel's forms submit through Inertia instead, where a validation error redirects back to the form with the error bag. `submitted_from(page)` sends a request that way, with the headers that the panel's forms send, from the page given. The page that the form goes back to shows the errors, and `assert_has_form_errors` names them by the model's columns once `resource` types the page:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_needs_a_title(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::title, ""))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    app.halogen()
        .store_raw::<PostResource>(json!({ "title": "Typed", "published": "yes" }))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["published"]);

    let rejected = app
        .halogen()
        .store::<PostResource>(FormData::new().set(Post::title, ""))
        .acting_as(&author)
        .submitted_from("/admin/posts/create")
        .await;
    rejected.assert_redirect_back_with_errors(&["title"]);

    app.halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .with_cookies_from(&rejected)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .assert_has_form_errors([Post::title])
        .assert_not_notified();
    Ok(())
}
```

A write that succeeds redirects to a page without errors, which `assert_has_no_form_errors()` asserts.

## Notifications and denied writes

A write flashes a notification that the page it redirects to shows as a toast. A create or a save of a resource's page names the model, as "Post created" or "Post saved", with the record's title as its body and a View action, unless the resource's [`created_notification` or `saved_notification`](resources.md#after-a-save) gives another; a delete says "Deleted.", and a relation manager's modal "Created." or "Saved.". A write that the policy denies shows the policy's message.

`assert_notified(status, title)` asserts on the toast's status and title, whatever its body and actions. `assert_notification(notification)` asserts on the whole toast, a `halogen::Notification` with its status, title, body, icon and actions, where a link to one of the panel's pages is absolute, as `laravel::url::to` makes it. `assert_not_notified()` asserts that the page shows none, as after a form that went back with its errors.

The Forge's community team adds readers from the list, so a subscriber's create returns there, with a toast that opens the reader:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, User};
use halogen::testing::prelude::*;
use halogen::{Notification, NotificationAction, Status};
use laravel::testing::prelude::*;
use laravel::url;

#[laravel::test]
async fn a_reader_added_by_the_team_opens_from_the_toast(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;

    let list = app
        .halogen()
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "mai.pham@example.com")
                .set(Subscriber::first_name, "Mai"),
        )
        .acting_as(&moderator)
        .follow_redirects()
        .await;

    let mai = Subscriber::first_where(Subscriber::email.eq("mai.pham@example.com"))
        .await?
        .expect("created");
    list.assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notification(
            Notification::new("Subscriber created")
                .status(Status::Success)
                .body("mai.pham@example.com")
                .actions([NotificationAction::new("View").url(url::to(&app.halogen().show_url::<SubscriberResource>(mai.id)))]),
        );
    Ok(())
}
```

A denied write goes back to the page it was sent from instead of showing an error page, so send it `from` that page. Then either follow the redirect to assert on the toast, or send the next request with the first one's cookies to assert on both the redirect and the toast:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn viewers_change_no_post(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let theirs = create!(Post::factory() { title: "Theirs" }).await?;

    app.halogen()
        .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
        .acting_as(&viewer)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");

    let denied = app
        .halogen()
        .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
        .acting_as(&viewer)
        .from("/admin/posts")
        .await;
    denied.assert_redirect_to("/admin/posts");
    app.halogen()
        .index::<PostResource>()
        .acting_as(&viewer)
        .with_cookies_from(&denied)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can only edit your own posts.");
    Ok(())
}
```

The Forge's policy denies its viewers every write. A record outside the resource's `query` scope answers `404` instead, as another writer's post does to an author.

## Stale saves

The edit page's record carries its [version](resources.md#stale-saves) as `record.version`, and `FormData::version` sends it back. An update whose version the record has moved past writes nothing, and goes back with a `conflict` flash that holds the record's current values:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_stale_save_conflicts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let post = create!(Post::factory() { user: &editor, title: "Mine" }).await?;
    let edit = app.halogen().edit_url::<PostResource>(post.id);

    let opened = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&editor)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the record's version");
    post.clone().update().title("Theirs").await?;

    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Mine").version(opened))
        .acting_as(&editor)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.title", "Theirs");
    Ok(())
}
```

## Actions

`call_action::<R, A>(key, input)` runs the record action `A` of the resource `R` on the record whose route key is `key`, with the input that its modal collects, as the row's button does. The built-in `EditAction`, `ViewAction` and `DeleteAction` run as any other. A record that doesn't offer the action, because its `visible` closure or its policy hides it, answers `403`, since its page never sends that request. An action that isn't one of the resource's, or an action of the wrong kind, fails to compile.

`call_bulk_action` runs a bulk action on the records whose route keys it is given, as the table's selection does, and `call_bulk_action_on_matching` on every record that the list matches with the panel's `search` and filters, as "select all" does. A bulk run skips the records that the action doesn't allow, and its toast sums up what it did:

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput, PublishSelected};
use app::admin::resources::PostResource;
use app::models::{Post, Stage, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_publish_and_delete_drafts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let draft = create!(Post::factory() { user: &editor }).await?;
    let published = create!(Post::factory().published() { user: &editor }).await?;

    app.halogen()
        .call_action::<PostResource, Publish>(draft.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published.");

    app.halogen()
        .call_action::<PostResource, DeleteAction>(published.id, ())
        .acting_as(&editor)
        .await
        .assert_forbidden();

    let other = create!(Post::factory() { user: &editor }).await?;
    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>([other.id, published.id], ())
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1.");

    app.halogen()
        .filter(Post::stage, Stage::Draft)
        .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
        .acting_as(&editor)
        .from("/admin/posts")
        .await
        .assert_redirect();
    Ok(())
}
```

An action halts when its `handle` fails with a client error, such as `laravel::abort_with(409, "..")`, which rolls back what it wrote, or returns `ActionResult::danger`. A run over the action's rate limit halts the same way, with a `429`. The page goes back with a danger toast, and its modal stays open with what the user entered. `assert_action_halted()`, Filament's `assertActionHalted`, asserts it on the page that the action redirects to. In The Forge, handing a post to the writer who already has it halts:

```rust,no_run,test_harness
use app::admin::actions::{ChangeAuthor, ChangeAuthorInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_stays_with_its_writer(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let author = create!(User::factory().author() { name: "An Pham" }).await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.halogen()
        .call_action::<PostResource, ChangeAuthor>(post.id, ChangeAuthorInput { user_id: author.id })
        .acting_as(&editor)
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_action_halted()
        .assert_notified(Status::Danger, "An Pham already writes this post.");
    Ok(())
}
```

## Live fields

`form_state::<R>(input)` changes a [live field](fields.md#live-fields) of the resource's form as the browser does. `input` is the form's state before the change, a `FormData` of the model; `set(column, value)` changes the field of that column, and the request runs that field's `after_state_updated`. The state is the create page's, or with `record(key)`, the edit page's of that record. The change is authorized as the page's save is, and writes nothing.

Awaited, it answers a `FormStateResponse`. `assert_set(column, value)` asserts the value that the hook set on a field, `assert_not_set(column)` that it left a field as the user had it, and `patch()` returns everything that the hook changed: the values it set, and for each field it touched, such as its options or whether it is hidden, required or disabled. The response dereferences to the framework's `TestResponse`, so a refused change asserts as any request does:

- `403` for a user whom the policy doesn't let save the form, or who may not change the field;
- `404` for a record outside the resource's query scope, and for a field that the page doesn't show or that has no `after_state_updated`.

The changes share one rate limit per user with the form's live validation.

```rust,no_run,test_harness
use app::admin::resources::MeetupResource;
use app::models::{Meetup, User, Venue};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn choosing_a_venue_fills_the_capacity(app: Application) -> laravel::Result<()> {
    let organiser = User::factory().moderator().create().await?;
    let hall = create!(Venue::factory() { capacity: 120 }).await?;

    app.halogen()
        .form_state::<MeetupResource>(FormData::new().set(Meetup::title, "Rust Hanoi"))
        .set(Meetup::venue_id, hall.id)
        .acting_as(&organiser)
        .await
        .assert_set(Meetup::capacity, 120)
        .assert_not_set(Meetup::title);
    assert_eq!(Meetup::query().count().await?, 0, "a live change writes nothing");

    let author = User::factory().author().create().await?;
    app.halogen()
        .form_state::<MeetupResource>(FormData::new())
        .set(Meetup::venue_id, hall.id)
        .acting_as(&author)
        .await
        .assert_forbidden();
    Ok(())
}
```

## Form actions

`call_form_action::<R, A>(input)` runs the [form action](actions.md#form-actions) `A` of the resource's form as its trigger does, on the form's state `input`, a `FormData` of the model. The state is the create page's, or with `record(key)`, the edit page's of that record. The run is authorized as the page's save is, then as the page shows the action, and writes nothing of the form. `call_page_form_action::<P, A>(input)` runs an action of a schema page's form, whose state is a `FormData` of the page's data. An action of another model's form fails to compile.

Awaited, it answers a `FormStateResponse`, as a live field's change does: `assert_set(column, value)` asserts the value that the action set on a field, `assert_not_set(column)` that it left a field as the user had it, and `patch()` returns everything that it changed. The response dereferences to the framework's `TestResponse`, so `assert_json_path` reads the action's toast under `notification` and its redirect under `redirect`, and a refused run asserts as any request does:

- `404` for an action that the page doesn't show the user, such as one on a field that `visible_to` hides from them, and for a record outside the resource's query scope;
- `403` for a user whom the policy doesn't let save the form, or whom the action's `authorize`, `visible` or `disabled` refuses;
- the status and errors of a client error from `handle`, such as `422`;
- `429` above the action's `rate_limit`.

An action that calls a service through `laravel::http::client` runs against the framework's `client::fake()`, which answers in place of the service and records what the action sent:

```rust,no_run,test_harness
use app::admin::actions::{LocateOnMap, RegenerateApiToken};
use app::admin::resources::{StaffResource, VenueResource};
use app::models::{User, Venue};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn an_admin_regenerates_a_writers_token(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = create!(User::factory().author() { api_token: "tok_old" }).await?;

    let response = app
        .halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new().set(User::api_token, "tok_old"))
        .record(writer.id)
        .acting_as(&admin)
        .await;
    response.assert_ok();
    assert_eq!(response.patch().state["api_token"].as_str().map(str::len), Some(40));
    assert_eq!(
        User::find_or_fail(writer.id).await?.api_token.as_deref(),
        Some("tok_old"),
        "the save writes the new token"
    );

    let editor = User::factory().editor().create().await?;
    app.halogen()
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
        .record(writer.id)
        .acting_as(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn locate_on_map_pins_the_address(app: Application) -> laravel::Result<()> {
    let organiser = User::factory().moderator().create().await?;
    let http = client::fake().with(
        "nominatim.openstreetmap.org/*",
        json!([{ "lat": "21.0245", "lon": "105.8532" }]),
    );

    app.halogen()
        .call_form_action::<VenueResource, LocateOnMap>(
            FormData::new()
                .set(Venue::address, "12 Hang Bai")
                .set(Venue::city, "Hanoi"),
        )
        .acting_as(&organiser)
        .await
        .assert_set(Venue::location, Some(Json(json!({ "lat": 21.0245, "lng": 105.8532 }))));
    http.assert_sent(|request| request.url().contains("city=Hanoi"));
    Ok(())
}
```

## Relation managers

`relation_manager::<StaffResource, PostsRelationManager>(key)` returns a `TestRelationManager`, which sends requests to a [relation manager](resources.md#relation-managers) on the edit page of the record whose route key is `key`. A manager of a relation of another model than the resource's fails to compile.

`page()` visits the edit page with the manager's tab open, which sends the manager's table with the page, under the prop that `prop()` names. `reload(version)` asks for that prop alone, as the tab's `<WhenVisible>` does, with the panel's asset version, which a page's `page().version` holds. `search`, `sort`, `filter` and `query` set the table's state under the relation's name, as `posts[search]`, and `sort` and `filter` take the related model's columns, as `sort(Post::title, SortDirection::Asc)`.

The manager's writes take the related model's `FormData`:

- `store(input)` creates a related record, as the create modal does;
- `edit(key)` fetches the edit modal's record as JSON, and `update(key, input)` saves it;
- `call_action::<A>(key)` runs a row action, such as `DetachAction`, on the related record;
- `link::<A>(keys)` runs `AttachAction` or `AssociateAction` on the records that it links, and `linkable::<A>(search)` fetches the records that such an action may link;
- `options(field, search)` fetches the options of a relationship select of the manager's form.

Each request checks the owner record as its edit page does, so a user who may not update the owner gets a `403`.

```rust,no_run,test_harness
use app::admin::relation_managers::{PostsRelationManager, TagsRelationManager};
use app::admin::resources::{PostResource, StaffResource};
use app::models::{Post, Tag, User};
use halogen::action::{AttachAction, DeleteAction};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_editor_manages_a_writers_posts(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let writer = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &writer, title: "A draft" }).await?;

    let posts = app.halogen().relation_manager::<StaffResource, PostsRelationManager>(writer.id);
    let page = posts.clone().search("draft").page().acting_as(&editor).await.assert_halogen();
    page.equals(&format!("{}.query.search", posts.prop()), "draft");

    posts.clone().store(FormData::new().set(Post::title, "Hello")).acting_as(&editor).await.assert_redirect();
    posts.call_action::<DeleteAction>(post.id).acting_as(&editor).await.assert_redirect();

    let rust = create!(Tag::factory() { name: "Rust" }).await?;
    let mine = create!(Post::factory() { user: &editor }).await?;
    app.halogen()
        .relation_manager::<PostResource, TagsRelationManager>(mine.id)
        .link::<AttachAction>([rust.id])
        .acting_as(&editor)
        .await
        .assert_redirect();
    Ok(())
}
```

## Schema pages

`page::<SettingsPage>()` visits a [schema page](panel.md#schema-pages). `submit::<SettingsPage>(input)` saves its form with a `FormData` of the page's data. `call_page_action::<SettingsPage, PurgeCache>(input)` runs an action of its header, which `assert_page_action_visible` and `assert_page_action_hidden` find on the page, and `call_page_form_action::<SettingsPage, SendTestEmail>(input)` runs an action of its form (see [Form actions](#form-actions)):

```rust,no_run,test_harness
use app::admin::pages::{InviteStaff, PurgeCache, SendTestEmail, Settings, SettingsPage};
use app::models::User;
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_keep_the_settings(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let settings = app.halogen().page_url::<SettingsPage>();

    app.halogen()
        .page::<SettingsPage>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_form_field_exists("site_name")
        .assert_page_action_visible::<PurgeCache>()
        .assert_page_action_hidden::<InviteStaff>();

    app.halogen()
        .submit::<SettingsPage>(
            FormData::new()
                .set(Settings::site_name, "The Forge")
                .set(Settings::contact_email, "editors@theforge.example"),
        )
        .acting_as(&editor)
        .from(&settings)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");

    app.halogen()
        .call_page_action::<SettingsPage, PurgeCache>(())
        .acting_as(&editor)
        .from(&settings)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The website's cache was purged.");

    let mail = mail::fake();
    app.halogen()
        .call_page_form_action::<SettingsPage, SendTestEmail>(
            FormData::new()
                .set(Settings::site_name, "The Forge")
                .set(Settings::contact_email, "desk@theforge.example"),
        )
        .acting_as(&editor)
        .await
        .assert_json_path("notification.status", "success");
    mail.assert_sent_where::<Message>(|sent| sent.has_to(&editor.email));
    Ok(())
}
```

## Smoke tests

`assert_resource_smoke::<PostResource>(&app, &user, denied, factory)` runs a resource end to end, on records that `factory` creates, such as `async || Post::factory().create().await`. It runs as `user`, whom the resource's policy must allow every ability, and in turn:

- visits the list, sorted both ways by each sortable column, with each filter applied and on each tab: a ternary filter with both of its values, a select filter with its first option, a relationship filter with its first related record, a date filter over its widest range, and a query filter on;
- visits the create page and the record's edit page;
- saves the record with what its edit page's form submits, which must redirect to the edit page, or to the record's View page or the list where the panel or the resource [sends a save](resources.md#after-a-save);
- deletes the record with `DeleteAction`, which must redirect to the list, after which the record's edit page answers `404`;
- creates a record from the deleted record's values, as the create page's form submits them, with each password field filled in and no upload, which must redirect to the created record's page, or to the list where the panel or the resource sends a create.

Each user in `denied` must be denied one ability at least, by the resource's policy, or kept out by the panel's. The test asks the policy what it denies them on a fresh record from `factory`, and checks that the panel refuses each of those, or all of them when the list answers them `403`:

| Denied | Refused |
|---|---|
| `view_any` | The list, with a `403` |
| `create` | The create page, and a create |
| `update` | The edit page, and a save |
| `delete` | `DeleteAction`, after which the record's edit page still opens for `user` |

A refused page answers `403`, or `404` when the policy hides the record with `Access::deny_as_not_found` or the resource's query scope leaves it out. A refused create or save answers the same, or goes back to the page it was sent from.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_run_the_posts_that_viewers_read(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;
    // A post's author is the staff member who writes it, so the smoke test's posts are the editor's.
    let post = async || Post::factory().for_(Post::user, &editor).create().await;
    assert_resource_smoke::<PostResource>(&app, &editor, [&viewer], post).await
}
```

A failure panics with the step, the status and the location it answered, and the start of the response's body, as "the `posts` smoke test failed at an update with the edit page's input, which answered 422". The smoke test checks that the resource works at all: keep the tests that assert what each field, column and action does beside it. `make:halogen-resource --generate` writes one with no denied users, to fill in once the policy denies someone.

## Schema snapshots

`assert_schema_snapshot::<PostResource>(&user, role)` compares what a role sees of a resource with a file of its own, `tests/snapshots/<slug>.<role>.json` in your crate, such as `tests/snapshots/posts.admin.json`. The snapshot is the schema that every page of the resource sends the user: its form and its list's table, without the fields, columns and actions that `visible_to` hides from them. A relationship filter's options are records rather than what the role may see, so the snapshot leaves them out. `role` names the file and may be any value that serializes as a string, such as your `Role` enum; any other value panics.

When the file is missing or differs, the assertion writes it and fails, naming the file: review its diff and commit it. A field that only admins see changes `posts.admin.json` alone, and a field that a role loses shows in that role's file. Write one test per role, so that one run rewrites every stale file:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_see_the_writers_fees(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    assert_schema_snapshot::<PostResource>(&admin, Role::Admin).await
}

#[laravel::test]
async fn editors_see_no_fee(_app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    assert_schema_snapshot::<PostResource>(&editor, Role::Editor).await
}
```

The snapshot is redacted before the comparison, so that it reads the same from run to run and from machine to machine:

| Value | Reads |
|---|---|
| A URL that begins with the application's URL, `APP_URL` | `{APP_URL}`, as in `{APP_URL}/admin/posts` |
| A date and time, such as a field's default of the current time | `[timestamp]`; a date alone stays as it is |
| The default that a select's `default_for` gives the user who opens the page, such as their own key | `[default_for]` |
| The value of a key that names a CSRF token, a password, a secret or an API key: one that ends in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey`, in any case and with or without `_` and `-`, such as `_token`, `csrfToken`, `client_secret` or `api_key` | `[redacted]` |
| A URL's `signature` parameter | `signature=[redacted]` |

`make:halogen-resource --generate` writes a snapshot test for the role `"user"`, to split into one per role of your application.

## Write events

The panel dispatches a [write event](resources.md#transactions-and-write-events) for each create, update, delete and action run: `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` and `BulkActionRan`. The framework's event fake records them, and `assert_write_event::<E>(&events, matches)` asserts that an event of type `E` that matches the closure was dispatched, listing the recorded ones when none does:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::events::RecordUpdated;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_save_dispatches_its_changes(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;

    let events = event::fake();
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Renamed"))
        .acting_as(&author)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(author.id) && event.change("title").is_some_and(|change| change.new == "Renamed")
    });
    Ok(())
}
```

A write event is dispatched inside the panel's transaction, and the fake records it when the transaction commits, so a write that a hook rolled back records none.

## Security events

Failed and successful logins, lockouts, logouts, password reset requests and resets, authorization denials, export downloads and import starts dispatch the panel's [security events](security.md#security-events). `assert_security_event::<E>(&events, matches)` asserts on them as `assert_write_event` does on writes:

```rust,no_run,test_harness
use app::models::User;
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_wrong_password_is_on_the_trail(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;

    let events = event::fake();
    app.post("/admin/login")
        .json(json!({ "email": ann.email, "password": "wrong" }))
        .await
        .assert_unprocessable();
    assert_security_event::<LoginFailed>(&events, |event| event.login == ann.email);
    Ok(())
}
```

## Database notifications

A [database notification](panel.md#database-notifications), sent with `send_to_database` or by a notification of your own with a `#[via(halogen::Database)]` method, goes through laravel-rust's notification channels, so the framework's notification fake records it instead of storing it. `assert_database_notification_sent::<T>(&user, matches)` asserts on what it would store for the user, where `T` is the type of the notification sent: `halogen::Notification`, or your own. `assert_database_notification_not_sent::<T>(&user)` asserts that the user got none.

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Notification;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn publishing_tells_the_contributor(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let contributor = User::factory().contributor().create().await?;
    let post = create!(Post::factory() { user: &contributor }).await?;

    let notifications = notification::fake();
    app.halogen()
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .await
        .assert_redirect();
    notifications
        .assert_database_notification_sent::<Notification>(&contributor, |notification| notification.title == "Published")
        .assert_database_notification_not_sent::<Notification>(&editor);
    Ok(())
}
```

The closure receives the `halogen::schema::Notification` that the user's drawer would show: its `title`, `body`, `status`, `icon` and `actions`. The assertions see a notification sent at once and one queued alike. One queued with `notification::to(&users).queue(..)` inside a transaction counts once the transaction commits, and never when it rolls back.

Without the fake, the notification lands in the user's drawer. Every page carries the unread count as `unreadDatabaseNotificationsCount`, and the drawer asks for the `databaseNotifications` prop alone, which `reload_only(&["databaseNotifications"])` fetches.

## Exports and imports

`export::<R>()` starts the list's [export](resources.md#exports-and-imports) of the records that the query string's search, filters, tab and sort select, as the list's Export button does. A streamed export redirects to its one-time link, which `follow_redirects()` downloads; a queued export goes back to the list with a toast.

`import::<R>(csv, mapping)` sends the text of a CSV file as the import dialog does. An `ImportMapping` maps the import's columns to the file's headers, typed by the model's columns, as `ImportMapping::new().column(Subscriber::first_name, "Name")`. A column that it doesn't map reads the header that is its name or label, ignoring case.

A queued export and an import run over a queue batch, which the framework's queue fake holds without running. `assert_export_queued::<R, _>(jobs)` and `assert_import_queued::<R, _>(jobs)` assert that the batch was queued, in that many jobs:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::{Subscriber, User};
use halogen::testing::prelude::*;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let sheet = "email,Name\nann@example.com,Ann\nbao@example.com,Bao\n";

    let queue = queue::fake();
    app.halogen()
        .import::<SubscriberResource>(sheet, ImportMapping::new().column(Subscriber::first_name, "Name"))
        .acting_as(&moderator)
        .await
        .assert_redirect();
    queue.assert_import_queued::<SubscriberResource, _>(1);
    Ok(())
}
```

Without the queue fake, the tests' `sync` queue runs the batch's jobs and its callback during the request: assert on the records written, and, with the notification fake, on the notification that links the user who started it to the file.

To test what an import does with a row, `import_row::<R>(&user, cells, mapping)` writes one row as a job of the import's batch would, with no file, queue or notification. `cells` are the file's headers with the row's cells. It answers `ImportOutcome::Imported` when the row created or updated a record, and `ImportOutcome::Failed` with the reason that the file of failed rows would give: the messages of the fields' validation, or the policy's message. It fails as the import's request would: with a `404` when the resource has no import, a `403` when the user may not list its records, and a validation error when the row lacks a column that the import requires.

`export_rows::<R>(&user)` reads the rows of the export as its CSV file has them, of the records that the panel's search, sort and filters select, with the table's defaults: the header row first, then each row as a list of its cells. A cell that a spreadsheet would run as a formula keeps its leading `'`, which makes it text.

```rust,no_run,test_harness
use app::admin::resources::{PostResource, SubscriberResource};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn rows_come_in_and_go_out(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let editor = User::factory().editor().create().await?;
    create!(Post::factory().published() { user: &editor, title: "Rust tips" }).await?;

    let added = app
        .halogen()
        .import_row::<SubscriberResource>(&moderator, [("Email", "ann@example.com"), ("First name", "Ann")], ImportMapping::new())
        .await?;
    assert_eq!(added, ImportOutcome::Imported);
    let refused = app
        .halogen()
        .import_row::<SubscriberResource>(&moderator, [("Email", "not an address"), ("First name", "Carl")], ImportMapping::new())
        .await?;
    assert_eq!(refused, ImportOutcome::Failed("The email field must be a valid email address.".into()));

    let rows = app.halogen().filter(Post::published, true).export_rows::<PostResource>(&editor).await?;
    assert_eq!(rows[0][1], "Title");
    assert_eq!(rows[1][1], "Rust tips");
    Ok(())
}
```

## Reference

`app.halogen()` returns a `TestPanel`. Its requests, with the URLs they send to for `PostResource` on a panel at `/admin`:

| Helper | Request |
|---|---|
| `index::<PostResource>()` | `GET /admin/posts` |
| `create::<PostResource>()` | `GET /admin/posts/create` |
| `store::<PostResource>(input)` | `POST /admin/posts` with `input`, a `FormData<Post>`, as JSON |
| `store_raw::<PostResource>(json)` | `POST /admin/posts` with any JSON |
| `show::<PostResource>(key)` | `GET /admin/posts/{key}`, the View page |
| `edit::<PostResource>(key)` | `GET /admin/posts/{key}/edit` |
| `update::<PostResource>(key, input)` | `PATCH /admin/posts/{key}` with `input`, a `FormData<Post>`, as JSON |
| `update_raw::<PostResource>(key, json)` | `PATCH /admin/posts/{key}` with any JSON |
| `call_action::<PostResource, Publish>(key, input)` | `POST /admin/posts/{key}/actions/publish` with `input` as JSON |
| `call_bulk_action::<PostResource, PublishSelected>(keys, input)` | `POST /admin/posts/bulk-actions/publish-selected` with `{ "keys": [...], "input": {...} }` |
| `call_bulk_action_on_matching::<PostResource, PublishSelected>(input)` | `POST /admin/posts/bulk-actions/publish-selected` with `{ "all": true, "input": {...} }` |
| `options::<PostResource>(field)` | `GET /admin/posts/fields/{field}/options` |
| `filter_options::<PostResource>(filter)` | `GET /admin/posts/filters/{filter}/options` |
| `form_state::<PostResource>(input)` | A `TestFormState` of `POST /admin/posts/form-state`, whose `set`, `record` and `acting_as` build the change, and which answers a `FormStateResponse` |
| `call_form_action::<StaffResource, RegenerateApiToken>(input)` | A `TestFormAction` of `POST /admin/staff/form-actions/regenerate-api-token`, whose `record` and `acting_as` build the run, and which answers a `FormStateResponse` |
| `export::<PostResource>()` | `POST /admin/posts/exports`, with the query string in the body |
| `import::<PostResource>(csv, mapping)` | `POST /admin/posts/import`, a multipart form of `file` and `mapping[column]`, with `mapping` an `ImportMapping<Post>` |
| `relation_manager::<StaffResource, PostsRelationManager>(key)` | A `TestRelationManager` of `/admin/staff/{key}/relations/posts`: `page()`, `reload(version)`, `store`, `edit`, `update`, `call_action`, `link`, `linkable` and `options`, with `page_url()` and `prop()` |
| `page::<SettingsPage>()` | `GET /admin/settings`, a schema page (`#[halogen::page]`) |
| `submit::<SettingsPage>(input)` | `PATCH /admin/settings` with `input`, a `FormData` of the page's data, as JSON |
| `call_page_action::<SettingsPage, PurgeCache>(input)` | `POST /admin/settings/actions/purge-cache` with `input` as JSON |
| `call_page_form_action::<SettingsPage, SendTestEmail>(input)` | A `TestFormAction` of `POST /admin/settings/form-actions/send-test-email`, with `input`, a `FormData` of the page's data |

`search`, `sort`, `sort_relationship`, `sort_computed`, `filter`, `filter_relationship`, `filter_named` and `query` add to the query string of each request, and `path` sets the panel's path (see [Visiting pages](#visiting-pages)). `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the URLs of the pages. Two helpers run without a request:

| Helper | Does |
|---|---|
| `import_row::<R>(&user, cells, mapping).await` | Writes one row of `R`'s import as `user`, answering an `ImportOutcome` (see [Exports and imports](#exports-and-imports)). |
| `export_rows::<R>(&user).await` | Reads the rows of `R`'s export as `user`, of the records that the query string selects. |

The functions:

| Function | Asserts |
|---|---|
| `assert_panel_boots(&panel)` | The panel boots (see [The boot check](#the-boot-check)). |
| `assert_plugin_conforms::<User, P>()` | The plugin `P` conforms to the panel's contract. |
| `assert_resource_smoke::<R>(&app, &user, denied, factory).await` | `R` works end to end and refuses what its policy denies (see [Smoke tests](#smoke-tests)). |
| `assert_schema_snapshot::<R>(&user, role).await` | What `role` sees of `R` matches `tests/snapshots/<slug>.<role>.json` (see [Schema snapshots](#schema-snapshots)). |
| `assert_write_event::<E>(&events, matches)` | A write event `E` that matches was dispatched. |
| `assert_security_event::<E>(&events, matches)` | A security event `E` that matches was dispatched. |

The prelude brings the traits that give the framework's types their Halogen methods:

| Trait | On | Gives |
|---|---|---|
| `InteractsWithHalogen` | `Application` | `app.halogen()` |
| `AssertsHalogenPages` | `TestResponse` | `response.assert_halogen()` |
| `SubmitsHalogenForms` | `TestRequest` | `request.submitted_from(page)` |
| `DatabaseNotificationAssertions` | the notification fake | `assert_database_notification_sent::<T>(&user, matches)` and `assert_database_notification_not_sent::<T>(&user)` |
| `BatchAssertions` | the queue fake | `assert_export_queued::<R, _>(jobs)` and `assert_import_queued::<R, _>(jobs)` |

With them come `TestPanel`, `TestRelationManager`, `TestFormState`, `TestFormAction`, `FormStateResponse`, `AssertableHalogenPage`, `FormData`, `ImportMapping`, `ImportOutcome`, `SortDirection` and the functions above. Outside the prelude, `halogen::testing` has `IntoInput`, the values that `FormData::set` takes for a field, `WidgetData`, which types `widget_data` by a widget's content, and `TableOf` and `Of`, which type a `TestPanel` by the model whose table its query string names.
