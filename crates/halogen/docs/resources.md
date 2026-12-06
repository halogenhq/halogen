# Resources

- [Introduction](#introduction)
- [The model](#the-model)
- [Defining a resource](#defining-a-resource)
- [Authorization](#authorization)
- [Scoping the records](#scoping-the-records)
- [Labels, URLs and navigation](#labels-urls-and-navigation)
- [The View page](#the-view-page)
- [Rules that need the user](#rules-that-need-the-user)
- [Locking the form](#locking-the-form)
- [Hooks](#hooks)
- [Changing the form's data](#changing-the-forms-data)
- [Extra inputs](#extra-inputs)
- [Saving the form](#saving-the-form)
- [After a save](#after-a-save)
- [Stale saves](#stale-saves)
- [Transactions and write events](#transactions-and-write-events)
- [Relation managers](#relation-managers)
- [Exports and imports](#exports-and-imports)
- [Linking to a resource's pages](#linking-to-a-resources-pages)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)

## Introduction

A resource is what gives a model its pages in the panel: a list, a create page, an edit page and a View page. You write it as an `impl` block under `#[halogen::resource]`, whose functions build the [form](fields.md), the [table](columns.md), the [infolist](entries.md) and the [actions](actions.md) from typed builders. The macro writes the rest from that block: the handlers of the resource's routes, the policy checks before each read and write, the typed write through the model's setters, and the struct that each page receives. The builders produce a schema, from which the panel's [renderer](renderers.md) draws the pages in the browser, so a resource holds no frontend code.

`laravel make:halogen-resource Post` writes a resource, a policy when the model has none, and the line that adds the resource to the panel; [Your first resource](installation.md#your-first-resource) walks through it. This page covers what a resource declares, who reaches its records, and what happens around its reads and writes. The list's columns, filters, rows and layout, the form's fields and the actions each have pages of their own.

## The model

A resource names the model's columns as typed values, such as `Category::name`, never as strings. The `halogen::columns!` line under a model binds its columns and relations to Halogen's builders, so a field on another model's column, or on a column whose type the field can't edit, doesn't compile. The Forge files its posts in categories, which URLs name by their slug:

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
    /// The accent of the category's section on the website, as hex.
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

A column's Rust type decides which fields and table columns take it: a `String` for text, a `bool` for a toggle, an `Option<Timestamp>` for a date and time that may be empty. A column that is neither an `Option` nor `#[default]` has to be written on create, and the [boot check](testing.md#the-boot-check) fails when the form could leave it out. The resource finds a record by the model's route key, here the slug, as in `/admin/categories/news/edit`, and a key that doesn't parse as the route key's type is a `404`.

## Defining a resource

The Forge's categories have a form, a table, and a menu of actions on each row:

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

The macro declares `pub struct CategoryResource`, implements `halogen::Resource<User>` for it, and the panel adds it with `.resource::<CategoryResource>()`. As it adds the resource, the panel builds its form, its table and its lists of actions once. When anything is wrong, such as an empty label, a slug that another resource or page already has, or an action placed where it can't run, the panel fails to boot with a report of every problem it found.

The macro knows the block's functions by their names. A function whose name is a typo of one of them, such as `fn rule` for `rules`, is a compile error that names the function it means, because a misspelt `query` or `rules` would otherwise drop a scope or a rule without a word. Any other function belongs to the resource, and its code may call it. Implementing `Resource` is the macro's job: the code it writes uses `halogen::macro_support`, which exists for Halogen's macros alone, while your code implements the traits that are meant for it, such as [`Action`](actions.md) and `HasLabel`.

Each page receives only what it shows. Beside the resource, the macro declares a struct for each page's records, holding the record's route key, its `record_title_attribute`, and the table's columns or the form's fields, and never a password's value. A column that the resource doesn't show can't reach the browser, and neither can a model field marked `#[serde(skip)]`. `without_projection` sends whole records instead, as the model serializes them (see [Security](security.md#model-attribute-exposure)).

The macro's arguments, with what each one is when left out:

| Argument | When left out |
|---|---|
| `model`, `policy` | Never: both are required. |
| `user` | `crate::models::User`, the panel's user model. |
| `input` | None. A struct that derives `halogen::Input`, whose fields are the form's [extra inputs](#extra-inputs), the values that no column holds, as `input = SubscriberInput`. |
| `slug` | The model's name in the plural and in kebab case, as `categories` or `agenda-items`. It is the resource's segment of the URL. |
| `model_label`, `plural_model_label`, `navigation_label` | Derived from the model's name: "category", "categories" and "Categories". |
| `navigation_icon` | None. One of the [Lucide icons](https://lucide.dev/icons), as `Icon::Folder`. |
| `navigation_group` | None. The sidebar group of the resource's item: a value of the panel's own type of groups, which `halogen::HasLabel` names, as `Desk::Newsroom` (see [Navigation](panel.md#navigation)). |
| `navigation_sort` | None. The item's place in its group, lowest first. The items without one come after, in the order that the panel adds them. |
| `navigation` | `true`. With `navigation = false`, the sidebar leaves the resource out, while its pages stay reachable by their URLs. |
| `max_content_width` | The panel's [content width](panel.md#layout). A `halogen::Width` for the resource's pages: `max_content_width = Width::Full` gives The Forge's posts, its widest list, the whole width of the window. |
| `record_title_attribute` | None. The column that names a record in titles, toasts and the command palette's recently opened records, and that attaching and associating search by, as `Post::title`. |
| `view` | `false`. `view = true` has the policy's `view` authorize the View page rather than its `update` (see [The View page](#the-view-page)). |
| `version` | `updated_at`. An integer column that counts the record's saves, such as `version = Post::lock_version` (see [Stale saves](#stale-saves)). |
| `database_transactions` | What the panel's [`database_transactions()`](#transactions-and-write-events) says. `true` or `false` decides for this resource alone. |
| `autosave` | None. A `std::time::Duration`, as `autosave = Duration::from_secs(5)`: once the user stops changing the form for that long, the edit page saves it (see [Saving the form](#saving-the-form)). |
| `without_sticky_form_actions` | Off. Puts the create and edit forms' buttons under the form, rather than in a bar along the bottom of the window. |
| `without_projection`, `without_version_check` | Off. Both opt out of a protection, as [Security](security.md) describes. |

`form` and `table` are required, and the block may declare any of these functions besides:

| Function | What it declares |
|---|---|
| `form(form: Form<M>) -> Form<M>` | The [fields](fields.md) and layouts of the create and edit pages. |
| `table(table: Table<M>) -> Table<M>` | The [columns](columns.md), [filters](filters.md), tabs and pagination of the list. |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The [entries](entries.md) that the View page shows instead of the read-only form. |
| `query(query: Builder<M>, user: &User) -> Builder<M>` | The records that the user may reach (see [Scoping the records](#scoping-the-records)). |
| `rules(user: &User, record: Option<&M>) -> Rules<M>` | Rules beside the fields' own, which may depend on the user and the record (see [Rules that need the user](#rules-that-need-the-user)). |
| `form_locked(record: &M, user: &User) -> Option<String>` | Why the record's form no longer changes it, if it doesn't (see [Locking the form](#locking-the-form)). |
| `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` | The [hooks](#hooks) that run before and after a write. |
| `mutate_before_create`, `mutate_before_save`, `mutate_before_fill` | [Changes to the form's data](#changing-the-forms-data), before a write and before a page shows a record. |
| `create_page_redirect`, `edit_page_redirect` | The pages that the create and edit pages go to once they save (see [After a save](#after-a-save)). |
| `created_notification`, `saved_notification` | The toasts of a create and of a save (see [After a save](#after-a-save)). |
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | The [actions](actions.md#record-actions) of each row of the list. |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The table's toolbar, with the [bulk actions](actions.md#bulk-actions) on the selected rows and the actions that run on no record. |
| `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` | The header's actions on the list, the create page, the edit page and the View page, each as an `Actions<Self>` (see [Listing a resource's actions](actions.md#listing-a-resources-actions)). |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The [relation managers](#relation-managers) of the edit and View pages, under the record or in tabs beside it. |
| `header_widgets`, `footer_widgets` | The [widgets](panel.md#widgets) above and below the list and the record's pages. |
| `navigation_badge(user: &User) -> laravel::Result<Option<Badge>>` | The badge on the sidebar's item (see [Labels, URLs and navigation](#labels-urls-and-navigation)). |
| `export`, `import` | The [export and the import](#exports-and-imports) of the list. |
| `#[filter("name")]` methods | What a [`QueryFilter`](filters.md#query-filters) of that name does to the query. |

The hooks, the changes to the form's data, `form_locked` and `navigation_badge` may be `async`, since they may query the database. Every other function describes the resource rather than running anything, so none of them is `async`.

A page whose actions the resource doesn't list shows its defaults. Each row's menu offers Edit and Delete, and the toolbar a bulk delete, which checks the policy's `delete` for each selected record. The list's header shows the import and the export that the resource configures, the edit page's header View and Delete, and the View page's header Edit. The create page's header shows nothing.

## Authorization

A resource asks its policy before every read and write. It calls the policy's methods directly, so a policy that lacks one of them doesn't compile, and the error names the method:

| Method | What it authorizes |
|---|---|
| `view_any(user)` | The list and its item in the sidebar, with the list's endpoints: the search, the filters' options, the export and the import. |
| `create(user)` | The create page, and the write it sends. |
| `update(user, record)` | The edit page and the write it sends, and the View page too unless the resource sets `view = true`. |
| `view(user, record)` | The View page, when the resource sets `view = true`. |
| `delete(user, record)` | A delete, and every record of a bulk delete. |

Each method returns a `bool` or a `laravel::auth::Access`, and the pages follow what it allows. A user who can't create sees no "New category" button, a row leaves out Edit and Delete for a user who may not update or delete its record, and a write that the policy denies goes back to the form with the `Access::deny` message as a toast. The list arrives with the abilities that the policy grants on each row, so the browser never guesses them. Each [action](actions.md) authorizes itself in its required `authorize` method, and [fields](fields.md#who-sees-and-changes-a-field) answer to policy methods through `visible_to` and `editable_by`.

## Scoping the records

`query` narrows every read of a resource to the records that the user may reach: the list and its exports, the bulk actions, the View and edit pages, the record actions and the writes. A record outside the scope is a `404`, so that its existence never shows. The Forge's authors and contributors reach their own posts and nobody else's:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// Writers reach their own posts alone: anyone else's is a 404 to them.
    pub fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.when(user.role.is_writer(), |query| query.filter(Post::user_id.eq(user.id)))
    }

    /// The "My posts" toggle: the posts that the user writes.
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

`query` builds the query without running it, so it isn't `async`. The scope reaches beyond the resource's own pages, to every relationship to its model in the rest of the panel: another resource's relationship select or filter offers only the records within it, a write that chooses one outside it is an error on the field, and a [relationship entry](entries.md#relationships-and-lists) on another resource's View page shows only these records. A relation manager's records keep to the scope of its related model's resource, and a widget counts within a resource's scope through [`Context::scope`](panel.md#widgets). Your own code, such as a custom page or a [resource action](actions.md#resource-actions), reuses a `pub` scope as `PostResource::query(Post::query(), user)`.

## Labels, URLs and navigation

Halogen names a resource after its model: `Category` gives "category", "categories", the sidebar's "Categories" and the URL `/admin/categories`. The macro's arguments name it otherwise, as they do The Forge's users, who are its staff:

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

The labels reach every place that names the model: the page titles, the "New staff member" button, the toasts, and the command palette, which offers the resource's list among the sidebar's pages, and on that list "Create staff member" to a user who may create.

`navigation_badge` puts a badge, such as a count, on the resource's item in the sidebar. It may be `async`, and the sidebar loads it after the page, so a slow count never holds up a visit. The Forge's moderators see how many comments are waiting for them:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    /// The comments that wait for a moderator, when there are any.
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

The order of the sidebar's groups, and the links that the panel adds to them, are the panel's (see [Navigation](panel.md#navigation)).

## The View page

A record's View page, at `/admin/posts/{key}`, shows the form read-only, or the resource's `infolist` when it declares one (see [Entries](entries.md)). The policy's `update` authorizes it, unless the resource sets `view = true`, which hands that to the policy's `view(user, record)`. A user whom `view` allows and `update` denies then opens a record's View page from its row, where everyone else opens its edit page.

The View page's header shows Edit, unless `view_header_actions` lists the [actions](actions.md#listing-a-resources-actions) to show there instead. The Forge's issues put Send in it, since the editor reads an issue through before sending it. A record that holds little can be read in a modal over the list rather than on its View page, as the categories' `ViewAction` shows a category with `in_modal()`.

## Rules that need the user

A field's rules see only its own value, and the policy sees the record as it was before the write. `rules` adds the checks that need the acting user or the record. The Forge's admins manage the staff, and nobody may change their own role, so the magazine always keeps an admin:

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

    /// A staff member's own role stays as it is, so the magazine always keeps an admin.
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

`rules` gets the record being edited as its second argument, or `None` on the create page. Its rules run together with the fields' own, and an error shows under the field that its rule names. `Rules<User>` names the model's typed columns, and a `Rule` takes values of its column's type, so neither a misspelt column nor a value of another type compiles. `Rule::one_of` and `Rule::not_one_of` take such values, and every other `laravel::validation::Rule` converts into a `Rule`, as in `Rule::from(laravel::validation::Rule::max_length(40))`. A rule on a column without a field in the form fails the boot, since no input ever writes that column.

A value that the user never chooses, such as a post's author, needs no rule: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes it on the server, whatever the input holds (see [Fields](fields.md#who-sees-and-changes-a-field)).

## Locking the form

Some records stop changing once they reach a certain state, while the user may still open them. `form_locked(record, user)` returns the reason why the record's form no longer changes it, or `None` while it does. For as long as it gives a reason, the edit page shows every field read-only under a warning with that reason, and an update of the record answers `409` with the reason, after the policy and before anything is validated or written, so the user's toast says why. The Forge sends each issue of its newsletter once, and a sent issue stays as its readers got it:

```rust
# use app::*;
use halogen::form::{DateTimePicker, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Issue, IssuePolicy, IssueStatus, User};

#[halogen::resource(model = Issue, policy = IssuePolicy, record_title_attribute = Issue::subject)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::subject).required().max_length(255),
            DateTimePicker::new(Issue::send_at).label("Send at"),
        ))
    }

    /// The readers already have a sent issue, so its form no longer changes it.
    fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        (issue.status == IssueStatus::Sent).then(|| "This issue has been sent, so it can't change.".to_owned())
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

`form_locked` may be `async` and may read the user, so a lock can spare an admin. The lock covers the form alone: the policy still decides who opens the edit page and who deletes the record, and the record's actions run under their own authorization. A form that locks itself by its values, with no reason to give, uses [`Form::disabled_when`](fields.md#who-sees-and-changes-a-field) instead, and a [`before_save`](#hooks) hook refuses a save that depends on what the user changed.

## Hooks

A create or an update goes through these steps, and the hooks have their places among them:

1. The policy authorizes the write. An update also refuses a record whose [form is locked](#locking-the-form), then locks the record and checks its [version](#stale-saves).
2. The form's fields and `rules` validate the input, its [extra inputs](#extra-inputs) are decoded, and its uploads are stored.
3. `mutate_before_create(data, user)` or `mutate_before_save(data, record, user)` [changes the form's data](#changing-the-forms-data).
4. `before_create(user)` or `before_save(record, user)` runs; `before_save` sees the record as it stood before the save.
5. The model's setters write the record, one for each field of the form, so the model's own hooks and events run as they do for any other write, and the relationships that the form edits are synced.
6. The write dispatches its [event](#transactions-and-write-events).
7. `after_create(record, user)` or `after_save(record, user)` runs on the saved record.

A delete runs `before_delete(record, user)`, deletes the record, dispatches its event and runs `after_delete(record, user)` with a copy of the record as it was, and a bulk delete does the same for each record. Each hook returns `laravel::Result<()>` and may be `async`. An error halts the write, and inside a [transaction](#transactions-and-write-events) rolls it back. A client error, such as `laravel::abort_with(409, "..")`, sends the user back to the form with its message as a danger toast and what they typed kept. A bulk delete skips a record whose `before_delete` halts it, and its toast counts the records it skipped.

A `before_*` hook can refuse a write, and an `after_*` hook does the work that needs the saved record. The Forge caps a writer's drafts, keeps a published post out of its writer's hands, deletes a post's licensed cover with it, and deletes no staff member who still writes posts:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::storage;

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

    /// Once a post is published, only an editor changes it.
    fn before_save(post: &Post, user: &User) -> laravel::Result<()> {
        if user.role.is_writer() && post.published {
            return Err(laravel::abort_with(409, "An editor changes a post once it's published."));
        }
        Ok(())
    }

    /// The licensed cover of a deleted post leaves the private disk.
    async fn after_delete(post: &Post, _user: &User) -> laravel::Result<()> {
        if let Some(cover) = &post.cover {
            storage::disk("local")?.delete(cover).await?;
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
    /// A staff member's posts would go with them, so they hand their posts over first. A bulk delete
    /// skips whoever still has some.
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

The Forge's posts also check in `after_save` that the slug their model derives from the title is free, and start a reindex of the post there.

## Changing the form's data

Three hooks rework a form's values as a whole. Each gets a `&mut halogen::form::FormData<M>`, which reads and writes the values by typed column:

- `mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` run once the input is valid, before the model's setters take it, and change what the create or the update writes.
- `mutate_before_fill(data, record, user)` runs before the edit and View pages show a record, and changes the values they start from, so that the user sees the change and a save writes it.

`data.get(Post::title)` is `None` when the form holds no value for the column, and `data.set(Post::title, "..")` takes a value of the column's type. A write takes only the form's columns, so a value set for a column without a field goes nowhere. Each of these hooks returns `laravel::Result<()>` and may be `async`, and an error halts the write as a [hook](#hooks)'s does. The Forge dates a post that an editor publishes without a date, and opens a post without a reading time with an estimate from its words:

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

/// Dates a post that the form publishes without a date.
fn stamp_publication(data: &mut FormData<Post>) {
    if data.get(Post::published) == Some(true) && data.get(Post::published_at) == Some(None) {
        data.set(Post::published_at, Some(laravel::now().timestamp()));
    }
}
# fn main() {}
```

When a value depends on nothing but who creates the record, it needs no hook: [`Hidden::fill_on_create`](fields.md#who-sees-and-changes-a-field) sets it on its field. A change to a single field's value, such as an address stored lowercased, belongs on the field itself (see [Derived and transformed values](fields.md#derived-and-transformed-values)).

## Extra inputs

A form can ask for values that no column of the model holds, such as a password typed twice or whether to send an email. These are the resource's extra inputs: the fields of a struct that derives `halogen::Input`, which the macro's `input` argument names. A field binds to one of them exactly as it binds to a column, as `Toggle::new(SubscriberInput::send_confirmation)`, so the input's Rust type decides which fields take it, and its value is validated with the rest of the form and never written to the record. Once the input is valid, the write decodes the struct, and the hooks that take it receive it typed, just before the user:

- `before_create(input, user)` and `after_create(record, input, user)`;
- `before_save(record, input, user)` and `after_save(record, input, user)`;
- `mutate_before_create(data, input, user)` and `mutate_before_save(data, record, input, user)`.

The Forge's community team adds readers who signed up by phone or at a meetup's desk, some of whom confirmed their address there and need no confirmation email:

```rust
# use app::*;
use halogen::form::{Form, Operation, Select, TextInput, Toggle, field};
use halogen::table::{Table, TextColumn};
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::http::handlers::subscriptions;
use crate::models::{Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// What the create form asks besides the reader's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct SubscriberInput {
    /// Whether a reader whom the team adds gets the email that confirms their address.
    #[serde(default)]
    pub send_confirmation: bool,
}

#[halogen::resource(
    model = Subscriber,
    policy = SubscriberPolicy,
    input = SubscriberInput,
    database_transactions = false,
    record_title_attribute = Subscriber::email
)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            TextInput::new(Subscriber::email).email().required().max_length(255),
            TextInput::new(Subscriber::first_name).required().max_length(100),
            Select::new(Subscriber::status)
                .enum_options()
                .required()
                .default(SubscriberStatus::Pending),
            Toggle::new(SubscriberInput::send_confirmation)
                .label("Send confirmation email")
                .default(true)
                .visible_on(Operation::Create)
                .visible_when(field(Subscriber::status).eq("pending")),
        ))
    }

    /// Mails a pending reader whom the team adds the link that confirms their address, unless the
    /// team turned the email off.
    async fn after_create(subscriber: &Subscriber, input: &SubscriberInput, _user: &User) -> laravel::Result<()> {
        if subscriber.status != SubscriberStatus::Pending || !input.send_confirmation {
            return Ok(());
        }
        let link = laravel::url::signed_route(subscriptions::confirm, subscriber.id)?;
        let message = Message::new()
            .subject("Confirm your subscription to The Forge")
            .text(format!(
                "Hi {},\n\nPlease confirm that you want The Forge's newsletter at this address:\n\n{link}",
                subscriber.first_name
            ));
        mail::to(&subscriber.email).queue(message).await
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).searchable(),))
    }
}
# fn main() {}
```

A field of the struct that the form may leave out, because a condition hides its field or because it shows on one page only, takes `#[serde(default)]`, as `send_confirmation` does: here the toggle is on the create page alone, and only while the reader is pending. A hook that takes the input on a resource without `input` is a compile error that names the argument, and so is a field of another struct's input. The edit and View pages show no stored value for an extra input, since none is stored, and an import column on one fails the boot, since an import writes columns. An imported row carries no extra input, so its hooks receive each one at its `#[serde(default)]`. The Forge's staff form asks for a new password twice through `StaffInput::password_confirmation`, which the password's `confirmed` rule compares (see [Validation](fields.md#validation)).

## Saving the form

The create and edit forms keep their buttons, Create or Save changes, and Cancel, in a bar along the bottom of the window while the form runs past it, so that a long form saves from anywhere in it. Once the user changes a value, the bar says "Unsaved changes". ⌘S, or Ctrl+S, saves the form as its first button does, from inside any field, and the shortcut sheet that `?` opens lists it; the panel fails to boot when a header action of the create or edit page binds the same keys. `without_sticky_form_actions` keeps the buttons under the form. A form with a [wizard](fields.md#layouts) shows its buttons in the wizard's steps, and its Create or Save on the last step only, with neither the bar nor the shortcut. A [section that saves alone](fields.md#layouts) adds a Save button of its own under its fields on the edit page.

What the user types stays in the form until it is saved:

- A panel with [`unsaved_changes_alerts()`](panel.md#requests-and-writes) asks before the user leaves a form with unsaved changes, whether by a link, by closing the tab or by reloading it.
- The form remembers its unsaved values in the page's entry in the browser's history, encrypted with the panel's [history encryption](security.md#history-encryption). Coming back to the page through the history restores them, under a bar that offers to discard them, while a reload starts the form over. A password and a file upload are never remembered, and the remembered values are forgotten once the form saves, or when the record's version has changed since.
- A save that the network fails keeps the form as it was, says "Not saved, you're offline" with a Retry button, and goes again once the browser is back online. The record's version keeps that save from overwriting a later one.

`autosave` has the edit page save on its own, once the user has stopped changing the form for the delay it gives. The Forge's writers draft long posts, which a closed tab must never lose, so a post's edit page saves five seconds after they stop typing:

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

An autosave is a save of the whole form under the policy's `update`, the form's validation, the hooks and the [version check](#stale-saves), so it writes nothing that the Save button wouldn't. Each pause makes one save of every change since the last, which dispatches one `RecordUpdated` when it changes a column and none when it changes nothing, rather than one for each keystroke. It shows no toast and leaves the page where it is scrolled. The bar says "Saving…", then "Saved", or "Not saved" when the input is invalid, a hook refuses the save or the network fails, and the form's errors show under their fields as a save's do. A failed autosave waits for the user's next change before it tries again. What the user types while one runs stays in the form, unsaved, for the next. An autosave that another save overtook opens the conflict dialog, as a save does.

A test autosaves as the edit page does with `app.halogen().autosave::<PostResource>(post.id, data)`, which goes back to the edit page and shows no toast.

## After a save

Once it saves, the create page opens the record it created, and the edit page stays on the record it saved: both go to the record's edit page. `Panel::resource_create_page_redirect` and `resource_edit_page_redirect` choose another page for every resource of the panel, `RedirectPage::Index`, `Edit` or `View`. When the user may not open the chosen record page, the save goes to the first that they may open of the edit page, the View page and the list. "Create & create another" returns to a blank create page, and a [section that saves alone](fields.md#layouts) and an [autosave](#saving-the-form) stay on the edit page.

A resource chooses for its own pages with `create_page_redirect(record)` and `edit_page_redirect(record)`, which return a `ResourcePage` typed by the model's route key. The Forge's community team adds readers from support requests, one after another, so a subscriber's create goes back to the list:

```rust
# use app::*;
use halogen::ResourcePage;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    /// The team adds readers one after another, so a create returns to the list.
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

A save's toast names the model and the record: "Post created" or "Post saved" as its title, the record's `record_title_attribute` as its body, and a View action that opens the record when the user may view it. The panel's catalog words the title with the messages `resources.notifications.created` and `resources.notifications.saved` (see [Languages](panel.md#languages)).

`created_notification(record)` and `saved_notification(record)` replace that toast with a `halogen::Notification` of their own, or with none when they return `None`. Whoever saves a published post of The Forge learns that readers see the change at once:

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

A redirect or a toast is a plain function of the saved record, so neither is `async`. An autosave has neither, since the form's bar tells the user that it saved, and a [relation manager](#relation-managers), whose modal saves without leaving its page, declares the toasts and not the redirects. [Testing](testing.md#notifications-and-denied-writes) shows the assertions on a save's toast and on where it goes.

## Stale saves

Two people who edit one record never silently overwrite each other's work. The edit page's record carries a version, which the save sends back. The update locks the record's row and compares the versions, and when another save has changed the record in between, it writes nothing. The edit page then takes the record's current values into the form and asks, for each field that both sides changed, which value to keep. A section that saves alone and an autosave send the version too.

The version is, in order of preference, an integer column that `version = Post::lock_version` names and each save increments, the model's `updated_at`, or a hash of the edit page's record. `updated_at` may miss two saves within one second, which a counter catches, so The Forge's posts, which a writer and an editor work on together, count their saves. A resource turns the check off with `without_version_check`.

An update that carries a version runs in a transaction whatever the settings, so that the row stays locked until the write ends, and the check holds on every database. On SQLite, which has no row locks, each of the panel's write transactions takes the database's write lock before it reads: of two saves at the same moment, one waits for the other, and the second finds the record changed rather than failing as busy.

## Transactions and write events

`Panel::database_transactions()` runs each write of the panel in a database transaction on the model's connection, together with its hooks, its relationship syncs and the `at_dispatch` listeners of its write event, so that an error anywhere rolls the whole write back. A save that syncs a `#[belongs_to_many]` field or writes a has-many repeater's records runs in a transaction whatever the setting. A resource sets its own with `database_transactions = false` or `true`. A [resource action](actions.md#resource-actions) runs on no record, so it opens a transaction of its own when its writes need one.

The Forge's subscribers opt out with `database_transactions = false`, because their `after_create` mails the double opt-in link, which mustn't wait on a transaction (see [Extra inputs](#extra-inputs)).

Every write dispatches one of the events of `halogen::events`. A create, an update and a delete dispatch `RecordCreated`, `RecordUpdated` and `RecordDeleted`, an action run on a record `ActionRan`, and a bulk action a `BulkActionRan` for each record it ran on. The event holds the panel's path, the resource's slug, the record's key and the acting user's key, with the changes to the form's columns, each as its value before and after; `event.change("title")` picks out one field's change. An update that changes nothing dispatches nothing, and a secret value reads `[redacted]`: one of a `PasswordHash` or `Encrypted` column, or one that the model doesn't serialize. An extra input is no column, so it is never among the changes.

A listener marked `at_dispatch` runs within the write's transaction, so that whatever it stores commits or rolls back together with the write. The Forge's audit log is such a listener:

```rust
# use app::*;
use halogen::events::RecordUpdated;
use laravel::db::Json;
use laravel::event::{Event, listener};
use laravel::model::create;

use crate::models::AuditEntry;

/// Logs an update with the write that made it.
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

The other listeners run once the transaction commits. A job that a hook dispatches reads who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `PANEL`. [Testing](testing.md#write-events) shows how to assert on the events.

## Relation managers

A relation manager shows a record's related records, such as a post's tags, in a table under its edit and View pages. The generator writes one from the relation:

```shell
laravel make:halogen-relation-manager Post tags --generate
```

It reads the `tags` relation of `Post`, writes `TagsRelationManager` with a form and a table of `Tag` in `src/admin/relation_managers/tags.rs`, and adds it to `PostResource`. The Forge's manager creates tags, attaches existing ones, which editors know by their handle as often as by their name, and detaches them one at a time, or several at once when a post is retagged, while the tags themselves stay:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::{Actions, AttachAction, BulkActions, CreateAction, DetachAction, DetachBulkAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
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

    /// Editors know a tag by its handle as often as by its name.
    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
            .add::<CreateAction>()
            .add_with::<AttachAction>(|attach| attach.preload().search_columns([Tag::handle, Tag::name]))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DetachBulkAction>()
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

A resource's `managers.add` compiles only with a manager of its own model. The panel needs a resource of the related model, since that resource is what the manager reads through: the table lists the post's tags that the tags resource gives the user, under that resource's `query` scope and policy, and the related policy's `view_any` authorizes the manager. Everything else follows the owner's authorization. A manager writes on the edit page, which the owner's `update` authorizes, and attaches to the post a tag created there; on the View page, it only shows its records.

A manager lists its table's actions in three lists typed by the manager, as a resource's are by the resource:

| Function | What it takes | Without it |
|---|---|---|
| `header_actions(actions: HeaderActions<Self>)` | `CreateAction`, `AttachAction` and `AssociateAction` | New |
| `record_actions(actions: Actions<Self>)` | `EditAction`, `ViewAction`, `DeleteAction`, `DetachAction`, `DissociateAction` and the host's own [actions](actions.md#record-actions) | Edit and Delete |
| `toolbar_actions(actions: BulkActions<Self>)` | `DeleteBulkAction`, `DetachBulkAction`, `DissociateBulkAction` and the host's own [bulk actions](actions.md#bulk-actions) | Nothing |

Only a `#[belongs_to_many]` relation compiles with attaching and detaching. Associating and dissociating write the related records' foreign key, which the macro's `foreign_key = Post::reviewer_id` names, as The Forge's editors assign a colleague the posts to review and release them, and dissociating needs the key to be nullable. An edit, an attach, a detach, an associate and a dissociate each ask the related policy's `update` of the record, and a bulk detach or dissociate asks it of each selected record, while a delete asks the related policy's `delete`.

A host's action runs in a manager's rows once it implements `Action` for the manager, as The Forge's `Publish` implements `Action<PostsRelationManager>` beside `Action<PostResource>`, so that an editor publishes a writer's draft from the writer's staff record. It runs on the manager's records alone, under its own `authorize` and the related policy's `update`, dispatches its `ActionRan` as it does on a resource's list, and refreshes the manager's table. A host's bulk action implements `BulkAction` for the manager the same way.

`ViewAction` opens a record read-only in a modal of the manager's form, as The Forge's reviewers read a draft's title and excerpt from their own staff record. On the owner's View page, the rows keep their `ViewAction` alone, and the header and the toolbar show nothing.

`add_with` sets how the modal of a header's action shows, and what Attach and Associate pick from:

- `slide_over()` and `modal_width(Width::..)` show the modal as a slide-over or at a width.
- `preload()` lists the records as the picker opens, rather than once the user types.
- `search_columns([Tag::handle, Tag::name])` searches those columns rather than the manager's `record_title_attribute`.
- `options_scope(|query, user| ..)` narrows the records that the picker offers, within the related resource's scope. The Forge's editors assign reviews from the unpublished posts alone.
- `allow_duplicates()` lets Attach link a record that the owner already has, for a join table that holds a pair more than once.

The panel fails to boot when Create sets one of the picker's options, or anything but Attach allows duplicates. A row's action takes its modal's options from its definition, as it does anywhere: The Forge's community team cancels a meetup in a slide-over from its venue's page, with the `CancelMeetup` action of its meetups manager. The create modal offers "Create & create another" unless the manager's table sets `without_create_another()`.

A manager may give its tab a badge and decide whether the owner has the tab at all, from the owner record. `badge(owner)` returns a `laravel::Result<Option<Badge>>` and may be `async`; the page loads the badges after it shows, so a slow count never holds up a visit. `is_visible(owner)` returns whether the owner has the manager, and the endpoints of a manager that it hides answer `404`. The Forge's staff records count a writer's posts, while a moderator, who writes none, has no Posts tab:

```rust
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Icon};

use crate::models::{Post, User};

/// A writer's work, under their staff record.
#[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title, icon = Icon::Newspaper)]
impl PostsRelationManager {
    async fn badge(owner: &User) -> laravel::Result<Option<Badge>> {
        let posts = owner.posts().count().await?;
        Ok((posts > 0).then(|| Badge::new(posts)))
    }

    fn is_visible(owner: &User) -> bool {
        owner.role.can_edit() || owner.role.is_writer()
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }
}
# fn main() {}
```

A record with one manager shows it as a section under its heading, and a record with several shows a tab for each, which the URL's `relation` query names. The resource arranges them in `relation_managers`:

- `managers.group(RelationGroup::new("Writing").icon(Icon::Newspaper).add::<PostsRelationManager>().add::<ReviewsRelationManager>())` puts several managers in one tab, one under the other, each under its heading, with the badges of each. The group's slug names its tab.
- `managers.combine_with_form_tabs()` puts the record's form, or on the View page its infolist, in the first tab, so that the managers' tabs follow it in one row.
- A tab's tables load the first time the tab shows, unless `managers.add_with::<MeetupsRelationManager>(RelationManager::eager)` sends the manager's table with the page, as a venue's meetups come. A link that names a tab gets that tab's tables with the page.

The `#[halogen::relation_manager]` macro requires `relationship`, and takes `user`, the tab's `label` and `icon`, `model_label` and `plural_model_label`, `record_title_attribute`, which attaching and associating search by unless `search_columns` says otherwise, `foreign_key`, and four arguments of the resource's macro: `without_projection`, `database_transactions`, `version` and `without_version_check`. A manager builds its table with a resource's builders, and declares hooks, changes to the form's data, toasts, `#[filter]` methods and `rules` that work as a resource's do. Its modal's toasts say "Created." and "Saved.", unless its `created_notification` or `saved_notification` says otherwise.

A manager can't declare what belongs to the related model's resource, and the compile error points to that resource: a `query` scope, an `infolist`, an export, an import and a `navigation_badge`. Nor can it declare what needs pages of its own: `create_page_redirect` and `edit_page_redirect`, since its modal stays on the owner's page, and a page's header actions, such as `index_header_actions`. Its forms take the related model's columns alone, without extra inputs or a lock.

## Exports and imports

`fn export` configures the list's export, which downloads the records that the list's search, filters, tab and sort select, with the columns that the table shows and any that you add. `fn import` configures the list's import, whose dialog writes records from a CSV file. Each is a [built-in action](actions.md#built-in-actions), which the list's header shows unless the resource places it elsewhere: `add_export()` and `add_import()` put it in `index_header_actions` or `toolbar_actions` (see [Resource actions](actions.md#resource-actions)). The panel fails to boot when a resource places one that it doesn't configure, configures one that it places nowhere, or places one anywhere else. The Forge's editors send their syndication partners the list with each post's original URL, and import the partners' feeds back:

```rust
# use app::*;
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{Form, Select, TextInput};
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
            Select::relationship(Post::category_id, Category::name),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns([ExportColumn::new(Post::canonical_url).label("Original URL")])
    }

    /// A partner's feed imported again updates its posts rather than filing them twice.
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

A CSV export streams as it is written, with no queue worker, up to `max_rows` rows (50,000 by default) within `timeout` (5 minutes). It reads the records 500 at a time in the list's order, with the relations that its columns show, and each batch starts after the last record of the one before it, by the sorted columns and the key. A batch deep in a large list therefore costs what the first one does, and records that sort alike are each written once. A larger list, an export marked `queued()`, and an XLSX workbook, `format(ExportFormat::Xlsx)`, run over a queue batch instead, and a [database notification](panel.md#database-notifications) links the user who asked to the file; a panel without database notifications refuses them. `laravel make:halogen-exporter Post` writes `fn export`, with `--generate` for the model's columns that the table doesn't show and `--xlsx` for a workbook.

The import's dialog reads a CSV file and maps its headers to the import's columns, matching each by its name or its label. Every row goes through the resource's form, as a write from the create or the edit page does: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, a [locked form](#locking-the-form) refuses the row that would update its record, and the hooks, the changes to the form's data and the write events run. With `resolve_record(Post::canonical_url)`, a row updates the record whose column matches its value, or else creates one, and `fill_on_create(Subscriber::source, "import")` sets a column on the records that the import creates alone. The import runs over a queue batch, in chunks of `chunk_size` rows (100), refuses a file of more than `max_rows` rows (10,000), and when it finishes notifies the user, with a CSV of the rows that failed and the reasons. `laravel make:halogen-importer Post` writes a `fn import` with a column for each of the form's fields.

A queued export's or import's files stay on the panel's [files disk](panel.md#requests-and-writes), or on the disk that `file_disk("exports")` names on the `ExportAction` or the `ImportAction`, for a week, until the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes them. Formula injection, who may download the files and which disks may hold them are in [Security](security.md#exports-and-imports).

## Linking to a resource's pages

`PostResource::url(ResourcePage::Edit(&post.id))` gives the absolute URL of one of the resource's pages, under the panel's path. `ResourcePage::Index`, `Create`, `Edit(&key)` and `View(&key)` name the pages, and the key is typed as the model's route key, so a key of another type doesn't compile. A notification about a post links to its edit page, where its writer and its reviewer work:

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

Code that can't name the resource builds the URL from the panel's user type and the resource's slug, as `ResourcePage::Edit(&key).url::<User>("posts")`. To open the list with an action's modal on a record, link to `PostResource::action_url::<Publish>(&post.id)` (see [Linking to an action](actions.md#linking-to-an-action)).

A create page starts its fields with the values of its URL's `fill` query, as `/admin/comments/create?fill[post_id]=12`, with `fill[tags][]=..` once for each item of a list. `create_url_with` builds that URL from typed values. A post's View page offers "Add comment", a [URL action](actions.md#url-actions) that opens the comment form with the post already chosen:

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

A value starts a field only when a create writes the field, the user may see and change it, and the value is one of its column's. The page ignores every other value: one for a field hidden from the user or locked by `editable_by`, for a [`fill_on_create`](fields.md#who-sees-and-changes-a-field) column, for an [extra input](#extra-inputs) or for an unknown name, and one that its column doesn't take. The values are only where the form starts, so the save validates and authorizes them as it does anything that the user types.

## How a request goes through Halogen

The path that a request takes explains most surprises:

1. The request enters the panel's own middleware stack, with its cookies, session, CSRF protection and Inertia, and never your `web` middleware.
2. `Authenticate` sends a guest to the panel's login page, and answers a logged-in user whom the panel's access rule denies with a `403`. For a user it admits, it shares the panel's [form defaults](panel.md#form-defaults) with the forms that the request builds.
3. The resource's handler asks the policy, and looks the record up within the resource's `query` scope.
4. A write refuses a record whose form is locked, validates its input against the form's fields and your `rules`, applies the changes to the form's data, runs the `before_*` hook, calls the model's setter for each field that the page shows and the user may change, dispatches its write event and runs the `after_*` hook. It then redirects, with its toast, to the page that [After a save](#after-a-save) chooses.
5. The response is an Inertia page whose props, typed in Rust, hold the resource's schema with its `v` version, and the records, each projected to what the page shows. The [renderer](renderers.md) that the panel chooses draws the page from those props: with `.renderer::<React>()`, the React bundle that the `halogen-react` crate embeds and the panel serves at `/vendor/halogen-react/`. The browser keeps the page encrypted in its history, so it can't be restored after logging out (see [Security](security.md#history-encryption)).
