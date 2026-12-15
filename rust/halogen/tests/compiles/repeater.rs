use crate::support;
use halogen::form::{Form, Repeater, Select, TextInput, Toggle, field};
use laravel::db::Json;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    pub role: String,
    pub minutes: i32,
    pub lead: bool,
    #[serde(default)]
    pub email: Option<String>,
}

support::model!(Team {
    id: i64,
    members: Json<Vec<Member>>,
    alumni: Option<Json<Vec<Member>>>,
});

#[test]
fn a_repeater_takes_the_fields_of_its_items() {
    let _ = Form::<Team>::new().components((
        Repeater::new(Team::members)
            .schema(|item: Form<Member>| {
                item.columns(2).components((
                    TextInput::new(Member::name).required().max_length(100),
                    Select::new(Member::role).options([("member", "Member"), ("owner", "Owner")]),
                    TextInput::new(Member::minutes).min_value(5),
                    Toggle::new(Member::lead),
                    TextInput::new(Member::email)
                        .email()
                        .required_when(field(Member::lead).is_true()),
                ))
            })
            .item_label(Member::name)
            .min_items(1)
            .max_items(10)
            .max_items_for_processing(100)
            .cloneable()
            .collapsed(),
        Repeater::new(Team::alumni)
            .schema(|item| item.components((TextInput::new(Member::name),)))
            .without_adding(),
    ));
}
