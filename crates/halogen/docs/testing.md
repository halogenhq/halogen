# Testing

- [Introduction](#introduction)
- [Setting up](#setting-up)
- [The boot check](#the-boot-check)
- [Visiting pages](#visiting-pages)
- [Asserting on pages](#asserting-on-pages)
- [Schema snapshots](#schema-snapshots)
- [Smoke tests](#smoke-tests)
- [Writing records](#writing-records)
- [Form input](#form-input)
- [Validation errors](#validation-errors)
- [Notifications and denied writes](#notifications-and-denied-writes)
- [Actions](#actions)
- [Relationship select options](#relationship-select-options)
- [Relation managers](#relation-managers)
- [Schema pages](#schema-pages)
- [Write events](#write-events)
- [Security events](#security-events)
- [Database notifications](#database-notifications)
- [Exports and imports](#exports-and-imports)
- [Stale saves](#stale-saves)
- [Reference](#reference)

## Introduction

Halogen's pages are ordinary Inertia responses, so a panel is tested with the feature tests you already write for Laravel for Rust: send a request, then assert on the response. `halogen::testing` adds what a panel needs on top:

- Request helpers named after a resource's handlers, such as `app.halogen().edit::<PostResource>(post.id)`, so tests don't spell out the panel's URLs, and `FormData`, the input of a create or an update, typed by the model's columns.
- `assert_halogen()`, which reads a Halogen page and asserts on what it shows: its table's records, columns and filters, what the user may do to its records, its form's fields and errors, and its notification. The assertions take Filament's names in snake case, such as `assert_can_see_table_records` and `assert_notified`.
- `assert_schema_snapshot`, which keeps what each role may see of a resource in a file of its own, so that a change to one role's view shows in that file's diff.
- `assert_resource_smoke`, which walks a resource through its list, its pages and its writes in one test, and checks that its policy refuses the users it denies.
- Checks of the panel's boot and of a plugin, and assertions on write events, database notifications and queued exports and imports, over the framework's fakes.

Test authorization end to end, with a user of each role, through the panel's routes, as The Forge's feature tests do.

## Setting up

The helpers need nothing besides the `halogen` dependency. Import their prelude next to the framework's, in a test under `tests/`:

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
        .resource("posts");
    Ok(())
}
```

Each `#[laravel::test]` gets its own application and, with `refresh_database()` in `src/testing.rs`, its own database. See the [Laravel for Rust testing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/testing.md) for factories, `acting_as` and the database assertions this page uses.

## The boot check

The panel checks its resources, pages and plugins when the application boots, and fails the boot once, with a list of every problem: two resources or pages with one slug, a slug that the panel's own routes take, such as `login`, an empty label, a relationship field, filter or relation manager whose related model has no resource in the panel, and what each resource found as the panel built it, such as a form field whose column isn't written as `Post::title`, a create that could leave a required column out, an invalid `regex`, or a cursor-paginated table sorted by a nullable column:

```text
the panel at `/admin` can't boot:
- PostResource and ArticleResource share the slug `posts`, so only the first would be reachable: give each its own
- the `posts` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

`assert_panel_boots` runs the same checks in a test and panics with the same list, registering the panel's plugins with their default config sections. `halogen:install` writes it as `tests/panel_boots.rs`, so `cargo test` catches a mistake before a deploy does. `assert_plugin_conforms` checks one plugin on its own, in a panel of its own: that it was built for this Halogen's schema version, that it boots with every component it renders listed, and that its resources' and render hooks' schema reads back as the schema types that the renderer is generated from. The boot check reads the code alone; [`halogen:doctor`](deployment.md#checking-a-release) checks the resources against the database, and a test runs it as `app.command("halogen:doctor --strict")`:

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

## Visiting pages

`app.halogen()` is the panel mounted at `/admin`. Each request helper takes the resource as a type parameter and returns the framework's `TestRequest`, which you authenticate and send as usual. `search`, `sort` and `filter`, Filament's `searchTable`, `sortTable` and `filterTable`, set the table's state as its controls do: they add `search=rust`, `sort=-title` and `filter[published]=1` to the query string, and `sort` takes the column as the query string spells it.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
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
        .sort("-title")
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .resource("posts")
        .assert_table_column_exists("title")
        .assert_table_filter_exists("published")
        .assert_count_table_records(2)
        .assert_can_see_table_records([tips.id, traps.id])
        .assert_can_not_see_table_records([theirs.id])
        .equals("records.data.0.title", "Rust traps");

    app.halogen()
        .filter("published", 1)
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_can_see_table_records([tips.id]);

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

`query` adds any other pairs to the query string, encoding each one, brackets included: `.query([("per_page", 25), ("page", 2)])`. A panel mounted elsewhere with `Panel::path("/backoffice")` takes the same path in tests: `app.halogen().path("/backoffice")`.

## Asserting on pages

`response.assert_halogen()` reads the response's Inertia page, as `assert_inertia()` does, and returns an `AssertableHalogenPage`. Use it rather than `assert_inertia().component("Halogen/…")`: the framework's `component` assertion looks for a page file in your application's `resources/js/pages`, and Halogen's pages live in its own bundle.

| Assertion | Checks |
|---|---|
| `component("Halogen/Resources/Index")` | The page component, without looking for a page file. |
| `resource("posts")` | The page belongs to the resource with that slug. |
| `assert_can_see_table_records([keys])`, `assert_can_not_see_table_records([keys])` | The table's rows have, or don't have, those route keys: ids, or slugs when the model's route key is a slug. |
| `assert_count_table_records(2)` | The number of records the table matches: the paginator's `total`, or the rows on the page with simple and cursor pagination, which don't count. |
| `assert_table_column_exists("title")` | The table has the column. |
| `assert_table_filter_exists("published")` | The table has the filter. |
| `assert_form_field_exists("title")`, `assert_form_field_does_not_exist("featured")` | The form has the field, inside a layout component or not, or doesn't: a field that `visible_to` hides from the user is left out of their pages. |
| `assert_form_field_hidden("published_at")`, `assert_form_field_visible(..)` | The page hides the field, or shows it: see [Field states](#field-states). |
| `assert_form_field_disabled("canonical_url")`, `assert_form_field_enabled(..)` | The page shows the field disabled, or not. |
| `assert_form_field_read_only("reviewer_id")` | The page shows the field read-only: `read_only`, or `editable_by` for a user whom the policy doesn't let change it. |
| `form_field("title")` | Returns the field's props, to assert on: `form_field("title")["maxLength"]`. |
| `assert_has_form_errors(["title"])`, `assert_has_no_form_errors()` | The page shows validation errors on those fields, or none (see [Validation errors](#validation-errors)). |
| `assert_record_allowed(RecordAbility::Update, key)`, `assert_record_forbidden(RecordAbility::Delete, key)` | The list lets the user view, update or delete the record, or doesn't, as its policy decides. |
| `assert_record_action_visible::<Publish>(key)`, `assert_record_action_hidden::<DeleteAction>(key)` | The record shows the action, enabled or not, or hides it: a row of the list, or the record of an edit or View page, in the page's header. |
| `assert_notified(Status::Success, "Saved.")` | The notification the page shows as a toast: its status, `Success` or `Danger` for Halogen's own, and its title. |

The page has the framework's `equals`, `has`, `has_count` and `missing`, which chain with Halogen's assertions, as `equals("record.title", ..)` on an edit page's record. It dereferences to the framework's `AssertablePage` for the rest, such as `prop` and `flash`.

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

### Field states

The field assertions read the page as the browser starts it. `hidden_on` and `visible_on` hide a field, or a layout around it, on the page's operation: create, edit or View; the list carries the form as the create page shows it. `visible_when`, `hidden_when` and `disabled_when` are evaluated over the values the form starts with, the record's on the edit and View pages and the fields' defaults on the create page, as the browser evaluates them: a field that is hidden, disabled or read-only submits nothing, so it reads as `null` in the other fields' conditions.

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

### Abilities and record actions

The list tells the table what the user may do to each row, as the resource's policy decides. `assert_record_allowed` and `assert_record_forbidden` assert on it, and `assert_record_action_visible` and `assert_record_action_hidden`, typed by the action, on the actions each row shows. On an edit or View page, the action assertions read the page's header.

```rust,no_run,test_harness
use app::admin::actions::Publish;
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::RecordAbility;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_published_post_stays(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;
    let draft = create!(Post::factory() { user: &author }).await?;
    let published = create!(Post::factory().published() { user: &author }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .assert_record_allowed(RecordAbility::Update, draft.id)
        .assert_record_forbidden(RecordAbility::Delete, published.id)
        .assert_record_action_visible::<Publish>(draft.id)
        .assert_record_action_visible::<DeleteAction>(draft.id)
        .assert_record_action_hidden::<DeleteAction>(published.id);
    Ok(())
}
```

## Schema snapshots

`assert_schema_snapshot::<PostResource>(&user, role)` compares what a role may see of a resource with a file of its own, `tests/snapshots/<slug>.<role>.json` in your crate, such as `tests/snapshots/posts.admin.json`. The snapshot is the schema that every page of the resource sends the user: its form and its list's table, without the fields, columns and actions that `visible_to` hides from them. A relationship filter's options are records rather than what the role may see, so the snapshot has none. `role` names the file and may be anything that serializes as a string, such as your `Role` enum.

When the file is missing or differs, the assertion rewrites it and fails: review the diff and commit it. A field that only admins see changes `posts.admin.json` alone, and a field that a role loses shows in that role's file. Write one test per role, so that each file is rewritten when it is stale:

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

The snapshot is redacted before it is compared, so that it holds from run to run and from machine to machine:

| Value | Reads |
|---|---|
| A host URL that begins with the application's URL, `APP_URL` | `{APP_URL}`, as in `{APP_URL}/admin/posts` |
| A date and time, such as a field's default of now | `[timestamp]`, while a date alone stays as it is |
| The default that a field's `default_for` gives the user, such as their own key as a post's author | `[default_for]` |
| The value of a key that names a CSRF token, a password, a secret or an API key: one that ends in `token`, `csrf`, `xsrf`, `password`, `secret` or `apikey`, in any case and with or without `_` and `-`, such as `_token`, `csrfToken`, `client_secret` or `api_key` | `[redacted]` |
| A URL's `signature` parameter | `signature=[redacted]` |

## Smoke tests

`assert_resource_smoke::<PostResource>(&app, &user, denied, factory)` runs a resource end to end, as a user whom its policy allows every ability, on records that `factory` creates. It visits the list sorted both ways by each sortable column, with each filter applied and on each tab; visits the create page and a record's edit page; saves the record with what its edit page's form submits; deletes it with `DeleteAction`, after which its edit page is a `404`; and creates a record from the deleted one's values as the create page's form submits them, with each password field filled in and no upload. Each write must succeed and redirect where the panel's own pages go.

Each user in `denied` must be denied one ability at least, by the resource's policy or by the panel's. The test asks the policy what it denies them and checks that the panel refuses each: the list for `view_any`, the create page and a create for `create`, the edit page and a save for `update`, and `DeleteAction` for `delete`, on a fresh record from `factory`. A page they are refused answers `403`, or `404` when the policy hides the record with `Access::deny_as_not_found` or the query scope leaves it out; a write they are refused answers the same or goes back with the panel's error toast, and saves nothing.

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn editors_run_the_posts_that_viewers_read(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;
    let viewer = User::factory().viewer().create().await?;
    // A new post's author is the staff member who writes it, so the posts are the editor's.
    let post = async || Post::factory().for_(Post::user, &editor).create().await;
    assert_resource_smoke::<PostResource>(&app, &editor, [&viewer], post).await
}
```

A failure panics with the step, the status and the location it answered, and the start of the response's body, as "the `posts` smoke test failed at an update with the edit page's input, which answered 422". The test checks that a resource works at all, so keep the tests that assert what each field, column and action does next to it. `make:halogen-resource --generate` writes a smoke test and a schema snapshot for the resource it writes, in `tests/<records>_resource.rs`, such as `tests/posts_resource.rs`, with no denied users until you add them.

## Writing records

`store` and `update` send what the panel's forms send: the form's input as JSON, which `FormData` builds (see [Form input](#form-input)). A successful create or save redirects to the record's edit page; when the policy doesn't let the user update the saved record, it redirects to its View page if they may view it, and to the list otherwise. A delete runs the built-in `DeleteAction` (see [Actions](#actions)) and redirects to the list, with the search, filters and page the list had when the request comes from it (`.from("/admin/posts?page=2")`):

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
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Hello"))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("posts", json!({ "title": "Hello" })).await;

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

## Form input

`FormData::<Post>::new()` is the input of a create or an update of a post, as its form sends it. `set` sets the field of a column, and takes the type that the column's field writes: `bool` for a `bool` column, a `civil::Date` for a date, text for a `String` and for the plaintext of a `PasswordHash`, and for an `Option` column, a value or `None`, which clears it. A field that the input leaves out isn't written on an update, and has its default on a create.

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

`set_relationship` sets the field of a `#[belongs_to_many]` relation to the keys of the records it links, `set_virtual` sets a field that no column holds, such as the `password_confirmation` of `TextInput::virtual_field`, and `version` sends the record's version that the edit page opened with (see [Stale saves](#stale-saves)). `store` and `update` infer the model from the resource, so `FormData::new()` needs no type there.

A value of the wrong type, such as `.set(Post::published, "yes")`, or a column of another model fails to compile. `store_raw` and `update_raw` take any JSON, to send what the form never sends: a value its column can't take, or a key the form doesn't have.

## Validation errors

Sent as JSON, invalid input answers `422` with the errors. The panel's forms submit as Inertia, where a validation error redirects back to the form with the error bag; `submitted_from(page)` sends a request that way, with the headers that the panel's forms send:

```rust,no_run,test_harness
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_needs_a_title(app: Application) -> laravel::Result<()> {
    let author = User::factory().author().create().await?;

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, ""))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["title"]);

    app.halogen()
        .store_raw::<PostResource>(json!({ "user_id": author.id, "title": "Typed", "published": "yes" }))
        .acting_as(&author)
        .await
        .assert_unprocessable()
        .assert_invalid(&["published"]);

    let rejected = app
        .halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, ""))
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
        .assert_has_form_errors(["title"]);
    Ok(())
}
```

A write that succeeds redirects to a page without errors, which `assert_has_no_form_errors()` asserts.

## Notifications and denied writes

A write flashes a notification, shown as a toast on the page it redirects to: "Created.", "Saved." or "Deleted." on success, and the policy's message when the policy denies the write. A denied write redirects back rather than showing an error page, so send it `from` the page it came from. Follow the redirect to assert on the notification, or send the next request with the cookies of the first to assert on the redirect too:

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

The policy denies The Forge's viewers every write. A record outside the resource's `query` scope is a `404` instead, as another writer's post is to its authors.

## Actions

`call_action` runs a record action, typed by the resource and the action, with the input its modal collects; the built-in `EditAction`, `ViewAction` and `DeleteAction` run as any other. A record that doesn't offer the action, because its `visible` closure or its policy says so, answers `403`, since the page never sends that request. `call_bulk_action` runs a bulk action on the records with the given route keys, as the table's selection does, and `call_bulk_action_on_matching` on every record that the list matches with its `search` and `filter`, as "select all" does. A bulk run skips the records that the action doesn't allow, and its toast sums up what it did:

```rust,no_run,test_harness
use app::admin::actions::{Publish, PublishInput, PublishSelected};
use app::admin::resources::PostResource;
use app::models::{Post, User};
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
        .filter("stage", "draft")
        .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
        .acting_as(&editor)
        .from("/admin/posts")
        .await
        .assert_redirect();
    Ok(())
}
```

An action that isn't one of the resource's, or the wrong kind of action, fails to compile.

## Relationship select options

`options` fetches the options of a relationship select, filtered by `search`, and `filter_options` those of a relationship filter, or the options of the related records whose keys `query([("values[]", key)])` names, which the list shows on its chips:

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

## Relation managers

`relation_manager::<StaffResource, PostsRelationManager>(key)` sends requests to a [relation manager](resources.md#relation-managers) on the edit page of the record whose route key is `key`. `page()` visits the edit page with the manager's tab open, which sends its table with the page, under the prop that `prop()` names; `reload(version)` asks for that prop alone, as the tab's `<WhenVisible>` does. `search`, `sort`, `filter` and `query` set the table's state under the relation's name, as `posts[search]`:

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

`store` and `update` take the `FormData` of the related model, and a manager of a relation of another model than the resource's fails to compile. `edit(key)` fetches the edit modal's record as JSON, `update(key, input)` saves it, `linkable::<AttachAction>(search)` fetches the records that a header action may link, and `options(field, search)` the options of a relationship select of the manager's form. Every request checks the owner as its edit page does, so a user who may not update the owner gets a `403`.

## Schema pages

`page::<SettingsPage>()` visits a [schema page](panel.md#schema-pages), `submit::<SettingsPage>(input)` saves its form with a `FormData` of the page's data, and `call_page_action::<SettingsPage, SendTestEmail>(input)` runs one of its header's actions:

```rust,no_run,test_harness
use app::admin::pages::{SendTestEmail, SendTestEmailInput, Settings, SettingsPage};
use app::models::User;
use halogen::Status;
use halogen::testing::prelude::*;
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
        .assert_form_field_exists("site_name");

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
        .call_page_action::<SettingsPage, SendTestEmail>(SendTestEmailInput { to: "ann@theforge.example".into() })
        .acting_as(&editor)
        .from(&settings)
        .await
        .assert_redirect();
    Ok(())
}
```

## Write events

The framework's event fake records the panel's [write events](resources.md#transactions-and-write-events), and `assert_write_event` asserts that one of a type was dispatched that matches a closure:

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
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "New"))
        .acting_as(&author)
        .await
        .assert_redirect();
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.actor == json!(author.id) && event.change("title").is_some_and(|change| change.new == "New")
    });
    Ok(())
}
```

Inside the panel's transaction, the fake records an event when the transaction commits, so a write that a hook rolled back records none.

## Security events

Logins, logouts, password resets, denials, export downloads and import starts dispatch the panel's [security events](security.md#security-events), and `assert_security_event` asserts on them as `assert_write_event` does on writes:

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

A [database notification](panel.md#database-notifications), sent with `send_to_database` or by a notification of your own with a `#[via(halogen::Database)]` method, goes through laravel-rust's notification channels, so the framework's notification fake records it instead of storing it. `assert_database_notification_sent`, typed by the notification sent, asserts on what it would store, and `assert_database_notification_not_sent` on who got none:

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

The closure gets the `halogen::schema::Notification` that the user's drawer would show: its `title`, `body`, `status`, `icon` and `actions`. A notification queued with `notification::to(&users).queue(..)` counts once the transaction around it commits, and one queued in a transaction that rolls back never does. Without the fake, the notification lands in the user's drawer: every page carries the unread count as `unreadDatabaseNotificationsCount`, and the drawer asks for the `databaseNotifications` prop alone, which `reload_only(&["databaseNotifications"])` fetches.

## Exports and imports

`export::<R>()` starts the list's [export](resources.md#exports-and-imports), as the search, filters and sort set on the panel select it: a streamed export redirects to its one-time link, which `follow_redirects()` downloads, and a queued export redirects to the list. `import::<R>(csv, mapping)` sends the text of a CSV file as the import dialog does, with the file's header that each of the import's columns reads; a column that `mapping` leaves out reads the header that is its name or label. A queued export and an import run over a queue batch, which the framework's queue fake holds without running: `assert_export_queued` and `assert_import_queued` assert on it and the number of its jobs:

```rust,no_run,test_harness
use app::admin::resources::SubscriberResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_is_imported(app: Application) -> laravel::Result<()> {
    let moderator = User::factory().moderator().create().await?;
    let sheet = "email,Name\nann@example.com,Ann\nbao@example.com,Bao\n";

    let queue = queue::fake();
    app.halogen()
        .import::<SubscriberResource>(sheet, [("first_name", "Name")])
        .acting_as(&moderator)
        .await
        .assert_redirect();
    queue.assert_import_queued::<SubscriberResource, _>(1);
    Ok(())
}
```

Without the queue fake, the tests' `sync` queue runs the jobs and their callback during the request, so a test asserts on the records written, and with the notification fake, on the notification that links the initiator to the file.

## Stale saves

The edit page's record carries its [version](resources.md#stale-saves) as `record.version`, which `FormData::version` sends back. An update that sends a version the record has moved past writes nothing, and goes back with a `conflict` flash of the record's current values:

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
| `export::<PostResource>()` | `POST /admin/posts/exports`, with the query string in the body |
| `import::<PostResource>(csv, mapping)` | `POST /admin/posts/import`, a multipart form of `file` and `mapping[column]` |
| `relation_manager::<StaffResource, PostsRelationManager>(key)` | A `TestRelationManager` of `/admin/staff/{key}/relations/posts`: `page()`, `reload(version)`, `store`, `edit`, `update`, `call_action`, `link`, `linkable` and `options` |
| `page::<SettingsPage>()` | `GET /admin/settings`, a schema page (`#[halogen::page]`) |
| `submit::<SettingsPage>(input)` | `PATCH /admin/settings` with `input`, a `FormData` of the page's data, as JSON |
| `call_page_action::<SettingsPage, SendTestEmail>(input)` | `POST /admin/settings/actions/send-test-email` with `input` as JSON |

`search(text)`, `sort(column)`, `filter(name, value)` and `query(pairs)` add to the query string of each of them, and `path(path)` sets the panel's path. `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the URLs of the pages, for `from` and `submitted_from`.

The traits behind the prelude are `InteractsWithHalogen` (`app.halogen()`), `AssertsHalogenPages` (`response.assert_halogen()`), `SubmitsHalogenForms` (`request.submitted_from(page)`), `DatabaseNotificationAssertions` (`notifications.assert_database_notification_sent::<T>(&user, matches)` on the notification fake) and `BatchAssertions` (`queue.assert_export_queued::<R, _>(jobs)` on the queue fake). The prelude brings them with `FormData`, `assert_schema_snapshot`, `assert_resource_smoke`, `assert_write_event`, `assert_security_event`, `assert_panel_boots` and `assert_plugin_conforms`.
