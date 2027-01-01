use std::time::Duration;

use halogen::action::{PageAction, PageActions};
use halogen::form::{DateRangePicker, Form, Select};
use halogen::i18n::{Label, timezone};
use halogen::widgets::{ContainerSize, Widgets};
use halogen::{Action, ActionDefinition, ActionResult, Dashboard, Icon, PanelPage, ability};
use halogen_health::HealthSummary;
use laravel::auth::Access;
use laravel::lang;
use laravel::time::{Timestamp, ToSpan, civil};
use serde::{Deserialize, Serialize};

use crate::admin::navigation::Desk;
use crate::admin::widgets::{
    AudienceOverview, NewSubscribers, NextMeetup, PendingComments, PostsByCategory, WriterFees,
};
use crate::models::{
    Category, CategoryPolicy, Comment, PostPolicy, Publication, Subscriber, SubscriberPolicy, SubscriberStatus, User,
};

/// The days up to today that the home dashboard covers. The browser keeps its name, so that the same
/// choice covers other days the next morning.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum Period {
    /// Today and the 6 days before.
    #[label("Last 7 days")]
    Week,
    /// Today and the 29 days before.
    #[label("Last 30 days")]
    Month,
    /// Today and the 89 days before.
    #[label("Last 90 days")]
    Quarter,
}

impl Period {
    const fn days(self) -> i64 {
        match self {
            Self::Week => 7,
            Self::Month => 30,
            Self::Quarter => 90,
        }
    }
}

/// What the dashboards' widgets count, from the query string, as `filters[period]=week`: on the home
/// dashboard a period and the section, and on the audience's the days.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct DashboardFilters {
    /// The days up to today: the last 30, unless set.
    pub period: Option<Period>,
    /// The first day: 29 days before the last, unless set.
    pub from: Option<civil::Date>,
    /// The last day: today in the reader's time zone, unless set.
    pub to: Option<civil::Date>,
    /// The section whose posts the charts count, by subsection: every section, unless set.
    pub category_id: Option<i64>,
}

impl DashboardFilters {
    /// The days that the filters name, or else the last 30.
    pub fn days(&self) -> laravel::Result<(civil::Date, civil::Date)> {
        let to = self
            .to
            .unwrap_or_else(|| laravel::now().with_time_zone(timezone()).date());
        let from = match self.from {
            Some(from) => from.min(to),
            None => to.checked_sub((self.period.map_or(30, Period::days) - 1).days())?,
        };
        Ok((from, to))
    }

    /// Whether the filters name any days.
    pub const fn has_days(&self) -> bool {
        self.period.is_some() || self.from.is_some() || self.to.is_some()
    }
}

/// The first moment of `day` in the reader's time zone.
pub fn start_of_day(day: civil::Date) -> laravel::Result<Timestamp> {
    Ok(day.to_zoned_datetime(timezone())?.start_of_day()?.timestamp())
}

/// The days on one calendar, from and to, which ends no earlier than it starts.
fn days() -> DateRangePicker<DashboardFilters, Option<civil::Date>, Option<civil::Date>> {
    DateRangePicker::new(DashboardFilters::from, DashboardFilters::to)
        .label("Days")
        .start_label("From")
        .end_label("To")
}

/// The panel's home page: the editor-in-chief's morning.
pub struct AdminDashboard;

impl PanelPage for AdminDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for AdminDashboard {
    type Filters = DashboardFilters;

    // The editor-in-chief looks at the same period and section each morning, from wherever they open the panel.
    const SHOULD_PERSIST_FILTERS: bool = true;

    /// The period, and the section whose posts the chart counts by subsection, among those the user may list.
    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.columns(2).components((
            Select::new(DashboardFilters::period).enum_options().label("Period"),
            Select::relationship(DashboardFilters::category_id, Category::name)
                .label("Section")
                .placeholder("Every section")
                .visible_for(ability!(CategoryPolicy::view_any)),
        ))
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            // The morning's figures show with the page, rather than right after it.
            // The pending comments' count follows the moderators' work as they approve and file comments.
            .add_with::<AudienceOverview>(|widget| widget.eager().column_span_full().live::<Comment>())
            .add_with::<WriterFees>(|widget| widget.visible_for(ability!(PostPolicy::view_fee)))
            // Counting the subscribers by day is expensive, and changes slowly.
            .add_with::<NewSubscribers>(|widget| {
                widget
                    .visible_for(ability!(SubscriberPolicy::view_any))
                    .cache(10.minutes(), 1.hour())
            })
            .add::<PostsByCategory>()
            // The queue's table follows the comments as they come in and as the moderators work through them, and holds its
            // place as it loads. Where no Reverb server reaches the panel, it polls instead.
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
            .add::<NextMeetup>()
            // The home page is the editor-in-chief's morning. The sidebar's Health item tells the admins what fails.
            .without::<HealthSummary<User>>()
    }
}

/// The community team's desk: the readers who join, and the comments that wait for them. Readers'
/// addresses are private, so only those who manage the audience open it.
pub struct AudienceDashboard;

impl PanelPage for AudienceDashboard {
    type User = User;

    const SLUG: &'static str = "audience";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartLine);
    const NAVIGATION_SORT: Option<i32> = Some(0);

    fn title() -> Label {
        Desk::Audience.into()
    }

    fn navigation_group() -> Option<Label> {
        Some(Desk::Audience.into())
    }

    // The item leads its desk, whose name it would repeat.
    fn navigation_label() -> Label {
        "Overview".into()
    }
}

impl Dashboard for AudienceDashboard {
    type Filters = DashboardFilters;

    // The widgets fill the page; the days stay a click away, behind the header's Filters.
    const HAS_FILTERS_IN_MODAL: bool = true;

    const OWNER: &'static str = "AudienceDashboard";

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::view_any(user))
    }

    fn filters(form: Form<DashboardFilters>) -> Form<DashboardFilters> {
        form.components([days()])
    }

    fn widgets(widgets: Widgets<User, DashboardFilters>) -> Widgets<User, DashboardFilters> {
        widgets
            // A phone leaves the daily chart out, where its thirty days would be too narrow to read.
            .add_with::<NewSubscribers>(|widget| widget.cache(10.minutes(), 1.hour()).visible_from(ContainerSize::Lg))
            .add_with::<PendingComments>(|widget| widget.poll(Duration::from_secs(30)).placeholder_height(320))
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<RemoveBouncedReaders>()
    }
}

/// Removes the readers whose address no longer takes mail, whom the mailing service stops sending to
/// and who only inflate the audience's figures.
#[derive(Action)]
pub struct RemoveBouncedReaders;

impl PageAction<AudienceDashboard> for RemoveBouncedReaders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Remove bounced readers")
            .past_label("Removed bounced readers")
            .requires_confirmation()
            .modal_description("Readers with bounced addresses are removed for good")
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(SubscriberPolicy::view_any(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let removed = Subscriber::query()
            .filter(Subscriber::publication_id.eq(halogen::tenancy::key::<Publication>()?))
            .filter(Subscriber::status.eq(SubscriberStatus::Bounced))
            .delete()
            .await?;
        Ok(ActionResult::success(lang::choice!(
            removed,
            "One bounced reader was removed",
            ":count bounced readers were removed"
        )))
    }
}
