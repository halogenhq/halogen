# Getting started

This guide picks up where the [README](../README.md) leaves off. You have a Laravel for Rust application with Halogen installed, a panel at `/admin` behind `AdminPolicy::view_panel`, and a `UserResource`. Now you'll add the posts of a blog: a model with a relationship to its author, a policy that gives each author their own posts, and a resource with a relationship, a choice of options, a section that shows a field only when another is on, and a filtered table.

- [The posts table and model](#the-posts-table-and-model)
- [Who may do what](#who-may-do-what)
- [The form](#the-form)
- [Rules that need the user](#rules-that-need-the-user)
- [The table](#the-table)
- [Registering the resource](#registering-the-resource)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)
- [Labels and URLs](#labels-and-urls)
- [Troubleshooting](#troubleshooting)

For a whole application built this way, read [The Forge](../examples/demo/README.md) in `examples/demo`, the reference app: a magazine with roles, posts, comments, events and a newsletter. Its coverage map points to where each builder and option is used, and why there.

## The posts table and model

Create a migration:

```shell
laravel make:migration create_posts_table
```

Fill in the file it created in `database/migrations/`:

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("posts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.string("status").default("draft");
            table.text("body").nullable();
            table.boolean("published").default(false);
            table.timestamp("published_at").nullable();
            table.timestamps();
        })
        .await
}
```

Then write the model in `src/models/post.rs`. Each column's Rust type decides which fields and columns Halogen accepts for it: `String` for text, `bool` for a toggle, `Option<Timestamp>` for a nullable date and time.

```rust
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    #[default]
    pub status: String,
    pub body: Option<String>,
    #[default]
    pub published: bool,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

halogen::columns!(Post);
```

`halogen::columns!(Post)` lets Halogen's builders take `Post`'s columns, such as `Post::title`, and its relations, such as `Post::user`. Every model with a resource needs it once.

## Who may do what

A resource checks its policy before every read and write: `view_any` for the list, `create` for the create page and its write, `update` for the edit page and its write, and `delete` for a delete and for each record of a bulk delete. Add the policy to `src/models/post.rs`:

```rust
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, post: &Post) -> Access {
        if post.user_id == user.id {
            Access::allow()
        } else {
            Access::deny("You can only edit your own posts.")
        }
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        if post.user_id != user.id {
            Access::deny("You can only delete your own posts.")
        } else if post.published {
            Access::deny("Unpublish the post before deleting it.")
        } else {
            Access::allow()
        }
    }
}
```

Each author may edit and delete only their own posts, and must unpublish a post before deleting it. The panel follows the policy everywhere: it hides "New post" from a user who can't create, hides a row's edit and delete items when the user can't update or delete that post, leaves the sidebar link out for a user who can't `view_any`, and shows a denial's message when a user tries anyway. A bulk delete skips the records that `delete` denies and says how many it deleted.

Declare the module in `src/models/mod.rs`, exporting the model and its policy:

```rust
mod post;
mod user;

pub use post::{Post, PostPolicy};
pub use user::{User, UserFactory};
```

Then run the migration:

```shell
laravel migrate
```

## The form

Create `src/admin/resources/posts.rs` and start with the form:

```rust
use halogen::form::{DateTimePicker, Form, Operation, Section, Select, TextInput, Textarea, Toggle, field};
use halogen::table::{IconColumn, SelectFilter, Table, TernaryFilter, TextColumn};
use halogen::{Color, Icon};
use laravel::validation::{Rule, Rules};

use crate::models::{Post, PostPolicy, User};

const STATUSES: [(&str, &str); 3] = [("draft", "Draft"), ("review", "In review"), ("published", "Published")];

#[halogen::resource(model = Post, policy = PostPolicy, navigation_icon = Icon::FileText, record_title_attribute = "title")]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name)
                .label("Author")
                .required()
                .hidden_on(Operation::Edit),
            TextInput::new(Post::title).required().max_length(255),
            Select::new(Post::status).options(STATUSES).default("draft"),
            Textarea::new(Post::body).max_length(5_000).rows(6).autosize().column_span_full(),
            Section::new("Publishing").description("When readers see the post.").schema((
                Toggle::new(Post::published).on_icon(Icon::Eye).off_icon(Icon::EyeOff),
                DateTimePicker::new(Post::published_at).visible_when(field(Post::published).is_true()),
            )),
        ))
    }
}
```

A few things happen here:

- `Select::relationship(Post::user_id, User::name)` lists users by name, searches them as you type, and checks that the chosen user exists. Its options come from the panel's `UserResource`, so only users whose `UserPolicy::view_any` allows it see them. A create or save may only choose a user that `UserResource` reaches, within its `query` scope when it has one, and only when its `view_any` allows the user: any other is a field error.
- `hidden_on(Operation::Edit)` hides the author on the edit page. A hidden field is neither validated nor written there, so an edit can't change a post's author.
- `Select::new(Post::status).options(STATUSES)` allows only those values, on the server as well as in the browser. `options` panics at boot if a value doesn't fit the column's type, so a typo fails fast.
- `Textarea::new(Post::body)` writes `NULL` when it's left empty, because `body` is an `Option<String>`.
- `Section::new("Publishing")` groups the last two fields under a heading. A layout writes nothing itself: its fields are validated and written as the form's.
- `visible_when(field(Post::published).is_true())` shows the publication date only while the toggle is on. The browser evaluates the condition as the user edits the form, and the server evaluates it again on submit, so a date sent for an unpublished post is neither validated nor written.
- `DateTimePicker::new(Post::published_at)` shows the instant in the browser's time zone and stores it in UTC.

## Rules that need the user

The policy sees a post as it was before the write, so it can't stop a user from choosing someone else as the author of a new post. Add a `rules` function to the resource for checks that need the acting user or the record:

```rust
    fn rules(user: &User, _record: Option<&Post>) -> Rules {
        Rules::new().field("user_id", [Rule::one_of([user.id.to_string()])])
    }
