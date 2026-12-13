//! Procedural macros for Halogen's Laravel Rust resources, pages, actions and typed inputs.
//!
//! Applications normally use the macros re-exported by `halogen`, such as `#[halogen::resource]`.
//! Direct imports from this crate use the same runtime traits.
//!
//! # Example
//!
//! Derive the labels shown for product statuses:
//!
//! ```
//! use halogen::HasLabel;
//!
//! #[derive(halogen_macros::HasLabel)]
//! enum ProductStatus {
//!     Draft,
//!     #[label("For sale")]
//!     Active,
//! }
//!
//! assert_eq!(ProductStatus::Active.label(), "For sale");
//! ```
//!
//! Read the [resource guide](https://halogenhq.dev/rust/docs/0.x/resources)
//! for model, policy and builder declarations.

#![warn(missing_docs)]

mod access_token;
mod action;
mod activity_log;
mod args;
mod blocks;
mod catalog;
mod cluster;
mod collaboration_draft;
mod columns;
mod database_notification;
mod discussion;
mod import;
mod input;
mod multi_factor_authentication;
mod oauth_store;
mod options;
mod page;
mod relation_manager;
mod resource;
mod row;
mod saved_view;
mod store;
mod widget;

use proc_macro::TokenStream;

/// Labels each variant of a unit-only enum: `#[derive(halogen::HasLabel)]` implements
/// `halogen::HasLabel` with the variant's `#[label("In review")]`, or the message of its
/// `#[label(Portal::InReview)]`, a key of a `halogen::i18n::Catalog`, in the request's locale, or else
/// its name in sentence case, as "In review" for `InReview`.
#[proc_macro_derive(HasLabel, attributes(label))]
pub fn has_label(item: TokenStream) -> TokenStream {
    options::expand_label(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Colors each variant of a unit-only enum: `#[derive(halogen::HasColor)]` implements
/// `halogen::HasColor` with the variant's `#[color(Success)]`, a `halogen::Color` variant, which
/// every variant has. With `HasOptions`, `Stage::colors()` lists them for a badge's, an icon's or a
/// toggle button's `colors(..)`.
#[proc_macro_derive(HasColor, attributes(color))]
pub fn has_color(item: TokenStream) -> TokenStream {
    options::expand_color(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Gives each variant of a unit-only enum an icon: `#[derive(halogen::HasIcon)]` implements
/// `halogen::HasIcon` with the variant's `#[icon(CircleCheck)]`, a `halogen::Icon` variant, which
/// every variant has. With `HasOptions`, `Stage::icons()` lists them for an icon column's, an icon
/// entry's or a toggle button's `icons(..)`.
#[proc_macro_derive(HasIcon, attributes(icon))]
pub fn has_icon(item: TokenStream) -> TokenStream {
    options::expand_icon(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Describes the variants of a unit-only enum: `#[derive(halogen::HasDescription)]` implements
/// `halogen::HasDescription` with the variant's `#[description("..")]`, if it has one. With
/// `HasOptions`, `Visibility::descriptions()` lists them for a radio's `descriptions(..)`.
#[proc_macro_derive(HasDescription, attributes(description))]
pub fn has_description(item: TokenStream) -> TokenStream {
    options::expand_description(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes each variant of a unit-only enum a key of the application's messages:
/// `#[derive(halogen::i18n::Catalog)]` implements `halogen::i18n::Catalog` with the messages of each
/// locale that `#[catalog(en = include_str!("../lang/forge/en.json"), vi = ..)]` names, and
/// `Display` with the key's message in the request's locale. A variant's key is its
/// `#[key("meetups.this_week")]`, or else its name in snake case, as `starts_at` for `StartsAt`.
#[proc_macro_derive(Catalog, attributes(catalog, key))]
pub fn catalog(item: TokenStream) -> TokenStream {
    catalog::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes each variant of a unit-only enum an option: `#[derive(halogen::HasOptions)]` implements
/// `halogen::HasOptions` with the variants in their order, which a select, a radio or a checkbox list
/// on a column of the enum offers with `enum_options()`. The enum also derives `HasLabel`, `Clone`,
/// `Serialize` and `Deserialize`, whose names the form sends and writes.
#[proc_macro_derive(HasOptions)]
pub fn has_options(item: TokenStream) -> TokenStream {
    options::expand_options(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Names an action on the wire: `#[derive(halogen::Action)] pub struct PublishSelected;` is the
/// action `publish-selected`, its type's name in the contract's kebab case, in which a run of capitals
/// is one word (`HTTPPing` and `HttpPing` are both `http-ping`). `#[action(id = "ping")]` declares
/// another ID, in kebab case. Implement `halogen::Action<R>` for the type to make it an action of the
/// resource `R`.
#[proc_macro_derive(Action, attributes(action))]
pub fn action(item: TokenStream) -> TokenStream {
    action::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Names a widget on the wire: `#[derive(halogen::widgets::Widget)] pub struct PostsOverview;` is the
/// widget `posts-overview`, which its page's `widget:posts-overview` prop carries: its type's name in
/// the contract's kebab case, or the `#[widget(name = "overview")]` it declares, in kebab case.
/// Implement `halogen::widgets::Widget` for the type to say what it shows.
#[proc_macro_derive(Widget, attributes(widget))]
pub fn widget(item: TokenStream) -> TokenStream {
    widget::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a struct with named fields the input of an action's modal, or an item of a repeater:
/// `#[derive(halogen::Input, Serialize, Deserialize)]`.
///
/// Each field gets a typed key, an associated constant of the field's name, which the fields of the
/// modal or of the repeater's item form take as their column: `TextInput::new(PublishInput::note)`
/// for the field `note`. The validated values decode into the struct with serde, after the values
/// of the types that a form writes, such as numbers and dates, are decoded as the resource's writes
/// decode them: a select's `"7"` is the number `7`. A value of a modal that doesn't decode is its
/// field's error. The derive also implements `halogen::form::FormValue`, so that a resource writes a
/// `Json<Vec<_>>` column of the struct through a `Repeater`.
#[proc_macro_derive(Input)]
pub fn input(item: TokenStream) -> TokenStream {
    input::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `halogen::table::Row` for a row of a table that a `TableSource` fills, such as the crawl
/// errors that an API reports, rather than a model's query.
///
/// Each field gets a typed key, an associated constant of the field's name, which the table's columns
/// and filters take as their column: `TextColumn::new(CrawlError::url)` for the field `url`. The field
/// marked `#[row(key)]` tells the rows apart, and every sort of the table ends with it, so that rows
/// whose sorted values tie keep one order from page to page.
#[proc_macro_derive(Row, attributes(row))]
pub fn row(item: TokenStream) -> TokenStream {
    row::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes an enum the blocks of a builder: `#[derive(halogen::Blocks, Serialize, Deserialize)]` with
/// `#[serde(tag = "type", content = "data")]`, whose variants each hold a struct that derives
/// `halogen::Input`, as `Heading(HeadingBlock)`.
///
/// Each variant gets a typed block, an associated constant of its name in snake case, which a
/// builder's `block` takes: `Builder::new(Page::content).block(ContentBlock::heading, |block| ..)`
/// for the variant `Heading`. Its type is the variant's tag, as the enum's `rename_all` and the
/// variant's `rename` name it, and its label the variant's `#[label("..")]`, or else its name in
/// sentence case. The derive implements `halogen::form::FormValue`, which decodes a block through its
/// struct's, so that a resource writes a `Json<Vec<_>>` column of the enum through a `Builder`.
#[proc_macro_derive(Blocks, attributes(label))]
pub fn blocks(item: TokenStream) -> TokenStream {
    blocks::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turns an `impl` block with `form` and `table` functions into a panel resource for a `#[model]`.
///
/// ```ignore
/// #[halogen::resource(model = Post, policy = PostPolicy)]
/// impl PostResource {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components((TextInput::new(Post::title).required(), Toggle::new(Post::published)))
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns((TextColumn::new(Post::title).searchable().sortable(),))
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).resource::<PostResource>()
/// ```
///
/// The macro declares `pub struct PostResource` and implements `halogen::Resource<User>` for it:
///
/// - The list, View, edit, create and delete endpoints, authorized by the policy's `view_any`,
///   `view`, `create`, `update` and `delete` methods. The View page shows the form read-only, under
///   `view` when the resource declares `view = true`, and under `update` otherwise.
/// - Search, sort and filters whitelisted from the table. A
///   `SelectFilter::relationship(Post::user, User::name)` constrains through its relation with a
///   correlated `exists` on the related model's key, so both must be written as paths; the panel
///   fails to boot on a relationship filter whose relation `new` can't read.
/// - Records found by the model's route key, which the schema advertises as `recordRouteKeyName`.
/// - Pages that receive only the attributes they show, as a struct the macro declares beside the
///   resource: each row of the list is a `PostIndexRow` of the route key, the
///   `record_title_attribute` and the table's columns, and the edit page's record a
///   `PostEditRecord` of the route key, the title and the form's fields other than passwords, to
///   which the form's entries add their values. A column the resource doesn't declare has no field, so
///   it can't reach a page, and a field that the built table or form doesn't show, such as a column
///   that `table()` adds only in some branch, is left out at run time. The values are the record's as the model serializes it, so a
///   `#[serde(skip)]` field never reaches a page either. The list also receives `can`, the
///   abilities (`view`, `update`, `delete`) that the policy allows on each row, by route key.
/// - The table's columns must be written as `Post::field` inside `columns(..)`, so that the macro
///   sees them; the panel fails to boot otherwise.
/// - Writes through the model's own setters, one per form field, so model hooks and events run.
///   Each field's column must be written as `Post::field`, as the first argument of the field's
///   constructor.
/// - The fields' rules, with `unique` on the model's table and connection, and for each
///   `Select::relationship(Post::user_id, User::name)`, `exists` on the related model's key. When
///   the panel has a resource for the related model, the chosen record must also be in that
///   resource's `query` scope for the user, whether or not the user may list it: a create or update
///   that writes any other is a field error with the `exists` message, and writes nothing. A null
///   value isn't checked, nor on an update the value that the record already holds.
///
/// Arguments:
///
/// - `model` and `policy` (required).
/// - `user`: the panel's user model, `crate::models::User` by default. A resource generic over the user
///   takes it from its parameter instead (see below).
/// - `slug`, `model_label`, `plural_model_label` and `navigation_label`: they are derived from the
///   model's name (`posts`, "post", "posts", "Posts") unless given. A label is a string or a key of a
///   `halogen::i18n::Catalog`, such as `Portal::Draft`, which resolves in the request's locale; a model
///   label from a catalog needs its plural, and a plural from one the navigation label, since Halogen
///   derives neither from a translation.
/// - `navigation_icon`, an `Icon` such as `Icon::Users`, and `record_title_attribute`, the model's column
///   that names a record, such as `Post::title`.
/// - `navigation_group`, a value of the panel's type of groups such as `Desk::Newsroom`, which
///   `halogen::HasLabel` names, `navigation_sort`, and `navigation = false`.
/// - `without_projection`: sends the pages whole records, as the model serializes them.
/// - `view = true`: the policy has a `view(user, record)` method, which authorizes the View page.
/// - `database_transactions = false` (or `true`): overrides the panel's
///   `Panel::database_transactions()` for this resource's writes.
/// - `version = Post::lock_version`: an integer column that versions the records, and that each
///   save increments. Without it, `updated_at` versions them, or for a model without one, a hash of
///   the edit page's record, which misses changes to the columns the form doesn't show.
/// - `without_version_check`: saves without checking the record's version.
/// - `without_activity_log`: leaves the resource's writes out of the panel's activity log. With
///   one, the View page shows a record's timeline to the users whom the policy's optional
///   `view_activity(user, record)` allows, or else its `view`.
/// - `discussions`: gives each record a discussion on its View and edit pages, in the panel's
///   `Panel::discussions`, which the users whom the policy's `view` allows read, those whom its
///   optional `discuss(user, record)`, or else its `view`, allows post in, and those whom its
///   optional `moderate_discussion(user, record)` allows moderate.
/// - `max_content_width = Width::Full`, a `halogen::Width` that bounds the content of the
///   resource's pages, the panel's `Panel::max_content_width` unless given.
/// - `input = PostInput`, a `#[derive(halogen::Input)]` struct of the form's extra inputs, which no
///   column holds, such as `PostInput::notify_subscribers`: its keys are columns of the form's model
///   for any field, which validates them as any other and never writes them, and the View page
///   leaves them out. The write hooks below that take one argument more receive the decoded input
///   before the user, as in `after_create(record: &Post, input: &PostInput, user: &User)`. A field
///   of the struct that the form may leave out, such as one that a condition hides, takes
///   `#[serde(default)]`.
///
/// The edit and View pages' record carries its version as `version`, and the edit form sends it
/// back. The update locks the row, inside the write's transaction when the panel has one, and when
/// another save changed the record since, it writes nothing: the edit page gets back a `conflict`
/// flash with the record's current values of the fields it shows and its current version, and
/// merges them into the form (D24). A save without a `version` isn't checked.
///
/// Each create, update and delete dispatches `halogen::events::RecordCreated`, `RecordUpdated` or
/// `RecordDeleted` right after the write, inside its transaction, with the changes to the form's
/// columns (D25). An update that changes none dispatches nothing.
///
/// An optional `fn query(query: Builder<Post>, user: &User) -> Builder<Post>` scopes every read:
/// the list, its bulk delete, the View and edit pages and the writes, where a record outside it is
/// a `404`. It also bounds the relationships whose related model this resource manages: the options
/// they offer, and the records their selects may write.
///
/// Each `QueryFilter::new("mine")` of the table needs a method marked `#[filter("mine")]`, of the
/// form `fn mine(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post>`, which
/// constrains the list's query while the filter is on. A `QueryFilter::new` with a literal name
/// and no such method is a compile error, and the panel fails to boot on any other mismatch.
///
/// Optional hooks run inside the write, and its transaction when the panel has one: `before_create(user)`,
/// `after_create(record, user)`, on an update `before_save(record, user)` and
/// `after_save(record, user)`, and around each delete, a bulk delete's included,
/// `before_delete(record, user)` and `after_delete(record, user)`. `mutate_before_create(data, user)`
/// and `mutate_before_save(data, record, user)` change the form's values, a
/// `&mut halogen::form::FormData<Post>` read and written by typed column, once they are valid and
/// before the model's setters take them, and `mutate_before_fill(data, record, user)` the record that
/// the edit and View pages start from. Each returns `laravel::Result<()>` and may be `async`. An
/// error halts the write: a client error such as `laravel::abort_with(409, "..")` shows its message
/// as a danger toast, and with transactions, rolls the write back. With `input`, `before_create`,
/// `after_create`, `before_save`, `after_save`, `mutate_before_create` and `mutate_before_save` may
/// take `&PostInput` before the user.
///
/// An optional `fn form_locked(record: &Post, user: &User) -> Option<String>`, which may be
/// `async`, locks the record's form while it gives a reason: the edit page shows every field
/// read-only under a warning with the reason, and an update answers `409` with it, before it
/// validates anything. The update checks it again on the record that it reads locked in its
/// transaction, so that a write that locks the form, such as a send, can't come between.
///
/// Optional `fn create_page_redirect(record: &Post) -> ResourcePage<'_, i64>` and
/// `fn edit_page_redirect` choose the page that the create and edit pages go to once they save,
/// over the panel's `resource_create_page_redirect` and `resource_edit_page_redirect`, and
/// `fn created_notification(record: &Post) -> Option<Notification>` and `fn saved_notification`
/// replace the toast that names the model and the record, or send none. A relation manager saves
/// in a modal that stays on its page, so it takes the toasts' hooks and not the redirects'.
///
/// An optional `fn record_actions(actions: Actions<Self>) -> Actions<Self>` lists the actions on each
/// row, as `actions.add::<Publish>()`, where `Publish` implements `halogen::Action<PostResource>`.
/// The macro implements `halogen::ModelResource`, which types an action's record and user. A run of
/// an action finds the record in the query scope, checks that the record offers the action to the
/// user, runs it inside the write's transaction when the panel has one, and dispatches
/// `halogen::events::ActionRan` with the changes to the form's columns.
///
/// Optional `fn header_widgets(widgets: Widgets<User>) -> Widgets<User>` and `fn footer_widgets`
/// list the widgets above and below the list and the records' edit and View pages, as
/// `widgets.add::<PostsOverview>()`, where `PostsOverview` implements `halogen::widgets::Widget`.
/// A widget reads the list's table query or the record's key from its `Context`.
///
/// An optional `fn rules(user: &User, record: Option<&Post>) -> Rules<Post>` adds rules to those of
/// the form's fields, each on a typed column with values of its type, as in
/// `Rules::new().field(Post::user_id, [Rule::one_of([user.id])])` (`halogen::form::Rules` and
/// `Rule`). `user` is the acting user, and `record` the record being edited, or `None` on create. The
/// policy sees the record as it was before the write, so check the values a user may write here,
/// such as the owner of a post. The panel fails to boot on a rule for a column that the form has no
/// field for.
///
/// The macro reads these functions by name. One whose name is a typo of theirs, such as `fn rule`
/// or `fn qeury`, is a compile error that names the function it means, since the macro would never
/// call it; any other function of the `impl` is the resource's own.
///
/// # Generic over the host's user
///
/// A plugin's resource, which doesn't know the user model of the application that installs it, is
/// generic over it in ordinary Rust: the `impl` takes one type parameter, bound by the plugin's own
/// user trait, which its type takes, and its functions name the parameter where they would name
/// `User`:
///
/// ```ignore
/// pub trait AnnouncementsUser: Authenticatable + Serialize {
///     fn can_publish(&self) -> bool;
/// }
///
/// #[halogen::resource(model = Announcement, policy = AnnouncementPolicy)]
/// impl<U: AnnouncementsUser> AnnouncementResource<U> {
///     fn query(query: Builder<Announcement>, user: &U) -> Builder<Announcement> {
///         query
///     }
///
///     fn form(form: Form<Announcement>) -> Form<Announcement> {
///         form.components((TextInput::new(Announcement::title).required(),))
///     }
///
///     fn table(table: Table<Announcement>) -> Table<Announcement> {
///         table
///     }
/// }
/// ```
///
/// The macro declares `pub struct AnnouncementResource<U: AnnouncementsUser>` and implements
/// `halogen::Resource<U>` for it under the `impl`'s bounds, so the plugin registers
/// `.resource::<AnnouncementResource<U>>()` in its `Plugin<U, P>::register` for any user that
/// implements its trait, and the host only writes `impl AnnouncementsUser for User`. The policy's
/// methods are generic too, as `fn create<U: AnnouncementsUser>(user: &U) -> bool`, which
/// laravel-rust takes as abilities over any user; `#[policy]` takes no generic `impl`, so the
/// policy is a plain `impl`. A mistake in the `impl`, such as a field of another model's column,
/// is reported in the plugin's code, as for any resource. `user` is no argument of a generic
/// resource, and its queued work, `export` and `import`, is a compile error, since a queue restores
/// a job by its type; its actions run in the request.
///
/// # Over a record store
///
/// `store = MediaStore` in place of `model` declares a resource over a `halogen::store::RecordStore`,
/// whose records are a `#[derive(halogen::Row)]` struct that `form`, `table` and the optional
/// `infolist` are typed by:
///
/// ```ignore
/// #[halogen::resource(store = MediaStore, policy = MediaPolicy, slug = "media", without_create_page)]
/// impl MediaResource {
///     fn form(form: Form<MediaFile>) -> Form<MediaFile> {
///         form.components((TextInput::new(MediaFile::name).required(),))
///     }
///
///     fn table(table: Table<MediaFile>) -> Table<MediaFile> {
///         table.columns((TextColumn::new(MediaFile::name).searchable().sortable(),))
///     }
/// }
/// ```
///
/// The macro implements `halogen::ModelResource`, whose `Model` is the record, and
/// `halogen::store::StoreResource`, for which `halogen` implements `halogen::Resource`. Each request
/// resolves the store from the application's container, where it registers once. The policy, with
/// `view = true` as for a model, authorizes every page and action; the form's fields and `rules`
/// validate each write; the edit page's version is the store's `version`, or a hash of the record,
/// which a save that another overtook writes nothing over; and each write dispatches its write event,
/// which the activity log records unless `without_activity_log`. The store finds each record for the
/// user, so a key outside their reach is a `404`.
///
/// The resource has a Create, an Edit and a View page unless `without_create_page`,
/// `without_edit_page` or `without_view_page` leaves one out, and lists by default the actions that
/// its pages and its store allow. The panel fails to boot with a page or an action that the store's
/// `CAPABILITIES` can't serve, naming both, with a store that doesn't sort by its record's key, and
/// with a table or a form that only a model's query can serve, such as tabs, groups or a unique
/// field. The `impl` takes `form`, `table`, `infolist`, `rules`, `record_actions`, `toolbar_actions`,
/// `edit_header_actions` and `view_header_actions`; another hook of a model's resource, such as
/// `query`, and an argument that stands on a model, such as `soft_deletes`, is a compile error.
#[proc_macro_attribute]
pub fn resource(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    resource::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// Turns an `impl` block with a `components` function into a schema page of the panel: a page
/// besides the resources', such as its settings or the user's profile, which needs no Node.
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Profile {
///     pub name: String,
///     pub email: String,
/// }
///
/// #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::UserCog)]
/// impl ProfilePage {
///     fn components(form: Form<Profile>) -> Form<Profile> {
///         form.components((TextInput::new(Profile::name).required(), TextEntry::new(Profile::email)))
///     }
///
///     async fn mount(user: &User) -> laravel::Result<Profile> {
///         Ok(Profile { name: user.name.clone(), email: user.email.clone() })
///     }
///
///     async fn submit(user: &User, profile: Profile) -> laravel::Result<ActionResult> {
///         user.clone().update().name(profile.name).await?;
///         Ok(ActionResult::none())
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).page::<ProfilePage>()
/// ```
///
/// The macro declares `pub struct ProfilePage;` and implements `halogen::PanelPage` and
/// `halogen::Page` for it. The page is at `{panel}/{slug}`, renders as `Halogen/Pages/Show` in the
/// panel's layout, and has a sidebar item for the users whom the policy method, which takes no
/// record, allows; anyone else gets a `403`.
///
/// - `components` lays out the page's form, typed by its data: fields, entries and layouts bound to
///   the typed keys of a struct that derives `halogen::Input`, or none for `Form<()>`.
/// - `mount(user)`, optional and possibly `async`, gives the data the form starts from. Without it,
///   the form starts from its fields' defaults.
/// - `submit(user, data)`, optional and possibly `async`, receives the data that the fields' rules
///   validated, after the values of the fields that the user may not change are taken from `mount`.
///   It returns a `laravel::Result<ActionResult>`: the toast, "Saved." unless set, and the page it
///   leads to, the page itself unless set. Without it, the page shows its form read-only.
/// - `header_actions(actions: PageActions<Self>) -> PageActions<Self>`, optional, lists the actions
///   in the page's header, as `actions.add::<RegenerateApiToken>()`, where `RegenerateApiToken`
///   implements `halogen::action::PageAction<ProfilePage>`.
/// - `navigation_badge(user)`, optional and possibly `async`, returns the
///   `laravel::Result<Option<Badge>>` of the page's sidebar item, which loads after the page.
/// - `heading(user, data)`, `subheading(user, data)` and `submit_label(user, data)`, optional, word
///   the page for the user with the data that `mount` gave, when it gave some: the heading is the
///   title unless given.
///
/// Arguments:
///
/// - `policy` (required): a policy method without a record, such as `SettingsPolicy::view`.
/// - `user`: the panel's user model, `crate::models::User` by default. A page generic over the user, as
///   `impl<U: AnnouncementsUser> BoardSettingsPage<U>`, takes it from its parameter instead, and a
///   plugin registers it for any user.
/// - `slug` and `title`, derived from the type's name without `Page` (`profile`, "Profile") unless
///   given, and `navigation_label`, the title unless given. The title and the navigation label are
///   words or a key of a `halogen::i18n::Catalog`, such as `Portal::Settings`, which resolves in the
///   request's locale.
/// - `navigation_icon`, an `Icon`, `navigation_group`, a value of the panel's type of groups such as
///   `Desk::Administration`, `navigation_sort`, and `navigation = false`, which leaves the page out of
///   the sidebar.
/// - `max_content_width = Width::Full`, a `halogen::Width` that bounds the page's content, the
///   panel's `Panel::max_content_width` unless given.
/// - `cluster = WebsiteCluster`, a `#[halogen::cluster]`, which the page joins: it lives under the
///   cluster's path, as `{panel}/website/settings`, and shows in the cluster's sub-navigation rather
///   than the sidebar.
/// - `requires_tenant_subscription = true`, which needs the tenant's subscription before the page
///   opens, or `= false`, which keeps the page open under the panel's
///   `requires_tenant_subscription()`.
#[proc_macro_attribute]
pub fn page(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    page::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// Turns a unit struct into a cluster of the panel: resources and pages that share one item of the
/// navigation, a URL prefix, a breadcrumb and a sub-navigation.
///
/// ```ignore
/// #[halogen::cluster(navigation_icon = Icon::Globe, navigation_group = Desk::Administration)]
/// pub struct WebsiteCluster;
///
/// #[halogen::page(policy = AdminPolicy::view_settings, cluster = WebsiteCluster)]
/// impl SettingsPage { /* .. */ }
/// ```
///
/// The macro implements `halogen::Cluster` for the struct. A resource joins it with
/// `#[halogen::resource(cluster = WebsiteCluster)]` and a schema page with
/// `#[halogen::page(cluster = WebsiteCluster)]`, and the panel adds the cluster with its first member.
///
/// Arguments:
///
/// - `slug` and `title`, derived from the type's name without `Cluster` (`website`, "Website") unless
///   given, and `navigation_label` and `breadcrumb`, the title unless given.
/// - `navigation_icon`, an `Icon`, `navigation_group`, a value of the panel's type of groups such as
///   `Desk::Administration`, and `navigation_sort`, of the cluster's item in the navigation.
#[proc_macro_attribute]
pub fn cluster(args: TokenStream, item: TokenStream) -> TokenStream {
    cluster::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Turns an `impl` block with `form` and `table` functions, typed by a relation's related model, into
/// a relation manager: the table of an owner record's related records under its edit and View pages.
///
/// ```ignore
/// #[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title)]
/// impl PostsRelationManager {
///     fn form(form: Form<Post>) -> Form<Post> {
///         form.components((TextInput::new(Post::title).required(),))
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns((TextColumn::new(Post::title).searchable(),))
///     }
/// }
/// ```
///
/// The owner's resource lists it in `fn relation_managers(managers: RelationManagers<Self>) ->
/// RelationManagers<Self>`, as `managers.add::<PostsRelationManager>()`, which only compiles for a
/// manager of the resource's own model.
///
/// The macro declares `pub struct PostsRelationManager` and implements
/// `halogen::relation_manager::ManagesRelation<User>` for it. Bound to an owner record, it is a
/// `halogen::Resource` of the owner's related records, as a `#[halogen::resource]` of the related
/// model is, with the same projection, search, filters, sort, pages and typed writes:
///
/// - Its records are the relation's, `user.posts()`, that the panel's resource of the related model
///   gives the user through its `query` scope. A record outside them is a `404`.
/// - The related resource's policy authorizes each read and write, and its `view_any` the tab: the
///   panel fails to boot without a resource of the related model.
/// - A create goes through the relation, which fills the owner's key in, and for a
///   `#[belongs_to_many]` relation, attaches the record to the owner. A required column that a
///   `#[belongs_to]` relation of the related model sets needn't be a form field.
///
/// The owner is authorized as its page is, by its resource: `update` on the edit page, and `view` on
/// the View page, whose managers are read-only.
///
/// Optional functions list the table's actions:
///
/// - `fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self>`, with `CreateAction` by
///   default, and `AttachAction` and `AssociateAction`, whose modals `add_with` sets.
/// - `fn record_actions(actions: Actions<Self>) -> Actions<Self>`, the rows' `halogen::Actions`, with
///   `EditAction` and `DeleteAction` by default, and `ViewAction`, `DetachAction`, `DissociateAction`
///   and the host's own, as `impl Action<PostsRelationManager> for Publish`.
/// - `fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self>`, the selection's, with
///   `DetachBulkAction`, `DissociateBulkAction`, `DeleteBulkAction` and the host's own.
///
/// Two optional functions of the owner shape the tab:
///
/// - `async fn badge(owner: &User) -> laravel::Result<Option<Badge>>`, possibly not `async`, the tab's
///   badge, which the page loads after it shows.
/// - `fn is_visible(owner: &User) -> bool`, whether the owner has the tab at all. A hidden manager's
///   endpoints are a `404`.
///
/// A host action runs under its own `authorize` and the related policy's `update`. Attaching and
/// detaching compile only for a `#[belongs_to_many]` relation; associating and dissociating write the
/// related records' foreign key, which `foreign_key` names, and dissociating needs it nullable.
///
/// Arguments:
///
/// - `relationship` (required): the owner model's relation method, as `User::posts` (D21).
/// - `user`: the panel's user model, `crate::models::User` by default. A manager generic over the
///   user, as `impl<U: AnnouncementsUser> CommentsRelationManager<U>`, takes it from its parameter
///   instead.
/// - `label` and `icon`: the tab's, which default to the relation's name in title case and none.
/// - `model_label` and `plural_model_label`, derived from the related model's name unless given, each a
///   string or a catalog's key, as a resource's.
/// - `record_title_attribute`, the related model's column, such as `Post::title`, which `AttachAction`
///   and `AssociateAction` search their records by.
/// - `foreign_key = Post::user_id`: the related model's column that holds the owner's key.
/// - `without_projection`, `database_transactions`, `version` and `without_version_check`, as a
///   resource's.
///
/// The hooks, `#[filter]` methods and `rules` of a resource apply too. A manager has no `query` of its
/// own: its records keep to the related resource's.
#[proc_macro_attribute]
pub fn relation_manager(args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    relation_manager::expand(args.into(), item.clone())
        .unwrap_or_else(|error| rejected(error, item))
        .into()
}

/// What a macro on an `impl` block expands to when it rejects the block: the error, beside the type
/// that the block implements and the block's own items, so that their imports resolve, their bodies
/// are still checked, and the error is the only one. A block that names no plain type is the error
/// alone.
fn rejected(error: syn::Error, item: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    let error = error.into_compile_error();
    let Ok(mut block) = syn::parse2::<syn::ItemImpl>(item) else {
        return error;
    };
    let Ok((name, user)) = resource::generic_self_type(&block, "", "") else {
        return error;
    };
    let declared = resource::generics::unit_struct(name, user.as_ref());
    // `#[filter]` marks a resource's filter methods for the macro alone.
    for item in &mut block.items {
        if let syn::ImplItem::Fn(function) = item {
            function.attrs.retain(|attr| !attr.path().is_ident("filter"));
        }
    }
    quote::quote! {
        #error

        #declared

        #[allow(dead_code)]
        #block
    }
}

/// Makes a `#[model]` the table of the users' database notifications, which `halogen:install
/// --notifications` writes with its migration:
///
/// ```ignore
/// #[model(table = "notifications")]
/// #[halogen::database_notification(user = User)]
/// pub struct DatabaseNotification {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub data: Json<halogen::schema::Notification>,
///     pub read_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
/// ```
///
/// The macro implements `halogen::DatabaseNotificationStore<User>` for the model, with typed queries
/// that each filter by the user's key, so that one of another user's notifications is a `404`. It
/// also implements `Receives<halogen::Database>` for `User`, whose key is where the channel stores
/// a notification, so `Notification::new("Export ready").send_to_database(&user)` compiles.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn database_notification(args: TokenStream, item: TokenStream) -> TokenStream {
    database_notification::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the panel's activity log, which `halogen:install --activity-log`
/// writes with its migration:
///
/// ```ignore
/// #[model(table = "activity_log")]
/// #[halogen::activity_log(user = User)]
/// pub struct ActivityEntry {
///     pub id: Ulid,
///     pub user_id: Option<i64>,
///     pub panel: String,
///     pub resource: Option<String>,
///     pub record_key: Option<String>,
///     pub event: String,
///     pub batch: Option<String>,
///     pub tenant: Option<String>,
///     pub origin: Option<Json<halogen::events::Origin>>,
///     pub changes: Json<Vec<halogen::events::FieldChange>>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).activity_log::<ActivityEntry>()
/// ```
///
/// The macro implements `halogen::activity_log::ActivityLogStore<User>` for the model, with typed
/// queries of a panel's entries, newest first, that load each entry's user.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn activity_log(args: TokenStream, item: TokenStream) -> TokenStream {
    activity_log::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the panel's discussions, which `halogen:install --discussions`
/// writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_discussion_messages")]
/// #[halogen::discussion(user = User, search = [User::name, User::email])]
/// pub struct DiscussionMessage {
///     pub id: Ulid,
///     pub user_id: Option<i64>,
///     pub panel: String,
///     pub context_type: String,
///     pub context_key: String,
///     pub parent_id: Option<Ulid>,
///     pub body: String,
///     pub mentions: Json<Vec<serde_json::Value>>,
///     pub edited_at: Option<Timestamp>,
///     pub deleted_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel)
///     .database_notifications::<DatabaseNotification>()
///     .discussions::<DiscussionMessage>()
/// ```
///
/// The macro implements `halogen::DiscussionStore<User>` for the model, with typed queries of a
/// context's messages that load their authors, and makes `User` receive
/// `halogen::DiscussionChannel`, which delivers the discussions' notifications.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `search`: the user's columns that the mention picker searches, `[User::name]` by default.
#[proc_macro_attribute]
pub fn discussion(args: TokenStream, item: TokenStream) -> TokenStream {
    discussion::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the collaborative fields' drafts, which `halogen:install
/// --collaboration` writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_collaboration_drafts")]
/// #[halogen::collaboration_draft]
/// pub struct CollaborationDraft {
///     pub id: Ulid,
///     pub panel: String,
///     pub resource: String,
///     pub record_key: String,
///     pub field: String,
///     pub state: Vec<u8>,
///     pub version: i64,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).collaboration_drafts::<CollaborationDraft>()
/// ```
///
/// The macro implements `halogen::collaboration::CollaborationDraftStore` for the model: one draft
/// per document, a field of a record of a resource of a panel, whose state a write replaces only at
/// the version it read, so that no update is lost.
#[proc_macro_attribute]
pub fn collaboration_draft(args: TokenStream, item: TokenStream) -> TokenStream {
    collaboration_draft::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the users' saved views of the lists, which `halogen:install
/// --saved-views` writes with its migration:
///
/// ```ignore
/// #[model(table = "saved_views")]
/// #[halogen::saved_view(user = User)]
/// pub struct SavedView {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub panel: String,
///     pub resource: String,
///     pub name: String,
///     pub state: Json<halogen::schema::props::TableState>,
///     pub shared: bool,
///     pub is_default: bool,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
/// ```
///
/// The macro implements `halogen::SavedViewStore<User>` for the model, with typed queries of one
/// list that each filter by the user's key, or by the view's sharing for the views a user may
/// apply, so that a change to another user's view is a `404`.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn saved_view(args: TokenStream, item: TokenStream) -> TokenStream {
    saved_view::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the users' personal access tokens, with which AI clients act as
/// them, which `halogen:install --ai` writes with its migration:
///
/// ```ignore
/// #[model(table = "halogen_access_tokens")]
/// #[halogen::access_token(user = User)]
/// pub struct AccessToken {
///     pub id: Ulid,
///     pub user_id: i64,
///     pub name: String,
///     #[serde(skip)]
///     pub token_hash: String,
///     pub scopes: Json<halogen::ai::Grant>,
///     pub expires_at: Timestamp,
///     pub last_used_at: Option<Timestamp>,
///     pub revoked_at: Option<Timestamp>,
///     pub created_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel).access_tokens::<AccessToken>()
/// ```
///
/// The macro implements `halogen::ai::AccessTokenStore<User>` for the model, with typed queries that
/// each filter a user's tokens by the user's key, so that revoking another user's token is a `404`,
/// and that load a token by its key, with its user, for the guard.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
#[proc_macro_attribute]
pub fn access_token(args: TokenStream, item: TokenStream) -> TokenStream {
    access_token::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a `#[model]` the table of the clients of a panel's OAuth 2.1 authorization server, and
/// implements the server's store over it and the models of the users' consents, the authorization
/// codes, the tokens and the identity provider's users linked to the panel's, which
/// `halogen:install --ai` writes with their migration:
///
/// ```ignore
/// #[model(table = "halogen_oauth_clients")]
/// #[halogen::oauth_store(user = User)]
/// pub struct OauthClient {
///     pub id: Ulid,
///     pub client_id: String,
///     pub name: String,
///     pub client_uri: Option<String>,
///     pub logo_uri: Option<String>,
///     pub redirect_uris: Json<Vec<String>>,
///     pub is_registered: bool,
///     pub created_at: Timestamp,
///     pub updated_at: Timestamp,
/// }
///
/// Panel::new(AdminPolicy::view_panel)
///     .mcp(Mcp::new().oauth())
///     .oauth_store::<OauthClient>()
/// ```
///
/// The macro implements `halogen::ai::oauth::OauthStore<User>` for the model, with typed queries
/// that filter a user's consents by the user's key and find a code or a token by its SHA-256 alone,
/// and that rotate a refresh token in one transaction on the tokens model's connection, and
/// `halogen::ai::oauth::enterprise::EnterpriseIdentityStore<User>`, which finds the user of an
/// identity provider's subject by its link, or the first time by a verified email address: the user
/// model needs an `email` column and `MustVerifyEmail`.
///
/// Arguments:
///
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `consents`, `codes`, `tokens` and `identities`: the models of the other tables,
///   `crate::models::OauthConsent`, `OauthAuthorizationCode`, `OauthToken` and `OauthIdentity` by
///   default.
#[proc_macro_attribute]
pub fn oauth_store(args: TokenStream, item: TokenStream) -> TokenStream {
    oauth_store::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasAppAuthentication` on a `#[model]` user, whose authenticator app
/// a panel's app authentication checks codes against. The model needs
/// `app_authentication_secret: Option<Encrypted<String>>` and `app_authentication_last_step:
/// Option<i64>`, both `#[serde(skip)]`, and an `email`, which names the account in the app.
#[proc_macro_derive(HasAppAuthentication)]
pub fn has_app_authentication(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_app)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasAppAuthenticationRecovery` on a `#[model]` user, whose recovery
/// codes stand in for the authenticator app once each. The model needs
/// `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasAppAuthenticationRecovery)]
pub fn has_app_authentication_recovery(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_recovery)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasEmailAuthentication` on a `#[model]` user, who receives codes by
/// email. The model needs `has_email_authentication: bool`.
#[proc_macro_derive(HasEmailAuthentication)]
pub fn has_email_authentication(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_email)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Implements `halogen::auth::HasPasskeys` on a `#[model]` user, who passes the second factor with
/// a passkey. The model needs `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>`, `#[serde(skip)]`.
#[proc_macro_derive(HasPasskeys)]
pub fn has_passkeys(item: TokenStream) -> TokenStream {
    syn::parse(item)
        .and_then(multi_factor_authentication::expand_passkeys)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
