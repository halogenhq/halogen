use std::future::Future;

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Catalog;
use halogen::i18n::{Label, timezone};
use halogen::{Badge, Icon, PanelPage, ResourcePage, Width};
use laravel::auth::{Ability, Access};
use laravel::http::Query;
use laravel::time::tz::TimeZone;
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::newsroom::Newsroom;
use crate::admin::resources::{MeetupResource, PostResource};
use crate::models::{Meetup, MeetupPolicy, Post, PostPolicy, Records, User};
use crate::policies::AdminPolicy;
use crate::write::Write;

/// What the `Calendar` page component receives as `props`, which
/// `resources/js/halogen/calendar.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarProps {
    /// The month shown, as `2026-12`.
    pub month: String,
    /// The months before and after it, which the page's `month` parameter takes.
    pub previous_month: String,
    pub next_month: String,
    /// The month's grid: whole weeks from Monday to Sunday, so the first and last start and end in
    /// the months around it.
    pub weeks: Vec<Vec<CalendarDay>>,
    /// Where a meetup that the user drops on another day moves, for those who organise meetups.
    pub move_url: Option<String>,
    pub words: CalendarWords,
}

/// The page's words in the user's language. `:month` stands for the month's name, which the browser
/// writes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarWords {
    pub months: String,
    pub events_in: String,
    pub empty: String,
    pub empty_description: String,
    pub stays: String,
    pub post: String,
    pub meetup: String,
}

impl CalendarWords {
    fn new() -> Self {
        Self {
            months: Newsroom::CalendarMonths.message(),
            events_in: Newsroom::CalendarEventsIn.message(),
            empty: Newsroom::CalendarEmpty.message(),
            empty_description: Newsroom::CalendarEmptyDescription.message(),
            stays: Newsroom::CalendarStays.message(),
            post: Newsroom::CalendarPost.message(),
            meetup: Newsroom::CalendarMeetup.message(),
        }
    }
}

/// A day of the grid, with what happens on it in the panel's time zone, the user's own or the
/// newsroom's.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarDay {
    /// The day, as `2026-12-04`.
    pub date: String,
    /// Whether the day is in the month shown. The others have no events.
    pub in_month: bool,
    /// The posts published and the meetups held on the day, by time.
    pub events: Vec<CalendarEvent>,
}

/// A post published, or a meetup held, on a day of the month.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    pub kind: CalendarEventKind,
    pub title: String,
    /// When it happens, in RFC 3339.
    pub at: String,
    /// The record's page that the user may open, or none.
    pub url: Option<String>,
    /// The meetup's key, when the user may move it to another day: a JSON number.
    pub meetup: Option<i64>,
}

/// What a calendar event is.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CalendarEventKind {
    Post,
    Meetup,
}

/// The calendar's parameters: the month that it shows, as `2026-12`, or else the current month.
#[laravel::query]
pub struct CalendarQuery {
    pub month: Option<String>,
}

/// The month's published posts and meetups as a month grid, which no schema page renders, on a page
/// that the `Calendar` component of the demo's asset module renders inside the panel's layout. Its
/// `month` parameter pages from month to month, and an organiser moves a meetup by dropping it on
/// another day ([`MoveMeetup`]). Both panels have it: the staff's under the Events desk, and the
/// contributors' portal as its own item, where writers see the meetups that they pitch around.
pub struct CalendarPage;

impl PanelPage for CalendarPage {
    type User = User;

    const SLUG: &'static str = "calendar";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Calendar);
    const NAVIGATION_SORT: Option<i32> = Some(3);

    fn title() -> Label {
        Newsroom::CalendarTitle.into()
    }

    fn navigation_group() -> Option<Label> {
        Some(Desk::Events.into())
    }
}

impl CustomPage for CalendarPage {
    type Props = CalendarProps;
    type Query = Query<CalendarQuery>;

    const COMPONENT: &'static str = "Calendar";
    const OWNER: &'static str = "CalendarPage";
    // A month grid reads better the wider it is.
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The meetups of the next seven days, which organisers and writers plan around.
    fn navigation_badge(_user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(Self::week_badge(Newsroom::CalendarThisWeek))
    }

