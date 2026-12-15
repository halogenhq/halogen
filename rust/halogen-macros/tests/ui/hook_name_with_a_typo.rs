mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// `befor_save` is a typo of `before_save`, which isn't a hook of `ResourceHooks`: the compiler
// rejects it, where the resource would otherwise never call it.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    async fn befor_save(_post: &Post, _input: &(), _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}

fn main() {}
