mod support;

mod models {
    pub use super::support::User;
}

use halogen::form::Form;
use halogen::table::Table;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use support::{Category, CategoryPolicy, Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
    }
}

/// An action of the categories, not of the posts.
#[derive(halogen::Action)]
struct Unpublish;

impl Action<CategoryResource> for Unpublish {
    type Input = ();

    fn definition(definition: ActionDefinition<Category>) -> ActionDefinition<Category> {
        definition
    }

    async fn authorize(_user: &User, _category: &Category) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_category: &mut Category, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

fn unpublish(app: &laravel::Application) {
    let _ = app.halogen().call_action::<PostResource, Unpublish>(1, ());
}

fn main() {}
