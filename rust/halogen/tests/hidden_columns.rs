//! Columns that a model doesn't serialize, in a form that shows them as plain fields. The Forge's only one is a password
//! field's, which never loses its value, so a hall with a door code stands in for an application's own model.

use halogen::form::{Form, Repeater, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::model::{HasMany, create, model};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/hidden_columns");

#[model]
pub struct Hall {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub door_code: Option<String>,
    #[serde(skip)]
    pub is_guarded: bool,
    #[has_many]
    pub rooms: HasMany<Room>,
}

#[model]
pub struct Room {
    pub id: i64,
    pub hall_id: i64,
    pub name: String,
    #[serde(skip)]
    pub key_code: Option<String>,
}

macro_rules! open_policy {
    ($policy:ident, $model:ty) => {
        pub struct $policy;

        impl $policy {
            pub fn view_any(_user: &User) -> bool {
                true
            }
            pub fn view(_user: &User, _record: &$model) -> bool {
                true
            }
            pub fn create(_user: &User) -> bool {
                true
            }
            pub fn update(_user: &User, _record: &$model) -> bool {
                true
            }
            pub fn delete(_user: &User, _record: &$model) -> bool {
                true
            }
        }
    };
}

open_policy!(HallPolicy, Hall);
open_policy!(RoomPolicy, Room);

#[halogen::resource(model = Hall, policy = HallPolicy, user = User)]
impl halogen::ResourceHooks for HallResource {
    fn form(form: Form<Hall>) -> Form<Hall> {
        form.components((
            TextInput::new(Hall::name).required(),
            TextInput::new(Hall::door_code).required(),
            Toggle::new(Hall::is_guarded),
            Repeater::has_many(Hall::rooms).schema(|room: Form<Room>| {
                room.components((
                    TextInput::new(Room::name).required(),
                    TextInput::new(Room::key_code).required(),
                ))
            }),
        ))
    }

    fn table(table: Table<Hall>) -> Table<Hall> {
        table.columns((TextColumn::new(Hall::name),))
    }
}

#[halogen::resource(model = Room, policy = RoomPolicy, user = User)]
impl halogen::ResourceHooks for RoomResource {
    fn form(form: Form<Room>) -> Form<Room> {
        form.components((TextInput::new(Room::name).required(),))
    }

    fn table(table: Table<Room>) -> Table<Room> {
        table.columns((TextColumn::new(Room::name),))
    }
}

fn desk() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<HallResource>()
            .resource::<RoomResource>(),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

async fn hall(door_code: Option<&str>) -> laravel::Result<Hall> {
    create!(Hall {
        name: "Roundhouse",
        door_code: door_code.map(str::to_owned),
        is_guarded: true
    })
    .await
}

async fn save(app: &Application, hall: &Hall, query: &str, values: Value) -> TestResponse {
    app.patch(format!("/admin/halls/{}{query}", hall.id))
        .header("if-match", "*")
        .json(values)
        .acting_as(&EDITOR)
        .await
}

#[laravel::test(app = desk)]
async fn a_save_keeps_the_value_that_the_page_shows_its_field_without(app: Application) -> laravel::Result<()> {
    let hall = hall(Some("9041")).await?;
    app.get(format!("/admin/halls/{}/edit", hall.id))
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .missing("record.door_code")
        .missing("record.is_guarded");

    for (query, name) in [("", "The Roundhouse"), ("?_section=1", "Roundhouse")] {
        let values = json!({ "name": name, "door_code": "", "is_guarded": false });
        save(&app, &hall, query, values).await.assert_redirect();
        let saved = Hall::find_or_fail(hall.id).await?;
        assert_eq!(
            (saved.name.as_str(), saved.door_code.as_deref(), saved.is_guarded),
            (name, Some("9041"), true)
        );
    }

    save(
        &app,
        &hall,
        "",
        json!({ "name": "Roundhouse", "door_code": "7355", "is_guarded": false }),
    )
    .await
    .assert_redirect();
    assert_eq!(Hall::find_or_fail(hall.id).await?.door_code.as_deref(), Some("7355"));
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_field_whose_record_has_no_value_either_is_still_required(app: Application) -> laravel::Result<()> {
    let hall = hall(None).await?;
    save(
        &app,
        &hall,
        "",
        json!({ "name": "Roundhouse", "door_code": "", "is_guarded": false }),
    )
    .await
    .assert_invalid(&["door_code"]);
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_repeaters_item_keeps_it_and_a_new_one_needs_it(app: Application) -> laravel::Result<()> {
    let hall = hall(Some("9041")).await?;
    let room = create!(Room {
        hall_id: hall.id,
        name: "Cellar",
        key_code: "12".to_owned()
    })
    .await?;
    let values = |rooms: Value| json!({ "name": "Roundhouse", "door_code": "", "is_guarded": false, "rooms": rooms });

    let kept = json!({ "id": room.id, "name": "The cellar", "key_code": "" });
    save(&app, &hall, "", values(json!([kept]))).await.assert_redirect();
    let saved = Room::find_or_fail(room.id).await?;
    assert_eq!(
        (saved.name.as_str(), saved.key_code.as_deref()),
        ("The cellar", Some("12"))
    );

    save(
        &app,
        &hall,
        "",
        values(json!([kept, { "name": "Loft", "key_code": "" }])),
    )
    .await
    .assert_invalid(&["rooms.1.key_code"]);
    Ok(())
}