```

`record` is the post being edited, or `None` on the create page. These rules are checked together with the fields' own rules, and their errors show under the fields they name.

## The table

Add the list page to the resource:

```rust
    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).sortable().searchable().limit(60),
                TextColumn::new(Post::status)
                    .badge()
                    .colors([("draft", Color::Gray), ("review", Color::Warning), ("published", Color::Success)]),
                IconColumn::new(Post::published).boolean(),
                TextColumn::new(Post::published_at).since(),
                TextColumn::new(Post::created_at).date_time().label("Created").sortable().toggleable(),
            ))
            .filters((
                TernaryFilter::new(Post::published),
                TernaryFilter::new(Post::published_at).name("scheduled"),
                SelectFilter::new(Post::status).options(STATUSES),
                SelectFilter::relationship(Post::user, User::name).label("Author"),
            ))
    }
```

`badge()` shows the status as a badge, colored by its value: `colors` takes values of the column's own type, here `String`, so a `bool` column's would be `(true, Color::Success)`. `IconColumn::new(Post::published).boolean()` shows a check or a cross, and compiles only on a `bool` column, as `since()` and `date_time()` compile only on a timestamp or a date, which they show in the viewer's locale and time zone.

Only `title` is searchable and only `title` and `created_at` are sortable: the list endpoint ignores a search or sort on any other column, whatever the URL says. A `TernaryFilter` on a `bool` filters on its value, and on any other nullable column, such as `published_at`, on whether it is set. `SelectFilter::relationship(Post::user, User::name)` filters through the `user` relation, as `filter[user]=3`, and offers the users that `UserResource` lets the viewer see. The filters' state lives in the URL, as in `/admin/posts?filter[published]=1&sort=-created_at`, so a filtered list can be bookmarked and shared.

For a table that grows large, add `.cursor_paginate()` after `.filters(..)`. It pages with previous and next only, after a cursor, so deep pages stay fast and the table is never counted. A cursor can't point past a `NULL`, so in a cursor-paginated table only make columns that never hold `NULL` sortable.

`.default_sort(Post::created_at, SortDirection::Desc)` sorts a list whose URL asks for no sort, and the header shows its arrow. Each row links to the post's edit page, or to its View page for a user who may only view it, and prefetches that page as the pointer passes over it. Link rows elsewhere with `.record_url(|post: &Post| format!("/blog/{}", post.slug))`, which links only to a relative URL or an `http`, `https`, `mailto` or `tel` one, or not at all with `.without_record_url()`. The create page offers "Create & create another", which saves and returns to a blank form; `.without_create_another()` leaves it out. Elsewhere in your app, `PostResource::url(ResourcePage::Edit(&post.id))` gives a page's URL, with the key typed as the post's route key.

## Registering the resource

Export the resource from `src/admin/resources/mod.rs`:

```rust
mod posts;
mod users;

