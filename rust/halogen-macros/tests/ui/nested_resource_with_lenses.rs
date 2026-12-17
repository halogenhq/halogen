mod support;

use halogen::Lens;
use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// A nested resource's list is a page of its parent record, which lists no lenses.
#[halogen::resource(model = Post, policy = PostPolicy, user = User, parent = AuthorResource, parent_relationship = Post::user)]
impl halogen::ResourceHooks for AuthorPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    fn lenses() -> Vec<Lens<Post>> {
        vec![Lens::new("drafts")]
    }
}

fn main() {}
