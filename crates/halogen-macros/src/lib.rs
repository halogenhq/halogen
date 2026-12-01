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
///         form.schema((TextInput::make(Post::title).required(), Toggle::make(Post::published)))
///     }
///
///     fn table(table: Table<Post>) -> Table<Post> {
///         table.columns((TextColumn::make(Post::title).searchable().sortable(),))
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
/// - Writes through the model's own setters, one per form field, so model hooks and events run.
///   Each field's column must be written as `Post::field`.
///
/// Arguments:
///
/// - `model` and `policy` (required).
/// - `user`: the panel's user model, `crate::models::User` by default.
/// - `slug`, `model_label`, `plural_model_label` and `navigation_label`: they are derived from the
///   model's name (`posts`, "post", "posts", "Posts") unless given.
/// - `navigation_icon` and `record_title_attribute`.
///
/// An optional `fn rules(record: Option<&Post>) -> Rules` adds rules to those of the form's fields.
/// `record` is the record being edited, or `None` on create.
#[proc_macro_attribute]
pub fn resource(args: TokenStream, item: TokenStream) -> TokenStream {
    resource::expand(args.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
