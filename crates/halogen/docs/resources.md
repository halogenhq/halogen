# Resources

- [Introduction](#introduction)
- [The model](#the-model)
- [Defining a resource](#defining-a-resource)
- [Authorization](#authorization)
- [Labels, URLs and navigation](#labels-urls-and-navigation)
- [Scoping the records](#scoping-the-records)
- [Rules that need the user](#rules-that-need-the-user)
- [Hooks](#hooks)
- [Changing the form's data](#changing-the-forms-data)
- [Saving the form](#saving-the-form)
- [After a save](#after-a-save)
- [The View page](#the-view-page)
- [Stale saves](#stale-saves)
- [Transactions and write events](#transactions-and-write-events)
- [Relation managers](#relation-managers)
- [Exports and imports](#exports-and-imports)
- [Linking to a resource's pages](#linking-to-a-resources-pages)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)

## Introduction

A resource is the panel's pages for one model: a list, a create page, an edit page and a View page. You declare it as an `impl` block under `#[halogen::resource]`, whose functions build its [form](fields.md), [table](columns.md), [infolist](entries.md) and [actions](actions.md) with typed builders. The macro generates the rest: the endpoints, their authorization, the typed write path and the struct that each page receives.

## The model

A resource's builders take the model's typed columns, such as `Category::name`, never strings. The `halogen::columns!` line under a model binds its columns and relations to Halogen's builders, so a field on another model's column, or on a column of a type that the field can't edit, fails to compile. The Forge files its posts in categories, which URLs name by their slug:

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

A column's Rust type decides which fields and columns accept it: `String` for text, `bool` for a toggle, `Option<Timestamp>` for a nullable date and time. A column that is neither an `Option` nor `#[default]` is required on create, and the [boot check](testing.md#the-boot-check) fails when the form could leave it out. A resource finds its records by the model's route key, here the slug, as in `/admin/categories/news/edit`, and a key that doesn't parse as the route key's type is a `404`.

## Defining a resource

The Forge's categories resource has a form, a table and the actions of each row:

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

    /// A category shows little, so its row opens it in a modal rather than on its own page.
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

`#[halogen::resource]` declares `pub struct CategoryResource` and implements `halogen::Resource<User>` for it, and the panel registers it with `.resource::<CategoryResource>()`. The panel builds the form, the table and the lists of actions once, as it adds the resource, and the boot fails with a list of every problem it finds, such as a field whose column isn't written as `Category::name`, or an action placed where it can't run.

The macro reads the `impl`'s functions by name: `form`, `table` and the optional functions listed below. A function whose name is a typo of one of theirs, such as `fn rule` for `rules`, is a compile error that names the function it means, since a misspelt `query` or `rules` would otherwise drop a scope or a rule without a word; any other function is the resource's own. `Resource` is the macro's to implement: the code it writes names the items of `halogen::macro_support`, which exist for Halogen's macros alone. Your code names the builders and the traits that you implement yourself, such as [`Action`](actions.md) and `HasLabel`.

Each page receives only what it shows. The macro declares a struct beside the resource for each page's records, which holds the record's route key, its `record_title_attribute`, and the table's columns or the form's fields, without password values. A column that the resource doesn't declare can't reach a page, and neither can a model field marked `#[serde(skip)]`. `without_projection` sends whole records instead, as the model serializes them (see [Security](security.md#model-attribute-exposure)).

The macro's arguments:

| Argument | Default |
|---|---|
| `model`, `policy` | Required. |
| `user` | The panel's user model, `crate::models::User`. |
| `slug` | The plural of the model's name in kebab case, as `categories` or `agenda-items`: the resource's URL segment. |
| `model_label`, `plural_model_label`, `navigation_label` | Derived from the model's name: "category", "categories", "Categories". |
| `navigation_icon` | None. Any [Lucide icon](https://lucide.dev/icons), as `Icon::Folder`. |
| `navigation_group` | None. The sidebar group the resource is in, a value of the panel's type of groups, such as `Desk::Newsroom`, which `halogen::HasLabel` names (see [Navigation](panel.md#navigation)). |
| `navigation_sort` | None. The resource's place in its group, lowest first; the items without one follow, in the panel's order. |
| `navigation` | `true`. `navigation = false` leaves the resource out of the sidebar, and its pages stay reachable. |
| `max_content_width` | The panel's [content width](panel.md#layout). A `halogen::Width` that bounds the resource's pages, as `max_content_width = Width::Full` lets The Forge's posts, its widest list, fill the window. |
| `record_title_attribute` | None. The model's column that names a record in titles, messages and searches, such as `Post::title`. |
| `view` | `false`. `view = true` authorizes the View page with the policy's `view` method rather than `update`. |
| `version` | `updated_at`. An integer column that versions the records, as `version = Post::lock_version` (see [Stale saves](#stale-saves)). |
| `database_transactions` | The panel's [`database_transactions()`](#transactions-and-write-events). `true` or `false` overrides it for this resource. |
| `autosave` | None. A `std::time::Duration` after which the edit page saves the form on its own once the user stops changing it, as `autosave = Duration::from_secs(5)` (see [Saving the form](#saving-the-form)). |
| `without_sticky_form_actions` | Off. Keeps the create and edit forms' buttons below the form rather than in a bar at the bottom of the window. |
| `without_projection`, `without_version_check` | Off. Security opt-outs, which [Security](security.md) describes. |

The `impl` block holds `form` and `table`, which are required, and any of these optional functions:

| Function | Does |
|---|---|
| `form(form: Form<M>) -> Form<M>` | The create and edit pages' form: [fields](fields.md) and layouts. |
| `table(table: Table<M>) -> Table<M>` | The list: [columns](columns.md), [filters](filters.md), tabs and pagination. |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The View page's [entries](entries.md), in place of the read-only form. |
| `query(query: Builder<M>, user: &User) -> Builder<M>` | The records the user reaches (see [Scoping the records](#scoping-the-records)). |
| `rules(user: &User, record: Option<&M>) -> Rules<M>` | Rules beside the fields' own (see [Rules that need the user](#rules-that-need-the-user)). |
| `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` | [Hooks](#hooks) around a write. |
| `mutate_before_create`, `mutate_before_save`, `mutate_before_fill` | [Changes to the form's data](#changing-the-forms-data) before a write, and before a page shows a record. |
| `create_page_redirect`, `edit_page_redirect` | The page that the create and edit pages go to once they save (see [After a save](#after-a-save)). |
| `created_notification`, `saved_notification` | The toast of a create or a save (see [After a save](#after-a-save)). |
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | The actions of each row of the list (see [Actions](actions.md)). |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The table's toolbar: the bulk actions on the selected rows, and actions that run on no record (see [Bulk actions](actions.md#bulk-actions)). |
| `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` | The actions in the header of the list, the create page, the edit page and the View page, each an `Actions<Self>` (see [Listing a resource's actions](actions.md#listing-a-resources-actions)). |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The [relation managers](#relation-managers) under the edit and View pages. |
| `header_widgets`, `footer_widgets` | The [widgets](panel.md#widgets) above and below the list and the record's pages. |
| `navigation_badge(user: &User) -> laravel::Result<Option<Badge>>` | The sidebar item's [badge](#labels-urls-and-navigation). |
| `export`, `import` | The list's [export and import](#exports-and-imports). |
| `#[filter("name")]` methods | The query of a [`QueryFilter`](filters.md#query-filters). |

The lists of actions and widgets, the redirects and the toasts only describe, so they aren't `async`; the hooks, the changes to the form's data and `navigation_badge` may be. A resource that doesn't declare a list of actions gets its default: each row's menu offers Edit and Delete, the toolbar a bulk delete that checks the policy's `delete` for each selected record, the list's header the import and the export that the resource configures, the edit page's header View and Delete, and the View page's header Edit. The create page's header shows nothing of its own.

## Authorization

A resource checks its policy before every read and write. It calls the policy's methods directly, so a missing method is a compile error that names it:

| Method | Authorizes |
|---|---|
| `view_any(user)` | The list, its sidebar item and its endpoints: the search, the filters' options, the export and the import. |
| `create(user)` | The create page and its write. |
| `update(user, record)` | The edit page and its write, and the View page unless the resource sets `view = true`. |
| `view(user, record)` | The View page, with `view = true`. |
| `delete(user, record)` | A delete, and each record of a bulk delete. |

A method returns a `bool` or a `laravel::auth::Access`. The pages follow the policy: a user who can't create doesn't see "New category", a row hides its edit and delete items from a user who can't update or delete that record, and a write the policy denies shows the `Access::deny` message as a toast. The list receives the abilities that the policy allows on each row, so the browser never guesses them. Each [action](actions.md) authorizes itself with a required `authorize` method, and [fields](fields.md#who-sees-and-changes-a-field) take policy methods with `visible_to` and `editable_by`.

## Labels, URLs and navigation

Halogen derives a resource's labels and URL segment from the model's name: `Category` becomes "category", "categories", the sidebar's "Categories", and `/admin/categories`. The arguments override them, as for The Forge's users, who are its staff:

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

`navigation_badge` puts a badge on the resource's sidebar item, such as a count. It may be `async`, and the sidebar loads it after the page, so counting never holds up a visit. The Forge's moderators see how many comments wait for them:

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

The panel orders the sidebar's groups and adds links of its own (see [Navigation](panel.md#navigation)).

## Scoping the records

An optional `query` scopes every read of a resource: the list, its exports, its bulk actions, the View and edit pages, the actions and the writes. A record outside the scope is a `404`. The Forge's authors and contributors reach only their own posts:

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

The scope bounds the relationships to the resource's model too. A relationship select or filter of another resource offers only the records in this scope, a write that chooses any other is a field error, and a [relationship entry](entries.md#relationships-and-lists) of another resource's View page shows only these records. A relation manager's records keep to the scope of its related model's resource, and a widget counts within it through [`Context::scope`](panel.md#widgets). Code of your own, such as a custom page or a [resource action](actions.md#resource-actions), reuses a `pub` scope as `PostResource::query(Post::query(), user)`.

## Rules that need the user

The policy sees a record as it was before the write, and a field's own rules see only its value. A `rules` function adds the checks that need the acting user or the record. The Forge's admins manage the staff, and nobody changes their own role, so the magazine always keeps an admin:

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

`record` is the record being edited, or `None` on the create page. The rules run together with the fields' own, and their errors show under the fields they name. `Rules<User>` takes the model's typed columns, and each `Rule` the values of its column's type, so a misspelt column, or a value of another type, doesn't compile. `Rule::one_of` and `Rule::not_one_of` take those values, and any other `laravel::validation::Rule` converts into a `Rule`, as `Rule::from(laravel::validation::Rule::max_length(40))`. The panel fails to boot on a rule for a column that the form has no field for, since its input is never written.

A value that the user never chooses, such as the author of a new post, needs no rule: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes it on the server whatever the input holds (see [Fields](fields.md#who-sees-and-changes-a-field)).

## Hooks

Optional hooks run inside a write: `before_create(user)` and `after_create(record, user)` around a create, `before_save(record, user)` and `after_save(record, user)` around an update, where `before_save` sees the record as it was before the save, and `before_delete(record, user)` and `after_delete(record, user)` around each delete, a bulk delete's included. Each returns `laravel::Result<()>` and may be `async`. An error halts the write, and inside a [transaction](#transactions-and-write-events) rolls it back; a client error, such as `laravel::abort_with(409, "..")`, shows its message as a danger toast. A bulk delete skips a record whose `before_delete` halts, and its toast counts the records it skipped.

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

The write itself goes through the model's setters, one per form field, so the model's own hooks and events run as they do for any other write. An `after_delete` cleans up what the record leaves behind, as The Forge's posts delete their licensed cover from the private disk.

## Changing the form's data

Three hooks change a form's values, a `&mut halogen::form::FormData<M>` read and written by typed column:

- `mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` change the values that a create or an update writes, once they are valid and before the model's setters take them;
- `mutate_before_fill(data, record, user)` changes the values that the edit and View pages start from, so the user sees the change and a save writes it.

`data.get(Post::title)` is `None` when the form sends no value for the column, and `data.set(Post::title, "..")` takes a value of the column's type. Only the form's columns are written, so a value set for a column without a field goes nowhere. Each hook returns `laravel::Result<()>` and may be `async`, and an error halts the write as a [hook](#hooks)'s does. The Forge dates a post that an editor publishes without a date, and opens a post without a reading time with an estimate from its words:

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

    /// A post that an editor publishes without a date goes out now.
    fn mutate_before_create(data: &mut FormData<Post>, _user: &User) -> laravel::Result<()> {
        publish_now(data);
        Ok(())
    }

    fn mutate_before_save(data: &mut FormData<Post>, _post: &Post, _user: &User) -> laravel::Result<()> {
        publish_now(data);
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

fn publish_now(data: &mut FormData<Post>) {
    if data.get(Post::published) == Some(true) && data.get(Post::published_at) == Some(None) {
        data.set(Post::published_at, Some(laravel::now().timestamp()));
    }
}
# fn main() {}
```

A value that depends only on who creates the record belongs on its field instead, with [`Hidden::fill_on_create`](fields.md#who-sees-and-changes-a-field).

## Saving the form

The create and edit forms keep their buttons, Create or Save changes, and Cancel, in a bar at the bottom of the window while the form runs past it, so a long form saves from anywhere in it. The bar says "Unsaved changes" once the user changes a value, and ⌘S or Ctrl+S saves the form as its first button does, from any field, the shortcut sheet listing it. `without_sticky_form_actions` keeps the buttons below the form instead. A form with a [wizard](fields.md#layouts) shows its buttons in the wizard's last step, without the bar or the shortcut.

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

An autosave is a save of the whole form, under the policy's `update`, the form's validation, the hooks and the [version check](#stale-saves), so it writes nothing that the Save button wouldn't. Each pause makes one save of every change since the last, and one `RecordUpdated` when it changes a column, rather than one for each keystroke; an autosave that changes nothing dispatches no event. It shows no toast and keeps the page where it was scrolled: the bar says "Saving…", then "Saved", or "Not saved" when the input is invalid, a hook refuses it or the network fails, and the form's errors show under their fields as a save's do. A failed autosave waits for the user's next change before it tries again. What the user types while one runs stays in the form, unsaved, for the next. An autosave that another save overtook opens the conflict dialog, as a save does.

`halogen::testing` saves as the edit page does on its own with `app.halogen().autosave::<PostResource>(post.id, data)`, which goes back to the edit page without a toast.

## After a save

The create page opens the record it created, and the edit page stays on the record it saved: each goes to the record's edit page. `Panel::resource_create_page_redirect` and `resource_edit_page_redirect` choose another page for every resource of the panel, `RedirectPage::Index`, `Edit` or `View`. A record page that the user may not open falls back to the edit page, then the View page, then the list. "Create & create another" returns to the create page, and a [section that saves alone](fields.md#layouts) and an [autosave](#saving-the-form) return to the edit page.

A resource's `create_page_redirect(record)` and `edit_page_redirect(record)` choose for its own pages, with a `ResourcePage` typed by its route key. The Forge's community team adds readers one after another from support requests, so a subscriber's create returns to the list:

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

A save's toast names the model and the record: "Post created" or "Post saved", the record's `record_title_attribute` as its body, and a View action that opens the record when the user may view it. The panel's catalog words the title, with the messages `resources.notifications.created` and `resources.notifications.saved` (see [Languages](panel.md#languages)).

`created_notification(record)` and `saved_notification(record)` replace the toast with a `halogen::Notification` of their own, or with none when they return `None`. The Forge tells whoever saves a live post that readers see it at once:

```rust
# use app::*;
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, NotificationAction, ResourcePage, Status};

use crate::models::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// A save of a live post tells whoever saved it that readers see it at once.
    fn saved_notification(post: &Post) -> Option<Notification> {
        let body = match post.published {
            true => format!("{} is live: readers see this version now.", post.title),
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

The redirects and the toasts are plain functions of the saved record, so they aren't `async`. An autosave shows neither the toast nor the redirect, since its bar says it saved. A [relation manager](#relation-managers) saves in a modal that stays on its page, so it takes the toasts' hooks and not the redirects'. [Testing](testing.md#notifications-and-denied-writes) asserts on the toast and on where the save went.

## The View page

A record's View page, at `/admin/posts/{key}`, shows the form read-only, or the resource's `infolist` when it has one (see [Entries](entries.md)). The policy's `update` authorizes it by default. With `view = true`, the policy's `view(user, record)` authorizes it instead, so a user who may read a record but not change it opens its View page from the list. Its header shows Edit unless `view_header_actions` lists other [actions](actions.md#listing-a-resources-actions), as The Forge's issues add Send there, where the editor reads an issue through before sending it.

## Stale saves

Two people editing one record never overwrite each other's work silently. The edit page's record carries a version, which the save sends back; the update locks the row and compares, and when another save changed the record in between, it writes nothing. The edit page then merges the record's current values into the form and asks about each field that both sides changed. A section that saves alone and an autosave send the version too.

The version is the integer column that `version = Post::lock_version` names, which each save increments, or else `updated_at`, or else a hash of the edit page's record. A counter catches two saves within the same second, which `updated_at` may miss, so The Forge's posts, which a writer and an editor co-edit, count their saves. `without_version_check` turns the check off for a resource.

The check holds on every database. SQLite has no row locks, so there each of the panel's write transactions takes the database's write lock before it reads: two saves at once wait for each other, and the second finds the record changed rather than failing as busy.

## Transactions and write events

`Panel::database_transactions()` runs each write of the panel in a database transaction, with its hooks, its relationship syncs and its write event's `at_dispatch` listeners, so an error anywhere rolls the whole write back. A resource opts out with `database_transactions = false`: The Forge's subscribers do, because their `after_create` mails the double opt-in, which must not wait on a transaction. A [resource action](actions.md#resource-actions) locks no record, so it opens a transaction of its own when its writes need one.

Each write dispatches an event from `halogen::events`: `RecordCreated`, `RecordUpdated` or `RecordDeleted` for a create, an update or a delete, `ActionRan` for a run of a record action, and `BulkActionRan` for each record that a bulk action runs on. An event carries the panel's path, the resource's slug, the record's key, the acting user's key and the changes to the form's columns; `event.change("title")` finds one field's change. An update that changes nothing dispatches nothing, and a secret value, such as a `PasswordHash`, an `Encrypted` column or one the model doesn't serialize, reads `[redacted]`.

A listener marked `at_dispatch` runs inside the write's transaction, so what it stores commits or rolls back with the write. The Forge keeps an audit log this way:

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

Other listeners run once the transaction commits. A job dispatched during the write reads who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `PANEL`. [Testing](testing.md#write-events) shows how to assert on the events.

## Relation managers

A relation manager shows a record's related records in a tab under its edit and View pages, such as a post's tags. The generator writes one from the relation:

```shell
laravel make:halogen-relation-manager Post tags --generate
```

It reads the `tags` relation of `Post`, writes `TagsRelationManager` in `src/admin/relation_managers/tags.rs` with a form and a table of `Tag`, and adds it to `PostResource`. The Forge's manager attaches existing tags, creates new ones and detaches them, keeping the tags themselves:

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

`managers.add` compiles only for a manager of the resource's own model. The manager's records are the post's tags that the panel's tags resource gives the user, under that resource's `query` scope and policy, so the panel needs a resource of the related model, and the related policy's `view_any` authorizes the tab. The owner's own authorization decides the rest: on the edit page, which its `update` authorizes, a manager writes, and a tag created there is attached to the post; on the View page, a manager only shows its records. Each tab's table loads when the tab first shows, unless `managers.add_with::<MeetupsRelationManager>(RelationManager::eager)` sends it with the page, as a venue's meetups are.

The header offers New, and each row Edit and Delete, unless the manager lists its own in `header_actions` and `record_actions`, whose `HeaderActions<Self>` and `RecordActions<Self>` are typed by the manager as a resource's `Actions<Self>` is by the resource. The header takes `CreateAction`, `AttachAction` and `AssociateAction`, and the rows take `EditAction`, `DeleteAction`, `DetachAction` and `DissociateAction`:

- Attaching and detaching compile only for a `#[belongs_to_many]` relation.
- Associating and dissociating write the related records' foreign key, which the macro's `foreign_key = Post::reviewer_id` names, as The Forge's editors assign and release the posts a colleague reviews. Dissociating needs the key nullable.
- Editing, attaching, detaching, associating and dissociating each need the related policy's `update` on the record.

The macro takes `relationship` (required), `user`, the tab's `label` and `icon`, `model_label`, `plural_model_label`, `record_title_attribute`, which attaching and associating search by, `foreign_key`, and a resource's `without_projection`, `database_transactions`, `version` and `without_version_check`. A manager's table takes the same builders as a resource's, and its hooks, its changes to the form's data, its toasts' hooks, its `#[filter]` methods and its `rules` work as a resource's do. A manager's modal toasts "Created." and "Saved." unless its `created_notification` or `saved_notification` gives another. Its `query` scope, its View page's `infolist`, its export and its import belong to the related model's resource, so a manager that declares `query`, `infolist`, `export` or `import` doesn't compile, with an error that points to that resource. Neither does one that declares `create_page_redirect` or `edit_page_redirect`, since its modal stays on its page, or a page's header actions, such as `index_header_actions`, since it has no pages of its own.

## Exports and imports

`fn export` configures the list's export, which downloads the records that the list's search, filters, tab and sort select, with the columns the table shows and those you add. `fn import` configures its import, whose dialog writes records from a CSV file. Each is a built-in [action](actions.md#built-in-actions) that the list's header shows by default, and that `add_export()` and `add_import()` place in the header or the table's toolbar instead (see [Resource actions](actions.md#resource-actions)). The panel fails to boot when a resource places one that it doesn't configure, configures one that it places nowhere, or places one anywhere else. The Forge's editors send syndication partners the list with each post's original URL, and import their feeds back:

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

A CSV export streams as it is written, with no queue worker, up to `max_rows` (50,000 by default) within `timeout` (5 minutes). An export reads the records 500 at a time in the list's order, with the relations that its columns show, and each batch starts after the last record of the one before it, by the sorted columns and the key: a batch deep in a large list costs what the first one does, and records that sort alike are written once each. A larger list, an export marked `queued()` and an XLSX workbook, `format(ExportFormat::Xlsx)`, run over a queue batch instead, and a [database notification](panel.md#database-notifications) links the user who asked to the file; a panel without database notifications refuses them. `laravel make:halogen-exporter Post` writes `fn export`, with `--generate` for the model's columns that the table doesn't show and `--xlsx` for a workbook.

The import's dialog takes a CSV file and maps the file's headers to the import's columns, guessing each by its name or label. Each row is written through the resource's form, as the create and edit pages write: the form's rules validate it, the policy's `create` or `update` authorizes it, the query scope bounds the records it may update, and the hooks, the changes to the form's data and the write events run. `resolve_record(Post::canonical_url)` updates the record whose column matches the row and creates one otherwise, and `fill_on_create(Subscriber::source, "import")` sets a column that only a created record gets. An import runs over a queue batch in chunks of `chunk_size` rows (100), refuses a file of more than `max_rows` rows (10,000), and notifies the user when it finishes, with a CSV of the rows that failed and why. `laravel make:halogen-importer Post` writes `fn import` with a column for each field of the form.

The files of queued exports and imports live on the panel's [files disk](panel.md#requests-and-writes), or on the disk that `file_disk("exports")` names on the `ExportAction` or `ImportAction`, until the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes them a week later. [Security](security.md#exports-and-imports) covers formula injection, who reaches the files and the disks they may live on.

## Linking to a resource's pages

`PostResource::url(ResourcePage::Edit(&post.id))` gives the absolute URL of one of the resource's pages, with the key typed as the model's route key, so a key of another type doesn't compile. `ResourcePage::Index`, `Create`, `Edit(&key)` and `View(&key)` name the pages, and the URL follows the panel's path:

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

`ResourcePage::Edit(&key).url::<User>("posts")` takes the panel's user type and the resource's slug instead, for code that doesn't name the resource.

A create page starts its fields with the values of its URL's `fill` query, as `/admin/comments/create?fill[post_id]=12`, and `fill[tags][]=..` once for each item of a list. `create_url_with` builds that URL from typed values, so the post's View page offers "Add comment", a [URL action](actions.md#url-actions) that opens the comment form with the post chosen:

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

A value starts a field only when the user may see and change that field on the create page and the value is one of its column's. The page ignores any other: a field hidden from the user or locked by `editable_by`, a [`fill_on_create`](fields.md#who-sees-and-changes-a-field) column, a virtual field, an unknown name, and a value that its column doesn't take. The values are where the form starts, so the save validates and authorizes them as it does what the user types.

## How a request goes through Halogen

The path of a request explains most surprises:

1. The panel's routes run under its own middleware stack: cookies, the session, CSRF protection and Inertia. They don't go through your `web` middleware.
2. `Authenticate` sends a guest to the panel's login page, and a logged-in user whom the panel's access rule denies gets a `403`.
3. The resource's handler checks the policy, and finds the record in the resource's `query` scope.
4. A write validates the input against the form's fields and your `rules`, runs the hooks and the changes to the form's data, then calls the model's setter for each field that the page doesn't hide and that the user may change, and dispatches its write event. It goes to the page that [After a save](#after-a-save) chooses, with its toast.
5. The response is an Inertia page whose props hold the resource's schema, with its `v` version, and the records, each projected to what the page shows. The React bundle embedded in the `halogen` crate renders it, and the browser keeps the page encrypted in its history, so it can't be restored after logging out (see [Security](security.md#history-encryption)).
