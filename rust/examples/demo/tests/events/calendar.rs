//! The meetups' calendar: what a move takes along, who may move a meetup, and the week's count beside the item, in
//! the staff's panel and in the writers' portal. The days that it reads are the HTTP case `lists/calendar`'s.

use app::models::{Meetup, MeetupPolicy, Role, User};
use app::policies::AdminPolicy;
use halogen::form::{DateTimePicker, Form, TextInput, Toggle, field};
use halogen::table::{Calendar, Table, TextColumn, TextInputColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{CalendarView, CalendarWidget, Context, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelId, PanelPage};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde_json::{Value, json};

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
        .header("if-match", "*")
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

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "agenda")]
impl halogen::ResourceHooks for AgendaMeetupResource {
    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::title),))
            .calendar(Calendar::new(Meetup::starts_at).without_moves())
    }
}

/// An online night keeps its title and ends when its stream does.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "nights")]
impl halogen::ResourceHooks for NightResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title)
                .required()
                .default("Online night")
                .disabled_when(field(Meetup::online).is_true()),
            Toggle::new(Meetup::online),
            DateTimePicker::new(Meetup::starts_at).required(),
            DateTimePicker::new(Meetup::ends_at).hidden_when(field(Meetup::online).is_true()),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextInputColumn::new(Meetup::title),))
            .calendar(Calendar::new(Meetup::starts_at).end(Meetup::ends_at))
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
                    .resource::<AgendaMeetupResource>()
                    .resource::<NightResource>(),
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

#[laravel::test(app = with_agendas)]
async fn a_cell_or_a_move_refuses_a_field_that_the_form_leaves_out(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let at = |time: &str| format!("2027-03-{time}:00Z").parse::<Timestamp>();
    let meetup = create!(Meetup::factory() {
        title: "Rust Hanoi",
        online: true,
        starts_at: at("04T11:00")?,
        ends_at: Some(at("04T13:00")?),
    })
    .await?;
    let write = async |column: &str, sent: Value| {
        app.patch(format!("/agendas/nights/{}/columns/{column}", meetup.id))
            .header("if-match", "*")
            .acting_as(&moderator)
            .json(sent)
            .await
    };

    write("title", json!({ "value": "Rust Saigon" }))
        .await
        .assert_forbidden();
    write("ends_at", json!({ "value": "2027-03-04T14:00:00Z" }))
        .await
        .assert_forbidden();
    write(
        "starts_at",
        json!({ "value": "2027-03-04T10:00:00Z", "end": "2027-03-04T12:00:00Z" }),
    )
    .await
    .assert_forbidden();
    let kept = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(
        (kept.title.as_str(), kept.starts_at, kept.ends_at),
        ("Rust Hanoi", at("04T11:00")?, Some(at("04T13:00")?))
    );

    write("starts_at", json!({ "value": "2027-03-04T10:00:00Z" }))
        .await
        .assert_redirect();
    assert_eq!(Meetup::find_or_fail(meetup.id).await?.starts_at, at("04T10:00")?);
    Ok(())
}
