mod support;

use halogen::table::Table;
use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
