mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::Form;
use halogen::table::Table;
use halogen::testing::prelude::*;
use support::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn unpublish(app: &laravel::Application) {
    let _ = app.halogen().call_action::<PostResource, Unpublish>(1, ());
}

fn main() {}
