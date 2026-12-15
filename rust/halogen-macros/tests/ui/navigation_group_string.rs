mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, navigation_group = "Newsroom")]
impl halogen::ResourceHooks for StringGroup {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
