mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::{Form, TextInput};
use halogen::table::Table;
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
struct PublishInput {
    note: String,
}

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
struct ArchiveInput {
    reason: String,
}

#[derive(halogen::Action)]
struct Publish;

impl Action for Publish {
    type Model = Post;
    type User = User;
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Post, PublishInput>) -> ActionDefinition<Post, PublishInput> {
        definition.schema((TextInput::new(ArchiveInput::reason),))
    }

    async fn authorize(_user: &User, _post: &Post) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_post: &mut Post, _user: &User, _input: PublishInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

fn main() {}
