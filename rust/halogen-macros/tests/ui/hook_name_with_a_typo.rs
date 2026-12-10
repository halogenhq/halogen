mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// `rule` is a typo of `rules`, which the resource would never call: the author rule would be lost.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    fn rule() {}
}

fn main() {}
