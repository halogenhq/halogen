mod support;

// The user of a resource that names none.
mod models {
    pub use super::support::User;
}

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

#[derive(Default)]
pub struct Placement;

// The configuration of a resource's registrations implements `ResourceConfiguration`.
#[halogen::resource(model = Post, policy = PostPolicy, configuration = Placement)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
