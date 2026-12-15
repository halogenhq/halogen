mod support;

use halogen::form::Form;
use halogen::table::Table;
use laravel::auth::policy;
use support::{Post, User};

/// A policy for a resource that deletes for good, which lacks `restore` and `force_delete`.
pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        true
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = User, soft_deletes = Post::published_at)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
