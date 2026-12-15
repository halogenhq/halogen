mod support;

use halogen::form::Form;
use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }
}

fn main() {}
