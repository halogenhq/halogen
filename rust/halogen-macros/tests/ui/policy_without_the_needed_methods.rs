mod support;

use halogen::form::Form;
use halogen::table::Table;
use laravel::auth::policy;
use support::{Post, User};

/// No `view_any`, and an `update` that doesn't take the record.
pub struct IncompletePolicy;

#[policy]
impl IncompletePolicy {
    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User) -> bool {
        true
    }

    pub fn delete(user: &User, post: &Post) -> bool {
        post.user_id == user.id
    }
}

#[halogen::resource(model = Post, policy = IncompletePolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
