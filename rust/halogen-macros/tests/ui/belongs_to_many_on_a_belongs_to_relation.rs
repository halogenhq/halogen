mod support;

use halogen::form::{Form, Select};
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// A post has one author, whom `Select::relationship(Post::user_id, User::name)` chooses: only a
// `#[belongs_to_many]` relation links several records.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Select::belongs_to_many(Post::user, User::name),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
