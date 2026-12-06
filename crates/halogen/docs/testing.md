# Testing

- [Introduction](#introduction)
- [Setting up](#setting-up)
- [The boot check](#the-boot-check)
- [Visiting pages](#visiting-pages)
- [Asserting on pages](#asserting-on-pages)
- [Widgets](#widgets)
- [Relationship select options](#relationship-select-options)
- [Form input](#form-input)
- [Writing records](#writing-records)
- [Validation errors](#validation-errors)
- [Notifications and denied writes](#notifications-and-denied-writes)
- [Stale saves](#stale-saves)
- [Live fields](#live-fields)
- [Actions](#actions)
- [Form actions](#form-actions)
- [Relation managers](#relation-managers)
- [Schema pages](#schema-pages)
- [Custom pages](#custom-pages)
- [Smoke tests](#smoke-tests)
- [Schema snapshots](#schema-snapshots)
- [Write events](#write-events)
- [Security events](#security-events)
- [Database notifications](#database-notifications)
- [Exports and imports](#exports-and-imports)
- [Reference](#reference)

## Introduction

A panel is tested the way the rest of a Laravel for Rust application is: with feature tests that send a request as some user and assert on the answer. Each Halogen page is an Inertia response and each write is an HTTP request, so those tests reach everything the server decides. `halogen::testing` adds the panel's side of them, typed by your models, resources, pages, actions and widgets. Naming a column of the wrong model, an action that the resource or page doesn't have, or a widget without typed data fails to compile rather than failing when the test runs.

The module provides:

- request helpers named after the handlers of a resource, such as `app.halogen().edit::<PostResource>(post.id)`, which build the panel's URLs and set a table's search, sort and filters by the model's columns;
- `FormData`, the typed input of a create, an update, a live field's change and a form action's run;
- `assert_halogen()`, which reads a Halogen page for assertions that take Filament's names in snake case, such as `assert_can_see_table_records` and `assert_notified`, and checks that the page's props are those its renderer is typed by;
- `assert_panel_boots` and `assert_plugin_conforms`, which run the panel's boot checks as tests, and `assert_renderer_conforms`, which tests the renderer contract from a renderer's own crate;
- `assert_resource_smoke`, which takes a resource through its list, its pages and its writes, and checks that the panel refuses what the policy denies;
- `assert_schema_snapshot`, which keeps what each role sees of a resource in a file;
- assertions on the framework's event, notification and queue fakes, for write and security events, database notifications, and queued exports and imports;
- `import_row` and `export_rows`, which write one row of an import and read the rows of an export with no file and no queue.

Authorization is tested end to end, as The Forge's feature tests do: sign in a user of each role and send the request through the panel's routes. Whatever the browser does without asking the server, such as key bindings, the command palette, the column manager and what a custom component draws, belongs to a browser test.

## Setting up

The helpers ship in `halogen`, so there is no package to add. A test under `tests/` imports Halogen's prelude beside the framework's:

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

Each `#[laravel::test]` gets an application of its own and, through the `refresh_database()` of `src/testing.rs`, a database of its own. The factories, `acting_as` and the database assertions on this page come from the framework, which the [Laravel for Rust testing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/testing.md) describes.

The generators write the first tests of what they generate, each in a file under `tests/` that grows with the code:

| Command | Writes |
|---|---|
| `halogen:install` | `tests/panel_boots.rs`, which runs the [boot check](#the-boot-check) |
| `make:halogen-resource --generate` | `tests/<records>_resource.rs`, such as `tests/posts_resource.rs`, holding the resource's [smoke test](#smoke-tests) and [schema snapshot](#schema-snapshots) |
| `make:halogen-action` | `tests/<action>_action.rs`, which runs the action on a record, on a selection with `--bulk`, or with `--page` from the header of a schema or [custom page](#custom-pages), and asserts on its answer |
| `make:halogen-plugin` | `tests/<plugin>_plugin.rs`, which asserts that the plugin [conforms](#the-boot-check) with the panel's renderer, whether its asset module is written for that renderer or, with `--element`, as custom elements |

The resource and action tests sign in a user made by the user model's factory and work on records made by the resource model's factory, and the command warns when either model lacks a factory. `make:halogen-component` and `make:halogen-page --custom`, with `--element` or without it, write no test: a component's props reach the page that shows it, whose own tests read them, and what the component draws is for a browser test.

## The boot check

While the application boots, the panel examines its renderer, its resources, its pages and its plugins. When something is wrong, the boot fails once and reports every problem it found:

- a missing renderer, a renderer built for another schema version, or a renderer whose bundle lacks one of the files that every renderer builds (`app.js`, `app.css`, `fonts.css` and Vite's `manifest.json`) or the entry of a module that the page's import map shares;
- an asset module of the application that is written for a renderer other than the panel's;
- a slug shared by two resources or pages, or taken by one of the panel's own routes, such as `login`;
- an empty label or title, and a custom page whose `COMPONENT` is empty or lies in Halogen's own `Halogen/` namespace;
- a relationship field, filter or relation manager whose related model has no resource in the panel;
- anything a resource's builder rejects, such as a form field whose column isn't written as `Post::title`, a create that could leave out a required column, an invalid `regex`, or a cursor-paginated table sorted by a nullable column;
- an action placed where it can't run, such as a record action in the list's header, or a form action anywhere other than a resource's create and edit forms and the form of a schema page that submits;
- [key bindings](actions.md#key-bindings) that collide on one page, the header of a schema or custom page included: two actions on one binding, an action on the panel's own `mod+k` or `?`, an action on `mod+s` on the create and edit pages, where that binding saves the form, Enter without a modifier, and any binding on a bulk action;
- a live field anywhere other than a resource's create and edit forms;
- a plugin built for another schema version, two plugins with one ID, a component that a plugin renders but that none of its modules for the panel's renderer and none of its custom-element modules lists, and an embedded module in Halogen's namespace `halogen` or a renderer's `halogen-{id}`;
- a panel locale without messages, messages for keys that Halogen doesn't define, a time zone that the IANA database lacks, and an application catalog that misses one of the panel's locales or a message for one of its keys;
- given the application's configuration, a files disk that isn't configured or is public, and an asset module or host theme whose file the public directory lacks.

```text
the panel at `/admin` can't boot:
- PostResource and ArticleResource share the slug `posts`, so only the first would be reachable: give each its own
- the `posts` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

`assert_panel_boots(&panel)` runs every check that depends on the code alone, which is every check but the configuration's, and panics with the same report. It registers the panel's plugins with their default config sections. `halogen:install` writes it into `tests/panel_boots.rs`, so that `cargo test` catches a mistake before a deploy meets it.

`assert_plugin_conforms::<User, P, R>()` tests the plugin `P` by itself, in a panel of its own whose user model is `User` and whose renderer is `R`, such as `halogen_react::React`. The plugin conforms when it targets this Halogen's schema version, boots with its default config section, lists every component it renders in one of its modules for `R` or in one of its custom-element modules, and gives each of its resources and render hooks a schema that survives a round trip through the schema types that renderers are generated from. A plugin whose components are all custom elements conforms with every renderer; The Forge's Redirects is one, since its sidebar notice is a custom element.

```rust,no_run,test_harness
use app::admin::plugins::Redirects;
use app::models::User;
use halogen_react::React;

#[test]
fn panel_boots() {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}

#[test]
fn the_redirects_plugin_conforms() {
    halogen::testing::assert_plugin_conforms::<User, Redirects, React>();
}
```

The boot check reads no database. [`halogen:doctor`](deployment.md#checking-a-release) compares the resources with the database, and a test that runs `app.command("halogen:doctor --strict").await.assert_successful()` fails on any problem the doctor reports.

### A renderer's contract

A renderer's crate implements `halogen::Renderer` and proves that it keeps the contract with `halogen::testing::assert_renderer_conforms::<R>()`, as `halogen-react` does for `React`. The renderer conforms when:

- its ID is a plain name, such as `react`;
- its `SCHEMA` is this Halogen's schema version;
- its bundle holds `app.js`, `app.css`, `fonts.css` and a Vite manifest that parses;
- every module that the import map shares, Halogen's and the renderer's own, is a file of the bundle and an entry of its manifest;
- it has a generator stub for each of the contract's names: `component.field`, `component.column`, `component.entry`, `page.custom`, `extensions.vite.config` and `theme.css`;
- its `STYLESHEET` is a file of its npm `PACKAGE`.

The assertion panics with every way in which the renderer breaks the contract, so a bundle built without one of its entries fails the renderer's own tests before any panel boots with it.

## Visiting pages

`app.halogen()` returns a `TestPanel` for the panel at `/admin`, and `app.halogen().path("/backoffice")` one for a panel that `Panel::path` mounts at another path. Its helpers take the resource or the page as a type parameter and return the framework's `TestRequest`, which you authenticate and send as you would any request.

A table's state is set before the request, as its controls set it, in the manner of Filament's `searchTable`, `sortTable` and `filterTable`:

| Helper | Adds |
|---|---|
| `search("rust")` | `search=rust` |
| `sort(Post::title, SortDirection::Desc)` | `sort=-title` |
| `sort_relationship(Post::user, User::name, SortDirection::Asc)` | `sort=user__name`, for the relation column that shows the author's name |
| `sort_computed("name", SortDirection::Asc)` | `sort=name`, for the computed column that `TextColumn::computed` names |
| `filter(Post::published, true)` | `filter[published]=true`; each value of a list is added, as `filter[stage][]=draft`, and a date filter's range is text, as `"2026-01-01..2026-01-31"` |
| `filter_relationship(Post::category, news.id)` | `filter[category]=…`, the related record that a relationship filter picks |
| `filter_named("mine", true)` | `filter[mine]=true`, for a query filter that the resource's `#[filter("mine")]` method applies, or a filter renamed with `name` |
| `query([("per_page", 25), ("page", 2)])` | `per_page=25&page=2`, or any other pairs, each one encoded, brackets included |

`sort`, `sort_relationship`, `filter` and `filter_relationship` take the columns and relations of the resource's model. A column of another model, columns of two models in one query, or a request for another model's list afterwards all fail to compile. Computed columns and query filters have no column to name, so they go by text. `SortDirection` comes with the prelude.

At The Forge, authors reach their own posts only, so an author's search finds theirs and no one else's:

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

`index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the pages' URLs, for the framework's `from` and for `submitted_from`.

## Asserting on pages

`response.assert_halogen()` reads the Inertia page of a response, as the framework's `assert_inertia()` does, and returns an `AssertableHalogenPage`. Use it instead of `assert_inertia().component("Halogen/…")`: the framework's `component` looks for a page file under your `resources/js/pages`, while Halogen's pages ship in the bundle of the panel's renderer. A redirect carries no page, so `assert_halogen()` panics on one, naming its status and its target; send the request with `follow_redirects()` to reach the page behind it.

On one of Halogen's own pages, reading it checks its props as well. Every such page has a props type in `halogen::schema::props`, such as `ResourcesIndexProps` for `Halogen/Resources/Index`, from which the renderer's TypeScript types are generated, and its props must read as that type, with no key beyond the type's and the framework's own. A prop renamed on the server or in the props type therefore fails the test that reads the page, just as it fails the renderer's type check. The page of a partial reload holds the props it asked for. A page of your own, such as a [custom page](#custom-pages), has props of its own, which aren't checked.

`resource::<PostResource>()` checks the page's resource by its slug and types the rest of the chain by that resource. From there, the assertions that name model columns take them typed, as `assert_table_column_exists(Post::title)` and `assert_has_form_errors([Post::title])`, and a column of another model fails to compile. Fields, filters and entries go by text, since a field can be one of the resource's [extra inputs](resources.md#extra-inputs), a filter can be a query filter or a relation's, and an entry can show a relation's column, as `user__name`, or a computed state.

For the page and its table:

| Assertion | Passes when |
|---|---|
| `component("Halogen/Resources/Index")` | The page's component is that one; no page file is looked for. |
| `resource::<PostResource>()` | The page belongs to the resource, which types the page from then on. |
| `assert_can_see_table_records([keys])`, `assert_can_not_see_table_records([keys])` | The rows include, or leave out, those route keys: ids, or slugs for a model routed by slug. |
| `assert_count_table_records(2)` | The table matches that many records: the paginator's `total`, or the rows of the page under simple and cursor pagination, which count nothing. |
| `assert_table_column_exists(Post::title)` | The table has the column. Needs `resource`. |
| `assert_computed_column_exists("name")` | The table has the computed column that `TextColumn::computed` names. Needs `resource`. |
| `assert_table_filter_exists("published")` | The table has the filter, named after its column or relation, a query filter, or renamed by `name`. |

For the form and the entries:

| Assertion | Passes when |
|---|---|
| `assert_form_field_exists("title")`, `assert_form_field_does_not_exist("featured")` | The form has the field, inside a layout or not, or lacks it, as it lacks a field that `visible_to` keeps from the user. |
| `assert_form_field_hidden("published_at")`, `assert_form_field_visible(..)` | The page starts with the field hidden, or shown (see [Field states](#field-states)). |
| `assert_form_field_disabled("canonical_url")`, `assert_form_field_enabled(..)` | The page starts with the field disabled, or enabled. |
| `assert_form_field_read_only("reviewer_id")` | The field is read-only, through `read_only`, through `editable_by` for a user whom the policy doesn't let change it, or because the record's [form is locked](resources.md#locking-the-form). |
| `form_field("title")` | Returns the field's props, as `form_field("title")["maxLength"]`. |
| `assert_has_form_errors([Post::title])`, `assert_has_no_form_errors()` | The page shows validation errors on the fields of those columns, or no errors (see [Validation errors](#validation-errors)). A tuple takes columns of different types. The first needs `resource`. |
| `assert_infolist_entry_exists("word_count")`, `assert_infolist_entry_hidden("created_at")`, `assert_infolist_entry_state("title", "Hello")` | The page has the entry, hides it, or shows that state in it (see [Entries](#entries)). |

For actions, toasts and widgets:

| Assertion | Passes when |
|---|---|
| `assert_record_allowed(RecordAbility::Update, key)`, `assert_record_forbidden(RecordAbility::Delete, key)` | The list lets the user view, update or delete the record, or doesn't, by the policy. |
| `assert_record_action_visible::<Publish>(key)`, `assert_record_action_hidden::<DeleteAction>(key)` | The record shows the action, or hides it (see [Actions on the page](#actions-on-the-page)). |
| `assert_record_action_enabled::<Approve>(key)`, `assert_record_action_disabled::<MarkAsSpam>(key, tooltip)` | The record shows the action enabled, or disabled with that tooltip. |
| `assert_record_action_has_url(&open_original(), key, url)` | The record's URL action opens `url`. |
| `assert_bulk_action_visible::<PublishSelected>()`, `assert_bulk_action_hidden::<..>()` | The list offers the bulk action for its selection, or doesn't. |
| `assert_header_action_visible::<EditAction>()`, `assert_header_action_hidden::<..>()` | The header of the resource's list, create, edit or View page shows the action, or hides it. |
| `assert_page_action_visible::<PurgeCache>()`, `assert_page_action_hidden::<..>()` | The header of a schema or custom page shows the action, or hides it. |
| `assert_action_has_label::<ChangeAuthor>("Change author")`, `assert_action_has_color::<MarkAsSpam>(Color::Warning)` | The action has that label or color, wherever the page lists it. |
| `assert_notified(Status::Success, "Post saved")`, `assert_notification(notification)`, `assert_not_notified()` | One of the page's toasts has that status and title, or is exactly that notification, or the page has no toast (see [Notifications and denied writes](#notifications-and-denied-writes)). |
| `assert_action_halted()` | The action that led to the page halted with a danger toast (see [Halted runs](#halted-runs)). |
| `assert_widget_visible::<WriterFees>()`, `assert_widget_hidden::<..>()`, `widget_data::<W>().await` | The page shows the widget, or hides it; the last returns the widget's data, typed by its content (see [Widgets](#widgets)). |

Each assertion returns the page, so they chain, along with the framework's `equals`, `has`, `has_count` and `missing`, as `equals("record.title", ..)` on an edit page. The page dereferences to the framework's `AssertablePage` for the rest, such as `prop`, `flash` and `missing_flash`. `reload_only(&["…"])` reloads only the props it names, as a lazy section, a widget, a poll or an action's modal does, and returns the reloaded page.

`form_field` shows what the page tells the browser about a field:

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

A failed assertion panics with the response first and the expectation after it. The first line gives the status, followed by the message of an error page or, when there is none, the title of the page's first toast. Next come the component and the URL, then what was expected, and last the page's props, without `translations`, `panel` and `head`, which every page shares. So a page that the policy refused shows it from the first line:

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

When an assertion looks for a column, field, entry, action or widget that the page lacks, it lists the ones the page has: "expected the page to show the widget `writer-fees`, but it shows [\"audience-overview\", \"posts-by-category\"]".

### Field states

The field-state assertions see the form as the browser first draws it. `hidden_on` and `visible_on` hide a field, or the layout around it, on the page's operation, which is create, edit or View; the list counts as create, since it carries the create page's form. `disabled` and `disabled_on` disable a field the same way. `visible_when`, `hidden_when` and `disabled_when` are evaluated as the browser evaluates them, over the form's starting values: the record's on the edit and View pages, and the defaults on the create page. A hidden, disabled or read-only field submits nothing, so the conditions of the other fields see it as `null`.

`visible_to` takes a field off a user's pages entirely. `assert_form_field_does_not_exist` asserts that, while `assert_form_field_hidden` requires the field to be on the page.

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

The entry assertions read the page's [entries](entries.md): the infolist of a View page, and on other pages the entries of the form, inside layouts or not. An entry is named by its column, as `title`, by its relation's column, as `user__name`, or by the name of its `TextEntry::state`, as `word_count`. `assert_infolist_entry_hidden` passes when `hidden_on` or `visible_on` drops the entry, or its layout, from the page's operation. `assert_infolist_entry_state` compares what the entry shows, the value of its column on the record or its `state`, with the value expected.

A lazy section loads its entries on their own once it scrolls into view, so `assert_infolist_entry_state` refuses them and says where they are: reload the section's prop with `reload_only(&["lazyEntries.activity"])` and read `lazyEntries.activity.values.word_count`.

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

The list tells its table, row by row, what the policy lets the user do, and `assert_record_allowed` and `assert_record_forbidden` check that. The record action assertions take the action's type and the record's route key, and read the record's row on the list or the record's header on its edit and View pages. An action is shown, hidden, or disabled: its `visible` closure or its policy hides it, and its `disabled` closure disables it, as its policy does with `authorization_tooltip`, whose denial becomes the tooltip. `assert_record_action_disabled` takes that tooltip, or `None` when there is none. A URL action such as "Open original" is a value rather than a type, so `assert_record_action_has_url` takes it as the resource's `record_actions` adds it.

A bulk action is visible when the table's toolbar lists it, in a group or not, and some record on the page allows it, which is when the selection bar offers it. `assert_header_action_visible` covers the headers of every page of the resource: the [resource actions](actions.md#resource-actions) of the list and the create page, and the record actions of the edit and View pages, each shown when the policy lets the user run it. `assert_page_action_visible` covers the header of a schema page or a custom page, which shows the [page actions](actions.md#page-actions) that their `authorize` allows and their `visible` keeps. `assert_action_has_label` and `assert_action_has_color` search every list of actions on the page, in groups too: the rows, the toolbar, the table's header and the page's.

Every staff member reads The Forge's comment queue, but only moderators and editors moderate it, so an author sees "Mark as spam" disabled, along with the reason:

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
        .assert_action_has_color::<MarkAsSpam>(Color::Warning)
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

A [widget](panel.md#widgets) is named by its type. `assert_widget_visible::<WriterFees>()` passes when the page shows the widget, whether on the dashboard or in the header or footer of a resource's page, and `assert_widget_hidden::<WriterFees>()` passes when its `can_view` keeps it from the user, who then receives none of its data.

`widget_data::<W>().await` returns the widget's data, typed by what the widget holds: `schema::StatsOverview` for a `StatsOverviewWidget`, `schema::Chart` for a `ChartWidget`, and a custom widget's own props. A widget's data arrives just after the page, so `widget_data` reloads it, unless the widget is eager and its data came with the page. A table widget shows a resource's table, which that resource's list tests cover, so `widget_data` on a table widget fails to compile.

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

A relationship select fetches its options from the server as the user types. `options::<R>(field)` sends that request for the select on `field`, narrowed by the panel's `search`, and answers a JSON list of `value` and `label` pairs. `filter_options::<R>(filter)` does the same for a relationship filter, and with `query([("values[]", key)])` it fetches the options of the keys given instead, as the list does to label the chips of its active filters.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_reviewer_is_found_by_email(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let ann = create!(User::factory() { name: "Ann", email: "ann@theforge.example", role: Role::Editor }).await?;

    let options = app
        .halogen()
        .search("ann@theforge")
        .options::<PostResource>("reviewer_id")
        .acting_as(&editor)
        .await
        .json();
    assert_eq!(options, json!([{ "value": ann.id.to_string(), "label": "Ann (ann@theforge.example)" }]));
    Ok(())
}
```

## Form input

`FormData::<Post>::new()` holds what a post's form sends when it creates or updates. `set` gives the field of a column a value of the type the field writes: a `bool` for a `bool` column, a `civil::Date` for a date, text for a `String` and for the plaintext behind a `PasswordHash`, a `T` for a JSON column of `T`, and for an `Option` column either a value or `None`, which clears the column. A field that the input leaves out keeps its value on an update and takes its default on a create. The server [trims and strips](fields.md#trimming-and-stripping) a text field's value before it validates, so it does the same to what `set` sends, and a title of spaces fails `required`.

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

`set_relationship` sets the field of a `#[belongs_to_many]` relation to the keys of exactly the records that the write should link. `set` also takes the key of one of the resource's [extra inputs](resources.md#extra-inputs), a field with no column behind it, as `.set(StaffInput::password_confirmation, "secret123")` on a staff member's form. `version` sends the record's version from when its edit page opened (see [Stale saves](#stale-saves)). The request helpers infer the model from their resource, so `FormData::new()` needs no annotation in a helper's argument.

A value of the wrong type, as `.set(Post::published, "yes")`, or a column of another model fails to compile. For input that the form would never send, such as a value that its column rejects or a key that the form doesn't have, `store_raw` and `update_raw` take any JSON.

## Writing records

`store` and `update` send the request that the panel's forms send: the form's input, a `FormData`, as JSON. A create or a save then redirects as [After a save](resources.md#after-a-save) describes, to the record's edit page unless the panel or the resource chooses another page. When the policy doesn't let the user update the record just saved, the record's View page takes the place of the edit page if they may view it, and the list if they may not.

The form's other buttons send the same requests with a query string, which `query` adds ahead of the helper. "Create & create another" is `store` with `query([("_another", 1)])`, and comes back to the create page. A [section that saves on its own](fields.md#layouts) is `update` with `query([("_section", 1)])`, which sends that section's fields alone and comes back to the edit page. `autosave::<R>(key, input)` saves as the edit page of a resource that [autosaves](resources.md#saving-the-form) does by itself, back to the edit page and with no toast.

A delete runs the built-in `DeleteAction` through `call_action` (see [Actions](#actions)) and redirects to the list. When the delete is sent from the list, as with `.from("/admin/posts?page=2")`, the list it returns to keeps its search, its filters and its page.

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

The create sends no `user_id`. A post's author is filled in on create (see [Fields](fields.md#who-sees-and-changes-a-field)), so the stored post belongs to whoever created it.

On a resource, `create_url_with` builds the URL of a create page whose fields start from [the values given](resources.md#linking-to-a-resources-pages). Visit that URL with `app.get(&url)`, and read each field's starting value from `form_field(name)["default"]`. The Forge's moderators file a comment from the post it belongs to:

```rust,no_run,test_harness
use app::admin::resources::CommentResource;
use app::models::{Comment, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_comment_filed_from_a_post_starts_on_that_post(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let post = create!(Post::factory() { title: "Ownership in practice" }).await?;

    let url = CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))?;
    let page = app.get(&url).acting_as(&moderator).await.assert_halogen();
    assert_eq!(page.form_field("post_id")["default"], json!(post.id));
    page.equals("optionLabels.post_id", "Ownership in practice");
    Ok(())
}
```

## Validation errors

Sent as JSON, invalid input answers `422` with the errors. The panel's forms send through Inertia instead, where a validation error redirects back to the form with an error bag. `submitted_from(page)` sends a request that way, with the panel's form headers, as if from `page`. The page the form returns to then shows the errors, and once `resource` has typed it, `assert_has_form_errors` names them by model columns:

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

The page that a successful write leads to has no errors, which `assert_has_no_form_errors()` confirms.

## Notifications and denied writes

Every write flashes a notification, which the page it redirects to shows as a toast. A create or a save from a resource's page names the model, as "Post created" or "Post saved", with the record's title as the body and a View action when the user may view the record, unless the resource's [`created_notification` or `saved_notification`](resources.md#after-a-save) gives its own. A delete says "Deleted.", and a relation manager's modal says "Created." or "Saved.". A write that the policy refuses shows the policy's message. A request can send several notifications, such as a hook's beside the save's, and the page shows them all, in the order they were sent.

`assert_notified(status, title)` checks that one of the page's toasts has that status and title, whatever its body and actions. `assert_notification(notification)` checks one whole toast, given as a `halogen::Notification` with its status, title, body, icon and actions, in which a link to one of the panel's pages is absolute, as `laravel::url::to` gives it. `assert_not_notified()` checks that the page has no toast, as after a form that came back with errors, or after an autosave.

The Forge's community team enters readers one after the other, so creating a subscriber returns to the list, whose toast links to the reader:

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

A refused write goes back to the page that sent it rather than to an error page, so give the request its `from`. Then either follow the redirect and assert on the toast, or send a second request with the first one's cookies to assert on both the redirect and the toast:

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

At The Forge, viewers may write nothing. A record outside the resource's `query` scope answers `404` instead of a refusal, which is what an author receives for another writer's post. A save of a record whose [form is locked](resources.md#locking-the-form) is refused in the same way as the policy's refusal, with the lock's reason as the danger toast, and writes nothing.

## Stale saves

The edit page gives the record's [version](resources.md#stale-saves) as `record.version`, and `FormData::version` sends it with the save. When the record has moved on since that version, the update writes nothing and comes back with a `conflict` flash that holds the record's current values:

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

A section's save and an autosave send the version too, and conflict in the same way, with no toast.

## Live fields

`form_state::<R>(input)` changes one [live field](fields.md#live-fields) of the resource's form as the browser does. `input`, a `FormData` of the model, is the state of the form before the change, and `set(column, value)` then changes the field of that column, which picks the `after_state_updated` that runs. The state is the create page's, or the edit page's for the record given to `record(key)`. The change is authorized as the page's save is, and writes nothing.

Awaiting the change gives a `FormStateResponse`. `assert_set(column, value)` checks a value that the hook set, `assert_not_set(column)` checks that the hook left a field as the user had it, and `patch()` returns everything the hook changed: the values it set and, for each field it touched, its options or whether it is hidden, required or disabled. The response dereferences to the framework's `TestResponse`, so a refused change is asserted as any response is:

- `403` when the policy doesn't let the user save the form, or the user may not change the field;
- `404` for a record outside the resource's query scope, and for a field that the page doesn't show or that has no `after_state_updated`.

A user's live field changes and the form's live validation share one rate limit.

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

## Actions

`call_action::<R, A>(key, input)` runs `A`, a record action of the resource `R`, on the record whose route key is `key`, with the input that its modal collects, exactly as its trigger does. The built-in `EditAction`, `ViewAction`, `DeleteAction` and `ReplicateAction` run like any other action. When the record doesn't offer the action, because its `visible` closure or its policy hides it, the answer is `403`, since no page of the panel would send that request. An action of another resource, or of another kind, fails to compile.

Each other kind of action has a helper that matches its trigger:

- `call_resource_action::<R, A>(input)` runs a [resource action](actions.md#resource-actions), which takes no record, from the list's header or toolbar;
- `call_bulk_action::<R, A>(keys, input)` runs a bulk action on the records with those route keys, as the selection bar does, and `call_bulk_action_on_matching::<R, A>(input)` runs it on every record that the panel's `search` and filters match, as "select all" does;
- `call_bulk_collection_action::<R, A>(keys, input)` runs a [collection action](actions.md#collection-actions) once over the selected records;
- `call_page_action::<P, A>(input)` runs a [page action](actions.md#page-actions) from the header of a [schema page](#schema-pages) or a [custom page](#custom-pages).

A bulk run passes over the records that the action doesn't allow, and its toast sums up the outcome, with the reasons of the records that `Skip` and `Fail` [held back](actions.md#skipped-and-failed-records) in its body:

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

At The Forge, syncing the partner feed from the posts list falls to the editors, and the community team writes to the readers it selects in one email:

```rust,no_run,test_harness
use app::admin::actions::{EmailSelectedSubscribers, EmailSubscribersInput, SyncPartnerFeed};
use app::admin::resources::{PostResource, SubscriberResource};
use app::models::{Subscriber, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;

#[laravel::test]
async fn writers_leave_the_partner_feed_to_the_editors(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_header_action_hidden::<SyncPartnerFeed>();
    app.halogen()
        .call_resource_action::<PostResource, SyncPartnerFeed>(())
        .acting_as(&author)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_selected_readers_share_one_email(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let ann = Subscriber::factory().create().await?;
    let bao = Subscriber::factory().create().await?;
    let mail = mail::fake();

    app.halogen()
        .call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>(
            [ann.id, bao.id],
            EmailSubscribersInput {
                subject: "Your issue was delayed".into(),
                message: "The issue goes out on Monday.".into(),
            },
        )
        .acting_as(&moderator)
        .from("/admin/subscribers")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notification(Notification::new("Emailed 2 readers.").status(Status::Success));
    mail.assert_queued_times::<Message>(1);
    Ok(())
}
```

With the framework's Precognition headers, `precognition: true` and `precognition-validate-only` listing the fields to check, a run only validates, as a modal's step or footer action does before it goes on. It answers `204` for valid input and `422` with the fields' errors otherwise, and runs nothing.

### Halted runs

An action halts when `handle` fails with a client error, such as `laravel::abort_with(409, "..")`, which also rolls back its writes, or when it returns `ActionResult::danger`. Going past the action's rate limit halts it too, with a `429`. The user returns to the page with a danger toast, and the modal stays open with what they entered. `assert_action_halted()`, Filament's `assertActionHalted`, checks this on the page that the run redirects to. At The Forge, handing a post to the writer who already has it halts:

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

### Redirects and downloads

A result that [leaves the page](actions.md#leaving-the-page) through `redirect` answers with a redirect, for `assert_redirect_to`, and `ReplicateAction` leads to the copy's edit page. A result that leaves with a full page load, as `redirect_external` does, answers an Inertia request, one sent with the `x-inertia: true` header, with `409` and the URL in `x-inertia-location`.

A [download](actions.md#downloads) takes two requests, as it does in the browser. The run answers an Inertia request with `409` and a signed link in `x-inertia-location`. `app.get(link)` then runs the action and answers with the file, for the framework's `assert_download`, and does so only once. The Forge's moderators copy a monthly meetup into the following month, and its admins download what a freelance writer is owed:

```rust,no_run,test_harness
use app::admin::actions::DownloadFeeStatement;
use app::admin::resources::{MeetupResource, StaffResource};
use app::models::{Meetup, User};
use halogen::action::ReplicateAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_meetup_is_copied_to_the_next_month(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let march = create!(Meetup::factory() { title: "Rust Hanoi monthly" }).await?;

    let copied = app
        .halogen()
        .call_action::<MeetupResource, ReplicateAction>(march.id, ())
        .acting_as(&moderator)
        .await;
    let april = Meetup::first_where(Meetup::id.ne(march.id)).await?.expect("the copy");
    copied.assert_redirect_to(app.halogen().edit_url::<MeetupResource>(april.id));
    assert_eq!(april.title, "Rust Hanoi monthly");
    Ok(())
}

#[laravel::test]
async fn an_admin_downloads_a_fee_statement_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let writer = create!(User::factory().contributor() { name: "Freelancer" }).await?;

    let started = app
        .halogen()
        .call_action::<StaffResource, DownloadFeeStatement>(writer.id, ())
        .acting_as(&admin)
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();

    app.get(link.as_str())
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download("Freelancer fee statement.csv");
    app.get(link.as_str()).acting_as(&admin).await.assert_not_found();
    Ok(())
}
```

### Opening an action from a link

On a resource, `action_url::<A>(&key)` is the list's address that [opens the action's modal](actions.md#linking-to-an-action) on a record. Visit it, reload the `actionModal` prop as the opening modal does, and assert on what the modal shows. A user whom the action refuses receives no modal:

```rust,no_run,test_harness
use app::admin::actions::Approve;
use app::admin::resources::CommentResource;
use app::models::{Comment, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_link_opens_approve_on_the_comment(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let comment = Comment::factory().create().await?;

    app.get(&CommentResource::action_url::<Approve>(&comment.id)?)
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .reload_only(&["actionModal"])
        .await
        .equals("actionModal.heading", format!("Approve {}'s comment?", comment.author_name));
    Ok(())
}
```

## Form actions

`call_form_action::<R, A>(input)` runs `A`, a [form action](actions.md#form-actions) of the resource's form, as its trigger does, on the form's state `input`, a `FormData` of the model. The state is the create page's, or the edit page's for the record given to `record(key)`. The run is authorized as the page's save is, then as the action's place on the page is, and it doesn't write the form. `call_page_form_action::<P, A>(input)` runs an action of a schema page's form, whose state is a `FormData` of the page's data. An action of another model's form fails to compile.

Awaiting the run gives a `FormStateResponse`, as a live field's change does: `assert_set(column, value)` checks a value that the action set, `assert_not_set(column)` a field that it left alone, and `patch()` returns everything it changed. Through the framework's `TestResponse`, `assert_json_path` reads the action's toast at `notification` and its redirect at `redirect`, and a refused run is asserted as any response is:

- `404` for an action that the page doesn't show the user, such as one on a field that `visible_to` keeps from them, and for a record outside the resource's query scope;
- `403` when the policy doesn't let the user save the form, or when the action's `authorize`, `visible` or `disabled` refuses them;
- a client error from `handle`, such as `422`, with its status and errors;
- `429` past the action's `rate_limit`.

When the action calls a service through `laravel::http::client`, the framework's `client::fake()` answers in the service's place and records the requests:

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
        "the save writes the token that the action generated"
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

`relation_manager::<StaffResource, PostsRelationManager>(key)` returns a `TestRelationManager`, which sends its requests to a [relation manager](resources.md#relation-managers) of the record whose route key is `key`. A manager of another model's relation fails to compile, and so does an action that isn't the manager's.

`page()` opens the edit page on the manager's tab, so the page comes with the manager's table, under the prop that `prop()` names. `reload(version)` asks for that prop alone, as the tab does when it first shows, with the panel's asset version taken from a page's `page().version`. `search`, `sort`, `filter` and `query` put the table's state under the relation's name, as `posts[search]`, and `sort` and `filter` take columns of the related model, as `sort(Post::title, SortDirection::Asc)`.

The tabs' badges come after the page, in the deferred prop `relationManagerBadges`, keyed by each manager's relation. The page leaves it out, for `missing`, and the framework's `deferred("default", &["relationManagerBadges"]).load_deferred_props()` fetches it as the browser does. A manager that its `is_visible` hides from the owner has no tab, and its requests answer `404`.

The requests to the manager take a `FormData` of the related model, and the actions' input as their modals collect it:

- `store(input)` creates a related record, as the create modal does;
- `edit(key)` fetches the record of the edit modal as JSON, `update(key, input)` saves it, and `view(key)` fetches the record that `ViewAction`'s modal shows;
- `call_action::<A>(key, input)` runs a row action on a related record, a built-in one such as `DetachAction` or one of the host's, such as `Publish`;
- `call_bulk_action::<A>(keys, input)` runs a toolbar action, such as `DetachBulkAction`, on the selected related records;
- `link::<A>(keys)` runs `AttachAction` or `AssociateAction` on the records to link, and `linkable::<A>(search)` fetches the records that the action's picker offers, under its `search_columns` and `options_scope`;
- `options(field, search)` fetches the options of a relationship select in the manager's form.

Each request checks the owner record as its page would: `view` as the View page does, and every other request as the edit page does, so a user who may not update the owner gets a `403` from a write. A related record outside the manager's records answers `404`, and an action that the record doesn't offer, or that the View page doesn't show, answers `403`.

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput};
use app::admin::relation_managers::{PostsRelationManager, TagsRelationManager};
use app::admin::resources::{PostResource, StaffResource};
use app::models::{Post, Tag, User};
use halogen::Status;
use halogen::action::{AttachAction, DetachBulkAction};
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

    posts.store(FormData::new().set(Post::title, "Hello")).acting_as(&editor).await.assert_redirect();
    posts
        .call_action::<Publish>(post.id, PublishInput { published_at: None })
        .acting_as(&editor)
        .from(&posts.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published.");

    let rust = create!(Tag::factory() { name: "Rust" }).await?;
    let mine = create!(Post::factory() { user: &editor }).await?;
    let tags = app.halogen().relation_manager::<PostResource, TagsRelationManager>(mine.id);
    tags.link::<AttachAction>([rust.id]).acting_as(&editor).await.assert_redirect();
    tags.call_bulk_action::<DetachBulkAction>([rust.id], ())
        .acting_as(&editor)
        .await
        .assert_redirect();
    Ok(())
}
```

## Schema pages

A [schema page](panel.md#schema-pages) has four helpers:

- `page::<SettingsPage>()` visits it;
- `submit::<SettingsPage>(input)` saves its form from a `FormData` of the page's data;
- `call_page_action::<SettingsPage, PurgeCache>(input)` runs an action of its header, which `assert_page_action_visible` and `assert_page_action_hidden` look for;
- `call_page_form_action::<SettingsPage, SendTestEmail>(input)` runs an action of its form (see [Form actions](#form-actions)).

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

A page action is authorized by the page's policy first and by its own `authorize` after. A user whom either refuses gets a `403`, as does a run of an action that its `visible` hides or its `disabled` disables, and a name that the page doesn't list answers `404`.

## Custom pages

A [custom page](plugins.md#custom-pages) has no form, and takes the schema page's helpers that don't need one. `page::<CalendarPage>()` visits it at its slug, `page_url::<CalendarPage>()` returns its URL, and `call_page_action::<P, A>(input)` runs an action of its header, which [`CustomPage::header_actions`](actions.md#on-a-custom-page) lists with the same `PageAction<P>` types as a schema page's header. `assert_page_action_visible` and `assert_page_action_hidden` read the page's `headerActions` prop, which holds the actions that the user may see, whatever renders the page's content.

The page's own props, its `CustomPage::Props`, sit under `props`, beside `title`, `maxContentWidth` and `headerActions`. No type of Halogen's describes them, so `assert_halogen()` doesn't check them, and you assert on them with `equals` and `has`. The Calendar shows every staff member the month's posts and meetups:

```rust,no_run,test_harness
use app::admin::pages::CalendarPage;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_open_the_calendar(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    app.halogen()
        .page::<CalendarPage>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .component("Calendar")
        .equals("title", "Calendar")
        .has("props.weeks");
    Ok(())
}
```

A custom page's action is refused as a schema page's is, with the page's `authorize` standing in for a schema page's policy: a user whom the page refuses gets its `403` and its message before the action's own `authorize` is asked. For a custom page's action, the test that `make:halogen-action --page` writes runs the action from the page, with `from(&app.halogen().page_url::<P>())`, and follows the redirect back to the page and its toast.

## Smoke tests

`assert_resource_smoke::<PostResource>(&app, &user, denied, factory)` takes a whole resource through its paces on records made by `factory`, such as `async || Post::factory().create().await`. As `user`, whom the policy must allow every ability, it:

- opens the list sorted both ways by each sortable column, with each filter applied and on each tab, using both values of a ternary filter, the first option of a select filter, the first related record of a relationship filter, the widest range of a date filter, and a query filter turned on;
- opens the create page and the record's edit page;
- saves the record with the input that its edit page's form submits, which must redirect to the edit page, or to the View page or the list when the panel or the resource [sends saves there](resources.md#after-a-save);
- deletes the record with `DeleteAction`, which must redirect to the list, and then expects `404` from the record's edit page;
- creates a record from the deleted one's values as the create page's form submits them, with every password field filled in and no upload, which must redirect to the created record's page, or to the list when the panel or the resource sends creates there.

Each user in `denied` must lack at least one ability, under the resource's policy or the panel's. For each of them, the test asks the policy what it refuses on a fresh record from `factory`, and checks that the panel refuses exactly that, or refuses everything when the list answers them `403`:

| Denied ability | What the panel must refuse |
|---|---|
| `view_any` | The list, with `403` |
| `create` | The create page and a create |
| `update` | The edit page and a save |
| `delete` | `DeleteAction`, after which the record's edit page still opens for `user` |

A refused page answers `403`, or `404` when the policy hides the record with `Access::deny_as_not_found` or the query scope leaves it out. A refused create or save answers in the same way, or goes back to the page that sent it.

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

A failure panics with the step, the status and location of the answer, and the start of its body, as "the `posts` smoke test failed at an update with the edit page's input, which answered 422". A smoke test shows only that the resource works at all, so keep tests of what each field, column and action does beside it. The smoke test that `make:halogen-resource --generate` writes denies no one; add denied users once the policy refuses someone.

## Schema snapshots

`assert_schema_snapshot::<PostResource>(&user, role)` compares what a role sees of a resource with a file of its own in your crate, `tests/snapshots/<slug>.<role>.json`, such as `tests/snapshots/posts.admin.json`. What the role sees is the schema that each of the resource's pages sends that user, its form and its list's table, without the fields, columns and actions that `visible_to` keeps from them. A relationship filter's options are records rather than part of what the role may see, so they stay out of it. `role` names the file and can be anything that serializes as a string, such as your `Role` enum; anything else panics.

When the file is missing or differs, the assertion writes it out and fails, naming the file, so that you review the diff and commit it. A field that only admins see changes `posts.admin.json` alone, and a field that a role loses shows in that role's file. With one test per role, one run refreshes every stale file:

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

The snapshot is redacted before the comparison, so that it is the same on every run and every machine:

| In the schema | In the snapshot |
|---|---|
| A URL that starts with the application's URL, `APP_URL` | `{APP_URL}`, as `{APP_URL}/admin/posts` |
| A date and time, such as a default of the current time | `[timestamp]`; a plain date stays |
| The default that a field's `default_with` gives the user who opens the page, such as their own key | `[default_with]` |
| The value under a key that names a CSRF token, a password, a secret or an API key: a key ending in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey`, in any case and with or without `_` and `-`, such as `_token`, `csrfToken`, `client_secret` or `api_key` | `[redacted]` |
| The `signature` parameter of a URL | `signature=[redacted]` |

The snapshot test that `make:halogen-resource --generate` writes uses the role `"user"`; split it into one test for each role of your application.

## Write events

Each create, update, delete and action run dispatches a [write event](resources.md#transactions-and-write-events): `RecordCreated`, `RecordUpdated`, `RecordDeleted`, `ActionRan` or `BulkActionRan`. While the framework's event fake records them, `assert_write_event::<E>(&events, matches)` checks that some event of type `E` matched the closure, and lists the events recorded when none did:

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

The panel dispatches a write event inside its transaction, and the fake records it when the transaction commits, so a write that a hook rolled back records nothing. A save that changes nothing, such as an autosave of a form left as it was, dispatches no `RecordUpdated`, which the framework's `events.assert_not_dispatched::<RecordUpdated>()` checks.

## Security events

The panel's [security events](security.md#security-events) cover failed and successful logins, lockouts, logouts, password reset requests and resets, authorization denials, export downloads and import starts. `assert_security_event::<E>(&events, matches)` checks them as `assert_write_event` checks writes:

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

[Database notifications](panel.md#database-notifications), sent with `send_to_database` or by a notification of your own with a `#[via(halogen::Database)]` method, travel through laravel-rust's notification channels, so the framework's notification fake captures them instead of storing them. `assert_database_notification_sent::<T>(&user, matches)` checks what would be stored for the user, where `T` is the type of the notification sent, `halogen::Notification` or your own, and `assert_database_notification_not_sent::<T>(&user)` checks that the user received none.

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

The closure receives the `halogen::schema::Notification` that the user's drawer would show, with its `title`, `body`, `status`, `icon` and `actions`. The assertions see a notification sent at once and a queued one alike. One queued with `notification::to(&users).queue(..)` inside a transaction counts once the transaction commits, and not at all when it rolls back.

Without the fake, the notification reaches the user's drawer. Every page carries the unread count as `unreadDatabaseNotificationsCount`, and the drawer asks for the `databaseNotifications` prop by itself, which `reload_only(&["databaseNotifications"])` fetches.

## Exports and imports

`export::<R>()` starts the list's [export](resources.md#exports-and-imports) of the records that the query string's search, filters, tab and sort select, as the Export button does. A streamed export redirects to a one-time link, which `follow_redirects()` downloads, and a queued export returns to the list with a toast.

`import::<R>(csv, mapping)` sends CSV text as the import dialog sends a file. An `ImportMapping`, typed by the model's columns, assigns the file's headers to the import's columns, as `ImportMapping::new().column(Subscriber::first_name, "Name")`. An unmapped column reads the header that matches its name or label, ignoring case.

A queued export or import runs as a queue batch, which the framework's queue fake holds without running. `assert_export_queued::<R, _>(jobs)` and `assert_import_queued::<R, _>(jobs)` check that the batch was queued with that many jobs:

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

Without the queue fake, the tests' `sync` queue runs the batch's jobs and its callback inside the request, so the test asserts on the records written and, with the notification fake, on the notification that links the user who started the batch to its file.

`import_row::<R>(&user, cells, mapping)` tests what an import does with one row: it writes the row as one of the batch's jobs would, with no file, no queue and no notification. `cells` pairs the file's headers with the row's values. It answers `ImportOutcome::Imported` when the row created or updated a record, and otherwise `ImportOutcome::Failed` with the reason that the file of failed rows would give: the fields' validation messages or the policy's message. It fails where the import's request would fail: `404` when the resource has no import, `403` when the user may not list its records, and a validation error when the row lacks a column that the import requires.

`export_rows::<R>(&user)` returns the export's rows as its CSV file holds them, for the records that the panel's search, sort and filters select, with the table's defaults: the header row, then each row as a list of cells. A cell that a spreadsheet would evaluate as a formula keeps its leading `'`, which makes it text.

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

### Requests

The request helpers of a `TestPanel`, and what each sends to a panel at `/admin`. For a resource's pages:

| Helper | Sends |
|---|---|
| `index::<PostResource>()` | `GET /admin/posts` |
| `create::<PostResource>()` | `GET /admin/posts/create` |
| `show::<PostResource>(key)` | `GET /admin/posts/{key}`, the View page |
| `edit::<PostResource>(key)` | `GET /admin/posts/{key}/edit` |
| `options::<PostResource>(field)` | `GET /admin/posts/fields/{field}/options` |
| `filter_options::<PostResource>(filter)` | `GET /admin/posts/filters/{filter}/options` |

For a resource's writes and form requests:

| Helper | Sends |
|---|---|
| `store::<PostResource>(input)` | `POST /admin/posts`, with `input`, a `FormData<Post>`, as JSON |
| `store_raw::<PostResource>(json)` | `POST /admin/posts`, with any JSON |
| `update::<PostResource>(key, input)` | `PATCH /admin/posts/{key}`, with `input`, a `FormData<Post>`, as JSON |
| `update_raw::<PostResource>(key, json)` | `PATCH /admin/posts/{key}`, with any JSON |
| `autosave::<PostResource>(key, input)` | `PATCH /admin/posts/{key}?_autosave=1`, with `input`, a `FormData<Post>`, as JSON |
| `form_state::<PostResource>(input)` | A `TestFormState` for `POST /admin/posts/form-state`, built with `set`, `record` and `acting_as`, that answers a `FormStateResponse` |
| `call_form_action::<StaffResource, RegenerateApiToken>(input)` | A `TestFormAction` for `POST /admin/staff/form-actions/regenerate-api-token`, built with `record` and `acting_as`, that answers a `FormStateResponse` |
| `export::<PostResource>()` | `POST /admin/posts/exports`, with the query string in the body |
| `import::<PostResource>(csv, mapping)` | `POST /admin/posts/import`, a multipart form of `file` and `mapping[column]`, from an `ImportMapping<Post>` |

For a resource's actions:

| Helper | Sends |
|---|---|
| `call_action::<PostResource, Publish>(key, input)` | `POST /admin/posts/{key}/actions/publish`, with `input` as JSON |
| `call_resource_action::<PostResource, SyncPartnerFeed>(input)` | `POST /admin/posts/actions/sync-partner-feed`, with `input` as JSON |
| `call_bulk_action::<PostResource, PublishSelected>(keys, input)` | `POST /admin/posts/bulk-actions/publish-selected`, with `{ "keys": [...], "input": {...} }` |
| `call_bulk_action_on_matching::<PostResource, PublishSelected>(input)` | `POST /admin/posts/bulk-actions/publish-selected`, with `{ "all": true, "input": {...} }` |
| `call_bulk_collection_action::<SubscriberResource, EmailSelectedSubscribers>(keys, input)` | `POST /admin/subscribers/bulk-actions/email-selected-subscribers`, with `{ "keys": [...], "input": {...} }` |

For relation managers and pages:

| Helper | Sends |
|---|---|
| `relation_manager::<StaffResource, PostsRelationManager>(key)` | A `TestRelationManager` for `/admin/staff/{key}/relations/posts`, with `page()`, `reload(version)`, `store`, `edit`, `update`, `view`, `call_action`, `call_bulk_action`, `link`, `linkable`, `options`, `page_url()` and `prop()` |
| `page::<SettingsPage>()` | `GET /admin/settings`, for a schema page (`#[halogen::page]`) or a custom page (`impl CustomPage`) |
| `submit::<SettingsPage>(input)` | `PATCH /admin/settings`, with `input`, a `FormData` of the schema page's data, as JSON |
| `call_page_action::<SettingsPage, PurgeCache>(input)` | `POST /admin/settings/actions/purge-cache`, with `input` as JSON, for an action in the header of a schema or custom page |
| `call_page_form_action::<SettingsPage, SendTestEmail>(input)` | A `TestFormAction` for `POST /admin/settings/form-actions/send-test-email`, with `input`, a `FormData` of the schema page's data |

`search`, `sort`, `sort_relationship`, `sort_computed`, `filter`, `filter_relationship`, `filter_named` and `query` add to the query string of every request, and `path` addresses a panel that `Panel::path` mounts elsewhere (see [Visiting pages](#visiting-pages)). `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the pages' URLs.

### Helpers without a request

| Helper | Does |
|---|---|
| `import_row::<R>(&user, cells, mapping).await` | Writes one row of `R`'s import as `user`, and answers an `ImportOutcome` (see [Exports and imports](#exports-and-imports)). |
| `export_rows::<R>(&user).await` | Reads the rows of `R`'s export as `user`, for the records that the query string selects. |
| `assert_panel_boots(&panel)` | Asserts that the panel boots (see [The boot check](#the-boot-check)). |
| `assert_plugin_conforms::<User, P, R>()` | Asserts that the plugin `P` meets the panel's contract, in a panel drawn by the renderer `R`. |
| `assert_renderer_conforms::<R>()` | Asserts that the renderer `R` keeps the renderer contract (see [A renderer's contract](#a-renderers-contract)). |
| `assert_resource_smoke::<R>(&app, &user, denied, factory).await` | Asserts that `R` works end to end and refuses what its policy denies (see [Smoke tests](#smoke-tests)). |
| `assert_schema_snapshot::<R>(&user, role).await` | Asserts that `role`'s view of `R` matches `tests/snapshots/<slug>.<role>.json` (see [Schema snapshots](#schema-snapshots)). |
| `assert_write_event::<E>(&events, matches)` | Asserts that a matching write event `E` was dispatched (see [Write events](#write-events)). |
| `assert_security_event::<E>(&events, matches)` | Asserts that a matching security event `E` was dispatched (see [Security events](#security-events)). |

### The prelude

`halogen::testing::prelude` brings the traits that add Halogen's methods to the framework's types:

| Trait | Extends | With |
|---|---|---|
| `InteractsWithHalogen` | `Application` | `app.halogen()` |
| `AssertsHalogenPages` | `TestResponse` | `response.assert_halogen()` |
| `SubmitsHalogenForms` | `TestRequest` | `request.submitted_from(page)` |
| `DatabaseNotificationAssertions` | the notification fake | `assert_database_notification_sent::<T>(&user, matches)`, `assert_database_notification_not_sent::<T>(&user)` |
| `BatchAssertions` | the queue fake | `assert_export_queued::<R, _>(jobs)`, `assert_import_queued::<R, _>(jobs)` |

The prelude also brings `TestPanel`, `TestRelationManager`, `TestFormState`, `TestFormAction`, `FormStateResponse`, `AssertableHalogenPage`, `FormData`, `ImportMapping`, `ImportOutcome`, `SortDirection`, and every function above except `assert_renderer_conforms`, which only a renderer's crate calls, as `halogen::testing::assert_renderer_conforms`. The rest of `halogen::testing` is `IntoInput`, the values that `FormData::set` accepts for a field, `WidgetData`, which types `widget_data` by a widget's content, and `TableOf` and `Of`, which tie a `TestPanel` to the model whose table its query string names.
