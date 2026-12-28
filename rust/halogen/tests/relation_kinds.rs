//! Relation managers over a polymorphic many-to-many relation and its inverse, which attach and detach with the join
//! row's form as a belongs-to-many manager does, and the boot's refusal of a create through a has-many-through
//! relation. The Forge links nothing through a polymorphic join table, and its section comments leave the create out,
//! so fixture models show what the boot takes and refuses.

use halogen::action::{Actions, AttachAction, CreateAction, DetachAction, EditAction};
use halogen::form::{Form, FormData, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::{Panel, any_user};
use laravel::model::{HasMany, HasManyThrough, MorphKey, MorphToMany, MorphedByMany, join_row, model, morph};

pub mod support;

use support::renderer::Fixture;
use support::{User, boot_report};

#[morph]
pub enum Labelable {
    Room(Room),
}

/// The join row that puts a label on a room, in the color the room shows it in.
#[join_row(table = "labelables")]
pub struct Labelling {
    pub labelable: MorphKey<Labelable>,
    pub color: String,
}

#[model]
pub struct Room {
    pub id: i64,
    pub name: String,
    #[has_many]
    pub aisles: HasMany<Aisle>,
    #[has_many_through(Room::aisles, Aisle::tomes)]
    pub tomes: HasManyThrough<Tome>,
    #[morph_to_many(Labelling::labelable)]
    pub labels: MorphToMany<Label, Labelling>,
}

#[model]
pub struct Aisle {
    pub id: i64,
    pub room_id: i64,
    #[has_many]
    pub tomes: HasMany<Tome>,
}

#[model]
pub struct Tome {
    pub id: i64,
    pub aisle_id: i64,
    pub title: String,
}

#[model]
pub struct Label {
    pub id: i64,
    pub name: String,
    #[morphed_by_many(Labelling::labelable)]
    pub rooms: MorphedByMany<Room>,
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

open_policy!(RoomPolicy, Room);
open_policy!(TomePolicy, Tome);
open_policy!(LabelPolicy, Label);

#[halogen::resource(model = Room, policy = RoomPolicy, user = User)]
impl halogen::ResourceHooks for RoomResource {
    fn form(form: Form<Room>) -> Form<Room> {
        form.components((TextInput::new(Room::name).required(),))
    }

    fn table(table: Table<Room>) -> Table<Room> {
        table.columns((TextColumn::new(Room::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers
            .add::<RoomLabelsRelationManager>()
            .add::<RoomTomesRelationManager>()
    }
}

#[halogen::resource(model = Room, policy = RoomPolicy, user = User, slug = "stocked-rooms")]
impl halogen::ResourceHooks for StockedRoomResource {
    fn form(form: Form<Room>) -> Form<Room> {
        form.components((TextInput::new(Room::name).required(),))
    }

    fn table(table: Table<Room>) -> Table<Room> {
        table.columns((TextColumn::new(Room::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<StockedTomesRelationManager>()
    }
}

#[halogen::resource(model = Tome, policy = TomePolicy, user = User)]
impl halogen::ResourceHooks for TomeResource {
    fn form(form: Form<Tome>) -> Form<Tome> {
        form.components((TextInput::new(Tome::title).required(),))
    }

    fn table(table: Table<Tome>) -> Table<Tome> {
        table.columns((TextColumn::new(Tome::title),))
    }
}

#[halogen::resource(model = Label, policy = LabelPolicy, user = User)]
impl halogen::ResourceHooks for LabelResource {
    fn form(form: Form<Label>) -> Form<Label> {
        form.components((TextInput::new(Label::name).required(),))
    }

    fn table(table: Table<Label>) -> Table<Label> {
        table.columns((TextColumn::new(Label::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<LabelRoomsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Room::labels, record_title_attribute = Label::name, user = User)]
impl halogen::RelationManagerHooks for RoomLabelsRelationManager {
    fn form(form: Form<Label>) -> Form<Label> {
        form.components((TextInput::new(Label::name).required(),))
    }

    fn table(table: Table<Label>) -> Table<Label> {
        table.columns((TextColumn::new(Label::name), TextColumn::join_row(Labelling::color)))
    }

    fn join_row_form(form: Form<Labelling>) -> Form<Labelling> {
        form.components((TextInput::new(Labelling::color).required(),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DetachAction>()
    }
}

#[halogen::relation_manager(relationship = Label::rooms, record_title_attribute = Room::name, user = User)]
impl halogen::RelationManagerHooks for LabelRoomsRelationManager {
    fn form(form: Form<Room>) -> Form<Room> {
        form.components((TextInput::new(Room::name).required(),))
    }

    fn table(table: Table<Room>) -> Table<Room> {
        table.columns((TextColumn::new(Room::name),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DetachAction>()
    }
}

/// The tomes on a room's aisles, which it reads through them, with no Create in its header.
#[halogen::relation_manager(relationship = Room::tomes, user = User)]
impl halogen::RelationManagerHooks for RoomTomesRelationManager {
    fn form(form: Form<Tome>) -> Form<Tome> {
        form.components((TextInput::new(Tome::title).required(),))
    }

    fn table(table: Table<Tome>) -> Table<Tome> {
        table.columns((TextColumn::new(Tome::title),))
    }
}

/// The same tomes, with a Create that has no aisle to put a tome on.
#[halogen::relation_manager(relationship = Room::tomes, user = User)]
impl halogen::RelationManagerHooks for StockedTomesRelationManager {
    fn form(form: Form<Tome>) -> Form<Tome> {
        form.components((TextInput::new(Tome::title).required(),))
    }

    fn table(table: Table<Tome>) -> Table<Tome> {
        table.columns((TextColumn::new(Tome::title),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>()
    }
}

#[halogen::resource(model = Room, policy = RoomPolicy, user = User, slug = "misread-rooms")]
impl halogen::ResourceHooks for MisreadRoomResource {
    fn form(form: Form<Room>) -> Form<Room> {
        form.components((TextInput::new(Room::name).required(),))
    }

    fn table(table: Table<Room>) -> Table<Room> {
        table.columns((TextColumn::new(Room::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<MisreadLabelsRelationManager>()
    }
}

/// Labels whose buttons write with an extra input that their form doesn't have.
#[halogen::relation_manager(relationship = Room::labels, record_title_attribute = Label::name, user = User)]
impl halogen::RelationManagerHooks for MisreadLabelsRelationManager {
    fn form(form: Form<Label>) -> Form<Label> {
        form.components((TextInput::new(Label::name).required(),))
    }

    fn table(table: Table<Label>) -> Table<Label> {
        table.columns((TextColumn::new(Label::name),))
    }

    fn join_row_form(form: Form<Labelling>) -> Form<Labelling> {
        form.components((TextInput::new(Labelling::color).required(),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
            .add_with::<CreateAction>(CreateAction::create_with(
                async |_: FormData<Label>, _: &String, _: &User| Err(laravel::abort(500)),
            ))
            .add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<EditAction>(EditAction::save_with(
            async |label: Label, _: FormData<Label>, _: &String, _: &User| Ok(label),
        ))
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<TomeResource>()
        .resource::<LabelResource>()
}

#[test]
fn a_panel_takes_managers_over_a_polymorphic_many_to_many_relation_and_a_has_many_through_one() {
    assert_panel_boots(&panel().resource::<RoomResource>());
}

#[test]
fn a_panel_refuses_a_create_through_a_has_many_through_relation() {
    let report = boot_report(&panel().resource::<StockedRoomResource>());
    assert!(
        report.contains(
            "can't create through `tomes`, a `#[has_many_through]` relation, which only reads: replace the create with \
             `CreateAction::create_with` or `create_record`, or leave `CreateAction` out of `header_actions`"
        ),
        "{report}"
    );
}

#[test]
fn a_panel_refuses_a_buttons_write_that_takes_another_extra_input() {
    let report = boot_report(&panel().resource::<MisreadRoomResource>());
    for button in ["CreateAction::create_with", "EditAction::save_with"] {
        assert!(
            report.contains(&format!(
                "MisreadLabelsRelationManager's `{button}` takes a `&alloc::string::String`, but its form's extra input \
                 is `()`"
            )),
            "{report}"
        );
    }
}
