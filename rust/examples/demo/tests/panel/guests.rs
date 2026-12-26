//! Guest access over the magazine's models, which neither of The Forge's panels can open, since both have tenants: a
//! programme panel of this test's own lists the meetups and shows each one's View page to a guest, the form read-only
//! without the fields that a guest may not see, with the label of its venue, whose resource lets guests list the
//! venues, unless the field narrows them by the user.

use app::models::{Meetup, User, Venue};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;

/// The programme that anyone reads, which the staff alone may change, and whose stream key the staff alone see.
pub struct ProgrammePolicy;

impl ProgrammePolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
        true
    }

    pub fn view(_user: Option<&User>, _meetup: &Meetup) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        false
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }

    pub fn see_stream(_user: Option<&User>) -> bool {
        false
    }
}

/// The venues, which anyone may list, so that a meetup names its venue to a guest.
pub struct VenueDirectoryPolicy;

impl VenueDirectoryPolicy {
    pub fn view_any(_user: Option<&User>) -> bool {
        true
    }

    pub fn view(_user: Option<&User>, _venue: &Venue) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _venue: &Venue) -> bool {
        false
    }

    pub fn delete(_user: &User, _venue: &Venue) -> bool {
        false
    }
}

#[halogen::resource(model = Meetup, policy = ProgrammePolicy, user = User, slug = "meetups")]
impl halogen::ResourceHooks for ProgrammeResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            Select::relationship(Meetup::venue_id, Venue::name),
            TextInput::new(Meetup::stream_url).visible_for(ProgrammePolicy::see_stream),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::resource(model = Venue, policy = VenueDirectoryPolicy, user = User, slug = "venues")]
impl halogen::ResourceHooks for VenueDirectoryResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }
}

/// The programme whose form offers each member the venues of their own.
#[halogen::resource(model = Meetup, policy = ProgrammePolicy, user = User, slug = "meetups")]
impl halogen::ResourceHooks for MembersProgrammeResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            Select::relationship(Meetup::venue_id, Venue::name).query_with(|venues, _user: &User| venues),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

/// The programme's panel, beside the staff's and the contributors'.
pub struct Programme;

impl PanelId for Programme {
    const ID: &'static str = "programme";
}

fn programme() -> Panel<User, Programme> {
    Panel::new(any_user::<User>)
        .id::<Programme>()
        .path("programme")
        .renderer::<React>()
        .guest_access()
        .resource::<VenueDirectoryResource>()
}

fn with_a_programme() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(programme().resource::<ProgrammeResource>());
        })
        .create()
}

fn with_a_members_programme() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(programme().resource::<MembersProgrammeResource>());
        })
        .create()
}

#[laravel::test(app = with_a_programme)]
async fn a_guest_reads_a_meetup_without_an_infolist_as_its_form_read_only(app: Application) -> laravel::Result<()> {
    let venue = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let meetup = create!(Meetup::factory() {
        title: "Rust Hanoi",
        venue_id: Some(venue.id),
        stream_url: Some("https://stream.example.com/rust-hanoi".to_owned()),
    })
    .await?;

    app.get("/programme/meetups")
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_can_see_table_records([meetup.id]);

    let view = app
        .get(format!("/programme/meetups/{}", meetup.id))
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("record.title", "Rust Hanoi")
        .equals("optionLabels.venue_id", "The Forge Loft")
        .missing("record.stream_url");

    // A guest changes nothing.
    app.get(format!("/programme/meetups/{}/edit", meetup.id))
        .await
        .assert_redirect_to("/programme/login");
    Ok(())
}

#[laravel::test(app = with_a_members_programme)]
async fn a_guest_reads_no_label_of_a_record_that_the_field_narrows_by_the_user(
    app: Application,
) -> laravel::Result<()> {
    let venue = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let meetup = create!(Meetup::factory() {
        title: "Rust Hanoi",
        venue_id: Some(venue.id),
    })
    .await?;
    let member = User::factory().create().await?;
    let path = format!("/programme/meetups/{}", meetup.id);

    app.get(&path)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View")
        .equals("record.title", "Rust Hanoi")
        .missing("optionLabels.venue_id");
    app.get(&path)
        .acting_as(&member)
        .await
        .assert_halogen()
        .equals("optionLabels.venue_id", "The Forge Loft");
    Ok(())
}
