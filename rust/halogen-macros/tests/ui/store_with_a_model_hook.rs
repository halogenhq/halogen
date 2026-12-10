mod support;

use halogen::form::Form;
use halogen::table::Table;
use laravel::db::Builder;
use support::{Post, PostPolicy, User};

pub struct PostStore;

#[halogen::resource(store = PostStore, policy = PostPolicy, user = User)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    fn query(query: Builder<Post>, _user: &User) -> Builder<Post> {
        query
    }
}

#[halogen::resource(store = PostStore, policy = PostPolicy, user = User, soft_deletes = Post::deleted_at)]
impl TrashedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
