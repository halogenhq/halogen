//! The day of a planner, its hours, its shade and its moves. The magazine plans its meetups by the month, which the
//! HTTP case `lists/planner` covers, so the resource is this test's.

use app::models::{Meetup, MeetupPolicy, Role, User, Venue, VenuePolicy};
use halogen::form::{DateTimePicker, Form, Select};
use halogen::table::{Board, Planner, PlannerView, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{Context, PlannerWidget, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelId, PanelPage};
use halogen_react::React;
use laravel::auth::Access;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::time;
use laravel::time::{Timestamp, ToSpan};
use serde_json::json;

use crate::support::staff;

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "bookings")]
impl halogen::ResourceHooks for BookingResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            DateTimePicker::new(Meetup::starts_at).required(),
            DateTimePicker::new(Meetup::ends_at),
            Select::relationship(Meetup::venue_id, Venue::name),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::title),))
            .board(
                Board::relationship(Meetup::venue_id, Venue::name).can_move_with(|_, _, to, user: &User| {
                    if to.is_none() && user.role != Role::Admin {
                        Access::deny("Only an admin takes a booking off its venue.")
                    } else {
                        Access::allow()
                    }
                }),
            )
            .planner(
                Planner::new(Meetup::starts_at)
                    .end(Meetup::ends_at)
                    .relationship(Meetup::venue_id, Venue::name)
                    .options_limit(2)
                    .hours(time(8, 0, 0, 0), time(18, 0, 0, 0))
                    .unavailable_with(cleaning),
            )
    }
}

#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "rooms")]
impl halogen::ResourceHooks for RoomResource {
    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }
}

// The first venue is cleaned for the first two hours that the planner shows.
async fn cleaning(
    venues: Vec<i64>,
    from: Timestamp,
    _until: Timestamp,
) -> laravel::Result<Vec<(i64, Timestamp, Timestamp)>> {
    Ok(venues
        .first()
        .map(|&venue| (venue, from, from + 2.hours()))
        .into_iter()
        .collect())
}

#[derive(Widget)]
struct Rota;

impl Widget for Rota {
    type User = User;
    type Filters = ();
    type Content = PlannerWidget<BookingResource>;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<PlannerWidget<BookingResource>> {
        Ok(PlannerWidget::new().view(PlannerView::Month))
    }
}

struct Front;

impl PanelPage for Front {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Front {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<Rota>()
    }
}

struct Desk;

impl PanelId for Desk {
    const ID: &'static str = "desk";
}

fn with_bookings() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(|_: &User| true)
                    .id::<Desk>()
                    .path("desk")
                    .timezone("UTC")
                    .renderer::<React>()
                    .dashboard::<Front>()
                    .resource::<BookingResource>()
                    .resource::<RoomResource>(),
            );
        })
        .create()
}

async fn venues() -> laravel::Result<[Venue; 3]> {
    Ok([
        create!(Venue::factory() { name: "Attic" }).await?,
        create!(Venue::factory() { name: "Barn" }).await?,
        create!(Venue::factory() { name: "Cellar" }).await?,
    ])
}

async fn booking(title: &str, venue: Option<i64>, starts_at: &str) -> laravel::Result<Meetup> {
    let starts_at = starts_at.parse::<Timestamp>()?;
    create!(Meetup::factory() {
        title,
        venue_id: venue,
        starts_at,
        ends_at: Some(starts_at + 2.hours()),
    })
    .await
}

#[laravel::test(app = with_bookings)]
async fn a_day_shows_the_records_of_its_rows_and_when_a_row_isnt_free(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let [attic, barn, cellar] = venues().await?;
    booking("In the attic", Some(attic.id), "2027-01-04T09:00:00Z").await?;
    booking("Nowhere yet", None, "2027-01-04T10:00:00Z").await?;
    booking("Past the rows", Some(cellar.id), "2027-01-04T11:00:00Z").await?;
    booking("The next day", Some(barn.id), "2027-01-05T09:00:00Z").await?;

    app.get("/desk/bookings?layout=planner&date=2027-01-04")
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .equals(
            "resource.table.planner.hours",
            json!({ "from": "08:00", "until": "18:00" }),
        )
        .equals("query.planner", "day")
        .equals(
            "plannerRows",
            json!([
                { "value": null },
                {
                    "value": attic.id.to_string(),
                    "label": "Attic",
                    "unavailable": [{ "start": "2027-01-04T00:00:00Z", "end": "2027-01-04T02:00:00Z" }],
                },
                { "value": barn.id.to_string(), "label": "Barn" },
            ]),
        )
        .has_count("records.data", 2);
    Ok(())
}

#[laravel::test(app = with_bookings)]
async fn a_move_writes_the_start_the_end_and_the_row_at_once(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let [attic, barn, _] = venues().await?;
    let meetup = booking("In the attic", Some(attic.id), "2027-01-04T09:00:00Z").await?;
    let moved = async |body: serde_json::Value| {
        app.patch(format!("/desk/bookings/{}/columns/starts_at", meetup.id))
            .header("if-match", "*")
            .acting_as(&moderator)
            .json(body)
            .await
    };

    moved(json!({ "value": "2027-01-04T13:00:00Z", "end": "2027-01-04T15:00:00Z", "row": barn.id }))
        .await
        .assert_redirect();
    let stored = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(
        (stored.venue_id, stored.starts_at, stored.ends_at),
        (
            Some(barn.id),
            "2027-01-04T13:00:00Z".parse()?,
            Some("2027-01-04T15:00:00Z".parse()?)
        )
    );

    // A venue that the select doesn't offer, and the board's rule for the venue that the row writes too.
    moved(json!({ "value": "2027-01-04T14:00:00Z", "row": 999 }))
        .await
        .assert_unprocessable();
    moved(json!({ "value": "2027-01-04T14:00:00Z", "row": null }))
        .await
        .assert_forbidden();
    let kept = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!((kept.venue_id, kept.starts_at), (Some(barn.id), stored.starts_at));
    Ok(())
}

#[laravel::test(app = with_bookings)]
async fn a_planner_widget_reads_the_month_that_the_page_asks_for(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let [attic, ..] = venues().await?;
    booking("In January", Some(attic.id), "2027-01-31T09:00:00Z").await?;
    booking("In February", Some(attic.id), "2027-02-01T09:00:00Z").await?;

    app.get("/desk?rota[date]=2027-01-04")
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .reload_only(&["widget:rota"])
        .await
        .equals("widget:rota.query.planner", "month")
        .has_count("widget:rota.plannerRows", 3)
        .has_count("widget:rota.records.data", 1)
        .equals("widget:rota.records.data.0.title", "In January");
    Ok(())
}
