//! Procedural macros for Halogen. Use them through the `halogen` crate, as `#[halogen::resource]`.

mod action;
mod args;
mod columns;
mod input;
mod resource;

use proc_macro::TokenStream;

/// Names an action on the wire: `#[derive(halogen::Action)] pub struct PublishSelected;` is the
/// action `publish-selected`, its type's name in kebab case. Implement `halogen::Action<R>` for the
/// type to make it an action of the resource `R`.
#[proc_macro_derive(Action)]
pub fn action(item: TokenStream) -> TokenStream {
    action::expand(item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Makes a struct with named fields the input of an action's modal: `#[derive(halogen::Input,
/// Serialize, Deserialize)]`.
///
/// Each field gets a typed key, an associated constant of the field's name, which the modal's
/// fields take as their column: `TextInput::new(PublishInput::note)` for the field `note`. The
/// modal's validated values decode into the struct with serde, after the values of the types that a
/// form writes, such as numbers and dates, are decoded as the resource's writes decode them: a
/// select's `"7"` is the number `7`. A value that doesn't decode is its field's error.
#[proc_macro_derive(Input)]
pub fn input(item: TokenStream) -> TokenStream {
    input::expand(item.into())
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
/// Panel::new(AdminPolicy::view_panel).resource(PostResource::new())
/// ```
///
/// The macro declares `pub struct PostResource` and implements `halogen::Resource<User>` for it:
///
/// - The list, View, edit, create and delete endpoints, authorized by the policy's `view_any`,
///   `view`, `create`, `update` and `delete` methods. The View page shows the form read-only, under
///   `view` when the resource declares `view = true`, and under `update` otherwise.
/// - Search, sort and filters whitelisted from the table.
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
///   sees them; `new` panics otherwise.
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
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `slug`, `model_label`, `plural_model_label` and `navigation_label`: they are derived from the
///   model's name (`posts`, "post", "posts", "Posts") unless given.
/// - `navigation_icon`, an `Icon` such as `Icon::Users`, and `record_title_attribute`.
/// - `without_projection`: sends the pages whole records, as the model serializes them.
/// - `view = true`: the policy has a `view(user, record)` method, which authorizes the View page.
/// - `database_transactions = false` (or `true`): overrides the panel's
///   `Panel::database_transactions()` for this resource's writes.
/// - `version = Post::lock_version`: an integer column that versions the records, and that each
///   save increments. Without it, `updated_at` versions them, or for a model without one, a hash of
///   the edit page's record, which misses changes to the columns the form doesn't show.
/// - `without_version_check`: saves without checking the record's version.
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
/// and no such method is a compile error, and `new` panics on any other mismatch.
///
/// Optional hooks run inside the write, and its transaction when the panel has one: `before_create(user)`,
/// `after_create(record, user)`, and on an update `before_save(record, user)` and
/// `after_save(record, user)`. Each returns `laravel::Result<()>` and may be `async`. An error halts
/// the write: a client error such as `laravel::abort_with(409, "..")` shows its message as a danger
/// toast, and with transactions, rolls the write back.
///
/// An optional `fn record_actions(actions: Actions<Self>) -> Actions<Self>` lists the actions on each
/// row, as `actions.add::<Publish>()`, where `Publish` implements `halogen::Action<PostResource>`.
/// The macro implements `halogen::ModelResource`, which types an action's record and user. A run of
/// an action finds the record in the query scope, checks that the record offers the action to the
/// user, runs it inside the write's transaction when the panel has one, and dispatches
/// `halogen::events::ActionRan` with the changes to the form's columns.
///
/// An optional `fn rules(user: &User, record: Option<&Post>) -> Rules` adds rules to those of the
/// form's fields. `user` is the acting user, and `record` the record being edited, or `None` on
/// create. The policy sees the record as it was before the write, so check the values a user may
/// write here, such as the owner of a post.
#[proc_macro_attribute]
pub fn resource(args: TokenStream, item: TokenStream) -> TokenStream {
    resource::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
