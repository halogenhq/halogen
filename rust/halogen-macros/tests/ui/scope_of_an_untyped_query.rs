mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::Form;
use halogen::table::{Tab, Table};
use support::{Post, PostPolicy};

/// `Tab::new` doesn't say its model, so the closure's `query` says it, as `query: Builder<Post>`.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.tabs([Tab::new("drafts").scope(|query| query.filter(Post::published.eq(false)))])
    }
}

fn main() {}