pub use posts::PostResource;
pub use users::UserResource;
```

And add it to the panel in `src/admin/mod.rs`:

```rust
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource(resources::UserResource::new())
        .resource(resources::PostResource::new())
}
```

Restart the application, or let `laravel dev` rebuild it, and choose "Posts" in the sidebar.

## How a request goes through Halogen

Knowing the path of a request helps when something doesn't behave as you expect:

1. The panel's routes run under its own middleware stack: cookies, the session, CSRF protection and Inertia. They don't go through your `web` middleware.
2. `Authenticate` sends a guest to the panel's login page, and a logged-in user whom `AdminPolicy::view_panel` denies gets a 403.
3. The resource's handler checks the policy, as described above.
4. A write validates the input against the form's fields and your `rules`, then calls the model's setter for each field the page doesn't hide. Your model's hooks and events run as they do for any other write.
5. The response is an Inertia page whose props hold the resource's schema, with its `v` version, and the records. Each record holds only what the page shows: its route key, its `record_title_attribute`, and the table's columns or the form's fields, without password values. The React bundle embedded in the `halogen` crate renders it, and the browser keeps the page encrypted in its history, over HTTPS or on `localhost`, so that it can't be restored after logging out.

## Labels and URLs

Halogen derives the resource's labels and URL from the model's name: `Post` becomes "post", "posts", the sidebar's "Posts", and `/admin/posts`. A field's label comes from its column, so `published_at` reads "Published at". Override any of them:

```rust
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    slug = "articles",
    model_label = "article",
    navigation_label = "Blog",
)]
```

```rust
DateTimePicker::new(Post::published_at).label("Publish on").helper_text("Leave empty to keep it a draft.")
```

## Troubleshooting

- **"`laravel::model::Column<Post, String>` isn't a column of `_`"** on every builder: the model is missing its `halogen::columns!(Post);` line.
- **"a boolean component can't show a column of type `String`"**, or "a text field can't edit a column of type `bool`": the field or column doesn't fit the column's type. The error's note names the ones that do, such as `Toggle` for a `bool`.
- **The application fails to boot with "the panel at `/admin` can't boot"**, followed by a list such as "PostResource: a create could leave out `title`, whose column the model requires": the panel reports every problem of its resources and pages at once. Here, a column that isn't an `Option` nor `#[default]` needs a field that the create page requires, with `required()` or `required_on(Operation::Create)`, or that has a `default(..)`, so the mistake can't reach a user as a failed INSERT. The `panel_boots` test that `halogen:install` writes in `tests/panel_boots.rs` runs the same checks with `cargo test`.
- **A missing policy method** is a compile error that names it. A resource's policy needs `view_any`, `create`, `update` and `delete`.
- **The login page says the credentials don't match** for a user whose password is right: the user is denied by `AdminPolicy::view_panel`. The panel doesn't tell a denied user apart from a wrong password.
- **Nobody can log in outside local development**: the `view_panel` that `halogen:install` writes lets verified users in only when `APP_ENV` is `local`. Before deploying, edit it in `src/policies/admin.rs` to say who may use the panel, for example by role or email domain.
- **A relationship select has no options**: the related model has no resource in the panel, or its policy's `view_any` denies the user.