    /// The posts are those the user reaches on the posts list, so a writer sees only their own; a
    /// post that was unpublished keeps its publication time but is no longer out. In the
    /// contributors' portal, the month shows its meetups alone, which writers pitch their posts
    /// around: the posts that are out and the meetups' own pages are the staff's, in `/admin`.
    async fn props(user: &User, Query(query): Query<CalendarQuery>) -> laravel::Result<CalendarProps> {
        let portal = halogen::is_panel::<Write>();
        let zone = timezone();
        let first = query
            .month
            .and_then(|month| civil::Date::strptime("%Y-%m-%d", format!("{month}-01")).ok())
            .unwrap_or_else(|| today(&zone).first_of_month());
        let (from, to) = (start(first, &zone)?, start(first.plus(1.month()), &zone)?);
        let posts = if portal {
            Vec::new()
        } else {
            PostResource::scoped_query(user)?
                .filter(Post::published.eq(true))
                .filter(Post::published_at.ge(from) & Post::published_at.lt(to))
                .get()
                .await?
        };
        let meetups = Meetup::query()
            .filter(Meetup::starts_at.ge(from) & Meetup::starts_at.lt(to))
            .get()
            .await?;

        let mut events = Vec::new();
        for post in posts {
            let Some(at) = post.published_at else {
                continue;
            };
            let url = post_url(user, &post)?;
            events.push((at, event(CalendarEventKind::Post, post.title, at, url, None)));
        }
        for meetup in meetups {
            let (url, key) = if !portal && MeetupPolicy::update(user, &meetup).allowed() {
                (
                    Some(MeetupResource::url(ResourcePage::Edit(&meetup.id))?),
                    Some(meetup.id),
                )
            } else {
                (None, None)
            };
            events.push((
                meetup.starts_at,
                event(CalendarEventKind::Meetup, meetup.title, meetup.starts_at, url, key),
            ));
        }
        events.sort_by_key(|(at, _)| *at);

        Ok(CalendarProps {
            month: first.format("%Y-%m"),
            previous_month: first.minus(1.month()).format("%Y-%m"),
            next_month: first.plus(1.month()).format("%Y-%m"),
            weeks: weeks(first, events, &zone),
            move_url: if !portal && MoveMeetup::can_move(user) {
                Some(MoveMeetup::url()?)
            } else {
                None
            },
            words: CalendarWords::new(),
        })
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<MoveMeetup>()
    }
}

impl CalendarPage {
    /// The badge of the meetups of the next seven days, with `tooltip`, which each panel words in its
    /// own language.
    pub async fn week_badge(tooltip: impl Into<Label>) -> laravel::Result<Option<Badge>> {
        let zone = timezone();
        let today = today(&zone);
        let from = start(today, &zone)?;
        let to = start(today.plus(7.days()), &zone)?;
        let meetups = Meetup::query()
            .filter(Meetup::starts_at.ge(from) & Meetup::starts_at.lt(to))
            .count()
            .await?;
        Ok((meetups > 0).then(|| Badge::new(meetups).tooltip(tooltip)))
    }
}

/// The meetup that an organiser drops on another day of the calendar, and that day.
#[laravel::input]
#[validate(authenticated)]
pub struct MoveMeetupInput {
    /// The meetup's key, a JSON number.
    #[validate(required)]
    pub meetup: i64,
    /// The day, as `2026-12-10`.
    #[validate(required, date)]
    pub day: String,
}

/// What the calendar tells the organiser once the meetup moved.
#[derive(Serialize)]
pub struct MovedMeetup {
    pub message: String,
}

/// Moves a meetup to the day that an organiser drops it on, at the same time of day in the panel's
/// time zone, with its end and its registration's close by as many days.
pub struct MoveMeetup;

impl MoveMeetup {
    fn can_move(user: &User) -> bool {
        user.role.can_moderate()
    }
}

