mod support;

use halogen::form::Form;
use halogen::table::{QueryFilter, Table};
use support::{Post, PostPolicy, User};

// A query filter needs the `#[filter(..)]` method that applies it.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.filters((QueryFilter::new("mine").toggle(),))
    }
}

fn main() {}
