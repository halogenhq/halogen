//! Hand-written relation managers over a nested resource, on its parent's pages and on another model's. The Forge
//! shows its nested lists through `RelationManagers::resource`.

use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::db::Builder;
use laravel::model::{BelongsTo, HasMany, create, model};
use laravel::testing::prelude::*;
use serde_json::Value;

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/nested_managers");

#[model]
pub struct Programme {
    pub id: i64,
    pub name: String,
    pub is_embargoed: bool,
    #[has_many]
    pub talks: HasMany<Talk>,
}

#[model]
pub struct Speaker {
    pub id: i64,
    pub name: String,
    #[has_many]
    pub talks: HasMany<Talk>,
}

#[model]
pub struct Talk {
    pub id: i64,
    pub programme_id: i64,
    pub speaker_id: i64,
    pub title: String,
    #[belongs_to]
    pub programme: BelongsTo<Programme>,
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

open_policy!(ProgrammePolicy, Programme);
open_policy!(SpeakerPolicy, Speaker);
open_policy!(TalkPolicy, Talk);

#[halogen::resource(model = Programme, policy = ProgrammePolicy, user = User)]
impl halogen::ResourceHooks for ProgrammeResource {
    fn query(query: Builder<Programme>, _user: Option<&User>, _: &()) -> Builder<Programme> {
        query.filter(Programme::is_embargoed.eq(false))
    }

    fn form(form: Form<Programme>) -> Form<Programme> {
        form.components((TextInput::new(Programme::name).required(),))
    }

    fn table(table: Table<Programme>) -> Table<Programme> {
        table.columns((TextColumn::new(Programme::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ProgrammeTalksRelationManager>()
    }
}

#[halogen::resource(model = Speaker, policy = SpeakerPolicy, user = User)]
impl halogen::ResourceHooks for SpeakerResource {
    fn form(form: Form<Speaker>) -> Form<Speaker> {
        form.components((TextInput::new(Speaker::name).required(),))
    }

    fn table(table: Table<Speaker>) -> Table<Speaker> {
        table.columns((TextColumn::new(Speaker::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<SpeakerTalksRelationManager>()
    }
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    parent = ProgrammeResource,
    parent_relationship = Talk::programme
)]
impl halogen::ResourceHooks for TalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::title),))
    }
}

#[halogen::relation_manager(relationship = Programme::talks, user = User)]
impl halogen::RelationManagerHooks for ProgrammeTalksRelationManager {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::title),))
    }
}

#[halogen::relation_manager(relationship = Speaker::talks, user = User)]
impl halogen::RelationManagerHooks for SpeakerTalksRelationManager {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((TextInput::new(Talk::title).required(),))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns((TextColumn::new(Talk::title),))
    }
}

fn desk() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ProgrammeResource>()
            .resource::<SpeakerResource>()
            .resource::<TalkResource>(),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

fn titles(records: Option<&Value>) -> Vec<&str> {
    records
        .and_then(Value::as_array)
        .expect("the manager's records")
        .iter()
        .filter_map(|record| record["title"].as_str())
        .collect()
}

#[laravel::test(app = desk)]
async fn a_manager_over_a_nested_resource_lists_its_owners_records(app: Application) -> laravel::Result<()> {
    let spring = create!(Programme {
        name: "Spring",
        is_embargoed: false
    })
    .await?;
    let autumn = create!(Programme {
        name: "Autumn",
        is_embargoed: true
    })
    .await?;
    let ann = create!(Speaker { name: "Ann" }).await?;
    let bao = create!(Speaker { name: "Bao" }).await?;
    for (programme, speaker, title) in [
        (&spring, &ann, "Borrowing"),
        (&spring, &bao, "Channels"),
        (&autumn, &ann, "Unannounced"),
    ] {
        create!(Talk {
            programme_id: programme.id,
            speaker_id: speaker.id,
            title
        })
        .await?;
    }

    let of_programme = app
        .halogen::<User>()
        .relation_manager::<ProgrammeResource, ProgrammeTalksRelationManager>(spring.id);
    let page = of_programme.page().acting_as(&EDITOR).await.assert_halogen();
    let mut listed = titles(page.prop(&format!("{}.records.data", of_programme.prop())));
    listed.sort_unstable();
    assert_eq!(listed, ["Borrowing", "Channels"]);

    // A talk opens under its programme alone, so the speaker's page leaves out the one of a programme that the user
    // doesn't reach.
    let of_speaker = app
        .halogen::<User>()
        .relation_manager::<SpeakerResource, SpeakerTalksRelationManager>(ann.id);
    let page = of_speaker.page().acting_as(&EDITOR).await.assert_halogen();
    let listed = titles(page.prop(&format!("{}.records.data", of_speaker.prop())));
    assert_eq!(listed, ["Borrowing"]);
    Ok(())
}
