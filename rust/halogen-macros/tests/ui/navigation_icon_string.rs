mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, navigation_icon = "nope")]
impl halogen::ResourceHooks for StringIcon {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
