//! Columns that a model doesn't serialize, in a form that shows them as plain fields. The Forge's only one is a password
//! field's, which never loses its value, so a hall with a door code stands in for an application's own model.

use halogen::action::{Actions, AttachAction, EditAction};
use halogen::form::{Builder, Form, Repeater, TextInput, Toggle};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::db::Json;
use laravel::model::{BelongsToMany, HasMany, create, join_row, joined, model};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/hidden_columns");

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Exit {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Blocks)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum Sign {
    Way(Exit),
}

#[model]
pub struct Hall {
    pub id: i64,
    pub name: String,
    #[serde(skip)]
    pub door_code: Option<String>,
    #[serde(skip)]
    pub is_guarded: bool,
    #[serde(skip)]
    #[default]
    pub exits: Option<Json<Vec<Exit>>>,
    #[serde(skip)]
    #[default]
    pub signs: Option<Json<Vec<Sign>>>,
    #[has_many]
    pub rooms: HasMany<Room>,
    #[belongs_to_many]
    pub guards: BelongsToMany<Guard, Shift>,
}

#[model]
pub struct Room {
    pub id: i64,
    pub hall_id: i64,
    pub name: String,
    #[serde(skip)]
    pub key_code: Option<String>,
    #[serde(skip)]
    #[default]
    pub alarm: Option<String>,
    #[has_many]
    pub lockers: HasMany<Locker>,
}

#[model]
pub struct Locker {
    pub id: i64,
    pub room_id: i64,
    pub name: String,
    #[serde(skip)]
    pub combination: Option<String>,
}

#[model]
pub struct Guard {
    pub id: i64,
    pub name: String,
}

