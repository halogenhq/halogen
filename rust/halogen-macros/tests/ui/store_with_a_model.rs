mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

pub struct PostStore;

#[halogen::resource(store = PostStore, model = Post, policy = PostPolicy, user = User)]
impl halogen::StoreHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
