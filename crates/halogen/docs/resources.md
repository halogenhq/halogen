# Resources

- [Introduction](#introduction)
- [The model](#the-model)
- [Defining a resource](#defining-a-resource)
- [Authorization](#authorization)
- [Scoping the records](#scoping-the-records)
- [Tenants](#tenants)
  - [Every read and write](#every-read-and-write)
  - [What the boot checks](#what-the-boot-checks)
  - [Shared records and the host's queries](#shared-records-and-the-hosts-queries)
  - [The tenant's subscription](#the-tenants-subscription)
- [Labels, URLs and navigation](#labels-urls-and-navigation)
  - [The panel's own paths](#the-panels-own-paths)
  - [A resource in a cluster](#a-resource-in-a-cluster)
- [Global search](#global-search)
- [A resource's pages](#a-resources-pages)
  - [The list](#the-list)
  - [The create and edit pages](#the-create-and-edit-pages)
  - [The View page](#the-view-page)
  - [Titles and headings](#titles-and-headings)
  - [Simple resources](#simple-resources)
- [Relation managers](#relation-managers)
  - [A manager's actions](#a-managers-actions)
  - [Sections, tabs and badges](#sections-tabs-and-badges)
  - [What a manager declares](#what-a-manager-declares)
- [A record's pages](#a-records-pages)
  - [Record pages](#record-pages)
  - [Relation pages](#relation-pages)
- [Nested resources](#nested-resources)
- [Widgets on a resource's pages](#widgets-on-a-resources-pages)
- [Rules that need the user](#rules-that-need-the-user)
- [Records in a tree](#records-in-a-tree)
- [Extra inputs](#extra-inputs)
- [Locking the form](#locking-the-form)
- [Hooks](#hooks)
- [Changing the form's data](#changing-the-forms-data)
- [Replacing the write](#replacing-the-write)
  - [One action's write](#one-actions-write)
- [Saving the form](#saving-the-form)
- [After a save](#after-a-save)
- [Stale saves](#stale-saves)
- [Transactions and write events](#transactions-and-write-events)
- [Soft deletes](#soft-deletes)
- [Exports and imports](#exports-and-imports)
  - [The export](#the-export)
  - [The import](#the-import)
  - [Who may export and import](#who-may-export-and-import)
  - [The files](#the-files)
- [Records from a store](#records-from-a-store)
  - [What a store can do](#what-a-store-can-do)
  - [A resource over a store](#a-resource-over-a-store)
  - [Testing a store](#testing-a-store)
- [Linking to a resource's pages](#linking-to-a-resources-pages)
- [How a request goes through Halogen](#how-a-request-goes-through-halogen)

## Introduction

A resource puts a model in the panel. You write it as an `impl` block under `#[halogen::resource]`. The block's functions return typed builders: the [form](fields.md), the [table](columns.md), the [infolist](entries.md) and the [actions](actions.md). The macro writes the rest from them: the handlers behind the resource's routes, a policy check before every read and write, a typed write through the model's setters, and a struct for each page's props. The builders together make a schema, which the panel's [renderer](renderers.md) draws in the browser, so a resource needs no frontend code of yours.

A resource gives its model a list, a create page, an edit page and a View page. A [simple resource](#simple-resources) creates and edits in a modal over its list instead of on pages of its own. A record that holds a lot can spread over [several pages](#a-records-pages), and records that belong to another record can [nest](#nested-resources) under it, with their own pages below the parent's URL. Records that no model reads, such as the files of a folder, stand on a [record store](#records-from-a-store) instead, with the same pages, policy and write events.

`laravel make:halogen-resource Post` writes a resource, writes a policy too when the model has none, and registers the resource with the panel, as [Your first resource](installation.md#your-first-resource) shows step by step. `--simple` writes a simple resource.

This page follows a resource from its declaration outwards. It starts with who may reach which records, and in a panel with [tenants](#tenants) whose records they are. It goes on to where the resource's pages live and what they show, what happens around each write, how a resource or one of its actions performs the write itself, and what its list exports and imports. It ends with the [record stores](#records-from-a-store) that hold records no model reads, the resources over them and the test that holds a store to its contract. The list's columns, filters and search, the form's fields and the actions each have a page of their own.

## The model

Halogen's builders take a model's columns as typed values: `Category::name`, never the string `"name"`. One line under the model, `halogen::columns!`, generates those values from the model's columns and relations. A field bound to another model's column, or to a column whose type it can't edit, fails to compile. The Forge files its posts under categories, and names a category in its URLs by its slug:

```rust,standalone_crate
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

A column's Rust type decides which fields and table columns may bind to it: a text input to a `String`, a toggle to a `bool`, an optional date and time picker to an `Option<Timestamp>`. A create has to write every column that is neither an `Option` nor `#[default]`, and the [boot check](testing.md#the-boot-check) fails for a form that could leave one of them out, unless the resource [replaces its create](#replacing-the-write). A tenant-owned resource writes the column that holds the tenant itself, so its form leaves that column out (see [Tenants](#tenants)).

The panel looks records up by the model's route key, the slug here, as in `/admin/categories/news`. A key that doesn't parse as the route key's type answers `404`.

## Defining a resource

The Forge's categories nest under each other. A category is a few fields, so its resource is simple: the list creates and edits categories in a modal. The resource declares a form that picks the parent from a tree, a table, and a menu of actions on each row:

```rust,standalone_crate
# use app::*;
use halogen::Icon;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{ColorPicker, Derive, Form, Select, TextInput};
use halogen::table::{ColorColumn, Table, TextColumn};

use crate::admin::navigation::Desk;
use crate::models::{Category, CategoryPolicy};

/// The magazine's sections, in a tree, which the list creates and edits in its modal.
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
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

    /// A category shows little, so its row opens it in a modal rather than on its own page, as its
    /// edit does.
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

From this block the macro declares `pub struct CategoryResource` and implements `halogen::Resource<User>` for it. `.resource::<CategoryResource>()` registers it with the panel. The panel builds the form, the table and the lists of actions once, at registration. If anything in them is wrong, such as an empty label, a slug that another resource or page already holds, or an action placed where it can't run, the panel doesn't boot, and it reports every problem together.

The macro recognizes the block's functions by their names. A name close to one of them, such as `fn rule` beside `rules`, is a compile error that names the function you meant, since a misspelt `query` or `rules` would otherwise drop a scope or a rule without a word. Any other function is the resource's own, for its code to call. The `Resource` implementation is the macro's to write. Its code goes through `halogen::macro_support`, which only Halogen's macros use. Your code implements the traits made for you, such as [`Action`](actions.md) and `HasLabel`.

A page receives only what it shows. Beside the resource, the macro declares a struct for each page's records. It holds the route key, the record's [title](#titles-and-headings), and the table's columns or the form's fields, never a password's value. A column that the resource doesn't show stays on the server, and so does a model field marked `#[serde(skip)]`. `without_projection` sends whole records instead, serialized the way the model serializes them (see [Security](security.md#model-attribute-exposure)).

The macro takes these arguments. Each row says what holds when the argument is left out:

| Argument | When omitted |
|---|---|
| `model`, `policy` | Never: both are required, unless `store` takes the place of `model` (see [A resource over a store](#a-resource-over-a-store)). |
| `user` | `crate::models::User`, the panel's user model. |
| `input` | None. A struct that derives `halogen::Input`, as `input = SubscriberInput`, whose fields are the form's [extra inputs](#extra-inputs): values that no column holds. |
| `slug` | The model's name, plural and in kebab case, as `categories` or `agenda-items`. It is the resource's segment of the URL, and can't be one of [the panel's own paths](#the-panels-own-paths). |
| `model_label`, `plural_model_label`, `navigation_label` | Derived from the model's name: "category", "categories" and "Categories". |
| `navigation_icon` | None. One of the [Lucide icons](https://lucide.dev/icons), as `Icon::Folder`. |
| `navigation_group` | None. The sidebar group of the resource's item, as `Desk::Newsroom`: a value of the panel's own type of groups, which `halogen::HasLabel` names (see [Navigation](panel.md#navigation)). |
| `navigation_sort` | None. The item's place in its group, lowest first. Items without one come after, in the order the panel registers them. |
| `navigation` | `true`. `navigation = false` leaves the resource out of the sidebar, and its pages stay reachable by their URLs. |
| `cluster` | None. A `#[halogen::cluster]` that the resource joins, as `cluster = WebsiteCluster` (see [A resource in a cluster](#a-resource-in-a-cluster)). |
| `simple` | Off. The list creates and edits the records in a modal, and the resource has no create or edit page (see [Simple resources](#simple-resources)). |
| `max_content_width` | The panel's [content width](panel.md#layout). A `halogen::Width` for the resource's pages: The Forge's posts, its widest list, take the whole window with `max_content_width = Width::Full`. |
| `record_title_attribute` | None. The column that names a record in headings, breadcrumbs, toasts and the command palette's recently opened records, and that attaching and associating search, as `Post::title` (see [Titles and headings](#titles-and-headings)). |
| `view` | `false`. `view = true` lets the policy's `view` authorize the View page in place of its `update` (see [The View page](#the-view-page)). |
| `version` | `updated_at`. An integer column that counts the record's saves, as `version = Post::lock_version` (see [Stale saves](#stale-saves)). |
| `soft_deletes` | None. A nullable time column, as `soft_deletes = Comment::deleted_at`, which puts the records that the resource deletes in the trash (see [Soft deletes](#soft-deletes)). |
| `database_transactions` | Whatever the panel's [`database_transactions()`](#transactions-and-write-events) says. `true` or `false` decides for this resource alone. |
| `autosave` | None. A `std::time::Duration`, as `autosave = Duration::from_secs(5)`: the edit page saves once the user has stopped changing the form for that long (see [Saving the form](#saving-the-form)). |
| `without_sticky_form_actions` | Off. Puts the create and edit forms' buttons under the form instead of in a bar along the bottom of the window. |
| `without_projection`, `without_version_check` | Off. Each opts out of a protection that [Security](security.md) describes. `version` and `without_version_check` together fail to compile. |
| `without_activity_log` | Off. Leaves the resource's writes, exports and imports out of the panel's [activity log](activity-log.md#what-the-log-records), with no timeline on its records. |
| `discussions` | Off. Gives each record a discussion on its View and edit pages, under the record's own `discussion` route (see [Discussions](discussions.md#turning-discussions-on)). |
| `globally_searchable_attributes`, `global_search_results_limit`, `global_search_sort`, `split_global_search_terms` | None. The resource's records in the panel's [global search](#global-search). |
| `parent`, `parent_relationship` | None. Both together nest the resource under another resource's records, as `parent = MeetupResource, parent_relationship = AgendaItem::meetup` (see [Nested resources](#nested-resources)). |
| `tenant`, `tenant_ownership_relationship` | None. Both together give each record to a tenant, as `tenant = Publication, tenant_ownership_relationship = Issue::publication_id`. A panel with tenants requires them, or `without_tenant_scope` (see [Tenants](#tenants)). |
| `without_tenant_scope` | Off. Shares the records between every tenant of a panel with tenants. Beside `tenant`, it fails to compile. |
| `requires_tenant_subscription` | The panel's `requires_tenant_subscription()`. `true` or `false` decides for the resource's pages whether the tenant needs its subscription (see [The tenant's subscription](#the-tenants-subscription)). |

The block must declare `form` and `table`. It may declare any of these functions besides:

| Function | What it declares |
|---|---|
| `form(form: Form<M>) -> Form<M>` | The [fields](fields.md) and layouts of the create and edit pages, or of a simple resource's modal. |
| `table(table: Table<M>) -> Table<M>` | The list's [columns](columns.md), [filters](filters.md), search, tabs and pagination. |
| `infolist(infolist: Infolist<M>) -> Infolist<M>` | The [entries](entries.md) that the View page shows in place of the read-only form. |
| `query(query: Builder<M>, user: &User) -> Builder<M>` | The records that the user may reach (see [Scoping the records](#scoping-the-records)). |
| `rules(user: &User, record: Option<&M>) -> Rules<M>` | Rules besides the fields' own, which may depend on the user and the record (see [Rules that need the user](#rules-that-need-the-user)). |
| `form_locked(record: &M, user: &User) -> Option<String>` | Why the record's form is locked, or `None` (see [Locking the form](#locking-the-form)). |
| `before_create`, `after_create`, `before_save`, `after_save`, `before_delete`, `after_delete` | The [hooks](#hooks) around a write. |
| `mutate_before_create`, `mutate_before_save`, `mutate_before_fill` | [Changes to the form's data](#changing-the-forms-data) before a write, and before a page shows a record. |
| `create_using`, `save_using`, `delete_using` | The write itself, in place of the model's insert, update and delete (see [Replacing the write](#replacing-the-write)). |
| `create_page_redirect`, `edit_page_redirect` | Where the create and edit pages go once they save (see [After a save](#after-a-save)). |
| `created_notification`, `saved_notification` | The toasts of a create and of a save (see [After a save](#after-a-save)). |
| `record_actions(actions: Actions<Self>) -> Actions<Self>` | The [actions](actions.md#record-actions) on each row of the list. |
| `toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>` | The table's toolbar: the [bulk actions](actions.md#bulk-actions) on the selected rows, and the actions that run on no record. |
| `index_header_actions`, `create_header_actions`, `edit_header_actions`, `view_header_actions` | The header's actions on the list, the create page, the edit page and the View page, each an `Actions<Self>` (see [Listing a resource's actions](actions.md#listing-a-resources-actions)). |
| `relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self>` | The [relation managers](#relation-managers) of the edit and View pages, in a section under the record or in tabs. |
| `record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>` | The record's pages, which each of them lists beside its content (see [A record's pages](#a-records-pages)). |
| `header_widgets(widgets: Widgets<User>) -> Widgets<User>`, `footer_widgets` | The widgets above and below the list and the records' edit and View pages (see [Widgets on a resource's pages](#widgets-on-a-resources-pages)). |
| `navigation_badge(user: &User) -> laravel::Result<Option<Badge>>` | The badge on the resource's sidebar item (see [Labels, URLs and navigation](#labels-urls-and-navigation)). |
| `export`, `import` | The list's [export and import](#exports-and-imports). |
| `#[filter("name")]` methods | What the [`QueryFilter`](filters.md#query-filters) of that name does to the query. |

Only the functions that may query the database can be `async`: the hooks, the changes to the form's data, the replaced writes, `form_locked` and `navigation_badge`. The others describe the resource and run nothing.

A page whose actions the resource doesn't list gets the defaults:

- each row's menu holds Edit and Delete;
- the selection bar holds a bulk delete, which asks the policy's `delete` of every selected record;
- the list's header holds the import and the export that the resource configures;
- the edit page's header holds View and Delete, and the View page's header holds Edit;
- the create page's header stays empty.

## Authorization

A resource asks its policy before every read and every write. It calls the policy's methods directly, so a policy that lacks a required one is a compile error that names it:

| Method | What it authorizes |
|---|---|
| `view_any(user)` | The list and the resource's sidebar item, with the list's endpoints, such as the search and the filters' options. |
| `create(user)` | The create page, or a simple resource's create modal, and the write it sends. |
| `update(user, record)` | The edit page, or a simple resource's edit modal, and the write it sends. It also authorizes the View page unless the resource sets `view = true`. |
| `view(user, record)` | The View page, when the resource sets `view = true`. |
| `delete(user, record)` | A delete, and each record of a bulk delete. |
| `restore(user, record)`, `force_delete(user, record)` | Taking a record out of the trash, and deleting it for good, when the resource sets [`soft_deletes`](#soft-deletes). |
| `export(user)`, optional | The list's export and `ExportBulkAction`, when the resource configures an export. |
| `import(user)`, optional | The list's import, when the resource configures one. |

A policy without `export` or `import` still builds: the resource falls back on `view_any` and `create`, as [Who may export and import](#who-may-export-and-import) details.

Each method returns a `bool`, a `laravel::auth::Access` or a `laravel::Result` of either, and may be `async`, as a check that reads the database is; the pages follow the answer. A user whom `create` refuses sees no "New category" button. A row offers no Edit or Delete to a user whom `update` or `delete` refuses for its record. A refused write returns to the form with the `Access::deny` message in a toast. The list carries the abilities that the policy grants on each row, so the browser never guesses them.

The policy decides what a user may do with the records that reach it. Which records reach it at all is the [scope's](#scoping-the-records) decision, and in a panel with tenants the [tenant's](#tenants) before it, so a policy never sees a record of a tenant that the request isn't under.

Other checks stand beside the policy:

- every [action](actions.md) authorizes itself in its required `authorize` method, and the actions that change who may do what can ask the user to [confirm it's them](actions.md#requiring-a-password-confirmation) as well;
- `visible_to` and `editable_by` tie a [field](fields.md#who-sees-and-changes-a-field) to policy methods, and `visible_to` does the same for an [entry](entries.md#who-sees-an-entry);
- `Table::read_only_when(PostPolicy::read_only)` gives the users whom that method allows a list with no actions and no selection, and the server refuses their runs of the list's actions (see [Read-only tables](columns.md#read-only-tables));
- a resource can lock a record's form while the record is in a state that mustn't change (see [Locking the form](#locking-the-form)).

A resource's policy keeps guarding its records when another resource's form creates or edits one of them in place. The [`create_option_form()` and `edit_option_form()`](fields.md#creating-and-editing-the-related-record-in-place) of a relationship select open the related resource's own form in a modal. That resource's `view_any` and `create` grant the create, and its `view_any` and `update` grant the edit of the chosen record. The save runs through its validation, hooks and events, exactly as on its own pages.

## Scoping the records

`query` narrows every read of a resource to the records that the user may reach: the list and its exports, a row's expansion, the bulk actions, the View and edit pages, the record's other pages, the record actions and the writes. A record outside the scope is a `404`, so the user can't even learn that it exists. In a panel with tenants, the query that `query` receives already holds the request's [tenant's](#tenants) records alone, so the hook narrows them further and never widens them. The Forge's authors and contributors reach only their own posts:

```rust,standalone_crate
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

`query` builds the query without running it, which is why it isn't `async`. The scope also holds wherever the panel reaches the model through a relationship:

- another resource's relationship select or filter offers only the records inside it, and a write that picks one outside it fails on the field;
- a dashboard's relationship filter offers only the records inside it, so The Forge's Section filter lists the categories that the user may see;
- the edit modal of a select's `edit_option_form()` looks the chosen record up within it;
- another resource's View page lists, in a [relationship entry](entries.md#relationships-and-lists), only the records inside it;
- a relation manager keeps its records to the scope of the related model's resource;
- a [nested resource](#nested-resources) finds its parent record within the parent resource's scope;
- an import's relationship column looks the related record up within it;
- a widget that narrows its query with [`Context::scope`](panel.md#widgets) counts only the records inside it.

A `pub` scope serves your own code too, such as a custom page or a [resource action](actions.md#resource-actions): `PostResource::query(Post::query(), user)` gives the posts that the user may reach through the hook alone. `PostResource::scoped_query(&user)?` gives the records that the resource's list starts from: the request's tenant's in a panel with tenants, within the `query` scope, and outside the [trash](#soft-deletes). A navigation badge or a widget counts with it, as [Labels, URLs and navigation](#labels-urls-and-navigation) shows.

## Tenants

In a panel with [tenants](panel.md#tenancy), as The Forge's staff panel is with the publisher's two titles, The Forge and The Anvil, every resource says whose its records are. It says one of two things:

- **The records are a tenant's.** `tenant` names the tenants' model, and `tenant_ownership_relationship` what holds a record's tenant. The resource keeps every read and write to the request's tenant.
- **Every tenant shares them.** `without_tenant_scope` shares the records between the tenants, as Filament's `$isScopedToTenant = false`. The resource reaches what its `query` reaches, under whichever tenant (see [Shared records and the host's queries](#shared-records-and-the-hosts-queries)).

The panel doesn't boot while one of its resources says neither, so a resource added to a panel with tenants never shows one tenant's records to another by omission. A [resource over a record store](#a-resource-over-a-store) says neither and passes the check: its store reads the tenant itself.

What holds a record's tenant is one of three things of the resource's model, each typed:

| `tenant_ownership_relationship` | What it is | What the resource does |
|---|---|---|
| `Issue::publication_id` | A column whose type is the tenant's key, never an `Option`, so every record has an owner | Keeps the records whose column holds the request's tenant's key, and writes that key into each record it creates, whatever the input says |
| `Comment::post` | A `#[belongs_to]` relation to a parent record that a tenant owns | Keeps the records whose parent the request's tenant owns, by the condition of the parent's own tenant-owned resource |
| `Sponsor::publications` | A `#[belongs_to_many]` relation to the tenants, whose join table holds no columns of its own | Keeps the records that the join table links to the request's tenant, and links each record it creates to that tenant |

A column of another type, such as an `Option<i64>`, and a `#[belongs_to_many]` relation to another model than the tenants' fail to compile, with a message that names what the resource takes. So does `tenant` without `tenant_ownership_relationship`, or beside `without_tenant_scope`.

Each of The Forge's titles numbers its own newsletter issues, and a reader's comment belongs to the title of the post it answers:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, Select, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Comment, CommentPolicy, Issue, IssuePolicy, Post, Publication};

/// Each title numbers its own issues, so The Forge and The Anvil may each send an issue 12.
#[halogen::resource(
    model = Issue,
    policy = IssuePolicy,
    tenant = Publication,
    tenant_ownership_relationship = Issue::publication_id,
    record_title_attribute = Issue::subject
)]
impl IssueResource {
    fn form(form: Form<Issue>) -> Form<Issue> {
        form.components((
            TextInput::new(Issue::number).required().min_value(1).unique(),
            TextInput::new(Issue::subject).required().max_length(150),
        ))
    }

    fn table(table: Table<Issue>) -> Table<Issue> {
        table.columns((
            TextColumn::new(Issue::number).sortable(),
            TextColumn::new(Issue::subject).searchable(),
        ))
    }
}

/// A reader's comment belongs to the title of the post it answers.
#[halogen::resource(
    model = Comment,
    policy = CommentPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Comment::post,
    soft_deletes = Comment::deleted_at,
    record_title_attribute = Comment::author_name
)]
impl CommentResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            Select::relationship(Comment::post_id, Post::title).searchable().required(),
            TextInput::new(Comment::author_name).required(),
            Textarea::new(Comment::body).required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table.columns((TextColumn::new(Comment::author_name).searchable(),))
    }
}
# fn main() {}
```

The comment's form keeps its post's select: a record owned through its parent writes its parent's foreign key, and the select offers only the posts of the request's title, as the posts' resource scopes them.

A record that some tenants share and others don't is owned through a join table to the tenants. The Forge has none, since its venues and its staff serve both titles alike and are shared. A sponsor that pays for the newsletters of some of a publisher's titles would be one:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;
use laravel::model::{BelongsToMany, model};

use crate::models::{Publication, User};

/// A sponsor of the newsletters, linked to each title it sponsors through `publication_sponsor`.
#[model]
pub struct Sponsor {
    pub id: i64,
    pub name: String,

    #[belongs_to_many]
    pub publications: BelongsToMany<Publication>,
}

halogen::columns!(Sponsor);

pub struct SponsorPolicy;

#[policy]
impl SponsorPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(user: &User) -> bool {
        user.role.can_edit()
    }

    pub fn update(user: &User, _sponsor: &Sponsor) -> bool {
        user.role.can_edit()
    }

    pub fn delete(user: &User, _sponsor: &Sponsor) -> bool {
        user.role.can_edit()
    }
}

/// The sponsors of the request's title: a sponsor created here sponsors that title.
#[halogen::resource(
    model = Sponsor,
    policy = SponsorPolicy,
    tenant = Publication,
    tenant_ownership_relationship = Sponsor::publications,
    record_title_attribute = Sponsor::name
)]
impl SponsorResource {
    fn form(form: Form<Sponsor>) -> Form<Sponsor> {
        form.components((TextInput::new(Sponsor::name).required().max_length(255),))
    }

    fn table(table: Table<Sponsor>) -> Table<Sponsor> {
        table.columns((TextColumn::new(Sponsor::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The other samples on this page leave out the ownership arguments that The Forge's resources carry, to keep to what each of them shows. In The Forge, the posts, categories, tags, issues and subscribers each hold a `publication_id`, the comments are owned through their post, and the staff, meetups, venues and agenda items are shared.

### Every read and write

The tenant's condition is the first part of the resource's scope, before its `query` hook. It holds wherever the resource reads or writes a record:

- the list, with its search, tabs, filters, groups, counts and pages, and a selection of every record that matches;
- the View, edit and [record pages](#record-pages), the [relation pages](#relation-pages) and the lists of the resources [nested](#nested-resources) under a record;
- the record actions, the bulk actions, the header actions of the record's pages and the [editable columns](columns.md#editable-columns);
- the exports, streamed or queued, and the imports' updates and the related records that their relationship columns look up;
- the [global search](#global-search);
- the options of every relationship select and filter, in any resource or dashboard of the panel, that offer the resource's records, with the `exists` check of a write that picks one;
- the relation managers whose related records the resource holds;
- the uploads to the record's form, and a widget's [`Context::scope`](panel.md#widgets).

A record of another tenant is a `404`, as a record outside the `query` scope is. A request under a tenant reads its key from the request (see [Under a tenant](panel.md#under-a-tenant)). The panel's queued work carries the tenant of the request that started it, as a queued export, an import's jobs and a queued action's runs do, so their queries keep to that tenant. A resource's query that runs where no tenant was identified, such as in a console command, reaches no record.

The writes hold to the tenant as the reads do:

- **A create** writes the tenant's key into a column-owned record and links a record owned through a join table to the tenant, whatever the form sends. A resource whose `create_using` [replaces the write](#replacing-the-write) finds the tenant's key in the column's value of its data.
- **Every create and save** checks, inside its transaction and once it has written, that the request's tenant owns the record. A write that leaves the tenant out, such as a replaced write that ignores it, or a parent of another tenant that reached the form past the select's check, fails with a `403`, and its transaction rolls it back.
- **A relation manager's create** of a tenant-owned model writes the tenant in, as the model's own resource would, and so does a shared resource's create of one. Both read how the model is owned from its tenant-owned resource.
- **`unique()` and `unique_where`** on a column-owned or join-table-owned resource look for the value among the tenant's records alone. The Forge's titles may each send an issue 12, and one title never learns from a refusal what another stores. A value that must be unique across every tenant takes a `rules` entry of its own, with `Rule::from(laravel::validation::Rule::unique(..))`, where Filament's `scopedUnique` goes the other way.

The panel sets the owner, so no form field, editable or searchable column, or filter may write or filter what holds it: the boot fails for one on the ownership column or on its `#[belongs_to]` relation, and on the join table's relation. A record owned through its parent keeps its parent's foreign key on the form, where the relationship select offers only the tenant's parents.

Every query of a column-owned resource's list filters by the tenant's column first, so [`halogen:doctor`](deployment.md#checking-a-release) looks for indexes that lead with it. A `unique()` field needs a unique index on its column alone or on the tenant's column with it, as The Forge's `issues(publication_id, number)` and `tags(publication_id, handle)`, for two saves at the same moment can both pass the check. A sortable column needs an index that starts with the tenant's column and then the sorted one, as `posts(publication_id, created_at)`. A nested list filters by its parent's key as well, and its index leads with both columns, in either order.

What the panel keeps of a list beside its records is the tenant's as well. A list's [saved views](panel.md#saved-views) are kept per tenant, since a view names the tenant's own records, such as one of its categories, so the editor's shared "This week's tutorials" of The Forge's posts never shows in The Anvil's. The query and the column layout that the browser remembers are kept per user and per tenant, and a cached [widget](panel.md#widgets) keeps each tenant's data apart.

### What the boot checks

The panel's boot fails, naming the resource, when:

- a resource of a panel with tenants declares neither `tenant` nor `without_tenant_scope`;
- a tenant-owned resource sits in a panel without tenants, or in a panel whose tenants are another model;
- a form field, a column or a filter writes or filters what holds the record's tenant;
- a resource owned through its parent names a relation that no foreign key of its model holds, or sits in a panel that has no tenant-owned resource of the parent's model, whose condition it reads;
- a resource owned through its parent declares `unique()`, since its table holds no tenant to scope the check by;
- two resources own one model in different ways, or for different tenants, since a parent's condition and a relation manager's create read the model's one owner.

The panel's general rule holds for a tenant-owned resource too: a relationship select, a filter or a relation manager that reaches a model with no resource in the panel fails the boot, since its `exists` check alone would accept another tenant's key.

### Shared records and the host's queries

A `without_tenant_scope` resource reaches the records of its `query` under every tenant, as The Forge's staff, meetups, venues and agenda items serve both titles. Its creates of a tenant-owned model still write the request's tenant in. A resource over a [record store](#a-resource-over-a-store) reaches what its store gives: a store whose records belong to a tenant reads it with `halogen::tenancy::key` in each of its methods, and The Forge's `MediaStore` reads none, since one photo desk keeps the images of both titles.

laravel-rust has no global scopes, so the panel's condition lives in the resource's generated queries, and a query of your own reaches every tenant's rows until you narrow it. A model's own finders, such as `Post::find`, reach them too. [laravel/rust-framework#451](https://github.com/laravel/rust-framework/issues/451) asks for global scopes, which would let an application make the condition hold for every query of a model. Until then, your code narrows its own queries:

- `PostResource::scoped_query(&user)?` gives the records that the user reaches through the resource, the tenant's within its `query` scope and outside the trash. It suits a navigation badge's count, a widget's query and a custom page's list, and it fails where no tenant was identified.
- `halogen::tenancy::key::<Publication>()?` gives the tenant's key to the rest of your code: a resource's hooks, an action's handler, a page's `mount`, a listener, and the jobs that the request dispatches, which inherit it from the request's hidden context. It fails where no tenant was identified, such as in a console command or a job that the scheduler starts, which pick their tenant themselves.

The Forge's posts' Tags manager [reuses a title's tag](#one-actions-write) through `halogen::tenancy::key`, and `ReindexPost`, which a save queues, notes the title that it ran under.

### The tenant's subscription

`requires_tenant_subscription = true` asks for the tenant's subscription before the resource's pages and writes, under a panel that doesn't ask for it everywhere, and `requires_tenant_subscription = false` leaves them open under a panel that does, as Filament's `isTenantSubscriptionRequired()`. Without the argument, the resource follows the panel's `requires_tenant_subscription()` (see [Billing](panel.md#billing)). A resource over a store takes the same argument.

## Labels, URLs and navigation

A resource takes its labels from the model's name. `Category` gives "category" and "categories", the sidebar's "Categories", and the URL `/admin/categories`. The macro's arguments rename it, as The Forge does for its users, who are the magazine's staff:

```rust,standalone_crate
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

The panel uses these labels wherever it names the model: in the page titles, on the "New staff member" button, in the toasts, and in the command palette. The palette lists the resource's list with the sidebar's pages and, while that list is open, offers "Create staff member" to a user who may create one.

`navigation_badge` puts a badge, such as a count, on the resource's sidebar item, and may be `async`. The sidebar loads its badges once the page has shown, so a slow count never holds up a visit. The Forge's moderators see how many comments of the current title wait for them, counted through the resource's [`scoped_query`](#scoping-the-records), so the badge counts what the list shows:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, Color};

use crate::models::{Comment, CommentPolicy, CommentStatus, User};

#[halogen::resource(model = Comment, policy = CommentPolicy, record_title_attribute = Comment::author_name)]
impl CommentResource {
    /// The comments that wait for a moderator, when there are any.
    async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let pending = Self::scoped_query(user)?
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

The order of the sidebar's groups, and the links that the panel adds to them, are the panel's to decide (see [Navigation](panel.md#navigation)).

### The panel's own paths

A resource's slug is a segment of the panel's URLs, beside the paths that the panel itself serves. The panel won't boot when a resource, a page or a cluster takes one of them, since the panel's own routes would shadow it, and it names the slug and whoever took it:

- `logout`, `auth`, `email-change`, `impersonation`, `uploads`, `verify-email`, `password`, `database-notifications`, `multi-factor-authentication`, `queued-runs` and `global-search`;
- the slugs of the panel's login, password reset and registration pages: `login`, `forgot-password`, `reset-password` and `register` unless the panel names them otherwise (see [Authentication pages](panel.md#authentication-pages));
- `activity`, once the panel has its [Activity page](activity-log.md#the-activity-page);
- in a panel with a billing provider, the slug of the tenant's billing page, `billing` unless `tenant_billing_route_slug` names another (see [Billing](panel.md#billing)).

It won't boot either when two resources, pages or clusters share a slug, since only the first would be reachable. `make:halogen-resource` writes no resource for a model whose slug would be one of the panel's own paths, and warns instead.

Under a record, the record's own routes take further segments: `edit`, `actions`, `columns`, `relations` and `discussion`, where its [discussion](discussions.md) lives. No [record page](#record-pages) of the record, and no [nested resource](#nested-resources) under it, may take one of them, nor `create` for a nested resource.

### A resource in a cluster

A cluster gathers resources and pages that belong together under one item of the navigation. The Forge's Website cluster holds the website's redirects, its settings and the page that checks where a reader's link leads. `cluster = WebsiteCluster` makes the resource a member of the `#[halogen::cluster]` that it names, and the panel adds the cluster with its first member:

- the resource's pages live under the cluster's path, as `/admin/website/redirects`, and its slug is that whole path, `website/redirects`;
- the resource has no item of its own in the navigation: the cluster's item stands for it, and is current on each of its pages;
- its pages start their breadcrumbs with the cluster's, and show the cluster's sub-navigation, with an item for each member that the user may open.

A [nested resource](#nested-resources) lives under its parent record, so `cluster` beside `parent` fails to compile. [Clusters](panel.md#clusters) describes the cluster itself, its item and its path.

## Global search

A resource opts into the panel's global search, which finds records from the [command palette](panel.md#command-palette) on any page, by listing the columns that the search looks in. They are typed as the resource's other arguments, so a misspelled column fails `cargo check`, and a column of a record that a `#[belongs_to]` relation relates is written as a pair, such as `(Post::user, User::name)`. The Forge's staff find meetups by their title, and tell this month's from last month's by where they meet:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Meetup, MeetupPolicy};

/// The magazine's meetups, which the global search finds by their title.
#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    record_title_attribute = Meetup::title,
    globally_searchable_attributes = [Meetup::title],
    global_search_results_limit = 5
)]
impl MeetupResource {
    fn modify_global_search_query(query: Builder<Meetup>, _search: &str) -> Builder<Meetup> {
        query.with(Meetup::venue)
    }

    fn global_search_result_details(meetup: &Meetup) -> Vec<(&'static str, String)> {
        let venue = meetup.venue.as_ref().map_or("Online", |venue| venue.name.as_str());
        vec![("Venue", venue.to_owned())]
    }

    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required().max_length(255),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).sortable().searchable(),))
    }
}
# fn main() {}
```

The search runs as the resource's list would. It runs only for a user whom the policy lets `view_any`, over the records of the resource's [`query` scope](#scoping-the-records), within the request's [tenant](#tenants) for a tenant-owned resource. It splits the search into terms, each of which a record must match in one of the columns, and matches them in the table's [search mode](columns.md#search-modes). A `FullText` table's index covers the table's own searchable text columns, and MySQL and MariaDB read it only for that whole list of columns, so the global search reads the index, the most relevant records first, when its text columns are the index's, and otherwise finds each term in its columns as `Contains` does, alike on every database. A column that the table shows only to some users is searched only for them, so which records match never tells a value that the user may not see. A record is a result only when the policy lets the user `view` or `update` it, and it reaches the browser as its title, its details, its URL and its URL actions, never as the record itself.

The resource shapes its results with optional functions of its `impl`:

| Function | Default |
|---|---|
| `fn modify_global_search_query(query: Builder<M>, search: &str) -> Builder<M>` | The query as it is, after the scope and the terms, such as eager loads for the details |
| `fn global_search_result_title(record: &M) -> String` | The record's title, as its pages show it |
| `fn global_search_result_details(record: &M) -> Vec<(&'static str, String)>` | None |
| `fn global_search_result_url(record: &M) -> Option<String>` | Its View page, when the resource has one and the policy allows it, or else its edit page |
| `fn global_search_result_actions() -> Vec<UrlAction<M>>` | None |

A custom URL replaces the page's for a record that the policy already admits, and must be relative or of a scheme that the panel links to; a `javascript:` URL drops the result. `global_search_results_limit` returns at most that many records of the resource, 10 unless set, since a palette is scanned rather than paged. `global_search_sort` orders the resources' groups in the palette, before the panel's order of its resources, and `split_global_search_terms = false` searches for the whole search rather than for each of its words. The Forge searches its posts, staff, subscribers, meetups and venues. Its posts are searched by their title and excerpt, two of the four columns of the list's full-text index, so the palette finds the text that a post's title or excerpt contains. An author finds only their own posts of the current title, as the posts' scope keeps to them, and an editor reads each post's author and section beside its title.

## A resource's pages

A resource's pages share the panel's layout: a header with the page's heading and actions, breadcrumbs, and the content at the resource's `max_content_width`, or else the panel's. The header's actions sit in one row, with the page's primary action filled at its end, the list's New button or the View page's Edit, the others outlined before it, and those that don't fit in a "More" menu, the destructive ones apart at its end (see [Layout](panel.md#layout)). The list shows the [table](columns.md) under the header, and the other pages show the record's form or its entries, in cards. Everything under the header lays out by the width of its own region rather than the window's, so a page reads the same beside a docked sidebar, on a tablet and on a wide screen.

The URLs on this page are a panel's at `/admin`. In a panel with tenants, each of them sits under the tenant's segment, as `/admin/forge/posts`, or on the tenant's own host with a [tenant domain](panel.md#tenant-domains).

### The list

The list, at `/admin/posts`, stacks the same regions on every resource, from the top:

- the header, with the New button as its primary action;
- the [header widgets](#widgets-on-a-resources-pages), such as The Forge's weekly chart of posts;
- the [tabs](columns.md#tabs), when the table has any;
- the toolbar, one row at every width: the search, the [toolbar actions](actions.md#listing-a-resources-actions) that run on no record, the Filters button and a View button with the sort, the group, the column manager and the saved views (see [Layout](filters.md#layout));
- the records, as rows, or as cards on a phone (see [Phones and cards](columns.md#phones-and-cards));
- the pagination, which shows its previous and next buttons at every width, and its page numbers and summary as the list's width allows (see [Pagination](columns.md#pagination)).

The filters wait behind the Filters button, in a popover, or a sheet on a phone, unless the table sets another [filters layout](filters.md#layout) for a list whose people work through its filters all day: above or below the records, or in an aside beside them. Those layouts show only where the list has room for them, and a narrower list falls back to the Filters button, so its first records stay above the fold. Selecting records puts the [selection bar](actions.md#the-selection-bar) in the toolbar's row, with the count and the bulk actions, and no bulk action shows before a selection.

### The create and edit pages

The create page, at `/admin/posts/create`, and the edit page, at `/admin/posts/{key}/edit`, both show the resource's form. It spans the page's content width and draws no card around itself: each section is a card, and each run of fields between the sections shares a card of its own, so no field stands loose on the page. The edit page's [relation managers](#relation-managers) and the [widgets](#widgets-on-a-resources-pages) placed on it share the form's column, with the same left and right edges.

A short form whose fields would stretch across a wide screen narrows with `form.max_width(Width::FourExtraLarge)`. The edit page's managers narrow with it, so the column keeps one width from the form to the last manager. The width belongs to the form, not to the resource, so a [schema page's](panel.md#schema-pages) form, such as a settings page, takes the same `max_width`, and every renderer reads it from the form's schema. [The form's width and contents](fields.md#the-forms-width-and-contents) covers the form's grid and its table of contents.

A resource's form also serves other resources' forms. A relationship select to this resource's model that sets [`create_option_form()` or `edit_option_form()`](fields.md#creating-and-editing-the-related-record-in-place) shows this form in its modal, as the user may see it. The modal saves through this resource's policy, rules, hooks and write events (see [Authorization](#authorization)), and a create in it writes the request's tenant into a tenant-owned record, as the create page does.

How the forms save, and where they go afterwards, is covered from [Rules that need the user](#rules-that-need-the-user) to [Soft deletes](#soft-deletes).

### The View page

The View page, at `/admin/posts/{key}`, shows the record and lets nothing change. A resource without an `infolist` shows its form there, with each field as its value under its label: text as text, a choice as its option's label, a color as its swatch, Markdown and rich content rendered, and a dash for a field without a value. It shows no hint, placeholder or toolbar. Some fields keep their read-only control, because a bare value would lose what they show: an upload, a repeater, a builder, a slider, a rich editor that stores JSON, and a field with prefix or suffix actions ([A View page without an infolist](entries.md#a-view-page-without-an-infolist) lists every field). The page keeps the form's width, so a form with a `max_width` reads at that width on its View page too.

A resource that declares `infolist` lays the page out with its [entries](entries.md) instead, across the page's content width, and the page receives only the values that those entries show. Either way, the page holds its entries in cards, as the edit page holds its fields: each section is a card, and the entries between sections share one. An entry's `visible_to` and `visible` keep the entry and its value off the page for the users or records they exclude, on the View page and in a View action's modal alike.

The policy's `update` authorizes the View page unless the resource sets `view = true`, which hands the decision to the policy's `view(user, record)`. A user whom `view` allows and `update` refuses then opens a record's View page from its row, where everyone else opens its edit page.

The View page's header holds Edit alone, as its primary action, unless `view_header_actions` lists [other actions](actions.md#listing-a-resources-actions). The Forge's issues add Send there, since the editor reads an issue through before sending it. A record that holds little can open in a modal over the list instead, as a category does through its `ViewAction` with `in_modal()`.

### Titles and headings

A record's title names it wherever the panel shows it: the edit and View pages' headings and breadcrumbs, the toasts, the delete confirmation, the command palette's recently opened records, and the pickers that attach and associate it. The title is the value of the `record_title_attribute` column, or the record's route key when the resource sets none. Each record that a page receives carries that column, so every page can name it.

Each page of a resource has a title, which the browser's tab shows, a heading and breadcrumbs, all built from the resource's labels and the record's title:

| Page | Title and heading | Breadcrumbs |
|---|---|---|
| The list | "Posts" | None, since a lone crumb would only repeat the heading |
| The create page | "Create Post", with the model's label in title case | Posts, Create |
| The edit page | "Edit Async traits land" | Posts, Async traits land, Edit |
| The View page | "View Async traits land" | Posts, Async traits land, View |

On the edit page, the record's crumb leads to its View page when the user may view it. A [cluster](#a-resource-in-a-cluster) puts its crumb first, and a [nested resource](#nested-resources) puts its parent's list and record first. The words come from the panel's catalog, under `resources.pages.create.title`, `resources.pages.edit.title` and `resources.pages.view.title` and their `breadcrumb` messages, which a language file changes (see [Languages](panel.md#languages)). A [schema page](panel.md#schema-pages) words its own heading with `title` and `subheading`, and a [record page](#record-pages) with `title`.

### Simple resources

A record of a few fields needs no page to edit it. A `simple` resource's list creates and edits its records in a modal over the list, so an editor fixes a tag's name without leaving the tags. The Forge's tags and categories are simple:

```rust,standalone_crate
# use app::*;
use halogen::form::{Derive, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Tag, TagPolicy};

/// A tag is a name and its hashtag, which the list creates and edits in its modal.
#[halogen::resource(model = Tag, policy = TagPolicy, simple, record_title_attribute = Tag::name)]
impl TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255).unique(),
            TextInput::new(Tag::handle)
                .derive_from(Tag::name, Derive::Lowercase)
                .prefix("#")
                .required()
                .alpha_num()
                .unique(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((
            TextColumn::new(Tag::name).sortable().searchable(),
            TextColumn::new(Tag::handle).prefix("#"),
        ))
    }
}
# fn main() {}
```

The modal has a URL of its own, so the browser's history, a reload and a shared link open it again:

| What opens it | URL |
|---|---|
| The list's New button | `/admin/tags?create=1` |
| A row's click, or its Edit action | `/admin/tags?edit={key}` |

The list's other query values stay in the URL beside the modal's. A visit to such a URL sends what the modal starts from along with the list. A modal that the list opens loads it alone, so the list's own visits never wait for it. Closing the modal drops it from the URL.

The resource has no create or edit page: `/admin/tags/create` and `/admin/tags/{key}/edit` answer `404`. Every link to them, from `ResourcePage::Create` and `Edit(&key)` to the toasts' and the notifications', leads to the modal instead. The View page stays.

The modal is the form that a [relation manager](#relation-managers) creates and edits in, with every guard of a page's form:

- the fields validate as the user types, and the save validates under the form's rules and the resource's `rules`, and runs its hooks and write events;
- an edit sends the record's version, so a save that another overtook asks which value to keep, as the edit page does (see [Stale saves](#stale-saves));
- a [locked form](#locking-the-form) shows its fields read-only under its reason, with nothing to save;
- a create offers "Create & create another", which starts the form over in the same modal, unless the table sets `without_create_another()`;
- the row's `EditAction` and the list's create action give the modal their slide-over and width when the resource sets them, and the row's `EditAction` may [replace the save](#one-actions-write) of its modal.

A save closes the modal, shows its toast and reloads the list's records, which stay as the user left them, with their search, filters and page. A save that fails keeps the modal open with the fields' errors. Since a save stays on the list, `create_page_redirect`, `edit_page_redirect` and the panel's redirects play no part. The modal saves only from its button, never by an `autosave`. The form's code loads the first time a modal opens, so a list that never opens one never downloads it.

## Relation managers

A relation manager shows a record's related records, such as a post's tags, in a table on the record's edit and View pages. The generator writes one from the relation:

```shell
laravel make:halogen-relation-manager Post tags --generate
```

The command reads the `tags` relation of `Post`, writes `TagsRelationManager` to `src/admin/relation_managers/tags.rs` with a form and a table of `Tag`, and adds it to `PostResource`. The Forge's manager creates tags and attaches existing ones, which editors know by their handle as often as by their name. It detaches tags one at a time, or several at once when a post is retagged, and the tags themselves stay:

```rust,standalone_crate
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

`managers.add` compiles only with a manager of the resource's own model. The panel also needs a resource of the related model, because the manager reads through it. The table lists the post's tags that the tags resource gives the user, under that resource's `query` scope and policy, and the related policy's `view_any` decides whether the manager shows at all. In a panel with tenants, that scope holds the related resource's [tenant](#tenants) condition, so the manager lists the tenant's records alone, its Attach offers them alone, and its Create writes the request's tenant into a tenant-owned record.

Everything else follows the owner's authorization. On the edit page, which the owner's `update` authorizes, a manager writes, and attaches each tag it creates there to the post. On the View page it only shows its records: each row keeps its `ViewAction` alone, and the header and toolbar are empty.

The managers sit in the record's column, edge to edge with the form or infolist above them, so a form's [`max_width`](#the-create-and-edit-pages) narrows them as well. A manager may also be a page of its own in the record's sub-navigation, as The Forge's post comments and tags are (see [Relation pages](#relation-pages)).

### A manager's actions

Three functions list a manager's actions, each typed by the manager as a resource's lists are typed by the resource:

| Function | What it takes | Without it |
|---|---|---|
| `header_actions(actions: HeaderActions<Self>)` | `CreateAction`, `AttachAction` and `AssociateAction` | New |
| `record_actions(actions: Actions<Self>)` | `EditAction`, `ViewAction`, `DeleteAction`, `DetachAction`, `DissociateAction` and the host's own [actions](actions.md#record-actions) | Edit and Delete |
| `toolbar_actions(actions: BulkActions<Self>)` | `DeleteBulkAction`, `DetachBulkAction`, `DissociateBulkAction` and the host's own [bulk actions](actions.md#bulk-actions) | Nothing |

Attach and detach compile for a `#[belongs_to_many]` relation alone. Associate and dissociate write the related records' foreign key, which the macro's `foreign_key = Post::reviewer_id` names. That is how The Forge's editors hand a colleague posts to review, and later take them back. Dissociating needs a nullable key. The related policy's `update` must allow every edit, attach, detach, associate and dissociate of its record, and every record of a bulk detach or dissociate. A delete asks the related policy's `delete`, and puts the record in the trash when the related resource [soft-deletes](#soft-deletes) its records.

A host's action runs in a manager's rows once it implements `Action` for the manager. The Forge's `Publish` implements `Action<PostsRelationManager>` beside `Action<PostResource>`, so an editor can publish a writer's draft from the writer's staff record. Inside a manager, the action runs on the manager's records alone, under its own `authorize` and the related policy's `update`. It dispatches its `ActionRan` as it does on a resource's list, and refreshes the manager's table. An action that [requires the version](actions.md#the-record-as-the-user-saw-it) takes each row's version from the manager's table, so Publish refuses there too a draft that its writer saved after the editor opened the page. A host's bulk action implements `BulkAction` for the manager in the same way.

`ViewAction` opens a record read-only in a modal of the manager's form. The Forge's reviewers read a draft's title and excerpt that way from their own staff record.

`add_with` shapes a header action's modal, and the records that Attach and Associate offer:

- `slide_over()` turns the modal into a slide-over, and `modal_width(Width::..)` sets its width.
- `preload()` lists the records as soon as the picker opens, instead of once the user types.
- `search_columns([Tag::handle, Tag::name])` searches the listed columns instead of the manager's `record_title_attribute`.
- `options_scope(|query, user| ..)` narrows what the picker offers, within the related resource's scope, as The Forge's editors pick reviews among the unpublished posts alone.
- `allow_duplicates()` lets Attach link a record that the owner already has, for a join table that may hold one pair twice.
- `CreateAction::using(..)` creates the related record through a write of your own, for this manager alone (see [One action's write](#one-actions-write)).

Create picks no record, so the panel won't boot when Create sets one of the picker's options. A foreign key holds a single owner, so the panel won't boot either when an action other than Attach allows duplicates. A row's action takes its modal's options from its own definition, as it does everywhere: The Forge's community team cancels a meetup in a slide-over from its venue's page, through the `CancelMeetup` action of the venue's meetups manager. The create modal offers "Create & create another" unless the manager's table sets `without_create_another()`.

### Sections, tabs and badges

A record with one manager shows it as a section under its heading, and a record with several shows a tab for each, which the URL's `relation` query names. A manager's heading shares its row with its header's actions. The resource arranges its managers in `relation_managers`:

- `managers.group(RelationGroup::new("Writing").icon(Icon::Newspaper).add::<PostsRelationManager>().add::<ReviewsRelationManager>())` puts several managers in one tab, one under another, each with its heading and badge. The group's slug names the tab.
- `managers.combine_with_form_tabs()` makes the record's form, or its infolist on the View page, the first tab, with the managers' tabs following in the same row.
- A tab's tables load the first time the tab shows, unless `managers.add_with::<MeetupsRelationManager>(RelationManager::eager)` sends the manager's table with the page, as a venue's meetups come. A link that names a tab receives that tab's tables with the page.

A manager may put a badge on its tab, and may decide from the owner record whether that owner has the tab at all:

- `badge(owner)` returns a `laravel::Result<Option<Badge>>` and may be `async`. The page loads the badges once it has shown, so a slow count never holds up a visit.
- `is_visible(owner)` says whether the owner has the manager. Its answer comes from the owner record alone, so it isn't `async`, and the endpoints of a hidden manager answer `404`.

The Forge's staff records count a writer's posts on their Posts tab, and a moderator, who writes none, has no such tab:

```rust,standalone_crate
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

A badge's own query runs as your code writes it, so this one counts the writer's posts of every title; the tab's table lists those of the request's title, through the posts' resource.

### What a manager declares

`#[halogen::relation_manager]` requires `relationship`. It also takes `user`, the tab's `label` and `icon`, `model_label` and `plural_model_label`, `record_title_attribute`, which Attach and Associate search unless `search_columns` says otherwise, and `foreign_key`. Five of the resource macro's arguments work on a manager too: `without_projection`, `database_transactions`, `version`, `without_version_check` and `input`. Whose its records are comes from the related model's resource, so a manager takes no ownership argument.

A manager builds its table with a resource's builders. Its block may declare those of a resource's functions that work in a modal on the owner's page, and they behave as a resource's do:

- the hooks, the changes to the form's data, and the [replaced writes](#replacing-the-write);
- the toasts, "Created." and "Saved." unless `created_notification` or `saved_notification` replaces them;
- `rules`, and `#[filter]` methods;
- `input` and its [extra inputs](#extra-inputs), which reach its hooks typed;
- [`form_locked`](#locking-the-form), asked of the related record that the update holds locked. A locked record's edit modal shows its fields read-only under the reason, with nothing to save, and an update of that record answers with the reason.

Some functions belong to the related model's resource, and a manager that declares one fails to compile with an error that points to that resource: a `query` scope, an `infolist`, an export, an import and a `navigation_badge`. Others need pages that a manager doesn't have, and fail to compile in the same way: `create_page_redirect` and `edit_page_redirect`, since its modal stays on the owner's page, and a page's header actions, such as `index_header_actions`.

## A record's pages

A record that holds a lot reads better on several pages than on one long edit page. `record_sub_navigation` lists the record's pages in their order:

- its View and edit pages;
- [record pages](#record-pages) of its own, each a form over the record;
- [relation pages](#relation-pages), each showing one of its relation managers;
- the lists of the resources [nested](#nested-resources) under it.

Each of those pages shows the list beside its content, named Pages, with the open page marked, and starts its breadcrumbs with the resource's list and the record. The list shows at the start of the content unless the panel's `sub_navigation_position` puts it at the end, or above the content as tabs (see [Layout](panel.md#layout)). The Forge's posts keep their comments, their tags and their listing in search engines on pages of their own:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};
use halogen::{Icon, Input, SubNavigation};
use serde::{Deserialize, Serialize};

use crate::admin::relation_managers::{CommentsRelationManager, TagsRelationManager};
use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, view = true, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    /// A post's pages: the post, its editing, its readers' comments, its tags and its search listing.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages
            .view()
            .edit()
            .relation::<CommentsRelationManager>()
            .relation::<TagsRelationManager>()
            .page::<SeoPreviewPage>()
    }
}

/// What a search engine shows of a post.
#[derive(Input, Serialize, Deserialize)]
pub struct SearchListing {
    /// The SEO title, or the headline while nobody shortened it.
    pub title: String,
    /// The excerpt, which engines show under the title.
    pub description: Option<String>,
}

/// The editors check what a reader sees in the results before the post goes out. The page only
/// reads, and the edit page changes what it shows.
#[halogen::page(resource = PostResource, record, title = "SEO preview", navigation_icon = Icon::Search)]
impl SeoPreviewPage {
    fn components(form: Form<SearchListing>) -> Form<SearchListing> {
        form.components((
            TextInput::new(SearchListing::title).max_length(60),
            Textarea::new(SearchListing::description).max_length(160),
        ))
    }

    async fn mount(_user: &User, post: &Post) -> laravel::Result<SearchListing> {
        Ok(SearchListing {
            title: post.seo_title.clone().unwrap_or_else(|| post.title.clone()),
            description: post.excerpt.clone(),
        })
    }
}
# fn main() {}
```

The list shows each user the pages that they may open and leaves out the rest, so a link never leads to a refusal:

| Item | Shows to a user who may |
|---|---|
| `view()`, the View page | View the record, under the policy's `view` with `view = true`, or else its `update`. |
| `edit()`, the edit page | Update the record. |
| `page::<P>()`, a record page | View the record, and open the page under its `authorize`. |
| `relation::<M>()`, a relation page | View the record, and list the related records under their resource's `view_any`. |
| `resource::<N>()`, a nested resource's list | View the record, and list the nested records under `N`'s `view_any`. |

A user who types the URL of a page left out of their list gets a `403`, since the page itself checks the same rules. The Forge's contributors open no View page of a post, so they see the edit page of their own drafts alone, while the comments, the tags and the SEO preview stay the editors', the moderators' and the readers'.

The panel won't boot when the list names a page twice, when a record page's slug is one of the record's own routes (`edit`, `actions`, `columns`, `relations` or `discussion`), or when a relation page's manager decides with `is_visible` which owners have it, which only a tab can follow. A [cluster's](panel.md#clusters) sub-navigation is drawn in the same way, under the same name, and lists the cluster's members.

### Record pages

A record page is a form over the record that is neither the edit page nor the View page, at its slug under the record, as `/admin/posts/{key}/seo-preview`. `#[halogen::page(resource = PostResource, record)]` declares one. It takes a [schema page's](panel.md#schema-pages) `policy`, `slug`, `title`, `navigation_label`, `navigation_icon` and `max_content_width`. It shows in the record's list rather than in the navigation, and its user is its resource's, so `user`, `navigation_group`, `navigation_sort`, `navigation` and `cluster` fail to compile on it. Its block declares:

| Function | What it does | Without it |
|---|---|---|
| `components(form: Form<Data>) -> Form<Data>` | The page's fields, entries and layouts, over a struct that derives `halogen::Input`. | Required. |
| `mount(user, record) -> laravel::Result<Data>` | Reads the form's data from the record. | Required. |
| `submit(user, record, data) -> laravel::Result<ActionResult>` | Writes the data, which the fields' rules validated, with the toast and the redirect of its `ActionResult`. It runs in a database transaction when the panel has them, or when the save checks the record's [version](#stale-saves). | The form is read-only, and its submit answers `404`. |
| `authorize_submit(user, record)` | Whether the user may submit, as a `bool` or an `Access`. A denial shows the form read-only under its message, and refuses the submit with a `403`. | The resource's policy's `update`. |
| `title(user, record, data) -> String` | The page's heading for the record. | The `title` argument, or the type's name in words. |

A record page has no header actions, widgets, table, subheading or navigation badge, and declaring one of those functions fails to compile. The page opens under the resource's View ability, the policy's `view` with `view = true` or else its `update`, or under the policy method that `policy = PostPolicy::view_seo` names. It opens only for a record within the resource's `query` scope, and its tenant's in a panel with tenants, so any other record is a `404`. It needs the tenant's subscription when its resource does.

The Forge's staff records keep a member's address and time zone on a Contact details page beside their profile. The editors keep it current for a colleague and the writers for themselves, through the staff policy's `update`. Its save sends the record's version, so the Contact details page and the staff member's edit page never overwrite each other's saves.

A record page's form has no resource behind it. The panel won't boot when it holds a file field, a field that looks up a relationship's records, a `unique` rule, a select whose options follow another field, a live field that runs `after_state_updated`, or a form action that runs on the server. Those belong on the record's edit page.

### Relation pages

`relation::<M>()` shows the relation manager `M` on a page of its own, at the relation's name under the record in kebab case, as `/admin/posts/{key}/comments`. The page holds the manager's table alone, under the manager's label. It has the header's, the rows' and the toolbar's actions that the manager declares, which run under the manager's URL as they do in a tab (see [A manager's actions](#a-managers-actions)). A manager is either a page or a tab: the panel won't boot when a resource lists one manager in both `record_sub_navigation` and `relation_managers`.

A relation page belongs to a record that the user may view, so its writes need the owner's View ability alone, where a tab's need the edit page's `update`. The related resource's policy still authorizes each of them, its `update` for an edit, an attach or a detach and its `delete` for a delete. The Forge's moderators therefore approve comments and mark them as spam on a post's Comments page, though they may only view the post, and its readers see the Tags page without a single action.

## Nested resources

A relation manager edits related records in modals. When the related records need pages of their own, with a full form, a View page and actions on each of them, the related model's resource nests under the owner's resource instead. The Forge's meetups each have a programme of slots, which the community team plans on the meetup's Agenda page:

```rust,standalone_crate
# use app::*;
use halogen::SubNavigation;
use halogen::form::{Form, TextInput, TimePicker};
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::{AgendaItem, AgendaItemPolicy, Meetup, MeetupPolicy};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, record_title_attribute = Meetup::title)]
impl MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required().max_length(255),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).searchable(),))
    }

    /// A meetup's pages: the meetup, its editing, and its programme.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().resource::<AgendaItemResource>()
    }
}

/// The slots of a meetup's programme, at `/admin/meetups/{meetup}/agenda-items`.
#[halogen::resource(
    model = AgendaItem,
    policy = AgendaItemPolicy,
    parent = MeetupResource,
    parent_relationship = AgendaItem::meetup,
    navigation_label = "Agenda",
    record_title_attribute = AgendaItem::title
)]
impl AgendaItemResource {
    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.components((
            TextInput::new(AgendaItem::title).required().max_length(255),
            TimePicker::new(AgendaItem::starts_at).required().minutes_step(5),
        ))
    }

    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table
            .columns((
                TextColumn::new(AgendaItem::title).searchable(),
                TextColumn::new(AgendaItem::starts_at),
            ))
            .default_sort(AgendaItem::position, SortDirection::Asc)
    }
}
# fn main() {}
```

`parent` names the owner's resource, and `parent_relationship` the nested model's `#[belongs_to]` relation to the owner's model, so a relation to any other model fails to compile. Every page of a nested resource lives under a record of its parent, with the parent's list and record at the head of its breadcrumbs:

| Page | URL |
|---|---|
| The list, which the parent record's sub-navigation lists | `/admin/meetups/{meetup}/agenda-items` |
| The create page | `/admin/meetups/{meetup}/agenda-items/create` |
| The View and edit pages | `/admin/meetups/{meetup}/agenda-items/{key}` and `.../{key}/edit` |

The parent record comes first. A request finds it within the parent resource's `query` scope, and needs the user to view it under the parent's policy, before the nested resource's own policy authorizes the list, the record or the write. The nested resource then reaches only the parent record's related records, so a slot asked for under another meetup is a `404`. A create writes the slot's `meetup_id` itself, whatever the form sends, which is why a nested resource takes no `create_using`. The nested resource's `query` scope, rules, hooks, row actions and the header actions of its edit and View pages work as a resource's do.

In a panel with tenants, a nested resource declares whose its records are as any resource does. The Forge's agenda items are shared, as their meetups are, and a parent that a tenant owns keeps its nested records to that tenant, since the parent is found within the tenant first.

Its list is one of the parent record's pages, so it has no sidebar item: `navigation = true` fails to compile. A nested resource has full pages and lives under its parent, so `simple`, `cluster` and `soft_deletes` fail to compile on it too.

Some parts of a resource call the panel back by the resource's slug alone, which names no parent record, so a nested resource can't have them:

- an export or an import, bulk actions and the list's header actions, relation managers and a sub-navigation of its own, widgets and a navigation badge each fail to compile;
- the panel won't boot for a live field that runs `after_state_updated`, a form action that runs on the server, a file field, a relationship select, a select whose options follow another field, or an editable column;
- the panel won't boot either when the nested resource's slug is `create` or one of the record's own routes, `edit`, `actions`, `columns`, `relations` or `discussion`, which its parent record's URLs already take.

The `halogen:doctor` command expects a nested list's sort to find an index that leads with the parent's key, such as `agenda_items(meetup_id, position)`, since each of its queries filters by the parent record. A column-owned nested resource's index leads with the tenant's column as well, in either order.

## Widgets on a resource's pages

`header_widgets` lists the widgets above a resource's list and its records' pages, and `footer_widgets` the widgets below them. Both take and return the panel's `Widgets<User>`, the list that a dashboard fills too, so each widget is written once and placed wherever it fits (see [Widgets](panel.md#widgets)). A widget shows on the list and on every record's edit and View pages, unless `on(WidgetPage::Index)`, `on(WidgetPage::Edit)` or `on(WidgetPage::View)` places it, once for each page that shows it. The pages left out neither show the widget, nor compute its data, nor load its code. The Forge's weekly chart of posts heads the list, and leaves a post's own pages to the post:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{WidgetPage, Widgets};

use crate::admin::widgets::PostsPerWeek;
use crate::models::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().max_length(255),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).sortable().searchable(),))
    }

    /// The posts published each week head the list, and a post's own pages are about the post.
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<PostsPerWeek>(|widget| widget.on(WidgetPage::Index))
    }
}
# fn main() {}
```

A widget learns where it shows from its `Context`: `page()` names the resource's page, `table_query()` gives the list's table query on the list, and `record_key()` the record's route key on an edit or View page. `scope` narrows a query of a model to what the user reaches through the model's resource, its tenant's records among them, so a widget counts what the list shows. The Forge places its widgets where each one answers a question. The subscribers list opens with the audience's growth and the readers by status. A venue's View page alone ends with the meetups the venue has held, through a footer widget placed with `on(WidgetPage::View)`.

A dashboard shows every widget it lists, so the panel won't boot when one of a dashboard's widgets is placed. The rest of a widget's options, such as `can_view`, `poll`, `cache` and `visible_from`, work on a resource's pages as on a dashboard (see [Placement and loading](panel.md#placement-and-loading)).

## Rules that need the user

A field's rules see nothing but its own value, and the policy sees the record as it stood before the write. `rules` adds the checks that need the acting user or the record under edit. The Forge's admins manage the staff, and nobody may change their own role, so the magazine can never lose its last admin:

```rust,standalone_crate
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

The second argument of `rules` is the record under edit, or `None` on the create page. These rules run together with the fields' own, and each error shows under the field that its rule names.

`Rules<User>` names the model's typed columns, and a `Rule` takes values of its column's type, so a misspelt column or a value of the wrong type fails to compile. `Rule::one_of` and `Rule::not_one_of` take such values, and every other `laravel::validation::Rule` converts into a `Rule`, as in `Rule::from(laravel::validation::Rule::max_length(40))`. The boot fails for a rule on a column that none of the form's fields writes, since no input could ever reach it.

A value that the user never chooses, such as a post's author, needs no rule at all: `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` writes it on the server, whatever the input says (see [Fields](fields.md#who-sees-and-changes-a-field)). A record's tenant is such a value too, which a tenant-owned resource writes itself.

## Records in a tree

When a model's records nest, as The Forge's categories nest under a parent, the form picks the parent with [`Select::tree`](fields.md#trees) over its own model, as the category form in [Defining a resource](#defining-a-resource) does. `ignore_record()` takes the record under edit, and everything beneath it, out of the tree.

The server enforces the same rule however the save was sent. It walks up from the chosen parent through each record's parent. A walk that reaches the edited record is an error on the field, because the save would put the record beneath itself.

The walk reads each record regardless of the user's query scope, so a parent outside the scope can't hide a loop. It locks every row it reads until the save's transaction ends, which is why a resource whose form holds a tree runs every update in a transaction, whatever its settings. Two editors who move two categories under each other at the same moment can't close a loop between them. The save whose walk reaches a row that the other holds waits until the other's transaction ends, then reads the other's move and finds the loop, or fails.

## Extra inputs

A form sometimes asks for something that no column of the model holds, such as a password typed a second time, or whether to send an email. Those values are the resource's extra inputs: the fields of a struct that derives `halogen::Input`, which the macro's `input` argument names. A form field binds to one of them just as it binds to a column, as in `Toggle::new(SubscriberInput::send_confirmation)`, so the field's Rust type decides which fields may take it. The form validates the value together with the rest of its input, and the write never stores it.

Once the form is valid, the write decodes the struct and passes it, typed, to each hook that asks for it, as the argument just before the user:

- a create calls `mutate_before_create(data, input, user)`, `before_create(input, user)` and `after_create(record, input, user)`;
- an update calls `mutate_before_save(data, record, input, user)`, `before_save(record, input, user)` and `after_save(record, input, user)`.

The Forge's community team adds readers who signed up by phone or at a meetup's desk. Some of them confirmed their address on the spot and need no confirmation email, so the create form lets the team leave it unsent:

```rust,standalone_crate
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

Every field of the struct that the form may leave out needs `#[serde(default)]`: a field that a condition hides, or that shows on one page only. `send_confirmation` is such a field, since its toggle shows on the create page alone, and only while the reader is pending. A missing value without a default makes the write a `400`.

The macro checks the hooks against the argument. A hook that asks for the input on a resource without `input` is a compile error that names the argument, and so is a field bound to another struct's input. Since nothing stores an extra input, the edit and View pages show no value for it, and a [write event's](#transactions-and-write-events) changes never list it. An import writes columns, so the boot fails for an import column on an extra input, and the hooks of an imported row receive each extra input at its `#[serde(default)]` (see [The import](#the-import)).

The Forge's staff form asks for a password twice through `StaffInput::password_confirmation`, which the password's `confirmed` rule compares it with (see [Validation](fields.md#validation)).

## Locking the form

Some records have to stop changing once they reach a certain state, yet their users still open them. `form_locked(record, user)` returns the reason why the record's form is locked, or `None` while the form may still change it. As long as it returns a reason:

- the edit page shows every field read-only, under a warning that gives the reason;
- the form's schema marks it locked, so the edit page has no Save button, binds neither ⌘S nor Ctrl+S, and never autosaves;
- a simple resource's or a relation manager's edit modal shows the fields read-only under the reason, with nothing to save;
- an update of the record answers `409` with the reason, once the policy has allowed it and before anything is validated or written, so a save sent anyway, say from a page opened before the lock, ends in a toast that gives the reason.

The update asks a second time inside its transaction, on the row it holds locked, so a write that locks the form, such as an issue's send, can't slip between the check and the save. That is why a resource with `form_locked` runs every update in a transaction. The Forge sends each issue of its newsletter once, and a sent issue stays as its readers received it:

```rust,standalone_crate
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

`form_locked` may be `async`, and because it receives the user, a lock can spare an admin. It locks the form and nothing more: the policy still decides who opens the edit page and who deletes the record, and the record's actions run under their own authorization. An [imported](#the-import) row that would update a locked record fails with the reason.

A form that locks itself from its own values, with no reason to give, uses [`Form::disabled_when`](fields.md#disabling-the-whole-form), which drops the Save button in the same way. A refusal that depends on what the user changed belongs in a [`before_save`](#hooks) hook.

## Hooks

A create or an update goes through these steps, and each hook has its own step:

1. The policy authorizes the write. An update then refuses a record whose [form is locked](#locking-the-form), locks the record's row and compares its [version](#stale-saves).
2. The form's fields and `rules` validate the input. The relationship fields' choices are checked against the related resource's scope and a [tree's](#records-in-a-tree) ancestry, the [extra inputs](#extra-inputs) are decoded, and the uploads are stored.
3. `mutate_before_create(data, user)` or `mutate_before_save(data, record, user)` gets its chance to [change the form's data](#changing-the-forms-data).
4. `before_create(user)` runs, or `before_save(record, user)` with the record as it stood before the save.
5. The model's setters write the record, one per form field, so the model's own hooks and events run as for any other write, or the resource's [replaced write](#replacing-the-write) writes it in their place. A tenant-owned resource writes the request's [tenant](#tenants) in and checks that the tenant owns what it wrote. The relationships that the form edits are then synced.
6. The write's [event](#transactions-and-write-events) is dispatched.
7. `after_create(record, user)` or `after_save(record, user)` receives the saved record.

On a resource with `input`, the hooks of steps 3, 4 and 7 may also take the extra inputs, just before the user.

A delete runs `before_delete(record, user)`, deletes the record, through the model, the resource's `delete_using` or into the [trash](#soft-deletes), dispatches its event, and runs `after_delete(record, user)` with a copy of the record as it was. A bulk delete does the same for each of its records.

Every hook returns `laravel::Result<()>` and may be `async`. An error stops the write, and inside a [transaction](#transactions-and-write-events) rolls it back. A client error, such as `laravel::abort_with(409, "..")`, returns the user to the form with its message in a danger toast and their input still in place. A bulk delete skips each record whose `before_delete` fails, and its toast counts the records it skipped.

A `before_*` hook is where a write is refused, and an `after_*` hook is where work that needs the saved record goes. The Forge caps a writer's drafts, takes a published post out of its writer's hands, deletes a post's licensed cover along with the post, and keeps every member of staff who still writes posts:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::storage;

use crate::models::{Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl PostResource {
    /// A writer holds at most 20 drafts, across the titles they write for.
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

A hook's own queries run as your code writes them, across every tenant: the drafts' cap counts a writer's drafts of both titles, and a staff member keeps their account while they write for either. A hook that should keep to the request's title narrows its query with `halogen::tenancy::key` or the resource's `scoped_query` (see [Shared records and the host's queries](#shared-records-and-the-hosts-queries)). The Forge's posts also use `after_save`, to check that the slug the model derives from the title is free within the title, and to start reindexing the post.

## Changing the form's data

Three hooks rework the form's values as a whole, through a `&mut halogen::form::FormData<M>` that reads and writes each value by its typed column:

- `mutate_before_create(data, user)` and `mutate_before_save(data, record, user)` run after the input is validated and before the model's setters receive it, so they change what the create or the update writes. On a resource with `input`, both may take the [extra inputs](#extra-inputs) before the user.
- `mutate_before_fill(data, record, user)` runs before the edit and View pages, or a simple resource's edit modal, show a record. It changes the values they start from, so the user sees the change and a save writes it.

`data.get(Post::title)` is `None` when the form has no value for the column, and `data.set(Post::title, "..")` takes a value of the column's type. A write takes the form's columns and no others, so a value set on a column that has no field is dropped, the column that holds a record's tenant among them, which the panel writes itself. Each of these hooks returns `laravel::Result<()>` and may be `async`, and an error stops the write just as any [hook's](#hooks) does. The Forge dates a post that an editor publishes without a date, and opens a post that has no reading time with an estimate from its word count:

```rust,standalone_crate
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

A value that depends only on who creates the record needs no hook, since [`Hidden::fill_on_create`](fields.md#who-sees-and-changes-a-field) sets it on its field. A change to a single field's value, such as an address stored lowercased, belongs on that field (see [Derived and transformed values](fields.md#derived-and-transformed-values)).

## Replacing the write

A write has three parts that a resource customizes apart: preparing it, through the [changes to the form's data](#changing-the-forms-data) and the `before_*` hooks; performing it; and following it up, through the `after_*` hooks and the [write events](#transactions-and-write-events). The model's setters perform the write unless the resource replaces them:

| Function | Replaces | Receives | Returns |
|---|---|---|---|
| `create_using(data, user)` | The model's insert | The form's valid values, as a `halogen::form::FormData<M>` | The created record |
| `save_using(record, data, user)` | The model's update | The record as it is stored, and the form's valid values | The saved record |
| `delete_using(record, user)` | The model's delete, or its move to the [trash](#soft-deletes) | The record | `()` |

Each returns a `laravel::Result` and may be `async`. The replacement serves every page and modal of the resource, and a relation manager declares its own as a resource does. A colleague who joins The Forge's staff is invited rather than inserted, so that nobody types a colleague's password: Staff's Create page calls the invitation service that the Settings page's "Invite staff" uses too, and both set a colleague up with the same account and the same mail:

```rust,standalone_crate
# use app::*;
use halogen::form::{Form, FormData, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::invitations;
use crate::models::{Role, User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, slug = "staff", record_title_attribute = User::name)]
impl StaffResource {
    /// A colleague added here is invited, as from the Settings page: an account with a password that
    /// nobody typed, and a mail that asks them to set their own.
    async fn create_using(data: FormData<User>, _user: &User) -> laravel::Result<User> {
        let name = data.get(User::name).unwrap_or_default();
        let email = data.get(User::email).unwrap_or_default();
        let role = data.get(User::role).unwrap_or(Role::Author);
        invitations::invite(&name, &email, role).await
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            Select::new(User::role).enum_options().required(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The replacement takes the place of the model's write and of nothing else, so no write can skip the steps around it:

- the policy authorizes the write, an update checks the [locked form](#locking-the-form) and the record's [version](#stale-saves), and the form and `rules` validate the input;
- `mutate_before_*` changes the data that the replacement receives, and the `before_*` hook runs;
- the write runs in a transaction unless the resource sets `database_transactions = false`, so an error from the replacement rolls back everything around it: an invitation whose mail can't go out leaves no account;
- on a column-owned resource, the data holds the request's [tenant's](#tenants) key in its ownership column, whatever the form sent, and once the replacement returns, the panel checks that the tenant owns the record it wrote, and fails the write with a `403` when it doesn't;
- once the replacement returns, the relationships that the form edits are synced with the record it returns, as Staff's beats are, the counter of `version = ..` counts the save, the write's event is dispatched and the [activity log](activity-log.md) records it, and the `after_*` hook runs.

A create that a resource replaces writes its required columns itself, so the boot doesn't ask its form to write each of them (see [The model](#the-model)). A [nested resource](#nested-resources) creates its records under the parent record that binds them, and fails to compile with a `create_using`. An [import](#the-import) writes its rows through the resource's replacements as the pages do.

A resource whose records no model holds at all goes one step further: its [record store](#a-resource-over-a-store) performs every write, under the same policy, validation, version check and write events, with no model write to replace.

### One action's write

`CreateAction::using(..)`, `EditAction::using(..)` and `DeleteAction::using(..)` replace the write for one action alone, and leave the resource's own pages and its imports on theirs. Each takes an `async fn` or an async closure of the same shape as the resource's replacement, typed by the action's model and the panel's user, through `add_with`, and runs inside the same path:

- `CreateAction::using(..)` in a relation manager's header creates the related record, which the manager then relates to the owner: it attaches it through a `#[belongs_to_many]` relation unless the owner has it already, or writes the owner's key into the manager's `foreign_key`. A manager that could do neither fails to boot.
- `EditAction::using(..)` saves where the action edits in a modal, in a relation manager's rows or a simple resource's list. A resource whose `EditAction` opens its edit page fails to boot with one, since that page saves through the resource's `save_using`.
- `DeleteAction::using(..)` deletes the record of its row, between `before_delete` and `after_delete`.

[Replacing a built-in action's write](actions.md#replacing-a-built-in-actions-write) lists them among the built-in actions. The Forge's editors type a post's tag as they think of it. The post's Tags manager gives them the title's tag of that handle, or else of that name, when there is one, and creates the tag under the request's title otherwise, while the Tags list's own Create keeps the insert that refuses a taken handle. Its queries are its own, so it narrows them to the title with `halogen::tenancy::key`, and writes the title's key into the tag it creates:

```rust,standalone_crate
# use app::*;
use halogen::action::{Actions, AttachAction, CreateAction, DetachAction, EditAction};
use halogen::form::{Form, FormData, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};
use laravel::model::create;

use crate::models::{Post, Publication, Tag, User};

#[halogen::relation_manager(relationship = Post::tags, record_title_attribute = Tag::name)]
impl TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required().max_length(255),
            TextInput::new(Tag::handle).required().alpha_num(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns((TextColumn::new(Tag::name).sortable().searchable(),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
            .add_with::<CreateAction>(CreateAction::using(Self::reuse_tag))
            .add::<AttachAction>()
    }

    /// The title's tag of the typed handle, or else of the typed name, rather than a second one.
    async fn reuse_tag(data: FormData<Tag>, _user: &User) -> laravel::Result<Tag> {
        let publication = halogen::tenancy::key::<Publication>()?;
        let name = data.get(Tag::name).unwrap_or_default();
        let handle = data.get(Tag::handle).unwrap_or_default().to_lowercase();
        let ours = || Tag::query().filter(Tag::publication_id.eq(publication));
        if let Some(tag) = ours().filter(Tag::handle.eq(handle.as_str())).first().await? {
            return Ok(tag);
        }
        if let Some(tag) = ours().filter(Tag::name.eq(name.as_str())).first().await? {
            return Ok(tag);
        }
        create!(Tag { publication_id: publication, name, handle }).await
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DetachAction>()
    }
}
# fn main() {}
```

## Saving the form

While a create or edit form runs past the bottom of the window, its buttons stay in a bar along that edge: Create or Save changes, and Cancel. The user can therefore save a long form from anywhere in it, and as soon as a value changes, the bar says "Unsaved changes". Save is the page's primary action, so the page's header fills none of its own, and toasts rise above the bar rather than cover it. ⌘S, or Ctrl+S, saves from inside any field just as the first button does, and the shortcut sheet that `?` opens lists it. The panel won't boot when a header action of the create or edit page binds the same keys. While a save is on its way, its button shows a spinner and can't send the form twice (see [Validation](fields.md#validation)).

`without_sticky_form_actions` puts the buttons under the form. A form with a [wizard](fields.md#wizards) shows its buttons in the wizard's steps, Create or Save on the last step only, and has neither the bar nor the shortcut. A [section that saves alone](fields.md#saving-a-section-alone) adds a Save button of its own under its fields on the edit page. A [locked form](#locking-the-form) offers no way to save at all, and a [simple resource's](#simple-resources) modal keeps its buttons at its foot.

The form holds on to what the user types until it is saved:

- On a panel with [`unsaved_changes_alerts()`](panel.md#requests-and-writes), leaving a form with unsaved changes asks first, whether through a link, by closing the tab or by reloading it.
- The form keeps its unsaved values in the page's entry of the browser's history, encrypted by the panel's [history encryption](security.md#history-encryption). Returning to the page through the history restores them, under a bar that offers to discard them, while a reload starts the form afresh. Passwords and file uploads are never kept, and the kept values are dropped once the form saves, or when the record's version has changed meanwhile.
- A save that the network fails leaves the form as it is, says "Not saved, you're offline" with a Retry button, and goes through once the browser is back online. The record's version stops that save from overwriting a later one.

`autosave` has the edit page save by itself once the user has stopped changing the form for the delay it gives. The Forge's writers draft long posts that a closed tab must never lose, so a post's edit page saves five seconds after they stop typing:

```rust,standalone_crate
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

An autosave saves the whole form under the policy's `update`, the form's validation, the hooks and the [version check](#stale-saves), so it writes nothing that the Save button wouldn't. Each pause makes one save of every change since the last, never one per keystroke. That save dispatches a single `RecordUpdated` when it changes a column, and nothing when it changes none. It shows no toast and leaves the page's scroll where it was. The bar says "Saving…", then "Saved", or "Not saved" when the input is invalid, a hook refuses the save or the network fails, and the form's errors show under their fields as a save's would.

After a failed autosave, the next one waits for the user's next change. Whatever the user types while an autosave runs stays in the form, unsaved, for the next one. An autosave that another save overtook opens the conflict dialog, as a save does. In a test, `app.halogen().autosave::<PostResource>(post.id, data)` autosaves as the edit page does, and returns to the edit page with no toast.

## After a save

A saved create opens the record it created, and a saved edit stays on its record, so both end on the record's edit page. `Panel::resource_create_page_redirect` and `resource_edit_page_redirect` choose another page for every resource of the panel: `RedirectPage::Index`, `Edit` or `View`. When the user may not open the record page chosen, the save goes to the first of the edit page, the View page and the list that the user may open. Every page that a save leads to is in the panel and the tenant that the request was under.

Some saves stay where they are: "Create & create another" returns to an empty create page, a [section that saves alone](fields.md#saving-a-section-alone) and an [autosave](#saving-the-form) both stay on the edit page, and a [simple resource's](#simple-resources) modal saves and stays on the list.

`create_page_redirect(record)` and `edit_page_redirect(record)` choose the page for a single resource, and return a `ResourcePage` typed by the model's route key. The Forge's community team adds readers from support requests one after another, so a created subscriber takes the team back to the list:

```rust,standalone_crate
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

A save's toast names the model and the record: "Post created" or "Post saved" as its title, the record's [title](#titles-and-headings) as its body, and a View action to the record when the user may view it. The titles come from the panel's catalog, as the messages `resources.notifications.created` and `resources.notifications.saved` (see [Languages](panel.md#languages)).

`created_notification(record)` and `saved_notification(record)` replace that toast with a `halogen::Notification` of their own, or with none when they return `None`. At The Forge, whoever saves a published post learns that readers see the change straight away:

```rust,standalone_crate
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

Redirects and toasts are plain functions of the saved record, so neither one is `async`. An autosave has neither, since the form's bar already says that it saved. A [relation manager](#relation-managers) and a simple resource save in a modal and stay on their page, so they use the toasts but not the redirects. [Testing](testing.md#notifications-and-denied-writes) shows how to assert on a save's toast and on the page it leads to.

## Stale saves

Two people editing the same record never silently overwrite each other's work. The edit page's record carries a version, which the save sends back. The update locks the record's row and compares the versions. When another save changed the record in between, it writes nothing. The edit page then takes the record's current values into the form and asks, for each field that both sides changed, which value to keep.

Every other save of a record sends the version as well: a simple resource's or a relation manager's edit modal, a [record page](#record-pages), a section that saves alone and an autosave. So does the run of an action that [requires the version](actions.md#the-record-as-the-user-saw-it), such as The Forge's Publish, which refuses a post that changed after the editor opened it. A [replaced update](#replacing-the-write) runs only once its record passed the check.

The version is, in order of preference:

1. an integer column that `version = Post::lock_version` names, and that every save increments;
2. the model's `updated_at`;
3. a hash of the edit page's record, which misses changes to the columns that the form doesn't show.

`updated_at` can miss two saves within one second, which a counter catches, so The Forge's posts, on which a writer and an editor work together, count their saves. `without_version_check` turns the check off for a resource, and with it its actions' version. A [record store](#a-resource-over-a-store) gives its records' versions itself, and compares them in its own `update`.

An update that carries a version always runs in a transaction, which keeps the row locked until the write ends, so the check holds on every database. SQLite has no row locks, so each of the panel's write transactions takes the database's write lock before it reads. Of two saves at the same moment, one waits for the other, and the second finds the record changed rather than failing as busy.

## Transactions and write events

`Panel::database_transactions()` runs each of the panel's writes in a database transaction on the model's connection, together with its hooks, its relationship syncs, its [replaced write](#replacing-the-write), the check that its [tenant](#tenants) owns what it wrote and the `at_dispatch` listeners of its write event, so an error anywhere rolls back the whole write. A resource decides for itself with `database_transactions = false` or `true`. Some writes run in a transaction whatever the settings:

- a save that syncs a `#[belongs_to_many]` field, or writes the records of a has-many repeater;
- an update with a [version](#stale-saves) to check;
- every update of a resource that declares [`form_locked`](#locking-the-form), or whose form holds a [tree](#records-in-a-tree).

A [resource action](actions.md#resource-actions) runs on no record, so it opens a transaction of its own when its writes need one. The Forge's subscribers opt out with `database_transactions = false`, since their `after_create` mails the double opt-in link, which mustn't wait on a transaction; their resource is the sample in [Extra inputs](#extra-inputs). A [record store](#a-resource-over-a-store) holds no database transaction, so each of its calls is a write of its own.

Every write dispatches one of the events in `halogen::events`:

- `RecordCreated`, `RecordUpdated` or `RecordDeleted` for a create, an update or a delete, the replaced ones and a store's included;
- `ActionRan` for an action's run on a record;
- `BulkActionRan` for each record that a bulk action ran on.

An event holds the panel's path, the resource's slug, the record's key, the acting user's key, and the changes to the form's columns, each with its value before and after; `event.change("title")` picks out one field's change. An update that changes nothing dispatches nothing. A secret reads `[redacted]`: the value of a `PasswordHash` or `Encrypted` column, or of one that the model doesn't serialize. An extra input is no column, so the changes never list one.

A listener marked `at_dispatch` runs inside the write's transaction, and what it stores commits or rolls back along with the write. The panel's [activity log](activity-log.md) records each write that way, with the tenant that it ran under. The Forge's headlines make its posts' links, so a retitled post keeps its old link as a redirect, which commits with the new title:

```rust,standalone_crate
# use app::*;
use halogen::events::RecordUpdated;
use laravel::event::{Event, listener};
use laravel::model::create;
use laravel::str::Str;

use crate::models::{Redirect, RedirectStatus};

/// Keeps the old link of a post whose headline a save of the panel changed.
#[listener(at_dispatch)]
pub async fn keep_old_post_link(event: Event<RecordUpdated>) -> laravel::Result<()> {
    let Some(title) = event.change("title").filter(|_| event.resource == "posts") else {
        return Ok(());
    };
    let (Some(old), Some(new)) = (title.old.as_str(), title.new.as_str()) else {
        return Ok(());
    };
    create!(Redirect {
        post_id: event.key.as_i64(),
        from_path: format!("/posts/{}", old.slug()),
        to_path: format!("/posts/{}", new.slug()),
        status: RedirectStatus::MovedPermanently,
    })
    .await?;
    Ok(())
}
# fn main() {}
```

Every other listener runs after the transaction commits. A job that a hook dispatches learns who wrote, and in which panel, from the hidden context values `halogen::events::ACTOR` and `PANEL`, and which tenant the write ran under from `halogen::tenancy::key`. [Testing](testing.md#write-events) shows how to assert on the events.

## Soft deletes

A resource that names a nullable time column in `soft_deletes`, as `soft_deletes = Comment::deleted_at`, puts the records that it deletes in the trash rather than deleting their rows: its delete sets the column to the current time through the model. The column must be an `Option<Timestamp>`, or the resource fails to compile. The policy then needs `restore(user, record)` and `force_delete(user, record)` as well, and fails to compile without them. A [nested resource](#nested-resources) deletes its records for good and takes no `soft_deletes`.

The list, its counts, `scoped_query`, a relationship select's options and a relation manager's rows leave the trash out, and a [trashed filter](filters.md#trashed-filters) shows it again. A record's own pages and actions still reach a trashed record by its key, within the scope and the tenant. The delete runs [hooks](#hooks) and dispatches `RecordDeleted` as any delete does, and a resource's `delete_using` takes the place of the move to the trash.

The built-in delete skips its confirmation, since its toast takes the delete back: the toast stays until the user closes it, and offers Restore to a user whom the policy's `restore` allows. The built-in `RestoreAction`, `ForceDeleteAction` and their bulk forms serve the records in the trash. The Forge's moderators delete comments, its editors restore them, and its admins delete them for good. [Soft deletes](actions.md#soft-deletes) describes the actions, the toast and the events.

## Exports and imports

A resource's list can hand its records out as a file and take records in from one:

- `fn export` configures the export, which downloads the records that the list's search, filters, tab and sort select, or the rows selected in the table;
- `fn import` configures the import, which writes records from a CSV file or an Excel workbook.

Both are [built-in actions](actions.md#built-in-actions), and the list's header shows them unless the resource places them elsewhere. `add_export()` and `add_import()` put one in `index_header_actions` or `toolbar_actions` (see [Resource actions](actions.md#resource-actions)), and `ExportBulkAction` exports the selection from among the bulk actions. The panel won't boot when a resource places one that it doesn't configure, configures one that it places nowhere, or places one anywhere else.

Both read and write as the list does. An export holds the records of the list's scope, and of the request's tenant for a tenant-owned resource, whether it streams or queues. An import updates only the records within them, creates its records under the request's tenant, and looks a relationship column's record up within the related resource's scope, so a cell that names another tenant's category matches nothing.

The Forge's editors send their syndication partners the list of posts with each one's original URL and tags, and import the partners' feeds back. A partner names sections of its own and writes the end of its licence day first. The import reads that date into the post's expiry, and files an article whose section the magazine lacks under News:

```rust,standalone_crate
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

### The export

An export writes the table's columns as the user sees them, formatted as the table formats them, without what only a screen can show, such as colors, icons and truncated text. An `ExportColumn` for one of the table's columns changes how the export writes it, and one for a column that the table doesn't show adds it. `columns` takes a tuple of columns of any types, or an array of columns of one type. A column that the table withholds from the user, because it is hidden or its `visible_when` denies them, stays out of their file.

| `ExportColumn` | What it writes |
|---|---|
| `new(Post::canonical_url)` | The column's value. |
| `relationship(Post::tags, Tag::name)` | The related records' values, a to-many relation's joined by commas, or by `separator("; ")`. |
| `count(Post::comments)`, `sum(..)`, `avg(..)` | An aggregate of the related records, computed as the table's aggregate columns compute it. |
| `.state(\|post: &Post\| post.word_count())` | Whatever the closure computes from the record. |
| `.format(\|stage: Stage\| stage.to_string())` | Each value as the closure writes it, a list's items one at a time. |
| `.label(..)`, `.prefix(..)`, `.suffix(..)`, `.limit(n)` | The header's text, text before or after every cell that isn't empty, and each cell cut to `n` characters. |
| `.without_formula_injection_protection()` | The cells exactly as they are, for a column whose values are all trusted (see [Security](security.md#exports-and-imports)). |

The Export button opens a dialog that says how many records the file will hold, and lists the export's columns as checkboxes: checked when the table shows the column, unchecked when the table hides it until the user shows it. `without_default_selection()` starts the dialog with every column unchecked, so the user chooses each one. An export offers CSV alone unless `formats([ExportFormat::Xlsx, ExportFormat::Csv])` offers both kinds of file, with the first chosen until the user picks another. Whatever order the user checks the columns in, the file keeps the export's order.

A CSV file is UTF-8 with a byte order mark, so Excel opens it as such. It streams to the browser as it is written, with no queue worker, up to `max_rows` rows (50,000 by default) within `timeout` (5 minutes). A download that runs out of time stops, and the browser marks it failed rather than keeping a file that looks complete. The export reads the records 500 at a time, in the list's order and with the relations its columns show. Each batch starts after the last record of the one before, by the sorted columns and the key, so a batch deep in a large list costs what the first one does, and records that sort alike are each written once.

Some exports run over a queue batch instead, and a [database notification](panel.md#database-notifications) gives the user who asked for one a link to the file:

- a list above `max_rows`;
- an export marked `queued()`;
- an XLSX workbook, which can't be sent while it is written, so it always queues.

A queued export has no row cap. As it starts, one query reads the keys of the records that the list holds, in the list's order, and writes them to the files disk, 10,000 to a file, which freezes the export's records: the batch has a job for each file of keys, and each job reads the records of its own keys, a page at a time, and writes them in the order that the query read them. A record that the list held at the start is therefore written once, however a change of its values moves it in the list's order while the jobs run, and whatever decides the order, a `#[sort]` method or a relationship's column included. A record added since waits for the next export, and one deleted since, or that the user's query scope or the export's filters leave out by then, is left out. Each job runs under the panel and the tenant of the request that started the export, so its queries keep to that tenant. Each job appends its rows to a part of the file on the files disk. Once every job has run, the batch's callback writes the file from the parts as streams and sends the notification, whose link leads under the tenant, and the keys and the parts are deleted whether the batch finished, failed or timed out. Neither a job nor the callback holds more than a page of rows in memory, so a list of a million records takes the memory of a short one.

The `xlsx` feature writes workbooks and is on by default. A workbook's cells hold text and numbers, never formulas, and its rows go on over further sheets beyond what one sheet holds. It is written a row at a time through temporary files, so a workbook of a million rows takes the memory of one. An export that may queue needs the panel's database notifications, or the panel fails to boot. Without them, a streamed export refuses a list above its cap, which the user narrows first.

`ExportBulkAction`, among the toolbar's bulk actions, opens the same dialog for the selected records, with the export's columns, formats, row cap and queue. Its file holds the selected records alone, among those that the list's search, filters and tab select. The panel won't boot when the resource has no `fn export`. The Forge's community team sends a sponsor the readers who opted into the sponsor's edition:

```rust,standalone_crate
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

`laravel make:halogen-exporter Post` writes an `fn export`. `--generate` adds the model's columns that the table doesn't show, and `--xlsx` offers a workbook.

### The import

The Import button opens a dialog that takes a CSV file or an Excel workbook, and maps the file's headers to the import's columns. Each column reads the header that the user picks for it, or else the header that matches its label, its name or one of its `guess`es, ignoring case. The dialog reads a CSV file's header row just as the server does, and offers its headers for each column with the matching one already picked; the server alone matches a workbook's headers. The panel reads the whole file during the request, and tells a workbook from a CSV file by its bytes rather than its name:

- A CSV file's cells are separated by whichever of commas, semicolons, tabs and bars its header holds most. Its encoding is UTF-8 or UTF-16 when a byte order mark says so, otherwise UTF-8 when it reads as UTF-8, and Windows-1252 when it doesn't, as Excel saves a CSV file on Windows.
- An Excel workbook, `.xlsx`, is read through the `xlsx` feature, from its first sheet: a date as `2026-12-07`, a whole number without a trailing `.0`, and a formula as its last result.
- `header_offset(n)` skips the `n` rows above the header, such as a sheet's title, and blank rows count for nothing.
- A file is refused with a `422`, before any of its rows is written, at the first cap that it reaches: `max_bytes` (20 MiB), `max_rows` (10,000), 200 columns, 32 KiB in a cell, and, for a workbook, files that unpack to more than ten times `max_bytes`, which the panel reads from the archive's directory before it opens a sheet. A file that is neither CSV nor a workbook, one with no row below its header, and one that maps no header to a column with `required_mapping()` are refused in the same way. The import's route takes uploads up to the largest `max_bytes` among the panel's imports.

Each row then goes through the resource's form, as a write from the create or the edit page does:

- the form's rules validate it, a `unique` rule within the tenant's records for a tenant-owned resource, and it needs the policy's `create` or `update`;
- it updates only records within the query scope and the tenant, and fails when it would update a record whose [form is locked](#locking-the-form);
- it creates its records under the request's tenant, as the create page does;
- it runs the hooks, the changes to the form's data and the write events, and writes through the resource's [replaced write](#replacing-the-write) where it has one, but never through an action's;
- it carries no [extra input](#extra-inputs), so its hooks receive each one at its `#[serde(default)]`.

A cell becomes the value that its field sends, the way a query string's text does: `"true"` or `"1"` for a boolean, `"5"` for a number, a list's items separated by commas, and a blank cell `null`. An `ImportColumn` shapes how its cells are read:

| `ImportColumn` | What it does |
|---|---|
| `new(Post::title)` | Writes the column through its form field, which validates it. |
| `relationship(Post::category_id, Category::name)` | Writes the key of the related record whose `name` is the cell, among those within the related resource's scope. A cell that matches none fails its row. |
| `.fallback("News")` | Takes the related record named `"News"` when a relationship column's cell matches none. |
| `.cast(\|cell\| ..)` | Rewrites the cell's text first, such as a date written day first. `None` leaves the cell blank. |
| `.separator("\|")` | Splits a list column's cell at a separator other than a comma. |
| `.ignore_blank_state()` | Keeps the record's value when the cell is blank, rather than clearing it. |
| `.guess(["E-mail"])` | Maps more headers to the column. |
| `.required_mapping()` | Refuses a file that maps no header to the column. |
| `.sensitive()` | Keeps the column's cells out of the file of the rows that failed. |
| `.example("ann@example.com")` | The column's cell in the example file. |
| `.label(..)` | The column's name in the dialog, which is its form field's label unless set. |

`resolve_record(Post::canonical_url)` makes the import an upsert. A row updates the record whose column holds the value that the row's field writes, after its `cast`, and creates one when no record does. `update_only()` updates the records it finds and creates none, so a row that finds no record fails. `fill_on_create(Subscriber::source, "import")` sets a column on the records that the import creates, and on no others.

The import runs on a durable [workflow](https://laravel.com/rust/docs/workflows), `{Resource}Import`, which the resource generates beside itself. It writes the rows in chunks of `chunk_size` rows (100 by default), a job for each chunk, in queue batches of ten chunks, and waits for each batch once. Each job runs under the panel and the tenant of the request that started the import, and checks the panel's access rule and the policy again before it writes. A row that fails lands in a file of failures with its reason, while the other rows are written. Once the last batch ends, a notification tells the user how it went, with a link to a CSV of the rows that failed and why.

The run survives a worker that stops halfway: its next advance goes on from the pending batch, and a chunk whose job stopped runs again in the run, skipping the rows that it wrote. Each row is recorded with its write, in the same transaction, in the `imported_rows` table, so a row is written once however often its chunk runs. A user runs one import into a resource at a time, and a second file is refused until the first has finished. `laravel workflow:cancel {id}` stops an import, whose rows written so far stay written. An import that failed, such as one whose user lost access to the resource halfway, keeps its file and the record of the rows it wrote until [`halogen:prune`](deployment.md#pruning) deletes them past the exports retention, so `laravel workflow:retry {id}` resumes it from the step that failed without writing a row twice. The import needs the workflow tables and the `imported_rows` table, whose migrations are in [Deployment](deployment.md#imports-and-workflows).

The panel won't boot with an import and without database notifications. It won't boot either when the import has no columns, imports a column twice, writes a column or a `fill_on_create` value that no field of the form writes, gives a `fallback` to a column that isn't a relationship, resolves records by a column it doesn't import, or is `update_only()` without `resolve_record`.

The dialog's "Download example CSV" link, `GET {panel}/{resource}/import/example`, downloads an example file: a header of the columns' labels, and a row of their examples, with each cell kept from running as a formula. `laravel make:halogen-importer Post` writes an `fn import` with a column for each of the form's fields.

### Who may export and import

Two optional policy methods, `export(user)` and `import(user)`, decide who may export and import a resource's records. The resource asks them through `halogen::ResourceAbility::Export` and `ResourceAbility::Import`, and falls back on the policy's other methods when one is missing:

| Ability | What it needs |
|---|---|
| `Export` | `view_any`, then the policy's `export`, which allows when the policy has none. |
| `Import` | The policy's `import`, or without one `create`, or `view_any` for an import that is `update_only()`. |

For a user whom the ability refuses, the list leaves out the Export and Import buttons and `ExportBulkAction`. The panel asks again when an export or an import starts, before a download, in every job, and for the file of an import's failed rows and for the example file. At The Forge, readers' addresses leave the panel only through the community team:

```rust,standalone_crate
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

### The files

A queued export's file, and an import's rows and the file of its failures, live on the panel's [files disk](panel.md#requests-and-writes), or on the disk that `file_disk("exports")` names on the `ExportAction` or the `ImportAction`. They stay for the panel's `exports_retention`, a week unless `.exports_retention(30.days())` or another span in days of 24 hours or shorter units sets it. Past that, the link in the user's notification answers `410` with a page that says the file expired, even before the scheduled [`halogen:prune`](deployment.md#uploads-and-files) deletes it. [Security](security.md#exports-and-imports) covers formula injection, the caps on an import's file, who may download the files, and which disks may hold them.

## Records from a store

Some records live where no model reads them: the files of a disk's folder, or the entries that another service keeps. A `halogen::store::RecordStore<U>` holds such records for a user of type `U`. It is a [`TableSource`](columns.md#tables-from-other-sources) whose rows are the records, a struct that derives `halogen::Row`, so it lists them page by page as a source fills a table, with the same `SORTABLE`, `SEARCHABLE` and `FILTERABLE`, and it finds, creates, updates and deletes them as far as it says it can. A store fills a [schema page's table](panel.md#a-table-under-the-form) through `PageTable::source` as any source does, and a [resource over it](#a-resource-over-a-store) gives its records a list and pages of their own.

The record's field marked `#[row(key)]` names it, as `halogen::store::record_key(&record)` gives it: a string as it is, and a number as its text. Every sort of the list ends with the key, so a record never shows on two pages or on none, which is why a store must sort by its key. Every method receives the user, so a store reaches only the records that the user may see, and a key outside them is a record that it doesn't find. In a panel with tenants, a store whose records belong to a tenant reads the request's tenant with `halogen::tenancy::key` in each method, and treats another tenant's record as one that it doesn't find.

### What a store can do

Besides `records`, a store implements the methods that its `CAPABILITIES` name, and a method that it doesn't name fails when it is called:

| Method | Capability | What it does |
|---|---|---|
| `find(key, user)` | `Capability::Find` | The record whose key is `key`, or `None` when the user has none. A View page, an edit page and every record action need it. |
| `create(data, user)` | `Capability::Create` | Creates a record from the form's valid values, a `FormData` of the record, and returns it. |
| `update(key, version, data, user)` | `Capability::Update` | Writes the form's valid values over the record, and returns `Stored::Saved` with the record it holds then, or `Stored::Stale` with the record as it is when its version differs from `version`, writing nothing. |
| `delete(key, user)` | `Capability::Delete` | Deletes the record. |

`version(record)` gives a record's version, such as its modification time or a hash of its contents, which an edit page holds and an update receives back, so that a save that another save overtook writes nothing, as a model's [stale save](#stale-saves) does. A store whose records have no version returns `None`, and a resource over it then compares a hash of the edit page's record.

`store_problems::<User, S>(owner, uses, &table)` lists what a resource that holds its records in the store `S` and does what `uses` says with them would need that `S` can't do, each as a sentence that names both: a View page over a store that doesn't find, a Create page over one that doesn't create, an Edit page over one that doesn't update, a delete action over one that doesn't delete, another record action over one that doesn't find, and a store that doesn't sort by its record's key, beside what the table claims that the source can't do, as `source_problems` lists it. A resource over a store runs the same check as it boots.

The Forge's writers attach pictures to their articles in the post's rich editor, which keeps them on the private `local` disk, in its `posts/` folder, beside the licensed covers, and no table lists them. A store over the folder lists them by name and size through laravel-rust's [storage](https://laravel.com/rust/docs/filesystem), finds one by its file name and deletes it:

```rust,standalone_crate
# use app::*;
use halogen::store::{Capability, RecordStore, StoreUse, store_problems};
use halogen::table::{SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde::Serialize;

use crate::models::User;

/// A picture that a writer attached to an article, named by its file name in the folder.
#[derive(halogen::Row, Serialize, Clone)]
pub struct Picture {
    #[row(key)]
    pub name: String,
    pub size: i64,
}

/// The pictures of the `local` disk's `posts/` folder, which every editor sees alike.
pub struct Pictures;

impl Pictures {
    /// The picture named `name`, which leaves the folder through no `/`.
    async fn picture(&self, name: &str) -> laravel::Result<Option<Picture>> {
        let disk = storage::disk("local")?;
        let path = format!("posts/{name}");
        if name.contains('/') || name.starts_with('.') || disk.missing(&path).await? {
            return Ok(None);
        }
        let size = i64::try_from(disk.size(&path).await?)?;
        Ok(Some(Picture { name: name.to_owned(), size }))
    }
}

impl TableSource<User> for Pictures {
    type Row = Picture;

    const SORTABLE: &'static [&'static str] = &["name", "size"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Picture>> {
        let paths: Vec<String> = storage::disk("local")?.files("posts").try_collect().await?;
        let mut pictures = Vec::new();
        for path in paths {
            if let Some(picture) = self.picture(path.trim_start_matches("posts/")).await? {
                pictures.push(picture);
            }
        }
        for &(field, direction) in query.sort.iter().rev() {
            pictures.sort_by(|a, b| {
                let order = match field {
                    "size" => a.size.cmp(&b.size),
                    _ => a.name.cmp(&b.name),
                };
                if direction == SortDirection::Desc { order.reverse() } else { order }
            });
        }
        let total = pictures.len() as u64;
        let rows = pictures.into_iter().skip(query.offset() as usize).take(query.per_page as usize).collect();
        Ok(SourcePage { rows, total: Some(total) })
    }
}

impl RecordStore<User> for Pictures {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Picture>> {
        self.picture(key).await
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        storage::disk("local")?.delete(&format!("posts/{key}")).await
    }
}

/// The pictures, the largest first.
pub fn pictures() -> Table<Picture> {
    Table::new()
        .columns((TextColumn::new(Picture::name), TextColumn::new(Picture::size).numeric(0).sortable()))
        .default_sort(Picture::size, SortDirection::Desc)
        .paginated([25, 50])
}

# fn main() {
let uses = StoreUse { view: true, delete: true, ..StoreUse::default() };
assert!(store_problems::<User, Pictures>("The media library", uses, &pictures()).is_empty());
# }
```

The Forge's own `MediaStore`, in `app::stores`, keeps each picture's modification time as well, gives that time with the size as its version, searches the names, and renames a picture as its update. A rename keeps the picture's extension, refuses a name that another picture of the folder holds, so no picture is overwritten, and follows the picture into the articles that show it, whose content holds its path. One photo desk keeps the images of both titles, so the store reads no tenant.

### A resource over a store

`#[halogen::resource(store = MediaStore, policy = MediaPolicy)]` puts a store's records in the panel as `model = ..` puts a model's. The store's record type is the resource's model: the form's fields, the table's columns and the infolist's entries bind its fields through `#[derive(halogen::Row)]`, so a misspelt field still fails `cargo check`. The macro implements `halogen::store::StoreResource` for the resource, beside `ModelResource`, and Halogen implements `Resource` for every such resource, so `.resource::<MediaResource>()` registers it as any other. Each call takes the store from the application's container, as a handler's `Inject<S>` would, so a store that holds a client or a disk registers once, as a laravel-rust `#[singleton]`.

The resource keeps what a model's resource guarantees around each write:

- the policy authorizes every read and write, with the methods of [Authorization](#authorization): `view_any`, `create`, `update`, `delete`, and `view` with `view = true`. A store deletes for good, so there is no restore or force delete;
- the form's fields and its `rules(user, record)` validate the input before the store's `create` or `update` receives it, and an error that the store returns, such as an `InvalidInput`, shows under its fields;
- a save sends the record's version, the store's own or else a hash of the edit page's record, and a stale one opens the conflict dialog as a model's [stale save](#stale-saves) does;
- every write dispatches its [write event](#transactions-and-write-events) with the changes to the form's fields, and the [activity log](activity-log.md) records it, unless the resource sets `without_activity_log`;
- record actions, bulk actions and the edit and View pages' header actions run under the policy and their own `authorize`, on the record that the store finds.

A store holds no database transaction, so each of its calls is a write of its own: a bulk action runs on the records one at a time, and an [atomic](actions.md#all-or-nothing) one fails its run.

The resource has a list, and a Create, an edit and a View page unless `without_create_page`, `without_edit_page` or `without_view_page` leaves one out; a page left out answers `404`, and nothing links to it. Its default actions follow its pages and its store: each row holds Edit when it has an edit page and Delete when its store deletes, the selection bar holds the bulk delete when its store deletes, the edit page's header holds View and Delete as far as those exist, and the View page's header holds Edit. `MediaResource::url(ResourcePage::Edit("hanoi-meetup-room.jpg"))` builds a page's URL from the record's key as text.

The macro takes `store`, `policy` and, as a model's resource does, `user`, `slug`, `model_label`, `plural_model_label`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation`, `record_title_attribute`, `view`, `without_version_check`, `without_activity_log`, `max_content_width`, `without_sticky_form_actions`, `autosave`, `cluster` and `requires_tenant_subscription`, besides the three opt-outs of its pages. It takes no ownership argument: in a panel with tenants, the panel's check that every resource declares whose its records are passes a store's resource, whose store decides (see [Tenants](#tenants)). Its labels derive from the record's type, so `MediaFile`'s records are "media files" at `media-files` until `slug` and the labels say otherwise. Its block declares `form` and `table`, and may declare `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`.

What stands on a model fails to compile, with an error that says the store lists, finds and writes the records itself: `model` beside `store`, the arguments `version`, `input`, `parent`, `soft_deletes`, `simple`, `database_transactions`, `without_projection`, `discussions` and the global search's, a `query`, the hooks, the replaced writes, an export or an import, relation managers, a sub-navigation, widgets, a navigation badge, the list's and the create page's header actions, the redirects and toasts of a save, and a `#[filter]`, `#[search]` or `#[sort]` method. The panel won't boot, and names the resource and the store, when:

- a page or an action needs what the store's capabilities don't name, such as an edit page over a store that doesn't update, with the opt-out that leaves the page out;
- `EditAction` or `ViewAction` opens a page that the resource leaves out;
- the store doesn't sort by its key, or the table sorts, searches or filters in a way that the store doesn't;
- a field is `unique`, which only a model's table can check, or is named `version` while the version check holds;
- the table has tabs, groups or cursor pagination, which narrow, order and page a model's query.

A store's records aren't another resource's relationship options, and a resource over a store has no relation managers, global search or navigation badge; each waits on its own work.

The Forge's Media library lists the pictures of the rich editor's folder, the newest first. An editor renames one for what it shows, and the articles that show it follow, deletes the ones that no article shows, such as the photos of a write-up that never ran, and the board browses them, while writers and moderators get a `403`:

```rust,standalone_crate
# use app::*;
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};

use crate::admin::navigation::Desk;
use crate::policies::MediaPolicy;
use crate::stores::{MediaFile, MediaStore};

/// The images that writers attach to their articles, which the store reads from the editor's folder.
/// Images arrive through the editor, and one has nothing to show beyond its row.
#[halogen::resource(
    store = MediaStore,
    policy = MediaPolicy,
    slug = "media",
    model_label = "image",
    plural_model_label = "images",
    navigation_label = "Media",
    navigation_icon = Icon::Images,
    navigation_group = Desk::Newsroom,
    navigation_sort = 3,
    record_title_attribute = MediaFile::name,
    without_create_page,
    without_view_page
)]
impl MediaResource {
    fn form(form: Form<MediaFile>) -> Form<MediaFile> {
        form.components((TextInput::new(MediaFile::name)
            .label("File name")
            .helper_text("Name the image for what it shows, keeping its extension, as hanoi-meetup-stage.jpg.")
            .required()
            .max_length(255),))
    }

    fn table(table: Table<MediaFile>) -> Table<MediaFile> {
        table
            .columns((
                TextColumn::new(MediaFile::name).label("File name").sortable().searchable(),
                TextColumn::new(MediaFile::size).numeric(0).suffix(" bytes").sortable(),
                TextColumn::new(MediaFile::modified_at).label("Uploaded").since().sortable(),
            ))
            .default_sort(MediaFile::modified_at, SortDirection::Desc)
            .paginated([25, 50])
    }
}
# fn main() {}
```

`MediaPolicy` lets the editors and admins rename and delete, the viewers browse, and nobody create, since images come from the editor. Its `delete` is `async`: it asks whether an article's content holds the picture's path, and denies an editor the delete of one that it does, with "An article shows this image: take it out of the article first.", so the row offers no Delete there.

### Testing a store

`halogen::testing::assert_store_conforms::<S, _>(&app, fixtures)` holds a store to the contract above, as a page over it relies on it. It takes the store from the application's container, as the resource does, so the store is registered as a service: `MediaStore` registers itself with laravel-rust's `#[singleton]`. A `StoreFixtures` names, as a user sees the store, the keys of every record that it holds for them, and what the test tries:

| `StoreFixtures` | What the store must do |
|---|---|
| `new(&user, keys)` | List those records and no others, over pages of two that repeat none and miss none, in the same order on every read, with a total that counts them all when it gives one, and find each by its key as it lists it. |
| `.search(search, keys)` | Find those records for the search, and no others. A store that searches needs it, and one that doesn't refuses it. |
| `.sort(field)` | Order the records by the field both ways, and the records whose values tie by their key, as its list by the key alone orders them. Two of the records at least must tie on the field. A store that sorts by any field besides its key needs it. |
| `.outside(key)` | Neither list nor find the record of a key outside the user's scope. |
| `.create(data)` | Create a record from the data, which it then finds and lists. A store that creates needs it. |
| `.update(key, data)` | Refuse an update of the record with a version that isn't its own as `Stored::Stale`, with the record as it is and nothing written, then save one with its own version. A store that updates needs it. |

A store that deletes then deletes the record that it created or updated, and neither finds nor lists it afterwards. The kit panics with the first step that the store fails, naming the store and the step. A store whose records belong to a tenant names another tenant's record with `.outside(key)`, and its resource meets [`assert_tenant_isolation`](testing.md#tenants) as a model's resource does. The Forge holds its `MediaStore` to it over a fake `local` disk, on a photo that a writer attached twice under two names, which tie on their size, and a licensed cover outside the folder that the library must never reach:

```rust,no_run,test_harness
use app::models::{Role, User};
use app::stores::{MediaFile, MediaStore};
use halogen::form::FormData;
use halogen::testing::{StoreFixtures, assert_store_conforms};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_media_store_conforms(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    local.put("posts/hanoi-room.jpg", "the room from the back").await?;
    local.put("posts/hanoi-room-copy.jpg", "the room from the back").await?;
    local.put("posts/saigon-stage.jpg", "the stage").await?;
    local.put("covers/rust-release.jpg", "a licensed cover").await?;
    let editor = User::factory().role(Role::Editor).create().await?;

    let mut renamed = FormData::new();
    renamed.set(MediaFile::name, "hanoi-room-wide.jpg");
    let fixtures = StoreFixtures::new(&editor, ["hanoi-room.jpg", "hanoi-room-copy.jpg", "saigon-stage.jpg"])
        .search("hanoi", ["hanoi-room.jpg", "hanoi-room-copy.jpg"])
        .sort(MediaFile::size)
        .outside("../covers/rust-release.jpg")
        .update("hanoi-room-copy.jpg", renamed);
    assert_store_conforms::<MediaStore, _>(&app, fixtures).await
}
```

The resource over a store is tested as any resource is, by its record's key as text: `app.halogen().index::<MediaResource>()`, `edit::<MediaResource>("hanoi-room.jpg")`, `update::<MediaResource>(key, data)` with the version that the edit page held, and `call_action::<MediaResource, DeleteAction>(key, ())`, with `assert_write_event` for the events (see [Testing](testing.md#writing-records)). The Forge's tests rename a picture from its edit page and refuse a rename from a page opened before a writer replaced the picture, keep a picture that an article shows, let the board browse without changing anything, and give writers and moderators a `403`.

## Linking to a resource's pages

A resource builds the absolute URLs of its own pages from a `ResourcePage`: `Index`, `Create`, `Edit(&key)` or `View(&key)`, as in `PostResource::url(ResourcePage::Edit(&post.id))`. The key is typed as the model's route key, so a key of any other type fails to compile; a resource over a store takes its record's key as text. `url` links into the panel `halogen::Admin`, and `url_in::<Write>(page)` into the panel whose ID type is `Write`, for a resource that both panels register (see [Several panels](panel.md#several-panels)). The Forge's notifications about a post link to its edit page, where the post's writer and reviewer work on it:

```rust,standalone_crate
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

The URL follows the resource wherever it lives:

- in a panel with tenants, it sits under the request's tenant, as `/admin/forge/posts/12/edit`, or on the tenant's host with a [tenant domain](panel.md#tenant-domains), and in a job that a request dispatched, under that request's tenant; outside both, it is the panel's own path, which leads the user to their default tenant;
- a resource in a [cluster](#a-resource-in-a-cluster) lives under the cluster's path, as `/admin/website/redirects`;
- a [simple resource](#simple-resources) opens its modal on the list, so `TagResource::url(ResourcePage::Edit(&tag.id))` gives `/admin/tags?edit=12`;
- a [nested resource's](#nested-resources) pages live under a parent record, so its `url` takes the parent's key first, as `AgendaItemResource::url(&meetup.id, ResourcePage::Index)` for a meetup's Agenda page;
- a [record page](#record-pages) builds its URL from the record, as `SeoPreviewPage::url(&post)`.

Code that can't name the resource's type builds the URL from the panel's user type, the panel's ID type and the resource's slug instead, as `ResourcePage::Edit(&key).url::<User, Admin>("posts")`. A link to `PostResource::action_url::<Publish>(&post.id)` opens the list with an action's modal open on a record (see [Linking to an action](actions.md#linking-to-an-action)).

The create page fills its fields from its URL's `fill` query, as in `/admin/comments/create?fill[post_id]=12`, with `fill[tags][]=..` repeated for each item of a list. `create_url_with` builds such a URL from typed values. A post's View page offers "Add comment", a [URL action](actions.md#url-actions) that opens the comment form with the post already chosen:

```rust,standalone_crate
# use app::*;
use crate::admin::resources::CommentResource;
use crate::models::{Comment, Post};

/// The comment form, with `post` chosen.
pub fn add_comment(post: &Post) -> laravel::Result<String> {
    CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))
}
# fn main() {}
```

The page takes a value only for a field that a create writes, that the user may see and change, and whose column accepts the value. It ignores the rest: a value for a field hidden from the user or locked by `editable_by`, for a [`fill_on_create`](fields.md#who-sees-and-changes-a-field) column, for the column that holds a record's tenant, for an [extra input](#extra-inputs) or for a name it doesn't know, and a value that its column doesn't accept. Such values only decide where the form starts, so the save validates and authorizes them like anything else the user types.

## How a request goes through Halogen

Most surprises make sense once you follow a request along its path:

1. The panel's own middleware stack receives the request, with its cookies, session, CSRF protection and Inertia, and your `web` middleware never sees it.
2. `Authenticate` sends a guest to the panel's login page, and answers `403` to a logged-in user whom the panel's access rule refuses. For a user it lets in, it hands the panel's [form defaults](panel.md#form-defaults) to the forms that the request builds.
3. In a panel with tenants, the panel finds the tenant that the URL names, answers `404` when it doesn't exist or the user doesn't belong to it, keeps its key in the request's hidden context, and checks its subscription when the resource needs one (see [Under a tenant](panel.md#under-a-tenant)).
4. The resource's handler asks the policy, and finds the record within the tenant's records and the resource's `query` scope, or through its store's `find`. A nested resource's handler finds its parent record first, and then the record among the parent's.
5. A write refuses a record whose form is locked, validates its input against the form's fields and your `rules`, and checks its relationship choices. It applies the changes to the form's data and runs the `before_*` hook. It then calls the model's setter for each field that the page shows and the user may change, or the resource's or the action's [replaced write](#replacing-the-write), or its store's write, checks that the tenant owns what it wrote, dispatches its write event and runs the `after_*` hook. It redirects, with its toast, to the page that [After a save](#after-a-save) chooses, or back to a simple resource's list.
6. The response is an Inertia page whose props, typed in Rust, hold the resource's schema with its `v` version, the page's [heading](#titles-and-headings), and the records, each cut down to what the page shows. The panel's chosen [renderer](renderers.md) draws the page from those props: with `.renderer::<React>()`, that is the React bundle which the `halogen-react` crate embeds and the panel serves under `/vendor/halogen-react/`. The browser keeps the page encrypted in its history, so it can't be restored after a logout (see [Security](security.md#history-encryption)).
