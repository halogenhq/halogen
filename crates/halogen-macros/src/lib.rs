//! Procedural macros for Halogen. Use them through the `halogen` crate, as `#[halogen::resource]`.

mod args;
mod columns;
mod resource;

use proc_macro::TokenStream;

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
/// - The list, edit, create and delete endpoints, authorized by the policy's `view_any`, `create`,
///   `update` and `delete` methods.
/// - Search, sort and filters whitelisted from the table.
/// - Records found by the model's route key, which the schema advertises as `recordRouteKeyName`.
/// - Pages that receive only the attributes they show, as a struct the macro declares beside the
///   resource: each row of the list is a `PostIndexRow` of the route key, the
///   `record_title_attribute` and the table's columns, and the edit page's record a
///   `PostEditRecord` of the route key, the title, the form's fields other than passwords and the
///   attributes that its placeholders show. A column the resource doesn't declare has no field, so
///   it can't reach a page, and a field that the built table or form doesn't show, such as a column
///   that `table()` adds only in some branch, is left out at run time. The values are the record's as the model serializes it, so a
///   `#[serde(skip)]` field never reaches a page either. The list also receives `can`, the
///   abilities (`update`, `delete`) that the policy allows on each row, by route key.
/// - The table's columns must be written as `Post::field` inside `columns(..)`, and a placeholder's
///   name as a string literal, so that the macro sees them; `new` panics otherwise.
/// - Writes through the model's own setters, one per form field, so model hooks and events run.
///   Each field's column must be written as `Post::field`, as the first argument of the field's
///   constructor.
/// - The fields' rules, with `unique` on the model's table and connection, and `exists` for each
///   `Select::relationship(Post::user_id, User::name)` on the related model's key.
///
/// Arguments:
///
/// - `model` and `policy` (required).
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `slug`, `model_label`, `plural_model_label` and `navigation_label`: they are derived from the
///   model's name (`posts`, "post", "posts", "Posts") unless given.
/// - `navigation_icon`, an `Icon` such as `Icon::Users`, and `record_title_attribute`.
/// - `without_projection`: sends the pages whole records, as the model serializes them.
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
