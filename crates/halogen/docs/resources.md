# Resources

- [Introduction](#introduction)
- [The model](#the-model)
- [Defining a resource](#defining-a-resource)
- [Authorization](#authorization)
- [Scoping the records](#scoping-the-records)
- [Labels, URLs and navigation](#labels-urls-and-navigation)
- [The create and edit pages](#the-create-and-edit-pages)
- [The View page](#the-view-page)
- [Rules that need the user](#rules-that-need-the-user)
- [Records in a tree](#records-in-a-tree)
- [Extra inputs](#extra-inputs)
- [Locking the form](#locking-the-form)
- [Hooks](#hooks)
- [Changing the form's data](#changing-the-forms-data)
- [Saving the form](#saving-the-form)
- [After a save](#after-a-save)
- [Stale saves](#stale-saves)
- [Transactions and write events](#transactions-and-write-events)
- [Relation managers](#relation-managers)
  - [A manager's actions](#a-managers-actions)
  - [Sections, tabs and badges](#sections-tabs-and-badges)
  - [What a manager declares](#what-a-manager-declares)
- [Exports and imports](#exports-and-imports)
  - [The export](#the-export)
  - [The import](#the-import)
  - [Who may export and import](#who-may-export-and-import)
- [Linking to a resource's pages](#linking-to-a-resources-pages)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)

## Introduction

A resource is what puts a model in the panel. It gives the model four pages, a list, a create page, an edit page and a View page, and you write it as an `impl` block under `#[halogen::resource]`. The block's functions return typed builders: the [form](fields.md), the [table](columns.md), the [infolist](entries.md) and the [actions](actions.md). The macro writes the rest from them: the handlers behind the resource's routes, a policy check before each read and write, a typed write through the model's setters, and a struct for the props of each page. The builders amount to a schema, which the panel's [renderer](renderers.md) turns into pages in the browser, so you write no frontend code for a resource.

`laravel make:halogen-resource Post` generates a resource, generates a policy when the model has none, and registers the resource with the panel. [Your first resource](installation.md#your-first-resource) walks through that command. This page covers the resource itself: what it declares, which records each user reaches, and what happens around each read and write. The list's columns, filters, rows and layout, the form's fields and the actions are each documented on a page of their own.

## The model

Halogen's builders name a model's columns as typed values, `Category::name` rather than `"name"`. The `halogen::columns!` line under the model generates those values from its columns and relations, so binding a field to a column of another model, or to a column whose type the field can't edit, is a compile error. The Forge files its posts under categories, and its URLs name a category by its slug:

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

Each column's Rust type picks the fields and table columns that can bind to it: text for a `String`, a toggle for a `bool`, an optional date and time for an `Option<Timestamp>`. A create must write every column that is neither an `Option` nor `#[default]`, and the [boot check](testing.md#the-boot-check) fails when the form could leave such a column out. The resource looks its records up by the model's route key, here the slug, as in `/admin/categories/news/edit`, and answers `404` to a key that doesn't parse as the route key's type.

## Defining a resource

The Forge's categories nest under each other. Their resource declares a form, whose parent is picked from a tree, a table, and a menu of actions on each row:

```rust
# use app::*;
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{ColorPicker, Derive, Form, Select, TextInput};
use halogen::table::{ColorColumn, Table, TextColumn};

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
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
            ColorPicker::new(Category::color).helper_text("The section's accent on the website."),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::new(Category::slug),
            ColorColumn::new(Category::color).label("Accent").copyable(),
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

From this block the macro declares `pub struct CategoryResource` and implements `halogen::Resource<User>` for it. `.resource::<CategoryResource>()` registers it with the panel, which builds its form, table and action lists once, at registration. The panel won't boot while anything in them is wrong, such as an empty label, a slug that another resource or page already holds, or an action placed where it can't run, and it reports every problem in one go.

The macro knows the block's functions by name. A name close to one of them, such as `fn rule` for `rules`, is a compile error that names the intended function, because a misspelt `query` or `rules` would otherwise lose a scope or a rule silently. Any other function belongs to the resource, for its own code to call. Leave the `Resource` implementation to the macro: its code goes through `halogen::macro_support`, which exists for Halogen's macros alone, while your code implements the traits meant for it, such as [`Action`](actions.md) and `HasLabel`.

Each page receives only what it shows. The macro declares a struct for each page's records beside the resource, holding the route key, the `record_title_attribute`, and the table's columns or the form's fields, and never a password's value. A column that the resource doesn't show stays on the server, as does a model field marked `#[serde(skip)]`. `without_projection` sends whole records instead, serialized as the model serializes them (see [Security](security.md#model-attribute-exposure)).

These are the macro's arguments, with what each one is when it is left out:

| Argument | When omitted |
|---|---|
| `model`, `policy` | Never: both are required. |
| `user` | `crate::models::User`, the panel's user model. |
| `input` | None. A struct that derives `halogen::Input`, whose fields are the form's [extra inputs](#extra-inputs), the values that no column holds, as `input = SubscriberInput`. |
| `slug` | The model's name in the plural and in kebab case, as `categories` or `agenda-items`. It is the resource's segment of the URL. |
| `model_label`, `plural_model_label`, `navigation_label` | Derived from the model's name: "category", "categories" and "Categories". |
| `navigation_icon` | None. One of the [Lucide icons](https://lucide.dev/icons), as `Icon::Folder`. |
| `navigation_group` | None. The sidebar group of the resource's item: a value of the panel's own type of groups, which `halogen::HasLabel` names, as `Desk::Newsroom` (see [Navigation](panel.md#navigation)). |
| `navigation_sort` | None. The item's place in its group, lowest first. Items without one follow, in the order that the panel registers them. |
| `navigation` | `true`. With `navigation = false`, the sidebar leaves the resource out, and its pages stay reachable by their URLs. |
| `max_content_width` | The panel's [content width](panel.md#layout). A `halogen::Width` for the resource's pages: `max_content_width = Width::Full` gives The Forge's posts, its widest list, the whole width of the window. |
| `record_title_attribute` | None. The column that names a record in titles, toasts and the command palette's recently opened records, and that attaching and associating search by, as `Post::title`. |
| `view` | `false`. `view = true` has the policy's `view` authorize the View page rather than its `update` (see [The View page](#the-view-page)). |
| `version` | `updated_at`. An integer column that counts the record's saves, such as `version = Post::lock_version` (see [Stale saves](#stale-saves)). |
| `database_transactions` | What the panel's [`database_transactions()`](#transactions-and-write-events) says. `true` or `false` decides for this resource alone. |
| `autosave` | None. A `std::time::Duration`, as `autosave = Duration::from_secs(5)`: once the user stops changing the form for that long, the edit page saves it (see [Saving the form](#saving-the-form)). |
| `without_sticky_form_actions` | Off. Puts the create and edit forms' buttons under the form, rather than in a bar along the bottom of the window. |
| `without_projection`, `without_version_check` | Off. Both opt out of a protection, as [Security](security.md) describes. |

The block must declare `form` and `table`, and may add any of these functions:

| Function | What it declares |
|---|---|
| `form(form: Form<M>) -> Form<M>` | The [fields](fields.md) and layouts of the create and edit pages. |
| `table(table: Table<M>) -> Table<M>` | The [columns](columns.md), [filters](filters.md), tabs and pagination of the list. |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The [entries](entries.md) that the View page shows in place of the read-only form. |
| `query(query: Builder<M>, user: &User) -> Builder<M>` | The records that the user may reach (see [Scoping the records](#scoping-the-records)). |
| `rules(user: &User, record: Option<&M>) -> Rules<M>` | Rules beside the fields' own, which may depend on the user and the record (see [Rules that need the user](#rules-that-need-the-user)). |
| `form_locked(record: &M, user: &User) -> Option<String>` | The reason why the record's form is locked, or `None` (see [Locking the form](#locking-the-form)). |
| `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` | The [hooks](#hooks) that run before and after a write. |
| `mutate_before_create`, `mutate_before_save`, `mutate_before_fill` | [Changes to the form's data](#changing-the-forms-data), before a write and before a page shows a record. |
| `create_page_redirect`, `edit_page_redirect` | The pages that the create and edit pages go to once they save (see [After a save](#after-a-save)). |
| `created_notification`, `saved_notification` | The toasts of a create and of a save (see [After a save](#after-a-save)). |
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | The [actions](actions.md#record-actions) of each row of the list. |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The table's toolbar, with the [bulk actions](actions.md#bulk-actions) on the selected rows and the actions that run on no record. |
| `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` | The header's actions on the list, the create page, the edit page and the View page, each as an `Actions<Self>` (see [Listing a resource's actions](actions.md#listing-a-resources-actions)). |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The [relation managers](#relation-managers) of the edit and View pages, in a section under the record or in tabs. |
| `header_widgets(widgets: Widgets<User>) -> Widgets<User>`, `footer_widgets` | The [widgets](panel.md#placement-and-loading) above and below the list and the record's edit and View pages. Each shows on all three, unless `on(WidgetPage::Index)`, `Edit` or `View` places it on some of them alone, as The Forge's weekly chart of posts heads the list and leaves a post's own pages to the post. |
| `navigation_badge(user: &User) -> laravel::Result<Option<Badge>>` | The badge on the sidebar's item (see [Labels, URLs and navigation](#labels-urls-and-navigation)). |
| `export`, `import` | The [export and the import](#exports-and-imports) of the list. |
| `#[filter("name")]` methods | What a [`QueryFilter`](filters.md#query-filters) of that name does to the query. |

Only the functions that may query the database can be `async`: the hooks, the changes to the form's data, `form_locked` and `navigation_badge`. The rest describe the resource without running anything.

A page whose actions the resource leaves unlisted gets the defaults. Each row's menu holds Edit and Delete, and the toolbar a bulk delete that asks the policy's `delete` of every selected record. The list's header holds the import and the export that the resource configures, the edit page's header holds View and Delete, the View page's header holds Edit, and the create page's header is empty.

## Authorization

A resource asks its policy before each read and each write. It calls the policy's methods directly, so a policy without one of them is a compile error that names the missing method:

| Method | What it authorizes |
|---|---|
| `view_any(user)` | The list and its item in the sidebar, with the list's endpoints, such as the search and the filters' options. |
| `create(user)` | The create page, and the write it sends. |
| `update(user, record)` | The edit page and the write it sends, and the View page too unless the resource sets `view = true`. |
| `view(user, record)` | The View page, when the resource sets `view = true`. |
| `delete(user, record)` | A delete, and every record of a bulk delete. |

Two methods are optional, and the resource asks them only when it configures an export or an import: `export(user)` and `import(user)` (see [Who may export and import](#who-may-export-and-import)). A policy without them builds, and the resource falls back on `view_any` and `create`.

A method returns a `bool` or a `laravel::auth::Access`, and the pages act on the answer. A user whom `create` refuses has no "New category" button, a row offers no Edit or Delete to a user whom `update` or `delete` refuses for its record, and a refused write returns to the form with the `Access::deny` message in a toast. The list carries the abilities that the policy grants for each row, so the browser never guesses them.

Other checks sit beside the policy:

- each [action](actions.md) authorizes itself in its required `authorize` method;
- [fields](fields.md#who-sees-and-changes-a-field) answer to policy methods through `visible_to` and `editable_by`, and [entries](entries.md#who-sees-an-entry) through `visible_to`;
- `Table::read_only_when(PostPolicy::read_only)` leaves the list without any action or selection for the users whom that method allows, and the server refuses their runs of the list's actions (see [Read-only tables](columns.md#read-only-tables));
- a resource can lock a record's form while the record is in a state that mustn't change (see [Locking the form](#locking-the-form)).

A resource's policy also guards its records when another resource's form creates or edits one in place. A relationship select's [`create_option_form()` and `edit_option_form()`](fields.md#creating-and-editing-the-related-record-in-place) open the related resource's own form in a modal: its policy's `view_any` and `create` grant the create, its `view_any` and `update` grant the edit of the chosen record, and the save goes through that resource's validation, hooks and events, as on its own pages.

## Scoping the records

`query` narrows every read of a resource to the records that the user may reach: the list and its exports, a row's expansion, the bulk actions, the View and edit pages, the record actions and the writes. Outside the scope a record is a `404`, so whether it exists never shows. The Forge's authors and contributors reach their own posts alone:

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

`query` returns the query without running it, so it isn't `async`. The scope holds wherever the panel reaches the model through a relationship:

- another resource's relationship select or filter offers only the records inside it, and a write that picks one outside it is an error on the field;
- a dashboard's relationship filter offers only the records inside it, as The Forge's Section offers the categories that the user may see;
- the edit modal of a select's `edit_option_form()` finds the chosen record within it;
- a [relationship entry](entries.md#relationships-and-lists) on another resource's View page shows only the records inside it;
- a relation manager's records keep to the scope of the related model's resource;
- an import's relationship column finds the related record within it;
- a widget counts within it through [`Context::scope`](panel.md#widgets).

Your own code, such as a custom page or a [resource action](actions.md#resource-actions), reuses a `pub` scope as `PostResource::query(Post::query(), user)`.

## Labels, URLs and navigation

The model's name gives a resource its labels: `Category` becomes "category" and "categories", the sidebar's "Categories", and the URL `/admin/categories`. The macro's arguments rename it, as The Forge does for its users, who are the magazine's staff:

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

The labels appear wherever the panel names the model: in the page titles, on the "New staff member" button, in the toasts, and in the command palette, which lists the resource's list among the sidebar's pages and, on that list, offers "Create staff member" to a user who may create one.

`navigation_badge` puts a badge, such as a count, on the resource's sidebar item. It may be `async`. The sidebar loads the badges after the page has shown, so a slow count never delays a visit. The Forge's moderators see how many comments wait for them:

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

The panel decides the order of the sidebar's groups and the links it adds to them (see [Navigation](panel.md#navigation)).

## The create and edit pages

The create page, at `/admin/categories/create`, and the edit page, at `/admin/categories/{key}/edit`, both show the resource's form. The form spans the page's content width, which is the resource's `max_content_width` or else the panel's, and draws no card around itself, so its sections are the cards. On the edit page, the [relation managers](#relation-managers) and the [widgets](panel.md#placement-and-loading) placed there sit in the same column as the form, with the same left and right edges.

`form.max_width(Width::FourExtraLarge)` narrows a short form whose fields would otherwise stretch across a wide screen, and the edit page's managers narrow with it, so the column keeps one width from the form down to the last manager. The width is the form's own setting rather than the resource's, so a [schema page's](panel.md#schema-pages) form, such as a settings page, takes the same `max_width`, and every renderer reads it from the form's schema. [The form's width and contents](fields.md#the-forms-width-and-contents) covers the form's grid and its table of contents.

A resource's form also serves other resources' forms. When a relationship select to this resource's model sets [`create_option_form()` or `edit_option_form()`](fields.md#creating-and-editing-the-related-record-in-place), its modal shows this form, as the user may see it, and saves through this resource's policy, rules, hooks and write events (see [Authorization](#authorization)).

## The View page

The View page, at `/admin/categories/{key}`, shows the record without letting it change. Without an `infolist`, the page shows the form, each field as its value under its label: a text as text, a choice as its option's label, a color as its swatch, rendered Markdown and rich content, and a dash for a field without a value, with no hint, placeholder or toolbar. An upload, a repeater, a builder, a slider, a rich editor that stores JSON, and a field with prefix or suffix actions keep their read-only control, since a value alone would lose what they show ([A View page without an infolist](entries.md#a-view-page-without-an-infolist) lists every field). The page keeps the form's width, so a form with a `max_width` reads at the same width on its View page.

A resource that declares `infolist` lays the page out with its [entries](entries.md) instead, across the page's content width, and the page receives only the values that those entries show. An entry's `visible_to` and `visible` leave it, and its value, out of the page for the users or the records they exclude, on the View page and in a View action's modal alike.

The policy's `update` authorizes the View page, unless the resource sets `view = true`, which hands the decision to the policy's `view(user, record)`. A user whom `view` allows and `update` refuses then opens a record's View page from its row, where everyone else opens its edit page.

Edit is the only action in the View page's header, unless `view_header_actions` lists [others](actions.md#listing-a-resources-actions). The Forge's issues put Send there, since the editor reads an issue through before sending it. A record that holds little can open in a modal over the list rather than on its View page, as a category does through its `ViewAction` with `in_modal()`. A venue's View page alone shows the meetups it has held, through a footer widget placed with `on(WidgetPage::View)`.

## Rules that need the user

A field's rules see only its own value, and the policy sees the record as it was before the write. `rules` adds the checks that need the acting user or the record being edited. The Forge's admins manage the staff, and no one may change their own role, so the magazine never ends up without an admin:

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

The second argument of `rules` is the record being edited, or `None` on the create page. Its rules run along with the fields' own, and each error shows under the field that its rule names. `Rules<User>` names the model's typed columns and a `Rule` takes values of its column's type, so a misspelt column or a value of the wrong type fails to compile. `Rule::one_of` and `Rule::not_one_of` take such values, and every other `laravel::validation::Rule` converts into a `Rule`, as in `Rule::from(laravel::validation::Rule::max_length(40))`. A rule on a column that no field of the form writes fails the boot, since no input could ever reach it.

A value that the user never picks, such as a post's author, needs no rule: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes it on the server, whatever the input says (see [Fields](fields.md#who-sees-and-changes-a-field)).

## Records in a tree

A model whose records nest under each other, as The Forge's categories nest under a parent, picks the parent with [`Select::tree`](fields.md#trees) on its own model, as the category form in [Defining a resource](#defining-a-resource) does. With `ignore_record()`, the tree leaves out the record being edited and everything under it, and the server enforces the same rule however the save was sent: it walks up from the chosen parent, through each record's parent, and a walk that reaches the edited record is an error on the field, since the save would put the record under itself.

The walk reads each record whatever the user's query scope, so a parent outside the scope can't hide a loop, and locks each row it reads until the save's transaction ends. A resource whose form holds a tree therefore runs every update in a transaction, whatever its settings. Two editors who move two categories under each other at the same moment can't close a loop between them: a save whose walk reaches a row that the other holds waits until the other's transaction ends, then reads the other's move and finds the loop, or fails.

## Extra inputs

A form sometimes asks for a value that no column of the model holds, such as a password typed a second time, or whether to send an email. Such values are the resource's extra inputs. They are the fields of a struct that derives `halogen::Input`, which the macro's `input` argument names. A form field binds to one of them as it binds to a column, as in `Toggle::new(SubscriberInput::send_confirmation)`, so the field's Rust type decides which fields accept it. The form validates the value with the rest of its input, and the write never stores it.

Once the form is valid, the write decodes the struct and hands it, typed, to each hook that asks for it, as the argument before the user:

- on a create, `mutate_before_create(data, input, user)`, `before_create(input, user)` and `after_create(record, input, user)`;
- on an update, `mutate_before_save(data, record, input, user)`, `before_save(record, input, user)` and `after_save(record, input, user)`.

The Forge's community team adds readers who signed up by phone or at a meetup's desk. Some confirmed their address on the spot and need no confirmation email, so the create form lets the team leave it unsent:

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

Give `#[serde(default)]` to each field of the struct that the form may leave out, because a condition hides it or because it shows on one page only. `send_confirmation` needs it: its toggle shows on the create page alone, and only while the reader is pending. A value that is missing and has no default makes the write a `400`.

The macro checks the hooks against the argument. A hook that asks for the input on a resource without `input` is a compile error that names the argument, and so is a field bound to another struct's input. Nothing stores an extra input, so the edit and View pages show no value for it, and a [write event's](#transactions-and-write-events) changes never list it. An import writes columns, so an import column on an extra input fails the boot, and an imported row's hooks receive each extra input at its `#[serde(default)]` (see [Exports and imports](#exports-and-imports)).

The Forge's staff form asks for a password twice through `StaffInput::password_confirmation`, which the password's `confirmed` rule compares with it (see [Validation](fields.md#validation)).

## Locking the form

Some records must stop changing once they reach a certain state, yet their users still open them. `form_locked(record, user)` gives the reason why the record's form is locked, or `None` while the form may change it. While it gives a reason:

- the edit page shows each field read-only, under a warning that states the reason;
- the form's schema says that it is locked, so the edit page has no Save button, binds neither ⌘S nor Ctrl+S, and never autosaves;
- an update of the record answers `409` with the reason, once the policy has allowed it and before anything is validated or written, so a save sent anyway, such as one from a page opened before the lock, ends in a toast that gives the reason.

The update asks a second time inside its transaction, on the row that it holds locked, so a write that locks the form, such as an issue's send, can't come between the check and the save. That is why a resource with `form_locked` runs every update in a transaction. The Forge sends each issue of its newsletter once, and a sent issue stays as its readers received it:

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

    /// A sent issue stays as its readers received it.
    fn form_locked(issue: &Issue, _user: &User) -> Option<String> {
        (issue.status == IssueStatus::Sent).then(|| "This issue has been sent, so it can't change.".to_owned())
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((TextColumn::new(Issue::subject).searchable(),))
    }
}
# fn main() {}
```

`form_locked` may be `async`, and since it receives the user, a lock can spare an admin. It locks the form and nothing else: the policy still decides who opens the edit page and who deletes the record, and the record's actions run under their own authorization. An [import](#exports-and-imports) row that would update a locked record fails with the reason. A form that locks itself from its own values, with no reason to show, uses [`Form::disabled_when`](fields.md#disabling-the-whole-form), which leaves out the Save button in the same way. A refusal that depends on what the user changed belongs in a [`before_save`](#hooks) hook.

## Hooks

A create or an update goes through these steps, and each hook runs at its own step:

1. The policy authorizes the write. An update then refuses a record whose [form is locked](#locking-the-form), locks the record's row, and compares its [version](#stale-saves).
2. The form's fields and `rules` validate the input, the relationship fields' choices are checked against the related resource's scope and a [tree's](#records-in-a-tree) ancestry, the [extra inputs](#extra-inputs) are decoded, and the uploads are stored.
3. `mutate_before_create(data, user)` or `mutate_before_save(data, record, user)` may [change the form's data](#changing-the-forms-data).
4. `before_create(user)` or `before_save(record, user)` runs, `before_save` with the record as it was before the save.
5. The model's setters write the record, one for each of the form's fields, so the model's own hooks and events run as for any other write, and the relationships that the form edits are synced.
6. Halogen dispatches the write's [event](#transactions-and-write-events).
7. `after_create(record, user)` or `after_save(record, user)` runs on the saved record.

On a resource with `input`, the hooks of steps 3, 4 and 7 may also take the extra inputs, just before the user. A delete runs `before_delete(record, user)`, deletes the record, dispatches its event, and runs `after_delete(record, user)` with a copy of the record as it was. A bulk delete does the same for each of its records.

Every hook returns `laravel::Result<()>` and may be `async`. An error stops the write, and rolls it back inside a [transaction](#transactions-and-write-events). A client error, such as `laravel::abort_with(409, "..")`, sends the user back to the form with its message in a danger toast and their input still in place. A bulk delete skips each record whose `before_delete` fails, and its toast counts the records it skipped.

A `before_*` hook is the place to refuse a write, and an `after_*` hook the place for work that needs the saved record. The Forge caps a writer's drafts, keeps a published post out of its writer's hands, deletes a post's licensed cover with the post, and keeps any member of staff who still writes posts:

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

The Forge's posts use `after_save` as well, to check that the slug that the model derives from the title is free, and to start reindexing the post.

## Changing the form's data

Three hooks rework the form's values as a whole. Each receives a `&mut halogen::form::FormData<M>`, which reads and writes the values by typed column:

- `mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` run once the input is valid and before the model's setters take it, so they change what the create or the update writes. On a resource with `input`, both may take the [extra inputs](#extra-inputs) before the user.
- `mutate_before_fill(data, record, user)` runs before the edit and View pages show a record, and changes the values that the pages start from, so the user sees the change and a save writes it.

`data.get(Post::title)` is `None` when the form holds no value for the column, and `data.set(Post::title, "..")` takes a value of the column's type. A write takes the form's columns and no others, so a value set on a column without a field is dropped. Each of these hooks returns `laravel::Result<()>` and may be `async`, and its error stops the write as any [hook's](#hooks) does. The Forge dates a post that an editor publishes without a date, and opens a post that has no reading time with an estimate from its word count:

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

A value that depends only on who creates the record needs no hook, since [`Hidden::fill_on_create`](fields.md#who-sees-and-changes-a-field) sets it on its field. A change to one field's value, such as an address stored lowercased, belongs on that field (see [Derived and transformed values](fields.md#derived-and-transformed-values)).

## Saving the form

The create and edit forms keep their buttons in a bar along the bottom of the window while the form runs past it: Create or Save changes, and Cancel. A long form therefore saves from wherever the user is in it, and once a value changes, the bar says "Unsaved changes". ⌘S, or Ctrl+S, saves from inside any field, as the first button does, and the shortcut sheet that `?` opens lists it; the panel won't boot when a header action of the create or edit page binds the same keys. While a save is on its way, its button shows a spinner and can't send the form a second time (see [Validation](fields.md#validation)).

`without_sticky_form_actions` puts the buttons under the form. A form with a [wizard](fields.md#wizards) shows its buttons in the wizard's steps, with Create or Save on the last step only, and has neither the bar nor the shortcut. A [section that saves alone](fields.md#saving-a-section-alone) adds its own Save button under its fields on the edit page. A [locked form](#locking-the-form) offers no save at all.

What the user types stays with the form until it is saved:

- A panel with [`unsaved_changes_alerts()`](panel.md#requests-and-writes) asks before the user leaves a form with unsaved changes, through a link, by closing the tab or by reloading it.
- The form keeps its unsaved values in the page's entry of the browser's history, encrypted by the panel's [history encryption](security.md#history-encryption). Coming back to the page through the history restores them, under a bar that offers to discard them, while a reload starts the form afresh. A password and a file upload are never kept, and the kept values are dropped once the form saves, or when the record's version has changed in the meantime.
- A save that the network fails leaves the form untouched, says "Not saved, you're offline" with a Retry button, and goes through once the browser is back online. The record's version keeps that save from overwriting a later one.

`autosave` makes the edit page save on its own once the user has stopped changing the form for the delay it gives. The Forge's writers draft long posts that a closed tab must never lose, so a post's edit page saves five seconds after they stop typing:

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

An autosave saves the whole form under the policy's `update`, the form's validation, the hooks and the [version check](#stale-saves), so it writes nothing that the Save button wouldn't. Each pause makes one save of every change since the last, never one per keystroke, and that save dispatches a single `RecordUpdated` when it changes a column and none when it changes nothing. It shows no toast and leaves the page's scroll where it was. The bar says "Saving…", then "Saved", or "Not saved" when the input is invalid, a hook refuses the save or the network fails, and the form's errors show under their fields as a save's do.

After a failed autosave, the next one waits for the user's next change. What the user types while an autosave runs stays in the form, unsaved, until the next one. An autosave that another save overtook opens the conflict dialog, as a save does. A test autosaves as the edit page does with `app.halogen().autosave::<PostResource>(post.id, data)`, which returns to the edit page and shows no toast.

## After a save

A saved create opens the record it created, and a saved edit stays on its record, so both end on the record's edit page. `Panel::resource_create_page_redirect` and `resource_edit_page_redirect` pick another page for every resource of the panel: `RedirectPage::Index`, `Edit` or `View`. When the user may not open the record page that they pick, the save goes to the first page of the edit page, the View page and the list that the user may open. "Create & create another" returns to an empty create page, and a [section that saves alone](fields.md#saving-a-section-alone) and an [autosave](#saving-the-form) stay on the edit page.

`create_page_redirect(record)` and `edit_page_redirect(record)` pick the page for one resource. They return a `ResourcePage` typed by the model's route key. The Forge's community team adds readers from support requests one after another, so a created subscriber returns the team to the list:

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

A save's toast names the model and the record: "Post created" or "Post saved" as its title, the record's `record_title_attribute` as its body, and a View action that opens the record when the user may view it. The titles come from the panel's catalog, under the messages `resources.notifications.created` and `resources.notifications.saved` (see [Languages](panel.md#languages)).

`created_notification(record)` and `saved_notification(record)` replace that toast with a `halogen::Notification` of their own, or with no toast when they return `None`. At The Forge, whoever saves a published post learns that readers see the change straight away:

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

Redirects and toasts are plain functions of the saved record, so neither is `async`. An autosave has neither, since the form's bar already says that it saved. A [relation manager](#relation-managers) saves in a modal without leaving its page, so it declares the toasts but not the redirects. [Testing](testing.md#notifications-and-denied-writes) shows how to assert on a save's toast and on the page it leads to.

## Stale saves

Two people who edit the same record never silently overwrite each other's work. The edit page's record carries a version, and the save sends it back. The update locks the record's row and compares the versions, and when another save changed the record in between, it writes nothing. The edit page then takes the record's current values into the form and asks, for each field that both sides changed, which value to keep. A section that saves alone and an autosave send the version too, and so does the run of an action that [requires the version](actions.md#the-record-as-the-user-saw-it), such as The Forge's Publish, which refuses a post that changed after the editor opened it.

The version is, by preference, an integer column that `version = Post::lock_version` names and that each save increments; then the model's `updated_at`; and last a hash of the edit page's record, which misses changes to the columns that the form doesn't show. `updated_at` can miss two saves within the same second, which a counter catches, so The Forge's posts, which a writer and an editor work on together, count their saves. `without_version_check` turns the check off for a resource, and with it the version of its actions.

An update that carries a version always runs in a transaction, so the row stays locked until the write ends and the check holds on every database. SQLite has no row locks, so each of the panel's write transactions takes the database's write lock before it reads: of two saves at the same moment, one waits for the other, and the second finds the record changed rather than failing as busy.

## Transactions and write events

`Panel::database_transactions()` runs each of the panel's writes in a database transaction on the model's connection, together with its hooks, its relationship syncs and the `at_dispatch` listeners of its write event, so an error anywhere rolls the whole write back. A resource decides for itself with `database_transactions = false` or `true`. Some writes run in a transaction whatever the settings:

- a save that syncs a `#[belongs_to_many]` field or writes a has-many repeater's records;
- an update that carries a [version](#stale-saves);
- every update of a resource with [`form_locked`](#locking-the-form), or whose form holds a [tree](#records-in-a-tree).

A [resource action](actions.md#resource-actions) runs on no record, so it opens a transaction of its own when its writes need one. The Forge's subscribers opt out with `database_transactions = false`, because their `after_create` mails the double opt-in link, which mustn't wait on a transaction; their resource is the sample of [Extra inputs](#extra-inputs).

Each write dispatches one of the events of `halogen::events`: `RecordCreated`, `RecordUpdated` or `RecordDeleted` for a create, an update or a delete, `ActionRan` for an action's run on a record, and a `BulkActionRan` for each record that a bulk action ran on. An event holds the panel's path, the resource's slug, the record's key and the acting user's key, and the changes to the form's columns, each with its value before and after; `event.change("title")` picks out one field's change. An update that changes nothing dispatches nothing. A secret reads `[redacted]`: a `PasswordHash` or `Encrypted` column's value, or one that the model doesn't serialize. An extra input is not a column, so the changes never list it.

A listener marked `at_dispatch` runs inside the write's transaction, so what it stores commits or rolls back with the write. The Forge's audit log is such a listener:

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

Every other listener runs once the transaction has committed. A job that a hook dispatches learns who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `PANEL`. [Testing](testing.md#write-events) shows how to assert on the events.

## Relation managers

A relation manager lists a record's related records, such as a post's tags, in a table on the record's edit and View pages. The generator writes one from the relation:

```shell
laravel make:halogen-relation-manager Post tags --generate
```

It reads `Post`'s `tags` relation, writes `TagsRelationManager`, with a form and a table of `Tag`, to `src/admin/relation_managers/tags.rs`, and adds it to `PostResource`. The Forge's manager creates tags and attaches existing ones, which editors know by their handle as often as by their name. It detaches tags one at a time, or several at once when a post is retagged, and the tags themselves remain:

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

`managers.add` compiles only with a manager of the resource's own model. The panel needs a resource of the related model too, because the manager reads through it: the table lists the post's tags that the tags resource gives the user, under that resource's `query` scope and policy, and the related policy's `view_any` decides whether the manager shows at all. Everything else follows the owner's authorization. A manager writes on the edit page, which the owner's `update` authorizes, and attaches to the post each tag that it creates there. On the View page it only shows its records: its rows keep their `ViewAction` alone, and its header and toolbar are empty.

The managers sit in the record's column, edge to edge with the form or the infolist above them, so a form's [`max_width`](#the-create-and-edit-pages) narrows them too.

### A manager's actions

Three functions list a manager's actions, each typed by the manager just as a resource's lists are typed by the resource:

| Function | What it takes | Without it |
|---|---|---|
| `header_actions(actions: HeaderActions<Self>)` | `CreateAction`, `AttachAction` and `AssociateAction` | New |
| `record_actions(actions: Actions<Self>)` | `EditAction`, `ViewAction`, `DeleteAction`, `DetachAction`, `DissociateAction` and the host's own [actions](actions.md#record-actions) | Edit and Delete |
| `toolbar_actions(actions: BulkActions<Self>)` | `DeleteBulkAction`, `DetachBulkAction`, `DissociateBulkAction` and the host's own [bulk actions](actions.md#bulk-actions) | Nothing |

Attach and detach compile for a `#[belongs_to_many]` relation alone. Associate and dissociate write the related records' foreign key, named by the macro's `foreign_key = Post::reviewer_id`: that is how The Forge's editors hand a colleague posts to review and later take them back. Dissociating needs a nullable key. The related policy's `update` must allow each edit, attach, detach, associate and dissociate on its record, and each record of a bulk detach or dissociate, while a delete asks the related policy's `delete`.

A host's action runs in a manager's rows once it implements `Action` for the manager. The Forge's `Publish` implements `Action<PostsRelationManager>` beside `Action<PostResource>`, so an editor publishes a writer's draft from the writer's staff record. In a manager, the action runs on the manager's records alone, under its own `authorize` and the related policy's `update`, dispatches its `ActionRan` as on a resource's list, and refreshes the manager's table. An action that [requires the version](actions.md#the-record-as-the-user-saw-it) gets each row's version from the manager's table, so Publish refuses there too a draft that its writer saved after the editor opened the page. A host's bulk action implements `BulkAction` for the manager in the same way.

`ViewAction` opens a record read-only in a modal of the manager's form, as The Forge's reviewers read a draft's title and excerpt from their own staff record.

`add_with` shapes a header action's modal, and what Attach and Associate pick from:

- `slide_over()` opens the modal as a slide-over, and `modal_width(Width::..)` sets its width.
- `preload()` lists the records as soon as the picker opens, rather than once the user types.
- `search_columns([Tag::handle, Tag::name])` searches the columns it lists in place of the manager's `record_title_attribute`.
- `options_scope(|query, user| ..)` narrows what the picker offers, inside the related resource's scope, as The Forge's editors pick reviews among the unpublished posts alone.
- `allow_duplicates()` lets Attach link a record that the owner already has, for a join table that may hold the same pair twice.

Create picks no record, so the panel won't boot when Create sets one of the picker's options. A foreign key holds one owner, so the panel won't boot either when an action other than Attach allows duplicates. A row's action takes its modal's options from its own definition, as it does anywhere: The Forge's community team cancels a meetup in a slide-over from its venue's page, through the `CancelMeetup` action of the venue's meetups manager. The create modal offers "Create & create another" unless the manager's table sets `without_create_another()`.

### Sections, tabs and badges

A record with one manager shows it as a section under its heading, and a record with several shows a tab for each, named in the URL's `relation` query. A manager's heading shares its row with its header's actions. The resource arranges its managers in `relation_managers`:

- `managers.group(RelationGroup::new("Writing").icon(Icon::Newspaper).add::<PostsRelationManager>().add::<ReviewsRelationManager>())` stacks several managers in one tab, each under its own heading and badge, and the group's slug names the tab.
- `managers.combine_with_form_tabs()` makes the record's form, or its infolist on the View page, the first tab, with the managers' tabs after it in one row.
- A tab's tables load the first time the tab shows, unless `managers.add_with::<MeetupsRelationManager>(RelationManager::eager)` sends the manager's table with the page, as a venue's meetups come. A link that names a tab gets that tab's tables with the page.

A manager can give its tab a badge, and decide from the owner record whether the owner has the tab at all:

- `badge(owner)` returns a `laravel::Result<Option<Badge>>` and may be `async`. The page loads the badges after it shows, so a slow count never delays a visit.
- `is_visible(owner)` returns whether the owner has the manager. It decides from the owner record alone, so it isn't `async`, and a hidden manager's endpoints answer `404`.

On The Forge's staff records, a writer's Posts tab counts their posts, and a moderator, who writes none, has no such tab:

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

### What a manager declares

`#[halogen::relation_manager]` requires `relationship`. It takes `user`, the tab's `label` and `icon`, `model_label` and `plural_model_label`, `record_title_attribute`, which Attach and Associate search by unless `search_columns` says otherwise, and `foreign_key`, and five arguments of the resource's macro: `without_projection`, `database_transactions`, `version`, `without_version_check` and `input`.

A manager builds its table with a resource's builders. Its block declares the functions of a resource's that work in a modal on the owner's page, and they behave as a resource's do:

- the hooks and the changes to the form's data;
- the toasts, which say "Created." and "Saved." unless `created_notification` or `saved_notification` says otherwise;
- `#[filter]` methods and `rules`;
- [extra inputs](#extra-inputs), through `input`, which its hooks receive typed;
- [`form_locked`](#locking-the-form), asked of the related record that the update holds locked. The edit modal of a locked record shows its fields read-only under the reason, with nothing to save, and an update of that record answers with the reason.

A manager can't declare what belongs to the related model's resource, and the compile error points to that resource: a `query` scope, an `infolist`, an export, an import and a `navigation_badge`. Nor can it declare what needs pages of its own: `create_page_redirect` and `edit_page_redirect`, since its modal stays on the owner's page, and a page's header actions, such as `index_header_actions`.

## Exports and imports

`fn export` configures the list's export, which downloads the records that the list's search, filters, tab and sort select, or the records selected in the table. `fn import` configures the list's import, which writes records from a CSV file or an Excel workbook. Both are [built-in actions](actions.md#built-in-actions) that the list's header shows, unless the resource places them elsewhere: `add_export()` and `add_import()` put one in `index_header_actions` or `toolbar_actions` (see [Resource actions](actions.md#resource-actions)), and `ExportBulkAction` exports the selection from among the bulk actions. The panel won't boot when a resource places one that it doesn't configure, configures one that it places nowhere, or places one anywhere else.

The Forge's editors send their syndication partners the list with each post's original URL and tags, and import the partners' feeds back. A partner names sections of its own and dates the end of its licence day first, so the import reads that date into the expiry, and files a section that the magazine lacks under News:

```rust
# use app::*;
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{DatePicker, Form, Select, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Post, PostPolicy, Tag};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required().max_length(255),
            TextInput::new(Post::canonical_url).url(),
            TextInput::new(Post::excerpt).max_length(500),
            Select::relationship(Post::category_id, Category::name),
            DatePicker::new(Post::expires_on),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    fn export(action: ExportAction<Post>) -> ExportAction<Post> {
        action.columns((
            ExportColumn::new(Post::canonical_url).label("Original URL"),
            ExportColumn::relationship(Post::tags, Tag::name)
                .label("Tags")
                .separator("; "),
        ))
    }

    /// A partner's feed imported again updates its posts rather than filing them twice.
    fn import(action: ImportAction<Post>) -> ImportAction<Post> {
        action
            .columns([
                ImportColumn::new(Post::title).required_mapping().example("Async traits land"),
                ImportColumn::new(Post::canonical_url)
                    .label("Original URL")
                    .required_mapping()
                    .example("https://partner.example/async-traits"),
                ImportColumn::new(Post::excerpt),
                ImportColumn::relationship(Post::category_id, Category::name)
                    .label("Category")
                    .fallback("News"),
                ImportColumn::new(Post::expires_on)
                    .label("Licence ends")
                    .cast(day_first)
                    .example("31/12/2026"),
            ])
            .resolve_record(Post::canonical_url)
    }
}

/// A partner's `31/12/2026`, day first, as the `2026-12-31` that a date field reads. Any other text
/// is left for the field to refuse.
fn day_first(cell: &str) -> Option<String> {
    match cell.split('/').collect::<Vec<_>>()[..] {
        [day, month, year] => Some(format!("{year}-{month:0>2}-{day:0>2}")),
        _ => Some(cell.to_owned()),
    }
}
# fn main() {}
```

A queued export's or import's files live on the panel's [files disk](panel.md#requests-and-writes), or on the disk that `file_disk("exports")` names on the `ExportAction` or the `ImportAction`. They stay for the panel's `exports_retention`, a week unless set: past it, the link in the user's notification says that the file expired, and the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes it. Formula injection, the caps on an import's file, who may download the files, and which disks may hold them are covered in [Security](security.md#exports-and-imports).

### The export

The export writes the table's columns as the user sees them, with their formatting but without what only a screen shows, such as colors, icons and cut text. An `ExportColumn` of one of them changes how the export writes it, and one of a column that the table doesn't show adds it. `columns` takes a tuple of columns of any types, or an array of columns of one type. A column that the table withholds from the user, because it is hidden or its `visible_when` denies them, stays out of their file.

| `ExportColumn` | What it writes |
|---|---|
| `new(Post::canonical_url)` | The column's value. |
| `relationship(Post::tags, Tag::name)` | The related records' values, a to-many relation's separated by commas, or by `separator("; ")`. |
| `count(Post::comments)`, `sum(..)`, `avg(..)` | An aggregate of the related records, as the table's aggregate columns compute it. |
| `.state(\|post: &Post\| post.word_count())` | What the closure computes from the record. |
| `.format(\|stage: Stage\| stage.to_string())` | Each value as the closure gives it, a list's items one by one. |
| `.label(..)`, `.prefix(..)`, `.suffix(..)`, `.limit(n)` | The header's text, text before or after each cell that isn't empty, and a cell cut to `n` characters. |
| `.without_formula_injection_protection()` | The cells as they are, for a column whose values are all trusted (see [Security](security.md#exports-and-imports)). |

The Export button opens a dialog that says how many records the file holds, and lists the export's columns as checkboxes, checked as the table shows them and unchecked when the table hides them until the user shows them. `without_default_selection()` starts with every column unchecked. `formats([ExportFormat::Xlsx, ExportFormat::Csv])` offers each kind of file in the dialog, the first chosen until the user picks another; the default is CSV alone. The file keeps the export's order of the columns, whatever order the user checks them in.

A CSV export streams as it is written, with no queue worker, up to `max_rows` rows (50,000 by default) within `timeout` (5 minutes). It reads the records 500 at a time in the list's order, with the relations that its columns show, and each batch starts after the last record of the batch before, by the sorted columns and the key. A batch deep in a large list costs what the first one does, and records that sort alike are each written once. A larger list, an export marked `queued()`, and an XLSX workbook, which the `xlsx` feature writes and which is on by default, run over a queue batch instead, and a [database notification](panel.md#database-notifications) gives the user who asked a link to the file. A panel without database notifications fails to boot with an export that may queue, and refuses a streamed export's list above its cap.

`ExportBulkAction`, among the toolbar's bulk actions, opens the same dialog for the selected records, and its file holds them alone, among those that the list's search, filters and tab select. The Forge's community team sends a sponsor the readers who opted into its edition:

```rust
# use app::*;
use halogen::action::{BulkActions, DeleteBulkAction};
use halogen::export::{ExportAction, ExportBulkAction, ExportFormat};
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Subscriber, SubscriberPolicy};

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, record_title_attribute = Subscriber::email)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            TextInput::new(Subscriber::email).email().required().max_length(255),
            TextInput::new(Subscriber::first_name).required().max_length(100),
            TextInput::new(Subscriber::last_name).max_length(100),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email).searchable(),))
    }

    /// The mailing service wants a workbook, and a quick count a CSV file.
    fn export(action: ExportAction<Subscriber>) -> ExportAction<Subscriber> {
        action.formats([ExportFormat::Xlsx, ExportFormat::Csv])
    }

    /// A sponsor's report holds the readers selected for it.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
    }

    /// The meetups' sign-up sheets, from Excel, which name the address in their own words.
    fn import(action: ImportAction<Subscriber>) -> ImportAction<Subscriber> {
        action
            .columns([
                ImportColumn::new(Subscriber::email)
                    .required_mapping()
                    .guess(["E-mail", "Email address"]),
                ImportColumn::new(Subscriber::first_name).required_mapping(),
                ImportColumn::new(Subscriber::last_name).ignore_blank_state(),
            ])
            .resolve_record(Subscriber::email)
    }
}
# fn main() {}
```

`laravel make:halogen-exporter Post` writes `fn export`, with `--generate` for the model's columns that the table doesn't show and `--xlsx` for a workbook.

### The import

The import's dialog takes a CSV file or an Excel workbook and maps its headers to the import's columns. A column reads the header that the user picks, or else the one that matches its label, its name or one of its `guess`es, ignoring case. The dialog reads a CSV file's header row as the server does, and offers its headers for each column with that match already picked; a workbook's headers are matched on the server alone. The panel reads the file during the request:

- a CSV file's cells are separated by the commas, semicolons, tabs or bars that its header holds most, and a file is UTF-8 or UTF-16 by its byte order mark, UTF-8 when it reads as UTF-8, and Windows-1252 otherwise, as Excel saves a CSV file on Windows;
- an Excel workbook, `.xlsx`, reads its first sheet through the `xlsx` feature, a date as `2026-12-07`, a whole number without a trailing `.0` and a formula as its last result;
- `header_offset(n)` skips the `n` rows above the header, such as a sheet's title, and blank rows count for nothing;
- the file is refused with a `422`, before any row is written, at the first cap that it reaches: `max_bytes` (20 MiB), `max_rows` (10,000), 200 columns, 32 KiB in a cell, or, for a workbook, files that unpack to more than ten times `max_bytes`, which the panel reads from the archive's directory before it opens a sheet. The route takes uploads of the largest `max_bytes` of the panel's imports.

Each row goes through the resource's form, as a write from the create or the edit page does:

- the form's rules validate it, and the policy's `create` or `update` authorizes it;
- the query scope bounds the records that it may update, and a [locked form](#locking-the-form) refuses the row that would update its record;
- the hooks, the changes to the form's data and the write events run;
- a row carries no [extra input](#extra-inputs), so its hooks receive each one at its `#[serde(default)]`.

A cell becomes the value that its field sends, as a query string's text does: `"true"` or `"1"` for a boolean, `"5"` for a number, a list's items separated by commas, and a blank cell `null`. An `ImportColumn` shapes how it reads:

| `ImportColumn` | What it does |
|---|---|
| `new(Post::title)` | Writes the column through its form field, which validates it. |
| `relationship(Post::category_id, Category::name)` | Writes the key of the related record whose `name` is the cell, among those of the related resource's scope. A cell that matches none fails its row. |
| `.fallback("News")` | Takes the related record named `"News"` when a relationship column's cell matches none. |
| `.cast(\|cell\| ..)` | Rewrites the cell's text first, as a date written day first. `None` leaves the cell blank. |
| `.separator("\|")` | Splits a list column's cell at another separator than a comma. |
| `.ignore_blank_state()` | Leaves the record's value as it is when the cell is blank, rather than clearing it. |
| `.guess(["E-mail"])` | Maps more headers to the column. |
| `.required_mapping()` | Refuses a file that maps no header to the column. |
| `.sensitive()` | Leaves the column's cells out of the file of the rows that failed. |
| `.example("ann@example.com")` | The value of the column's cell in the example file. |
| `.label(..)` | The column's name in the dialog, which defaults to its form field's label. |

With `resolve_record(Post::canonical_url)`, a row updates the record whose column holds the value that the row's field writes, after its `cast`, or creates one when none does. `update_only()` updates the records that it finds and creates none: a row that finds no record fails. `fill_on_create(Subscriber::source, "import")` sets a column on the records that the import creates, and on no others. The import runs over a queue batch, in chunks of `chunk_size` rows (100), and notifies the user when it finishes, with a CSV of the rows that failed and why. The panel won't boot with an import and without database notifications.

The dialog's "Download example CSV", `GET {panel}/{resource}/import/example`, downloads an example CSV file: a header of the columns' labels, and a row of their examples, each cell kept from running as a formula. `laravel make:halogen-importer Post` writes an `fn import` with a column for each of the form's fields.

### Who may export and import

The policy's optional `export(user)` and `import(user)` decide who may export and import a resource's records. The resource asks them through `halogen::ResourceAbility::Export` and `ResourceAbility::Import`, and falls back on the policy's other methods when one is missing:

| Ability | What it needs |
|---|---|
| `Export` | `view_any`, then the policy's `export`, which allows when the policy has none. |
| `Import` | The policy's `import`, or without one `create`, or `view_any` for an import that is `update_only()`. |

The list leaves out the Export and Import buttons, and `ExportBulkAction`, for a user whom the ability refuses. The panel asks it again when an export or an import starts, before a download, in every job, and for the file of an import's failed rows and the example file. At The Forge, the readers' addresses leave the panel through the community team alone:

```rust
# use app::*;
use laravel::auth::Access;

use crate::models::{Role, User};

pub struct SubscriberPolicy;

impl SubscriberPolicy {
    /// The mailing list leaves the panel for the mailing service and the sponsors alone, which the
    /// admins and the moderators deal with.
    pub fn export(user: &User) -> Access {
        match user.role {
            Role::Admin | Role::Moderator => Access::allow(),
            _ => Access::deny("Only admins and moderators export the mailing list."),
        }
    }
}
# fn main() {}
```

## Linking to a resource's pages

`PostResource::url(ResourcePage::Edit(&post.id))` returns the absolute URL of one of the resource's pages, under the panel's path. `ResourcePage::Index`, `Create`, `Edit(&key)` and `View(&key)` name the pages, and the key has the type of the model's route key, so a key of any other type fails to compile. A notification about a post links to its edit page, where its writer and its reviewer work:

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

Where the resource's type is out of reach, the URL comes from the panel's user type and the resource's slug, as `ResourcePage::Edit(&key).url::<User>("posts")`. A link to `PostResource::action_url::<Publish>(&post.id)` opens the list with an action's modal open on a record (see [Linking to an action](actions.md#linking-to-an-action)).

A create page starts its fields from the values in its URL's `fill` query, as in `/admin/comments/create?fill[post_id]=12`, with `fill[tags][]=..` once per item of a list. `create_url_with` builds that URL from typed values. A post's View page offers "Add comment", a [URL action](actions.md#url-actions) that opens the comment form with the post already chosen:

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

A value starts a field only when a create writes that field, the user may see and change it, and its column takes the value. The page ignores every other value: one for a field hidden from the user or locked by `editable_by`, for a [`fill_on_create`](fields.md#who-sees-and-changes-a-field) column, for an [extra input](#extra-inputs) or for an unknown name, and one that its column doesn't take. The values only set where the form starts, so the save validates and authorizes them like anything else the user types.

## How a request goes through Halogen

Most surprises make sense once you follow a request's path:

1. The panel's own middleware stack takes the request, with its cookies, session, CSRF protection and Inertia; your `web` middleware never sees it.
2. `Authenticate` sends a guest to the panel's login page, and answers `403` to a logged-in user whom the panel's access rule refuses. For a user whom it lets in, it hands the panel's [form defaults](panel.md#form-defaults) to the forms that the request builds.
3. The resource's handler consults the policy and looks the record up within the resource's `query` scope.
4. A write refuses a record whose form is locked, validates its input against the form's fields and your `rules`, checks its relationship choices, applies the changes to the form's data, runs the `before_*` hook, calls the model's setter for each field that the page shows and the user may change, dispatches its write event and runs the `after_*` hook. It then redirects, with its toast, to the page that [After a save](#after-a-save) picks.
5. The response is an Inertia page whose props, typed in Rust, hold the resource's schema with its `v` version, and the records, each cut down to what the page shows. The [renderer](renderers.md) that the panel chooses draws the page from those props: with `.renderer::<React>()`, the React bundle that the `halogen-react` crate embeds and that the panel serves at `/vendor/halogen-react/`. The browser keeps the page encrypted in its history, so it can't be restored after a logout (see [Security](security.md#history-encryption)).
