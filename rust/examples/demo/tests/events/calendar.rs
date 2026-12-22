//! The meetups' calendar: what a move takes along, who may move a meetup, and the week's count beside the item, in
//! the staff's panel and in the writers' portal. The days that it reads are the HTTP case `lists/calendar`'s.

use app::models::{Meetup, MeetupPolicy, Role, User};
use app::policies::AdminPolicy;
use halogen::table::{Calendar, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{CalendarView, CalendarWidget, Context, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelId, PanelPage};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::json;

use crate::support::staff;

#[laravel::test]
async fn registration_closes_as_long_before_a_meetup_that_moves(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let at = |time: &str| format!("2027-03-{time}:00Z").parse::<Timestamp>();
    let meetup = create!(Meetup::factory() {
        starts_at: at("04T11:00")?,
        ends_at: Some(at("04T13:00")?),
        registration_closes_at: Some(at("04T05:00")?),
    })
    .await?;

    app.patch(format!("/admin/forge/meetups/{}/columns/starts_at", meetup.id))
        .acting_as_past_challenge(&moderator)
        .json(json!({ "value": "2027-03-10T11:00:00Z", "end": "2027-03-10T13:00:00Z" }))
        .await
        .assert_redirect();
    let moved = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(
        (moved.starts_at, moved.ends_at, moved.registration_closes_at),
        (at("10T11:00")?, Some(at("10T13:00")?), Some(at("10T05:00")?))
    );
    Ok(())
}

#[laravel::test]
async fn the_meetups_of_the_week_count_in_the_badge_of_each_panel(app: Application) -> laravel::Result<()> {
    let now = Timestamp::now();
    create!(Meetup::factory() { starts_at: now }).await?;
    create!(Meetup::factory() { starts_at: now + 48.hours() }).await?;
    create!(Meetup::factory() { starts_at: now + (30 * 24).hours() }).await?;
    let author = staff(Role::Author).await?;
    let writer = staff(Role::Contributor).await?;

    app.get("/admin/forge")
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals(
            "navigationBadges./admin/forge/meetups",
            json!({ "label": "2", "tooltip": "Meetups this week" }),
        );
    app.get("/write/forge/drafts")
        .acting_as(&writer)
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals(
            "navigationBadges./write/forge/meetups",
            json!({ "label": "2", "tooltip": "Buổi gặp mặt tuần này" }),
        );
    Ok(())
}

#[laravel::test]
async fn the_portals_meetups_keep_their_time_and_open_no_page(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi", starts_at: Timestamp::now() }).await?;

    app.get("/write/forge/meetups?layout=calendar")
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.title", "Rust Hanoi")
        .equals("resource.table.calendar.withoutMoves", true)
        .equals("canCreate", false);
    app.patch(format!("/write/forge/meetups/{}/columns/starts_at", meetup.id))
        .acting_as(&writer)
        .json(json!({ "value": "2027-03-10T11:00:00Z" }))
        .await
        .assert_not_found();
    Ok(())
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "agenda")]
impl halogen::ResourceHooks for AgendaMeetupResource {
    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::title),))
            .calendar(Calendar::new(Meetup::starts_at).without_moves())
    }
}

#[derive(Widget)]
struct MeetupAgenda;

impl Widget for MeetupAgenda {
    type User = User;
    type Filters = ();
    type Content = CalendarWidget<AgendaMeetupResource>;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<CalendarWidget<AgendaMeetupResource>> {
        Ok(CalendarWidget::new().view(CalendarView::Day))
    }
}

struct Agenda;

impl PanelPage for Agenda {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Agenda {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<MeetupAgenda>()
    }
}

struct Agendas;

impl PanelId for Agendas {
    const ID: &'static str = "agendas";
}

fn with_agendas() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Agendas>()
                    .path("agendas")
                    .renderer::<React>()
                    .dashboard::<Agenda>()
                    .resource::<AgendaMeetupResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_agendas)]
async fn a_calendar_widget_reads_the_day_that_the_page_asks_for(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    for (title, day) in [("Rust Hanoi", "10"), ("Rust Saigon", "11")] {
        let starts_at = format!("2027-03-{day}T12:00:00Z").parse::<Timestamp>()?;
        create!(Meetup::factory() { title, starts_at }).await?;
    }

    app.get("/agendas?meetup-agenda[date]=2027-03-10")
        .acting_as(&moderator)
        .await
        .assert_halogen()
        .reload_only(&["widget:meetup-agenda"])
        .await
        .has_count("widget:meetup-agenda.records.data", 1)
        .equals("widget:meetup-agenda.records.data.0.title", "Rust Hanoi");
    Ok(())
}
