mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct PostInput {
    #[serde(default)]
    pub notify_subscribers: bool,
}

// The hook takes the extra input, which the resource never declares with `input = PostInput`.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }

    fn after_create(_post: &Post, _input: &PostInput, _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}

fn main() {}
