mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

// A model whose name has letters outside ASCII.
use support::Post as Café;

#[halogen::resource(model = Post, policy = PostPolicy, slug = "Blog_Posts")]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Café, policy = PostPolicy)]
impl halogen::ResourceHooks for CafeResource {
    fn form(form: Form<Café>) -> Form<Café> {
        form
    }

    fn table(table: Table<Café>) -> Table<Café> {
        table
    }
}

fn main() {}