impl PageHandler<CalendarPage> for MoveMeetup {
    const NAME: &'static str = "move-meetup";
    const OWNER: &'static str = "MoveMeetup";
    type Input = MoveMeetupInput;
    type Output = MovedMeetup;

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if Self::can_move(user) {
            Access::allow()
        } else {
            Access::deny(Records::CommunityOrganisesMeetups.message())
        })
    }

    async fn handle(user: &User, input: MoveMeetupInput) -> laravel::Result<MovedMeetup> {
        let meetup = Meetup::find_or_fail(input.meetup).await?;
        MeetupPolicy::update(user, &meetup).authorize()?;
        let zone = timezone();
        let day = civil::Date::strptime("%Y-%m-%d", &input.day)?;
        let days = i64::from(
            meetup
                .starts_at
                .to_zoned_datetime(zone.clone())
                .date()
                .until(day)?
                .get_days(),
        );
        let shift = |at: Timestamp| -> laravel::Result<Timestamp> {
            let zoned = at.to_zoned_datetime(zone.clone());
            Ok(zoned.with().date(zoned.date().plus(days.days())).build()?.timestamp())
        };
        let title = meetup.title.clone();
        meetup
            .clone()
            .update()
            .starts_at(shift(meetup.starts_at)?)
            .ends_at(meetup.ends_at.map(shift).transpose()?)
            .registration_closes_at(meetup.registration_closes_at.map(shift).transpose()?)
            .await?;
        Ok(MovedMeetup {
            message: Newsroom::CalendarMoved.message_with(&[
                ("title", &title),
                ("day", &day.strftime("%A %-d %B")),
                ("date", &day.strftime("%-d/%-m")),
            ]),
        })
    }
}

/// A post's View page, or for a contributor, who opens none, the edit page of their own post.
fn post_url(user: &User, post: &Post) -> laravel::Result<Option<String>> {
    if PostPolicy::view(user, post) {
        return PostResource::url(ResourcePage::View(&post.id)).map(Some);
    }
    if PostPolicy::update(user, post).allowed() {
        PostResource::url(ResourcePage::Edit(&post.id)).map(Some)
    } else {
        Ok(None)
    }
}

fn event(
    kind: CalendarEventKind,
    title: String,
    at: Timestamp,
    url: Option<String>,
    meetup: Option<i64>,
) -> CalendarEvent {
    CalendarEvent {
        kind,
        title,
        at: at.to_string(),
        url,
        meetup,
    }
}

/// The weeks from the Monday on or before the month's `first` day to the Sunday on or after its last,
/// with each of `events`, in time order, on its day in `zone`.
fn weeks(first: civil::Date, events: Vec<(Timestamp, CalendarEvent)>, zone: &TimeZone) -> Vec<Vec<CalendarDay>> {
    let last = first.last_of_month();
    let monday = first.minus(i64::from(first.weekday().to_monday_zero_offset()).days());
    let sunday = last.plus(i64::from(6 - last.weekday().to_monday_zero_offset()).days());
    let mut events = events.into_iter().peekable();
    let mut days = monday
        .series(1.day())
        .take_while(|day| *day <= sunday)
        .map(|day| {
            let mut on_day = Vec::new();
            while let Some((_, event)) = events.next_if(|(at, _)| at.to_zoned_datetime(zone.clone()).date() == day) {
                on_day.push(event);
            }
            CalendarDay {
                date: day.to_string(),
                in_month: day.year() == first.year() && day.month() == first.month(),
                events: on_day,
            }
        })
        .peekable();
    let mut weeks = Vec::new();
    while days.peek().is_some() {
        weeks.push(days.by_ref().take(7).collect());
    }
    weeks
}

/// The day it is in `zone`.
fn today(zone: &TimeZone) -> civil::Date {
    laravel::now().timestamp().to_zoned_datetime(zone.clone()).date()
}

/// The first moment of `day` in `zone`.
fn start(day: civil::Date, zone: &TimeZone) -> laravel::Result<Timestamp> {
    Ok(day.to_zoned_datetime(zone.clone())?.start_of_day()?.timestamp())
}
