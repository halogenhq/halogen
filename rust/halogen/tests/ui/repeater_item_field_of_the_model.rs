mod support;

use halogen::form::{Form, Repeater, TextInput};
use serde::{Deserialize, Serialize};
use laravel::db::Json;

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
}

support::model!(Team { id: i64, name: String, members: Json<Vec<Member>> });

fn main() {
    let _ = Form::<Team>::new().components((
        Repeater::new(Team::members).schema(|item: Form<Member>| item.components((TextInput::new(Team::name),))),
    ));
}
