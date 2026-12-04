# Testing

Halogen's pages are ordinary Inertia responses, so you test a panel with the feature tests you already write for Laravel for Rust: send a request with `app.get(…)`, then assert on the response. `halogen::testing` adds two things on top:

- Request helpers named after a resource's actions, such as `app.halogen().edit::<PostResource>(post.id)`, so that tests don't spell out the panel's URLs, and `FormData`, the input of a create or an update typed by the model's columns.
- `assert_halogen()`, which reads a Halogen page and asserts on the resource it shows: its table's records, columns and filters, what the user may do to its records, its form's fields and errors, and the notification it shows. The assertions take Filament's names, in snake case: `assert_can_see_table_records`, `assert_notified`.

- [Setting up](#setting-up)
- [The boot check](#the-boot-check)
- [Visiting pages](#visiting-pages)
- [Asserting on pages](#asserting-on-pages)
- [Writing records](#writing-records)
- [Form input](#form-input)
- [Validation errors](#validation-errors)
- [Notifications and denied writes](#notifications-and-denied-writes)
- [Actions](#actions)
- [Relationship select options](#relationship-select-options)
- [Reference](#reference)

## Setting up

The helpers need nothing besides the `halogen` dependency you already have. Import their prelude next to the framework's:

```rust
use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
```

Each `#[laravel::test]` gets its own application and, with `refresh_database()` in `src/testing.rs`, its own database. See the [Laravel for Rust testing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/testing.md) for factories, `acting_as` and the database assertions this page uses.

## The boot check

The panel checks its resources and pages when the application boots, and fails it once with a list of every problem: two resources or pages with one slug, a slug that the panel's own routes take, such as `login`, an empty label, a relationship field, filter or relation manager whose related model has no resource in the panel, and what each resource's `new` found, such as a form field whose column isn't written as `Post::title`, a create that could leave a required column out, an invalid `regex`, or a cursor-paginated table sorted by a nullable column:

```text
the panel at `/admin` can't boot:
- PostResource and ArticleResource share the slug `posts`, so only the first would be reachable: give each its own
- the `posts` resource's `category_id` relates to a model that the panel has no resource for: add that model's resource, whose query scope and policy bound the records it offers and writes
```

`assert_panel_boots` runs the same checks in a test, and panics with the same list. `halogen:install` writes it as `tests/panel_boots.rs`, so `cargo test` catches the mistake before a deploy does:

```rust
#[test]
fn panel_boots() {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

A panel's plugins register as the panel does, and their problems name them, as do those of a plugin built for another schema version, two plugins of one ID, a plugin's slug that another resource or page has, and a component that a plugin renders and none of its asset modules lists:

```text
the panel at `/admin` can't boot:
- RedirectResource of the `redirects` plugin and PostResource share the slug `posts`, so only the first would be reachable: give each its own
- the `redirects` plugin's render hook `sidebarNavEnd` renders the component `RedirectsNotice`, which none of the plugin's asset modules lists: register it in one, and list it, as in `AssetModule::new(url).components(["RedirectsNotice"])`
```

`assert_panel_boots` registers each plugin with its default config section. `assert_plugin_conforms` checks one plugin on its own, in a panel of its own: that it was built for this Halogen's schema version, that it boots, with every component that it renders listed, and that its resources' and render hooks' schema reads back as the schema types that the renderer is generated from:

```rust
#[test]
fn the_redirects_plugin_conforms() {
    halogen::testing::assert_plugin_conforms(app::admin::plugins::Redirects);
}
```

## Visiting pages

`app.halogen()` is the panel mounted at `/admin`. Each request helper takes the resource as a type parameter and returns the framework's `TestRequest`, which you authenticate and send as usual:

```rust
#[laravel::test]
async fn authors_see_their_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .resource("posts")
        .assert_table_column_exists("title")
        .assert_can_see_table_records([post.id]);

    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_form_field_exists("title")
        .equals("record.title", &post.title);
    Ok(())
}
```

Search, sort and filter the table as its controls do with `search`, `sort` and `filter`, Filament's `searchTable`, `sortTable` and `filterTable`. They add `search=rust`, `sort=-title` and `filter[published]=1` to the query string, and `sort` takes the column as the query string spells it: `"title"` sorts ascending and `"-title"` descending.

```rust
app.halogen()
    .search("rust")
    .sort("-title")
    .filter("published", 1)
    .index::<PostResource>()
    .acting_as(&author)
    .await
    .assert_halogen()
    .assert_table_filter_exists("published")
    .assert_count_table_records(2);
```

Add any other query string with `query`, which encodes each pair, brackets included: `.query([("per_page", 25), ("page", 2)])`.

A panel mounted elsewhere with `Panel::path("/backoffice")` needs the same path: `app.halogen().path("/backoffice")`.

## Asserting on pages

`response.assert_halogen()` reads the response's Inertia page, as `assert_inertia()` does, and returns an `AssertableHalogenPage`. Use it rather than `assert_inertia().component("Halogen/…")`: the framework's `component` assertion looks for a page file in your application's `resources/js/pages`, and Halogen's pages live in its own bundle instead.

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
| `assert_form_field_disabled("team")`, `assert_form_field_enabled(..)` | The page shows the field disabled, or not. |
| `assert_form_field_read_only("reviewer_id")` | The page shows the field read-only: `read_only`, or `editable_by` for a user whom the policy doesn't let change it. |
| `form_field("title")` | Returns the field's props, to assert on: `form_field("title")["maxLength"]`. |
| `assert_has_form_errors(["title"])`, `assert_has_no_form_errors()` | The page shows validation errors on those fields, or none (see [Validation errors](#validation-errors)). |
| `assert_record_allowed(RecordAbility::Update, key)`, `assert_record_forbidden(RecordAbility::Delete, key)` | The list lets the user view, update or delete the record, or doesn't, as its policy decides. |
| `assert_record_action_visible::<Publish>(key)`, `assert_record_action_hidden::<DeleteAction>(key)` | The record shows the action, enabled or not, or hides it: a row of the list, or the record of an edit or View page, whose header shows its actions. |
| `assert_notified(Status::Success, "Saved.")` | The notification the page shows as a toast: its status, `Success` or `Danger` for Halogen's own, and its title. |

The page also has `equals`, `has`, `has_count` and `missing` from the framework's `AssertablePage`, and they chain with Halogen's assertions: assert on an edit page's record with `equals("record.title", …)`. The page dereferences to `AssertablePage` for the rest, such as `prop` and `flash`.

```rust
let page = app
    .halogen()
    .create::<PostResource>()
    .acting_as(&author)
    .await
    .assert_halogen();
let title = page.form_field("title");
assert_eq!(title["required"], true);
assert_eq!(title["maxLength"], 255);
```

### Field states

The field assertions read the page as the browser starts it. `hidden_on` and `visible_on` hide a field, or a layout around it, on the page's operation: the create page's, the edit page's or the View page's, and the list carries the form as the create page shows it. `visible_when`, `hidden_when` and `disabled_when` are evaluated over the values the form starts with, the record's on the edit and View pages and the fields' defaults on the create page, as the browser evaluates them: a field that is hidden, disabled or read-only submits nothing, so it reads as `null` in the others' conditions.

```rust
app.halogen()
    .create::<PostResource>()
    .acting_as(&author)
    .await
    .assert_halogen()
    .assert_form_field_hidden("canonical_url")
    .assert_form_field_hidden("published_at");

app.halogen()
    .edit::<PostResource>(published.id)
    .acting_as(&author)
    .await
    .assert_halogen()
    .assert_form_field_visible("published_at");
```

### Abilities and record actions

The list tells the table what the user may do to each row, by the resource's policy. Assert on it with `assert_record_allowed` and `assert_record_forbidden`, and on the actions each row shows with `assert_record_action_visible` and `assert_record_action_hidden`, typed by the action. The built-in `EditAction`, `ViewAction` and `DeleteAction` work as any other:

```rust
use halogen::RecordAbility;
use halogen::action::DeleteAction;

app.halogen()
    .index::<PostResource>()
    .acting_as(&author)
    .await
    .assert_halogen()
    .assert_record_allowed(RecordAbility::View, published.id)
    .assert_record_forbidden(RecordAbility::Update, published.id)
    .assert_record_action_visible::<DeleteAction>(draft.id)
    .assert_record_action_hidden::<DeleteAction>(published.id);
```

On an edit or View page, the record action assertions read the actions of the page's header for its record.

## Writing records

`store` and `update` send what the panel's forms send: the form's input as JSON, which `FormData` builds (see [Form input](#form-input)). A successful create or save redirects to the record's edit page, or when the policy no longer lets the user update the record, to its View page if they may view it and to the list page otherwise. A write that the policy denies, or that a resource hook halts with a client error, redirects back with a danger toast. A delete runs the built-in `DeleteAction` (see [Actions](#actions)), and redirects to the list page, with the search, filters and page it had when the request comes from it (`.from("/admin/posts?page=2")`):

```rust
app.halogen()
    .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Hello"))
    .acting_as(&author)
    .await
    .assert_redirect_contains("/edit");
app.assert_database_has("posts", json!({ "title": "Hello" })).await;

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
```

## Form input

`FormData::<Post>::new()` is the input of a create or an update of a post, as its form sends it. `set` sets the field of a column, and takes the type that the column's field writes: `bool` for a `bool` column, a `civil::Date` for a date, text for a `String` and for the plaintext of a `PasswordHash`, and for an `Option` column, a value or `None`, which clears it. A field that the input leaves out isn't written on an update, and has its default on a create.

```rust
use laravel::time::civil;

let input = FormData::<Post>::new()
    .set(Post::title, "Hello")
    .set(Post::body, "First")
    .set(Post::published, true)
    .set(Post::expires_on, civil::date(2026, 12, 31))
    .set(Post::reviewer_id, None)
    .set_relationship(Post::tags, [rust.id, laravel.id]);
```

`set_relationship` sets the field of a `#[belongs_to_many]` relation to the keys of the records it links. `set_virtual` sets a field that no column holds, such as the `password_confirmation` of `TextInput::virtual_field`, and `version` sends the record's version that the edit page opened with (see [Stale saves](#stale-saves)). `store` and `update` infer the model from the resource, so `FormData::new()` needs no type there.

A value of the wrong type, such as `.set(Post::published, "yes")`, or a column of another model fails to compile. To send what the form never sends, a value its column can't take or a key the form doesn't have, use `store_raw` and `update_raw`, which take any JSON:

```rust
app.halogen()
    .store_raw::<PostResource>(json!({ "user_id": author.id, "title": "Typed", "published": "yes" }))
    .acting_as(&author)
    .await
    .assert_unprocessable()
    .assert_invalid(&["published"]);
```

## Validation errors

Sent as JSON, invalid input answers `422` with the errors:

```rust
app.halogen()
    .store::<PostResource>(FormData::new().set(Post::title, ""))
    .acting_as(&author)
    .await
    .assert_unprocessable()
    .assert_invalid(&["title"]);
```

The panel's forms submit as Inertia, and then a validation error redirects back to the form with the error bag. `submitted_from(page)` sends the request that way:

```rust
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
    .assert_has_form_errors(["title"]);
```

A write that succeeds redirects to a page without errors, which `assert_has_no_form_errors()` asserts.

## Notifications and denied writes

A write flashes a notification, shown as a toast, for the page it redirects to: "Created.", "Saved." or "Deleted." on success, and the policy's message when the policy denies the write. A denied write redirects back rather than showing an error page, so send it `from` the page it came from. Follow the redirect to assert on the notification:

```rust
app.halogen()
    .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
    .acting_as(&author)
    .from("/admin/posts")
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Danger, "You can only edit your own posts.");
```

To assert on the redirect too, send the next request with the cookies of the first:

```rust
let denied = app
    .halogen()
    .update::<PostResource>(theirs.id, FormData::new().set(Post::title, "Mine"))
    .acting_as(&author)
    .from("/admin/posts")
    .await;
denied.assert_redirect_to("/admin/posts");
app.halogen()
    .index::<PostResource>()
    .acting_as(&author)
    .with_cookies_from(&denied)
    .await
    .assert_halogen()
    .assert_notified(Status::Danger, "You can only edit your own posts.");
```

## Actions

`call_action` runs a record action, typed by the resource and the action, with the input its modal collects. The built-in `EditAction`, `ViewAction` and `DeleteAction` run as any other. A record that doesn't offer the action, because its `visible` closure or its policy says so, answers `403`, since the page never sends that request:

```rust
use halogen::action::DeleteAction;

app.halogen()
    .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
    .acting_as(&author)
    .from("/admin/posts")
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Success, "Published.");

app.halogen()
    .call_action::<PostResource, DeleteAction>(published.id, ())
    .acting_as(&author)
    .await
    .assert_forbidden();
```

`call_bulk_action` runs a bulk action on the records with the given route keys, as the table's selection does, and `call_bulk_action_on_matching` on every record the list matches, as "select all" does, scoped by `search` and `filter`. The run skips the records that the action doesn't allow, and its toast sums up what it did: a success when it ran on every record, a warning when it skipped some, and a danger when it ran on none:

```rust
use halogen::action::DeleteBulkAction;

app.halogen()
    .call_bulk_action::<PostResource, DeleteBulkAction>([first.id, published.id], ())
    .acting_as(&author)
    .from("/admin/posts")
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Warning, "Deleted 1, skipped 1.");

app.halogen()
    .filter("user_id", author.id)
    .call_bulk_action_on_matching::<PostResource, PublishSelected>(())
    .acting_as(&author)
    .from("/admin/posts")
    .follow_redirects()
    .await
    .assert_halogen()
    .assert_notified(Status::Success, "Publish selected: done for 2.");
```

An action that isn't one of the resource's, or the wrong kind of action, fails to compile.

## Relationship select options

`options` fetches the options of a relationship select, filtered by `search`:

```rust
let options = app
    .halogen()
    .search("ann")
    .options::<PostResource>("user_id")
    .acting_as(&author)
    .await
    .json();
assert_eq!(options, json!([{ "value": ann.id.to_string(), "label": "Ann" }]));
```

`filter_options` fetches those of a relationship filter, filtered by `search`, or the options of the related records whose keys `query([("values[]", key)])` names, which the list shows on its chips.

## Relation managers

`relation_manager::<UserResource, PostsRelationManager>(key)` sends requests to a manager on the edit page of the record whose route key is `key`. `page()` visits the edit page with the manager's tab open, which sends its table with the page, under the prop that `prop()` names; `reload(version)` asks for that prop alone, as the tab's `<WhenVisible>` does. `search`, `sort`, `filter` and `query` set the table's state under the relation's name, as `posts[search]`:

```rust
let posts = app.halogen().relation_manager::<UserResource, PostsRelationManager>(owner.id);
let page = posts.clone().search("draft").page().acting_as(&owner).await.assert_halogen();
page.equals(&format!("{}.query.search", posts.prop()), "draft");

posts.store(FormData::new().set(Post::title, "Hello")).acting_as(&owner).await.assert_redirect();
posts.call_action::<DeleteAction>(post.id).acting_as(&owner).await.assert_redirect();
tags.link::<AttachAction>([rust.id]).acting_as(&owner).await.assert_redirect();
```

`store` and `update` take the `FormData` of the related model, and a manager of a relation of another model than the resource's fails to compile. `edit(key)` fetches the edit modal's record as JSON, `update(key, input)` saves it, `linkable::<AttachAction>(search)` fetches the records that a header action may link, and `options(field, search)` the options of a relationship select of the manager's form. Every request checks the owner as its edit page does, so a user who may not update the owner gets a `403`.

## Write events

Each create, update and delete dispatches `RecordCreated`, `RecordUpdated` or `RecordDeleted` from `halogen::events`, each run of an action `ActionRan`, and each record that a bulk action runs on `BulkActionRan`. Record them with the framework's event fake, and assert on them with `assert_write_event`:

```rust
use halogen::events::RecordUpdated;
use laravel::event;

let events = event::fake();
app.halogen()
    .update::<PostResource>(post.id, FormData::new().set(Post::title, "New"))
    .acting_as(&author)
    .await
    .assert_redirect();
assert_write_event::<RecordUpdated>(&events, |event| {
    event.actor == json!(author.id) && event.change("title").is_some_and(|change| change.new == "New")
});
```

Inside the panel's transaction, the fake records an event when the transaction commits, so a write that a hook rolled back records none.

## Database notifications

A notification sent with `send_to_database`, or a host notification with a `#[via(halogen::Database)]` method, goes through laravel-rust's notification channels, so its fake records it instead of storing it. Assert on what it would store with `assert_database_notification_sent`, typed by the notification sent, and on who got none with `assert_database_notification_not_sent`:

```rust
use halogen::Notification;
use laravel::notification;

let notifications = notification::fake();
app.halogen()
    .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
    .acting_as(&author)
    .await
    .assert_redirect();
notifications
    .assert_database_notification_sent::<Notification>(&author, |notification| notification.title == "Published")
    .assert_database_notification_not_sent::<Notification>(&reader);
```

The closure gets the `halogen::schema::Notification` that the user's notifications would show: its `title`, `body`, `status`, `icon` and `actions`. A notification queued with `notification::to(&users).queue(..)` counts as soon as the transaction around it commits, and one queued in a transaction that rolls back never does.

Without the fake, the notification lands in the user's drawer. Every page carries the unread count as `unreadDatabaseNotificationsCount`, and the drawer asks for the list alone:

```rust
let page = app.get("/admin").acting_as(&author).await.assert_halogen();
page.equals("unreadDatabaseNotificationsCount", 1)
    .reload_only(&["databaseNotifications"])
    .await
    .equals("databaseNotifications.data.0.notification.title", "Published");
```

## Exports and imports

`export::<R>()` asks for the list's export, as the search, filters and sort set on the panel select it: a streamed CSV file comes back as the response, and a queued export redirects to the list. `import::<R>(csv, mapping)` sends the text of a CSV file as the import dialog does, with the file's header that each of the import's columns reads (a column that `mapping` leaves out reads the header that is its name or label).

A queued export and an import run over a queue batch. With the queue fake, which holds the batch without running it, assert on it with `assert_export_queued` and `assert_import_queued`, and the number of its jobs:

```rust
use laravel::queue;

let queue = queue::fake();
app.halogen()
    .import::<SubscriberResource>(&sheet, [("first_name", "Name")])
    .acting_as(&moderator)
    .await
    .assert_redirect();
queue.assert_import_queued::<SubscriberResource, _>(3);
```

Without it, the tests' `sync` queue runs the jobs and the callback during the request, so the test asserts on the records written, then on the notification that links the initiator to the file, with the notification fake:

```rust
notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
    notification.title == "Import finished" && notification.body.as_deref() == Some("2 rows imported. 1 row failed.")
});
```

## Stale saves

The edit page's record carries its version, `record.version`, which `FormData::version` sends back. An update that sends a version the record has moved past writes nothing and goes back with a `conflict` flash:

```rust
let opened = app
    .halogen()
    .edit::<PostResource>(post.id)
    .acting_as(&author)
    .await
    .assert_halogen()
    .prop("record.version")
    .cloned()
    .expect("the record's version");

app.halogen()
    .update::<PostResource>(post.id, FormData::new().set(Post::title, "Mine").version(opened))
    .acting_as(&author)
    .from(&edit)
    .follow_redirects()
    .await
    .assert_halogen()
    .flash("conflict.theirs.title", "Theirs");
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
| `export::<PostResource>()` | `GET /admin/posts/export` |
| `import::<PostResource>(csv, mapping)` | `POST /admin/posts/import`, a multipart form of `file` and `mapping[column]` |
| `relation_manager::<UserResource, PostsRelationManager>(key)` | A `TestRelationManager` of `/admin/users/{key}/relations/posts`: `page()`, `reload(version)`, `store`, `edit`, `update`, `call_action`, `link`, `linkable` and `options` |
| `page::<SettingsPage>()` | `GET /admin/settings`, a schema page (`#[halogen::page]`) |
| `submit::<SettingsPage>(input)` | `PATCH /admin/settings` with `input`, a `FormData` of the page's data, as JSON |
| `call_page_action::<SettingsPage, SendTestEmail>(input)` | `POST /admin/settings/actions/send-test-email` with `input` as JSON |

`search(text)`, `sort(column)`, `filter(name, value)` and `query(pairs)` add a query string to each of them, and `path(path)` sets the panel's path. `index_url`, `create_url`, `show_url`, `edit_url` and `page_url` return the URLs of the pages, for `from` and `submitted_from`.

`assert_halogen()` returns an `AssertableHalogenPage`, whose assertions are listed in [Asserting on pages](#asserting-on-pages).

The traits behind the prelude are `InteractsWithHalogen` (`app.halogen()`), `AssertsHalogenPages` (`response.assert_halogen()`), `SubmitsHalogenForms` (`request.submitted_from(page)`), `DatabaseNotificationAssertions` (`notifications.assert_database_notification_sent::<T>(&user, matches)` on the notification fake) and `BatchAssertions` (`queue.assert_export_queued::<R, _>(jobs)` on the queue fake). The prelude also brings `FormData`, `assert_write_event`, `assert_panel_boots` and `assert_plugin_conforms`.
