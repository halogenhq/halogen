# Resources

- [Introduction](#introduction)
- [The model](#the-model)
- [Defining a resource](#defining-a-resource)
- [Authorization](#authorization)
- [Labels, URLs and navigation](#labels-urls-and-navigation)
- [The View page](#the-view-page)
- [Scoping the records](#scoping-the-records)
- [Rules that need the user](#rules-that-need-the-user)
- [Hooks](#hooks)
- [Changing the form's data](#changing-the-forms-data)
- [Saving the form](#saving-the-form)
- [After a save](#after-a-save)
- [Stale saves](#stale-saves)
- [Transactions and write events](#transactions-and-write-events)
- [Relation managers](#relation-managers)
- [Exports and imports](#exports-and-imports)
- [Linking to a resource's pages](#linking-to-a-resources-pages)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)

## Introduction

A resource gives one model its pages in the panel: a list, a create page, an edit page and a View page. It is an `impl` block under `#[halogen::resource]`, whose functions build the [form](fields.md), the [table](columns.md), the [infolist](entries.md) and the [actions](actions.md) from typed builders. From that block the macro writes everything else: the routes' handlers, the policy checks before each read and write, the typed write through the model's setters, and the struct that each page receives. The panel's [renderer](renderers.md) draws the pages in the browser from the schema that those builders produce, so a resource holds no frontend code.

`laravel make:halogen-resource Post` writes a resource, its policy when the model has none, and its line in the panel; [Your first resource](installation.md#your-first-resource) walks through it. This page covers what a resource declares and what happens around its reads and writes. The list's columns, filters, rows and layout have their own pages, as do the form's fields and the actions.

## The model

A resource's builders name the model's columns as typed values, such as `Category::name`, never as strings. The `halogen::columns!` line under a model binds its columns and relations to Halogen's builders, so a field on another model's column, or on a column whose type the field can't edit, doesn't compile. The Forge files its posts in categories, which URLs name by their slug:

```rust
# use app::*;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model(route_key = "slug")]
pub struct Category {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub slug: String,
    /// The section's accent on the website, as hex.
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub posts: HasMany<Post>,
}

halogen::columns!(Category);
# fn main() {}
```

The column's Rust type decides which fields and table columns take it: a `String` for text, a `bool` for a toggle, an `Option<Timestamp>` for a date and time that may be empty. A column that is neither an `Option` nor `#[default]` must be written on create, and the [boot check](testing.md#the-boot-check) fails when the form could leave it out. The resource finds a record by the model's route key, here the slug, as in `/admin/categories/news/edit`, and a key that doesn't parse as the route key's type is a `404`.

## Defining a resource

The Forge's categories have a form, a table and a menu of actions on each row:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{ColorPicker, Derive, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::navigation::Desk;
use crate::models::{Category, CategoryPolicy};

/// The magazine's sections, in a tree.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    navigation_icon = Icon::Folder,
    navigation_group = Desk::Newsroom,
    navigation_sort = 3,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::relationship(Category::parent_id, Category::name)
                .label("Parent")
                .ignore_record()
                .preload(),
            ColorPicker::new(Category::color).helper_text("The section's accent on the website."),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::new(Category::slug),
            TextColumn::count(Category::posts).label("Posts").sortable(),
        ))
    }

    /// A category holds little, so its row opens it in a modal rather than on a page of its own.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| definition.in_modal())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
}
# fn main() {}
```

The macro declares `pub struct CategoryResource` and implements `halogen::Resource<User>` for it, and the panel adds it with `.resource::<CategoryResource>()`. The panel builds the resource's form, table and lists of actions once, as it adds the resource, and fails to boot with a report of every problem it finds, such as a label left empty, a slug that another resource or page already has, or an action placed where it can't run.

The macro reads the block's functions by their names. A function whose name is a typo of one of theirs, such as `fn rule` for `rules`, is a compile error that names the function it means, because a misspelt `query` or `rules` would otherwise drop a scope or a rule without a word. Any other function is the resource's own, which its code may call. `Resource` is the macro's to implement: the code it writes uses `halogen::macro_support`, which exists for Halogen's macros alone, while your code implements the traits meant for it, such as [`Action`](actions.md) and `HasLabel`.

Each page receives only what it shows. Beside the resource, the macro declares a struct for each page's records, which holds the record's route key, its `record_title_attribute` and the table's columns or the form's fields, and never a password's value. A column that the resource doesn't show can't reach the browser, and neither can a model field marked `#[serde(skip)]`. `without_projection` sends whole records instead, as the model serializes them (see [Security](security.md#model-attribute-exposure)).

The macro takes these arguments:

| Argument | Default |
|---|---|
| `model`, `policy` | Required. |
| `user` | The panel's user model, `crate::models::User`. |
| `slug` | The plural of the model's name in kebab case, as `categories` or `agenda-items`: the resource's segment of the URL. |
| `model_label`, `plural_model_label`, `navigation_label` | From the model's name: "category", "categories" and "Categories". |
| `navigation_icon` | None. Any [Lucide icon](https://lucide.dev/icons), as `Icon::Folder`. |
| `navigation_group` | None. The sidebar group of the resource's item, a value of the panel's own type of groups that `halogen::HasLabel` names, as `Desk::Newsroom` (see [Navigation](panel.md#navigation)). |
| `navigation_sort` | None. The item's place in its group, lowest first. The items without one follow, in the order the panel adds them. |
| `navigation` | `true`. `navigation = false` leaves the resource out of the sidebar, and its pages stay reachable by their URLs. |
| `max_content_width` | The panel's [content width](panel.md#layout). A `halogen::Width` for the resource's pages, as `max_content_width = Width::Full` gives The Forge's posts, its widest list, the window's whole width. |
| `record_title_attribute` | None. The column that names a record in titles, toasts and the command palette's recently opened records, and that attaching and associating search, as `Post::title`. |
| `view` | `false`. `view = true` authorizes the View page with the policy's `view` rather than its `update` (see [The View page](#the-view-page)). |
| `version` | `updated_at`. An integer column that counts the record's saves, as `version = Post::lock_version` (see [Stale saves](#stale-saves)). |
| `database_transactions` | The panel's [`database_transactions()`](#transactions-and-write-events). `true` or `false` sets it for this resource alone. |
| `autosave` | None. A `std::time::Duration`, as `autosave = Duration::from_secs(5)`, after which the edit page saves the form once the user stops changing it (see [Saving the form](#saving-the-form)). |
| `without_sticky_form_actions` | Off. Keeps the create and edit forms' buttons under the form rather than in a bar along the bottom of the window. |
| `without_projection`, `without_version_check` | Off. Security opt-outs, which [Security](security.md) describes. |

`form` and `table` are required, and the block may declare any of these functions too:

| Function | Declares |
|---|---|
| `form(form: Form<M>) -> Form<M>` | The create and edit pages' [fields](fields.md) and layouts. |
| `table(table: Table<M>) -> Table<M>` | The list's [columns](columns.md), [filters](filters.md), tabs and pagination. |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The View page's [entries](entries.md), in place of the read-only form. |
| `query(query: Builder<M>, user: &User) -> Builder<M>` | The records the user may reach (see [Scoping the records](#scoping-the-records)). |
| `rules(user: &User, record: Option<&M>) -> Rules<M>` | Checks beside the fields' own (see [Rules that need the user](#rules-that-need-the-user)). |
| `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` | The [hooks](#hooks) around a write. |
| `mutate_before_create`, `mutate_before_save`, `mutate_before_fill` | [Changes to the form's data](#changing-the-forms-data) before a write, and before a page shows a record. |
| `create_page_redirect`, `edit_page_redirect` | Where the create and edit pages go once they save (see [After a save](#after-a-save)). |
| `created_notification`, `saved_notification` | The toast of a create and of a save (see [After a save](#after-a-save)). |
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | The [actions](actions.md#record-actions) on each row of the list. |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The table's toolbar: the [bulk actions](actions.md#bulk-actions) on the selected rows, and actions that run on no record. |
| `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` | The actions in the header of the list, the create page, the edit page and the View page, each an `Actions<Self>` (see [Listing a resource's actions](actions.md#listing-a-resources-actions)). |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The [relation managers](#relation-managers) under the edit and View pages. |
| `header_widgets`, `footer_widgets` | The [widgets](panel.md#widgets) above and below the list and the record's pages. |
| `navigation_badge(user: &User) -> laravel::Result<Option<Badge>>` | The badge on the sidebar item (see [Labels, URLs and navigation](#labels-urls-and-navigation)). |
| `export`, `import` | The list's [export and import](#exports-and-imports). |
| `#[filter("name")]` methods | The query of a [`QueryFilter`](filters.md#query-filters). |

The hooks, the changes to the form's data and `navigation_badge` may be `async`, since they may query the database. Every other function describes the resource rather than running anything, so it isn't `async`.

A resource that doesn't list a page's actions gets that page's defaults. Each row's menu offers Edit and Delete. The toolbar offers a bulk delete, which checks the policy's `delete` for each selected record. The list's header shows the import and the export that the resource configures, the edit page's header View and Delete, and the View page's header Edit. The create page's header shows nothing.

## Authorization

A resource asks its policy before every read and write. It calls the policy's methods directly, so a policy without one of them doesn't compile, with an error that names the method:

| Method | Authorizes |
|---|---|
| `view_any(user)` | The list, its sidebar item, and the list's endpoints: the search, the filters' options, the export and the import. |
| `create(user)` | The create page and its write. |
| `update(user, record)` | The edit page and its write, and the View page unless the resource sets `view = true`. |
| `view(user, record)` | The View page, with `view = true`. |
| `delete(user, record)` | A delete, and each record of a bulk delete. |

Each method returns a `bool` or a `laravel::auth::Access`. The pages follow what the policy allows: a user who can't create sees no "New category" button, a row leaves out Edit and Delete for a user who may not update or delete its record, and a write that the policy denies goes back to the form with the `Access::deny` message as a toast. The server sends the abilities that the policy grants on each row with the list, so the browser never guesses them. Each [action](actions.md) authorizes itself in its required `authorize` method, and [fields](fields.md#who-sees-and-changes-a-field) answer to policy methods through `visible_to` and `editable_by`.

## Labels, URLs and navigation

Halogen names a resource from its model: `Category` gives "category", "categories", the sidebar's "Categories" and the URL `/admin/categories`. The macro's arguments name it otherwise, as for The Forge's users, who are its staff:

```rust
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::navigation::Desk;
use crate::models::{User, UserPolicy};

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    slug = "staff",
    model_label = "staff member",
    plural_model_label = "staff",
    navigation_label = "Staff",
    navigation_icon = Icon::Users,
    navigation_group = Desk::Administration,
    record_title_attribute = User::name
)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).label("Full name").required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The labels reach every place that names the model: the page titles, the "New staff member" button, the toasts, and the command palette, which offers the resource's list among the sidebar's pages and "Create staff member" on that list to a user who may create.

`navigation_badge` puts a badge, such as a count, on the resource's sidebar item. It may be `async`, and the sidebar loads it after the page, so a slow count never holds up a visit. The Forge's moderators see how many comments wait for them:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    async fn navigation_badge(_user: &User) -> laravel::Result<Option<Badge>> {
        let pending = Comment::query()
            .filter(Comment::status.eq(CommentStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| Badge::new(pending).color(Color::Warning)))
    }

    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((TextInput::new(Comment::author_name).required(),))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((TextColumn::new(Comment::author_name).searchable(),))
    }
}
# fn main() {}
```

The panel orders the sidebar's groups and adds links of its own to them (see [Navigation](panel.md#navigation)).

## The View page

A record's View page, at `/admin/posts/{key}`, shows the form read-only, or the resource's `infolist` when it declares one (see [Entries](entries.md)). The policy's `update` authorizes it unless the resource sets `view = true`, which makes the policy's `view(user, record)` authorize it instead. A user whom `view` allows and `update` denies then opens a record's View page from its row, where the others open its edit page.

The View page's header shows Edit, unless `view_header_actions` lists the [actions](actions.md#listing-a-resources-actions) it shows instead. The Forge's issues put Send there, where the editor reads an issue through before sending it. A record that holds little can be read in a modal over the list rather than on its View page, as the categories' `ViewAction` shows it with `in_modal()`.

## Scoping the records

`query` narrows every read of a resource to the records the user may reach: the list and its exports, the bulk actions, the View and edit pages, the record actions and the writes. A record outside the scope is a `404`, so its existence never shows. The Forge's authors and contributors reach their own posts and no one else's:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// Authors and contributors reach only their own posts: anyone else's is a 404 to them.
    pub fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.when(user.role.is_writer(), |query| query.filter(Post::user_id.eq(user.id)))
    }

    /// The "My posts" toggle: the posts the user writes.
    #[filter("mine")]
    fn mine(query: Builder<Post>, user: &User, _value: &FilterValue) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title).sortable().searchable(),))
            .filters([QueryFilter::new("mine").label("My posts").toggle()])
    }
}
# fn main() {}
```

`query` builds the query without running it, so it isn't `async`. The scope also bounds every relationship to the resource's model in the rest of the panel. A relationship select or filter of another resource offers only the records in this scope, a write that chooses one outside it is a field error, and a [relationship entry](entries.md#relationships-and-lists) on another resource's View page shows only these records. A relation manager's records keep to the scope of its related model's resource, and a widget counts within a resource's scope through [`Context::scope`](panel.md#widgets). Your own code, such as a custom page or a [resource action](actions.md#resource-actions), reuses a `pub` scope as `PostResource::query(Post::query(), user)`.

## Rules that need the user

A field's rules see only its own value, and the policy sees the record as it was before the write. `rules` adds the checks that need the acting user or the record. The Forge's admins manage the staff, and nobody changes their own role, so the magazine always keeps an admin:

```rust
# use app::*;
use halogen::form::{Form, Rule, Rules, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            Select::new(User::role).enum_options().required(),
        ))
    }

    /// Nobody changes their own role, so the magazine always keeps an admin.
    fn rules(user: &User, member: Option<&User>) -> Rules<User> {
        match member {
            Some(member) if member.id == user.id => Rules::new().field(User::role, [Rule::one_of([member.role])]),
            _ => Rules::new(),
        }
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The second argument is the record being edited, or `None` on the create page. The rules run with the fields' own, and their errors show under the fields they name. `Rules<User>` takes the model's typed columns, and each `Rule` takes values of its column's type, so a misspelt column or a value of another type doesn't compile. `Rule::one_of` and `Rule::not_one_of` take those values, and any other `laravel::validation::Rule` converts into a `Rule`, as `Rule::from(laravel::validation::Rule::max_length(40))`. The panel fails to boot on a rule for a column that the form has no field for, since no input ever writes that column.

A value that the user never chooses, such as the author of a post, needs no rule: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes it on the server whatever the input holds (see [Fields](fields.md#who-sees-and-changes-a-field)).

## Hooks

The hooks run inside a write, in this order:

1. The policy authorizes the write, and an update locks the record and checks its [version](#stale-saves).
2. The input is validated against the form's fields and `rules`, and its uploads are stored.
3. `mutate_before_create(data, user)` or `mutate_before_save(data, record, user)` [changes the form's data](#changing-the-forms-data).
4. `before_create(user)` or `before_save(record, user)` runs. `before_save` sees the record as it was before the save.
5. The model's setters write the record, one for each field of the form, so the model's own hooks and events run as they do for any other write. The relationships that the form edits are synced.
6. The [write event](#transactions-and-write-events) is dispatched.
7. `after_create(record, user)` or `after_save(record, user)` runs, with the saved record.

A delete runs `before_delete(record, user)`, deletes the record, dispatches its event and runs `after_delete(record, user)`, with a copy of the record as it was. A bulk delete does the same for each record. Each hook returns `laravel::Result<()>` and may be `async`. An error halts the write, and inside a [transaction](#transactions-and-write-events) rolls it back; a client error, such as `laravel::abort_with(409, "..")`, sends the user back to the form with its message as a danger toast and what they typed kept. A bulk delete skips a record whose `before_delete` halts it, and its toast counts the records it skipped.

The Forge caps a writer's drafts, keeps a published post from its writer, and deletes no staff member who still writes posts:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// A writer holds at most 20 drafts.
    async fn before_create(user: &User) -> laravel::Result<()> {
        let drafts = Post::query()
            .filter(Post::user_id.eq(user.id))
            .filter(Post::published.eq(false))
            .count()
            .await?;
        if drafts >= 20 {
            return Err(laravel::abort_with(
                409,
                format!("You have {drafts} drafts. Publish or delete one before starting another."),
            ));
        }
        Ok(())
    }

    /// Writers can't change a post once it's published.
    fn before_save(post: &Post, user: &User) -> laravel::Result<()> {
        if user.role.is_writer() && post.published {
            return Err(laravel::abort_with(409, "An editor changes a post once it's published."));
        }
        Ok(())
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    /// A staff member's posts go with them, so their posts are handed over first. A bulk delete skips
    /// whoever still has some.
    async fn before_delete(member: &User, _user: &User) -> laravel::Result<()> {
        let posts = Post::query().filter(Post::user_id.eq(member.id)).count().await?;
        if posts > 0 {
            return Err(laravel::abort_with(
                409,
                format!("{} still writes {posts} posts. Hand them over before deleting them.", member.name),
            ));
        }
        Ok(())
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required().max_length(255),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

An `after_*` hook does the work that needs the saved record. The Forge's posts check in `after_save` that the slug their model derives from the title is free, and start a reindex of the post; in `after_delete` they remove a deleted post's licensed cover from the private disk.

## Changing the form's data

Three hooks change a form's values, through a `&mut halogen::form::FormData<M>` that reads and writes them by typed column:

- `mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` change what a create or an update writes, once the input is valid and before the model's setters take it.
- `mutate_before_fill(data, record, user)` changes the values that the edit and View pages start from, so the user sees the change and a save writes it.

`data.get(Post::title)` is `None` when the form holds no value for the column, and `data.set(Post::title, "..")` takes a value of the column's type. A write takes only the form's columns, so a value set for a column that has no field goes nowhere. Each hook returns `laravel::Result<()>` and may be `async`, and an error halts the write as a [hook](#hooks)'s does. The Forge dates a post that an editor publishes without a date, and opens a post that has no reading time with an estimate from its words:

```rust
# use app::*;
use halogen::form::{DateTimePicker, Form, FormData, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            TextInput::new(Post::reading_time).min_value(1).max_value(600).suffix("min"),
            Toggle::new(Post::published),
            DateTimePicker::new(Post::published_at),
        ))
    }

    /// A post that an editor publishes without a date goes out at the moment of the save.
    fn mutate_before_create(data: &mut FormData<Post>, _user: &User) -> laravel::Result<()> {
        stamp_publication(data);
        Ok(())
    }

    fn mutate_before_save(data: &mut FormData<Post>, _post: &Post, _user: &User) -> laravel::Result<()> {
        stamp_publication(data);
        Ok(())
    }

    /// A post without a reading time opens with an estimate from its words, at 200 a minute.
    fn mutate_before_fill(data: &mut FormData<Post>, post: &Post, _user: &User) -> laravel::Result<()> {
        if data.get(Post::reading_time) == Some(None) {
            let words = post.content.as_deref().unwrap_or_default().split_whitespace().count();
            data.set(Post::reading_time, Some(i32::try_from(words.div_ceil(200)).unwrap_or(i32::MAX).max(1)));
        }
        Ok(())
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}

fn stamp_publication(data: &mut FormData<Post>) {
    if data.get(Post::published) == Some(true) && data.get(Post::published_at) == Some(None) {
        data.set(Post::published_at, Some(laravel::now().timestamp()));
    }
}
# fn main() {}
```

A value that depends only on who creates the record belongs on its field instead, with [`Hidden::fill_on_create`](fields.md#who-sees-and-changes-a-field).

## Saving the form

The create and edit forms keep their buttons, Create or Save changes, and Cancel, in a bar along the bottom of the window while the form runs past it, so a long form saves from anywhere in it. The bar says "Unsaved changes" once the user changes a value. ⌘S, or Ctrl+S, saves the form as its first button does, from inside any field, and the shortcut sheet that `?` opens lists it; the panel fails to boot when a header action of the create or edit page binds the same keys. `without_sticky_form_actions` keeps the buttons under the form. A form with a [wizard](fields.md#layouts) shows its buttons in the wizard's steps, and its Create or Save on the last step only, without the bar or the shortcut. A [section that saves alone](fields.md#layouts) adds its own Save button under its fields on the edit page.

The form keeps what the user types until it is saved:

- A panel with [`unsaved_changes_alerts()`](panel.md#requests-and-writes) asks before the user leaves a form with unsaved changes, by a link, by closing the tab or by reloading it.
- The form remembers its unsaved values in the page's entry in the browser's history, encrypted with the panel's [history encryption](security.md#history-encryption). Coming back to the page through the history restores them, under a bar that offers to discard them. A reload starts the form over. A password and a file upload are never remembered, and the remembered values are forgotten once the form saves, or when the record's version has changed since.
- A save that the network fails keeps the form as it was, says "Not saved, you're offline" with a Retry button, and sends the save again once the browser is back online. The record's version keeps that save from overwriting a later one.

`autosave` makes the edit page save on its own once the user has stopped changing the form for the delay it gives. The Forge's writers draft long posts, which a closed tab must never lose, so a post's edit page saves five seconds after they stop typing:

```rust
# use app::*;
use std::time::Duration;

use halogen::form::{Form, RichEditor, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy};

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    version = Post::lock_version,
    record_title_attribute = Post::title,
    autosave = Duration::from_secs(5)
)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            RichEditor::new(Post::content),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

An autosave is a save of the whole form, under the policy's `update`, the form's validation, the hooks and the [version check](#stale-saves), so it writes nothing that the Save button wouldn't. Each pause makes one save of every change since the last, which dispatches one `RecordUpdated` when it changes a column and none when it changes nothing, rather than one for each keystroke. It shows no toast and leaves the page where it is scrolled. The bar says "Saving…", then "Saved", or "Not saved" when the input is invalid, a hook refuses the save or the network fails, and the form's errors show under their fields as a save's do. A failed autosave waits for the user's next change before it tries again. What the user types while one runs stays in the form, unsaved, for the next. An autosave that another save overtook opens the conflict dialog, as a save does.

In a test, `app.halogen().autosave::<PostResource>(post.id, data)` saves as the edit page does on its own, and returns to the edit page without a toast.

## After a save

Once it saves, the create page opens the record it created, and the edit page stays on the record it saved: both go to the record's edit page. `Panel::resource_create_page_redirect` and `resource_edit_page_redirect` choose another page for every resource of the panel, `RedirectPage::Index`, `Edit` or `View`. When the user may not open the record page chosen, the save goes to the edit page, then the View page, then the list, whichever the user may open first. "Create & create another" returns to a blank create page, and a [section that saves alone](fields.md#layouts) and an [autosave](#saving-the-form) stay on the edit page.

A resource's `create_page_redirect(record)` and `edit_page_redirect(record)` choose for its own pages, with a `ResourcePage` typed by the model's route key. The Forge's community team adds readers one after another from support requests, so a subscriber's create returns to the list:

```rust
# use app::*;
use halogen::ResourcePage;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    /// The team adds readers one after another from support requests, so a create returns to the list.
    fn create_page_redirect(_subscriber: &Subscriber) -> ResourcePage<'_, i64> {
        ResourcePage::Index
    }

    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            TextInput::new(Subscriber::email).email().required().max_length(255),
            TextInput::new(Subscriber::first_name).required().max_length(255),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).searchable(),))
    }
}
# fn main() {}
```

The save's toast names the model and the record: "Post created" or "Post saved" as its title, the record's `record_title_attribute` as its body, and a View action that opens the record when the user may view it. The panel's catalog words the title with the messages `resources.notifications.created` and `resources.notifications.saved` (see [Languages](panel.md#languages)).

`created_notification(record)` and `saved_notification(record)` replace that toast with a `halogen::Notification` of their own, or with none when they return `None`. The Forge tells whoever saves a published post that readers see the change at once:

```rust
# use app::*;
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, NotificationAction, ResourcePage, Status};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// A save of a published post tells whoever saved it that readers see it at once.
    fn saved_notification(post: &Post) -> Option<Notification> {
        let body = match post.published {
            true => format!("{} is live: readers see this version.", post.title),
            false => post.title.clone(),
        };
        let toast = Notification::new("Post saved").status(Status::Success).body(body);
        Some(match Self::url(ResourcePage::View(&post.id)) {
            Ok(view) => toast.actions([NotificationAction::new("View").url(view)]),
            Err(_) => toast,
        })
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255), Toggle::new(Post::published)))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

The redirects and the toasts are plain functions of the saved record, so they aren't `async`. An autosave shows neither, since the form's bar tells the user that it saved. A [relation manager](#relation-managers) saves in a modal that stays on its page, so it declares the toasts but not the redirects. [Testing](testing.md#notifications-and-denied-writes) asserts on the toast and on the page that a save goes to.

## Stale saves

Two people editing one record never silently overwrite each other's work. The edit page's record carries a version, which the save sends back. The update locks the record's row and compares the versions, and when another save has changed the record in between, it writes nothing. The edit page then takes the record's current values into the form and asks, for each field that both sides changed, which value to keep. A section that saves alone and an autosave send the version too.

The version is the integer column that `version = Post::lock_version` names, which each save increments, or else the model's `updated_at`, or else a hash of the edit page's record. A counter catches two saves within the same second, which `updated_at` may miss, so The Forge's posts, which a writer and an editor edit together, count their saves. `without_version_check` turns the check off for a resource.

An update that carries a version always runs in a transaction, which holds the row's lock until the write ends, and the check holds on every database. SQLite has no row locks, so there each of the panel's write transactions takes the database's write lock before it reads: two saves at the same moment wait for each other, and the second finds the record changed rather than failing as busy.

## Transactions and write events

`Panel::database_transactions()` runs each write of the panel in a database transaction on the model's connection, with its hooks, its relationship syncs and the `at_dispatch` listeners of its write event, so an error anywhere rolls the whole write back. A save that syncs a `#[belongs_to_many]` field or writes a has-many repeater's records runs in a transaction whatever the setting. A resource sets its own with `database_transactions = false` or `true`. The Forge's subscribers opt out, because their `after_create` mails the double opt-in link, which mustn't wait on a transaction. A [resource action](actions.md#resource-actions) runs on no record, so it opens a transaction of its own when its writes need one.

Each write dispatches an event from `halogen::events`: `RecordCreated`, `RecordUpdated` or `RecordDeleted` for a create, an update or a delete, `ActionRan` for a run of an action on a record, and `BulkActionRan` for each record that a bulk action ran on. An event carries the panel's path, the resource's slug, the record's key, the acting user's key, and the changes to the form's columns, each with its old and its new value; `event.change("title")` finds one field's change. An update that changes nothing dispatches no event, and a secret value, from a `PasswordHash` or `Encrypted` column or one that the model doesn't serialize, reads `[redacted]`.

A listener marked `at_dispatch` runs inside the write's transaction, so what it stores commits or rolls back with the write. The Forge keeps its audit log this way:

```rust
# use app::*;
use halogen::events::RecordUpdated;
use laravel::db::Json;
use laravel::event::{Event, listener};
use laravel::model::create;

use crate::models::AuditEntry;

#[listener(at_dispatch)]
pub async fn audit_updated(event: Event<RecordUpdated>) -> laravel::Result<()> {
    create!(AuditEntry {
        event: "updated",
        panel: event.panel.as_str(),
        resource: event.resource.as_str(),
        record_key: event.key.to_string(),
        actor: Some(event.actor.to_string()),
        changes: Json(event.changes.clone()),
    })
    .await?;
    Ok(())
}
# fn main() {}
```

Other listeners run once the transaction commits. A job that a hook dispatches reads who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `PANEL`. [Testing](testing.md#write-events) shows how to assert on the events.

## Relation managers

A relation manager shows a record's related records in a tab under its edit and View pages, such as a post's tags. The generator writes one from the relation:

```shell
laravel make:halogen-relation-manager Post tags --generate
```

It reads the `tags` relation of `Post`, writes `TagsRelationManager` in `src/admin/relation_managers/tags.rs` with a form and a table of `Tag`, and adds it to `PostResource`. The Forge's manager attaches existing tags, creates tags and detaches them, keeping the tags themselves:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::{AttachAction, CreateAction, DetachAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RecordActions, RelationManagers};
use halogen::table::{Table, TextColumn};

use crate::models::{Post, PostPolicy, Tag};

#[halogen::relation_manager(relationship = Post::tags, record_title_attribute = Tag::name, icon = Icon::Tags)]
impl TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle).required().alpha_num().unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::new(Tag::handle).prefix("#"),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>().add::<AttachAction>()
    }

    fn record_actions(actions: RecordActions<Self>) -> RecordActions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<TagsRelationManager>()
    }
}
# fn main() {}
```

`managers.add` compiles only for a manager of the resource's own model. The manager's records are the post's tags that the panel's tags resource gives the user, under that resource's `query` scope and policy, so the panel needs a resource of the related model, and the related policy's `view_any` authorizes the tab. The owner's authorization decides the rest. On the edit page, which the owner's `update` authorizes, a manager writes, and a tag created there is attached to the post; on the View page, a manager only shows its records. A tab's table loads when the tab first shows, unless `managers.add_with::<MeetupsRelationManager>(RelationManager::eager)` sends it with the page, as a venue's meetups are.

The header offers New, and each row Edit and Delete, unless the manager lists its own in `header_actions` and `record_actions`. Their `HeaderActions<Self>` and `RecordActions<Self>` are typed by the manager, as a resource's `Actions<Self>` is by the resource. The header takes `CreateAction`, `AttachAction` and `AssociateAction`, and the rows take `EditAction`, `DeleteAction`, `DetachAction` and `DissociateAction`:

- Attaching and detaching compile only for a `#[belongs_to_many]` relation.
- Associating and dissociating write the related records' foreign key, which the macro's `foreign_key = Post::reviewer_id` names, as The Forge's editors assign and release the posts that a colleague reviews. Dissociating needs the key to be nullable.
- Editing, attaching, detaching, associating and dissociating each need the related policy's `update` on the record.

`#[halogen::relation_manager]` takes `relationship`, which is required, `user`, the tab's `label` and `icon`, `model_label`, `plural_model_label`, `record_title_attribute`, which attaching and associating search by, `foreign_key`, and the resource's `without_projection`, `database_transactions`, `version` and `without_version_check`. A manager's table takes the same builders as a resource's, and its hooks, its changes to the form's data, its toasts, its `#[filter]` methods and its `rules` work as a resource's do. Its modal toasts "Created." and "Saved." unless its `created_notification` or `saved_notification` gives another.

What belongs to the related model's resource can't be declared on a manager, and the compile error points to that resource: a `query` scope, an `infolist`, an export, an import and a `navigation_badge`. Neither can what needs pages of its own: `create_page_redirect` and `edit_page_redirect`, since its modal stays on the owner's page, and a page's header actions, such as `index_header_actions`.

## Exports and imports

`fn export` configures the list's export, which downloads the records that the list's search, filters, tab and sort select, with the columns the table shows and any that you add. `fn import` configures the list's import, whose dialog writes records from a CSV file. Each is a [built-in action](actions.md#built-in-actions) that the list's header shows unless the resource places it: `add_export()` and `add_import()` put it in `index_header_actions` or `toolbar_actions` (see [Resource actions](actions.md#resource-actions)). The panel fails to boot when a resource places one that it doesn't configure, configures one that it places nowhere, or places one anywhere else. The Forge's editors send syndication partners the list with each post's original URL, and import their feeds back:

```rust
# use app::*;
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            TextInput::new(Post::canonical_url).url(),
            TextInput::new(Post::excerpt).max_length(500),
            halogen::form::Select::relationship(Post::category_id, Category::name),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns([ExportColumn::new(Post::canonical_url).label("Original URL")])
    }

    /// Importing a partner's feed again updates its posts rather than filing them twice.
    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::title).required_mapping(),
                ImportColumn::new(Post::canonical_url)
                    .label("Original URL")
                    .required_mapping(),
                ImportColumn::new(Post::excerpt),
                ImportColumn::relationship(Post::category_id, Category::name).label("Category"),
            ])
            .resolve_record(Post::canonical_url)
    }
}
# fn main() {}
```

A CSV export streams as it is written, with no queue worker, up to `max_rows` rows (50,000 by default) within `timeout` (5 minutes). It reads the records 500 at a time in the list's order, with the relations that its columns show, and each batch starts after the last record of the one before it, by the sorted columns and the key, so a batch deep in a large list costs what the first one does, and records that sort alike are each written once. A larger list, an export marked `queued()` and an XLSX workbook, `format(ExportFormat::Xlsx)`, run over a queue batch instead, and a [database notification](panel.md#database-notifications) links the user who asked to the file; a panel without database notifications refuses them. `laravel make:halogen-exporter Post` writes `fn export`, with `--generate` for the model's columns that the table doesn't show and `--xlsx` for a workbook.

The import's dialog takes a CSV file and maps its headers to the import's columns, guessing each by its name or its label. Each row is written through the resource's form, as the create and edit pages write: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks, the changes to the form's data and the write events run. `resolve_record(Post::canonical_url)` updates the record whose column matches the row's value and creates one otherwise, and `fill_on_create(Subscriber::source, "import")` sets a column that only a created record gets. An import runs over a queue batch in chunks of `chunk_size` rows (100), refuses a file of more than `max_rows` rows (10,000), and notifies the user when it finishes, with a CSV of the rows that failed and why. `laravel make:halogen-importer Post` writes `fn import` with a column for each field of the form.

The files of queued exports and imports live on the panel's [files disk](panel.md#requests-and-writes), or on the disk that `file_disk("exports")` names on the `ExportAction` or `ImportAction`, until the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes them a week later. [Security](security.md#exports-and-imports) covers formula injection, who may download the files, and the disks they may live on.

## Linking to a resource's pages

`PostResource::url(ResourcePage::Edit(&post.id))` gives the absolute URL of one of the resource's pages, under the panel's path. `ResourcePage::Index`, `Create`, `Edit(&key)` and `View(&key)` name the pages, and the key is typed as the model's route key, so a key of another type doesn't compile. A notification about a post links to its edit page, where its writer and reviewer work:

```rust
# use app::*;
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::PostResource;
use crate::models::Post;

/// `notification` about `post`, with a link to its edit page, where its writer and reviewer work.
pub fn open_the_post(notification: Notification, post: &Post) -> laravel::Result<Notification> {
    let url = PostResource::url(ResourcePage::Edit(&post.id))?;
    Ok(notification
        .body(post.title.clone())
        .status(Status::Info)
        .icon(Icon::Newspaper)
        .actions([NotificationAction::new("Open the post").url(url).mark_as_read()]))
}
# fn main() {}
```

Code that doesn't name the resource gives the panel's user type and the resource's slug instead, as `ResourcePage::Edit(&key).url::<User>("posts")`. `PostResource::action_url::<Publish>(&post.id)` links to the list with an action's modal open on a record (see [Linking to an action](actions.md#linking-to-an-action)).

A create page starts its fields with the values of its URL's `fill` query, as `/admin/comments/create?fill[post_id]=12`, with `fill[tags][]=..` once for each item of a list. `create_url_with` builds that URL from typed values. A post's View page offers "Add comment", a [URL action](actions.md#url-actions) that opens the comment form with the post chosen:

```rust
# use app::*;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, Post};

/// The comment form, with `post` chosen.
pub fn add_comment(post: &Post) -> laravel::Result<String> {
    CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))
}
# fn main() {}
```

A value starts a field only when the field is one that a create writes, the user may see and change it, and the value is one of its column's. The page ignores any other value: one for a field hidden from the user or locked by `editable_by`, a [`fill_on_create`](fields.md#who-sees-and-changes-a-field) column, a virtual field or an unknown name, and one that its column doesn't take. The values are only where the form starts, so the save validates and authorizes them as it does anything the user types.

## How a request goes through Halogen

The path of a request explains most surprises:

1. The panel's routes run under the panel's own middleware stack: cookies, the session, CSRF protection and Inertia. They don't go through your `web` middleware.
2. `Authenticate` sends a guest to the panel's login page, and a logged-in user whom the panel's access rule denies gets a `403`.
3. The resource's handler asks the policy, and finds the record within the resource's `query` scope.
4. A write validates the input against the form's fields and your `rules`, runs the changes to the form's data and the `before_*` hook, calls the model's setter for each field that the page shows and the user may change, dispatches its write event and runs the `after_*` hook. It then goes to the page that [After a save](#after-a-save) chooses, with its toast.
5. The response is an Inertia page whose props hold the resource's schema, with its `v` version, and the records, each projected to what the page shows. The page's props are typed in Rust, and the [renderer](renderers.md) that the panel chooses draws the page from them: with `.renderer::<React>()`, the React bundle that the `halogen-react` crate embeds and the panel serves at `/vendor/halogen-react/`. The browser keeps the page encrypted in its history, so it can't be restored after logging out (see [Security](security.md#history-encryption)).
