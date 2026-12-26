//! The global search of a nested resource, whose policy lets the user edit a record under a parent that they can't
//! open, and of a resource without pages of its records. The Forge has neither.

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

// A programme's poster, which the site shows and the panel has no page of.
#[halogen::resource(
    model = Programme,
    policy = ProgrammePolicy,
    user = User,
    slug = "posters",
    without_view_page,
    without_edit_page,
    without_create_page,
    record_title_attribute = Programme::name,
    globally_searchable_attributes = [Programme::name]
)]
impl halogen::ResourceHooks for PosterResource {
    fn global_search_result_url(programme: &Programme) -> Option<String> {
        (programme.name != "Printed").then(|| format!("/posters/{}", programme.id))
    }

    fn table(table: Table<Programme>) -> Table<Programme> {
        table.columns((TextColumn::new(Programme::name),))
    }
}

fn foyer() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<PosterResource>(),
    )
    .with_migrations(migrations())
    .refresh_database()
    .create()
}

#[laravel::test(app = foyer)]
async fn a_record_without_a_page_is_a_result_by_its_own_url(app: Application) -> laravel::Result<()> {
    let open = create!(Programme {
        name: "Print fair",
        is_embargoed: false
    })
    .await?;
    for (name, is_embargoed) in [("Print week", true), ("Printed", false)] {
        create!(Programme { name, is_embargoed }).await?;
    }

    let search = app
        .halogen::<User>()
        .global_search("print")
        .acting_as(&EDITOR)
        .await
        .assert_global_search();
    let found: Vec<_> = search.groups().iter().flat_map(|group| &group.results).collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].url, format!("/posters/{}", open.id));
    Ok(())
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
