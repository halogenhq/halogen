//! A plugin's resource generic over the host's user, whose form names a column of another model:
//! the error points at the column in the plugin's own code.

#[path = "support/mod.rs"]
mod support;

use halogen::form::{Form, TextInput};
use halogen::table::Table;
use laravel::auth::Authenticatable;
use serde::Serialize;
use support::{Category, Post};

pub trait BoardUser: Authenticatable + Serialize {}

pub struct BoardPolicy;

impl BoardPolicy {
    pub fn view_any<U: BoardUser>(_user: &U) -> bool {
        true
    }

    pub fn create<U: BoardUser>(_user: &U) -> bool {
        true
    }

    pub fn update<U: BoardUser>(_user: &U, _post: &Post) -> bool {
        true
    }

    pub fn delete<U: BoardUser>(_user: &U, _post: &Post) -> bool {
        true
    }
}

#[halogen::resource(model = Post, policy = BoardPolicy)]
impl<U: BoardUser> halogen::ResourceHooks for BoardResource<U> {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Category::name),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