#[join_row(table = "guard_hall")]
pub struct Shift {
    pub starts_at: String,
    #[serde(skip)]
    pub badge: Option<String>,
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
open_policy!(LockerPolicy, Locker);
open_policy!(GuardPolicy, Guard);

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
                    TextInput::new(Room::alarm),
                    Repeater::has_many(Room::lockers).schema(|locker: Form<Locker>| {
                        locker.components((
                            TextInput::new(Locker::name).required(),
                            TextInput::new(Locker::combination),
                        ))
                    }),
                ))
            }),
            Repeater::new(Hall::exits)
                .schema(|exit: Form<Exit>| exit.components((TextInput::new(Exit::name).required(),))),
            Builder::new(Hall::signs).block(Sign::way, |way| {
                way.components((TextInput::new(Exit::name).required(),))
            }),
            Repeater::belongs_to_many(Hall::guards, Guard::name).schema(|shift: Form<Shift>| {
                shift.components((
                    TextInput::new(Shift::starts_at).required(),
                    TextInput::new(Shift::badge),
                ))
            }),
        ))
    }

    fn table(table: Table<Hall>) -> Table<Hall> {
        table.columns((TextColumn::new(Hall::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<GuardsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Hall::guards, record_title_attribute = Guard::name, user = User)]
impl halogen::RelationManagerHooks for GuardsRelationManager {
    fn form(form: Form<Guard>) -> Form<Guard> {
        form.components((TextInput::new(Guard::name).required(),))
    }

    fn table(table: Table<Guard>) -> Table<Guard> {
        table.columns((TextColumn::new(Guard::name),))
    }

    fn join_row_form(form: Form<Shift>) -> Form<Shift> {
        form.components((
            TextInput::new(Shift::starts_at).required(),
            TextInput::new(Shift::badge),
        ))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>()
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

#[halogen::resource(model = Locker, policy = LockerPolicy, user = User)]
impl halogen::ResourceHooks for LockerResource {
    fn form(form: Form<Locker>) -> Form<Locker> {
        form.components((TextInput::new(Locker::name).required(),))
    }

    fn table(table: Table<Locker>) -> Table<Locker> {
        table.columns((TextColumn::new(Locker::name),))
    }
}

#[halogen::resource(model = Guard, policy = GuardPolicy, user = User)]
impl halogen::ResourceHooks for GuardResource {
    fn form(form: Form<Guard>) -> Form<Guard> {
        form.components((TextInput::new(Guard::name).required(),))
    }

    fn table(table: Table<Guard>) -> Table<Guard> {
        table.columns((TextColumn::new(Guard::name),))
    }
}

fn desk() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<HallResource>()
            .resource::<RoomResource>()
            .resource::<LockerResource>()
            .resource::<GuardResource>(),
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

#[laravel::test(app = desk)]
async fn an_items_field_that_isnt_required_keeps_it_at_any_depth(app: Application) -> laravel::Result<()> {
    let hall = hall(Some("9041")).await?;
    let room = create!(Room {
        hall_id: hall.id,
        name: "Cellar",
        key_code: "12".to_owned(),
        alarm: "77".to_owned()
    })
    .await?;
    let locker = create!(Locker {
        room_id: room.id,
        name: "Left",
        combination: "3-1-4".to_owned()
    })
    .await?;

    for (query, name) in [("", "Right"), ("?_section=1", "Middle")] {
        let lockers = json!([{ "name": "Spare" }, { "id": locker.id, "name": name, "combination": "" }]);
        let rooms = json!([{ "id": room.id, "name": name, "key_code": "15", "alarm": "", "lockers": lockers }]);
        let values = json!({ "name": "Roundhouse", "door_code": "", "is_guarded": false, "rooms": rooms });
        save(&app, &hall, query, values).await.assert_redirect();

        let saved = Room::find_or_fail(room.id).await?;
        assert_eq!(
            (saved.name.as_str(), saved.key_code.as_deref(), saved.alarm.as_deref()),
            (name, Some("15"), Some("77"))
        );
        let saved = Locker::find_or_fail(locker.id).await?;
        assert_eq!(
            (saved.name.as_str(), saved.combination.as_deref()),
            (name, Some("3-1-4"))
        );
    }
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_list_that_a_hidden_column_holds_keeps_its_items(app: Application) -> laravel::Result<()> {
    let exit = || Exit { name: "North".into() };
    let hall = create!(Hall {
        name: "Roundhouse",
        door_code: "9041".to_owned(),
        is_guarded: true,
        exits: Json(vec![exit()]),
        signs: Json(vec![Sign::Way(exit())])
    })
    .await?;
    save(
        &app,
        &hall,
        "",
        json!({ "name": "Roundhouse", "door_code": "", "is_guarded": false, "exits": [], "signs": [] }),
    )
    .await
    .assert_redirect();

    let saved = Hall::find_or_fail(hall.id).await?;
    assert_eq!(saved.exits.map(|exits| exits.0), Some(vec![exit()]));
    assert_eq!(saved.signs.map(|signs| signs.0), Some(vec![Sign::Way(exit())]));
    Ok(())
}

#[laravel::test(app = desk)]
async fn a_join_row_keeps_it_in_a_repeater_and_in_a_relation_manager(app: Application) -> laravel::Result<()> {
    let hall = hall(Some("9041")).await?;
    let guard = create!(Guard { name: "Ada" }).await?;
    hall.guards()
        .attach([(
            &guard,
            joined!(Shift {
                starts_at: "18:00",
                badge: "B7".to_owned()
            }),
        )])
        .await?;

    let guards = json!([{ "id": guard.id, "starts_at": "19:00", "badge": "" }]);
    let values = json!({ "name": "Roundhouse", "door_code": "", "is_guarded": false, "guards": guards });
    save(&app, &hall, "", values).await.assert_redirect();
    assert_eq!(shift(&hall).await?, ("19:00".to_owned(), Some("B7".to_owned())));

    app.patch(format!("/admin/halls/{}/relations/guards/{}", hall.id, guard.id))
        .header("if-match", "*")
        .json(json!({ "name": "Ada", "join_row": { "starts_at": "20:00", "badge": "" } }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(shift(&hall).await?, ("20:00".to_owned(), Some("B7".to_owned())));
    Ok(())
}

async fn shift(hall: &Hall) -> laravel::Result<(String, Option<String>)> {
    let row = hall.guards().joined().get().await?.remove(0);
    Ok((row.join.starts_at, row.join.badge))
}
