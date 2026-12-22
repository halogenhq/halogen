//! The global search of a nested resource, whose policy lets the user edit a record under a parent that they can't
//! open. The Forge has no such role.

use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::model::{BelongsTo, create, model};
use laravel::testing::prelude::*;

pub mod support;
use support::renderer::Fixture;
use support::{EDITOR, User};

laravel::db::migrations!(fn migrations = "tests/nested_search");

#[model]
pub struct Programme {
    pub id: i64,
    pub name: String,
    pub is_embargoed: bool,
}

#[model]
pub struct Talk {
    pub id: i64,
    pub programme_id: i64,
    pub title: String,
    #[belongs_to]
    pub programme: BelongsTo<Programme>,
}

// `view_any` and the queries let every programme through, so only the check of the talk's own programme refuses it.
pub struct ProgrammePolicy;

impl ProgrammePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn view(_user: &User, programme: &Programme) -> bool {
        !programme.is_embargoed
    }
    pub fn create(_user: &User) -> bool {
        false
    }
    pub fn update(_user: &User, _programme: &Programme) -> bool {
        false
    }
    pub fn delete(_user: &User, _programme: &Programme) -> bool {
        false
    }
}

pub struct TalkPolicy;

impl TalkPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn create(_user: &User) -> bool {
        true
    }
    pub fn update(_user: &User, _talk: &Talk) -> bool {
        true
    }
    pub fn delete(_user: &User, _talk: &Talk) -> bool {
        true
    }
}

#[halogen::resource(model = Programme, policy = ProgrammePolicy, user = User)]
impl halogen::ResourceHooks for ProgrammeResource {
    fn form(form: Form<Programme>) -> Form<Programme> {
        form.components((TextInput::new(Programme::name).required(),))
    }

    fn table(table: Table<Programme>) -> Table<Programme> {
        table.columns((TextColumn::new(Programme::name),))
    }
}

#[halogen::resource(
    model = Talk,
    policy = TalkPolicy,
    user = User,
    parent = ProgrammeResource,
    parent_relationship = Talk::programme,
    record_title_attribute = Talk::title,
    globally_searchable_attributes = [Talk::title]
)]
impl halogen::ResourceHooks for TalkResource {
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
            .resource::<TalkResource>(),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

#[laravel::test(app = desk)]
async fn a_talk_under_a_programme_that_the_user_cant_open_is_no_result(app: Application) -> laravel::Result<()> {
    let open = create!(Programme {
        name: "Spring",
        is_embargoed: false
    })
    .await?;
    let embargoed = create!(Programme {
        name: "Autumn",
        is_embargoed: true
    })
    .await?;
    let shown = create!(Talk {
        programme_id: open.id,
        title: "Opening: borrowing"
    })
    .await?;
    create!(Talk {
        programme_id: embargoed.id,
        title: "Opening: channels"
    })
    .await?;

    let search = app
        .halogen::<User>()
        .global_search("opening")
        .acting_as(&EDITOR)
        .await
        .assert_global_search();
    let found: Vec<_> = search.groups().iter().flat_map(|group| &group.results).collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Opening: borrowing");
    assert!(
        found[0]
            .url
            .ends_with(&format!("/admin/programmes/{}/talks/{}/edit", open.id, shown.id)),
        "{}",
        found[0].url
    );
    Ok(())
}
