//! The pages that a model's resource leaves out answer a 404, and its list leads to those that it keeps. Every resource
//! of The Forge has its pages, so the resources are this test's.

use app::models::{Meetup, MeetupPolicy, Role, User, Venue, VenuePolicy};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn, TextInputColumn};
use halogen::testing::assert_resource_smoke;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::meetup;
use crate::support::{forge, staff};

#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    user = User,
    slug = "programmes",
    without_tenant_scope,
    without_create_page,
    without_view_page
)]
impl halogen::ResourceHooks for ProgrammeResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    user = User,
    slug = "rooms",
    without_tenant_scope,
    without_version_check,
    without_create_page,
    without_edit_page
)]
impl halogen::ResourceHooks for RoomResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            TextInput::new(Venue::city).required(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name), TextInputColumn::new(Venue::city)))
    }
}

#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    user = User,
    slug = "addresses",
    without_tenant_scope,
    without_create_page,
    without_view_page,
    without_edit_page
)]
impl halogen::ResourceHooks for AddressResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }
}

fn with_fewer_pages() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<ProgrammeResource>()
                    .resource::<RoomResource>()
                    .resource::<AddressResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_fewer_pages)]
async fn a_resource_without_a_view_page_keeps_its_edit_page(app: Application) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;
    let talk = meetup("Rust Hanoi").await?;
    let base = "/admin/forge/programmes";
    let record = format!("{base}/{}", talk.id);

    for url in [record.clone(), format!("{base}/create")] {
        app.get(url).acting_as_past_challenge(&editor).await.assert_not_found();
    }
    app.post(base)
        .json(json!({ "title": "Go Hanoi" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(Meetup::query().filter(Meetup::title.eq("Go Hanoi")).count().await?, 0);
    app.get(base)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("canCreate", false)
        .equals(&format!("can.{}", talk.id), json!(["update", "delete"]));
    app.get(format!("{record}/edit"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("canView", false);
    app.patch(record.clone())
        .header("if-match", "*")
        .json(json!({ "title": "Rust Hanoi #2" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(Meetup::find_or_fail(talk.id).await?.title, "Rust Hanoi #2");
    Ok(())
}

#[laravel::test(app = with_fewer_pages)]
async fn a_resource_without_an_edit_page_leads_its_rows_to_the_view_page(app: Application) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;
    let hall = Venue::factory().create().await?;
    let base = "/admin/forge/rooms";
    let record = format!("{base}/{}", hall.id);

    app.get(base)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals(&format!("can.{}", hall.id), json!(["view", "update", "delete"]))
        .equals(&format!("recordUrls.{}", hall.id), format!("http://localhost{record}"));
    app.get(record.clone())
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has_count("headerActions", 0);
    app.get(format!("{record}/edit"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    app.patch(record.clone())
        .json(json!({ "name": "Hue Loft", "city": "Huế" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();

    app.patch(format!("{record}/columns/city"))
        .header("if-match", "*")
        .json(json!({ "value": "Huế" }))
        .acting_as_past_challenge(&editor)
        .await;
    assert_eq!(Venue::find_or_fail(hall.id).await?.city, "Huế");
    Ok(())
}

#[laravel::test(app = with_fewer_pages)]
async fn the_smoke_test_skips_the_pages_that_a_resource_leaves_out(app: Application) -> laravel::Result<()> {
    forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let venue = async || Venue::factory().create().await;
    assert_resource_smoke::<ProgrammeResource>(&app, &editor, [&author], async || meetup("Rust Hanoi").await).await?;
    assert_resource_smoke::<RoomResource>(&app, &editor, [&author], venue).await?;
    assert_resource_smoke::<AddressResource>(&app, &editor, [&author], venue).await
}
