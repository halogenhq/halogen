//! The View page asks the policy's own `view`, and `update` when the policy has none, with no
//! argument that says which.

#[path = "../support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use support::{Category, CategoryPolicy, Post, PostPolicy};

/// `PostPolicy::view` authorizes a post's View page.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

/// `CategoryPolicy` has no `view`, so its `update` authorizes a category's View page.
#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

fn main() {}
