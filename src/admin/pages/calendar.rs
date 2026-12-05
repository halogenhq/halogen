use std::future::Future;

use halogen::custom::CustomPage;
use halogen::i18n::timezone;
use halogen::{Badge, HasLabel, Icon, ResourcePage, Width};
use laravel::auth::{Ability, Access};
use laravel::time::tz::TimeZone;
use laravel::time::{Dates, Timestamp, ToSpan, civil};
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::resources::{MeetupResource, PostResource};
use crate::models::{Meetup, MeetupPolicy, Post, PostPolicy, User};
use crate::policies::AdminPolicy;

/// What the `Calendar` page component receives as `props`, which `cargo test` exports to
/// `resources/js/halogen/calendar.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/calendar.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CalendarProps {
    /// The month shown, as `2026-12`.
    pub month: String,
    /// The month's grid: whole weeks from Monday to Sunday, so the first and last start and end in
    /// the months around it.
    pub weeks: Vec<Vec<CalendarDay>>,
}

/// A day of the grid, with what happens on it in the panel's time zone, the user's own or the
/// newsroom's.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/calendar.gen.ts"
)]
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
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/calendar.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    pub kind: CalendarEventKind,
    pub title: String,
    /// When it happens, in RFC 3339.
    pub at: String,
    /// The record's page that the user may open, or none.
    pub url: Option<String>,
}

/// What a calendar event is.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/calendar.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub enum CalendarEventKind {
    Post,
    Meetup,
}

/// The month's published posts and meetups as a month grid, which no schema page renders, on a page
/// that the `Calendar` component of the demo's asset module renders inside the panel's layout.
pub struct CalendarPage;

impl CustomPage for CalendarPage {
    type User = User;
    type Props = CalendarProps;

    const COMPONENT: &'static str = "Calendar";
    const SLUG: &'static str = "calendar";
    const TITLE: &'static str = "Calendar";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Calendar);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> = Some(&Desk::Newsroom);
    const NAVIGATION_SORT: Option<i32> = Some(4);
    // A month grid reads better the wider it is.
    const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The meetups of the next seven days, which organisers and writers plan around.
    fn navigation_badge(_user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async {
            let zone = timezone();
            let today = today(&zone);
            let from = start(today, &zone)?;
            let to = start(today.plus(7.days()), &zone)?;
            let meetups = Meetup::query()
                .filter(Meetup::starts_at.ge(from) & Meetup::starts_at.lt(to))
                .count()
                .await?;
            Ok((meetups > 0).then(|| Badge::new(meetups).tooltip("Meetups this week")))
        })
    }

    /// The posts are those the user reaches on the posts list, so a writer sees only their own; a
    /// post that was unpublished keeps its publication time but is no longer out.
    async fn props(user: &User) -> laravel::Result<CalendarProps> {
        let zone = timezone();
        let first = today(&zone).first_of_month();
        let (from, to) = (start(first, &zone)?, start(first.plus(1.month()), &zone)?);
        let posts = PostResource::query(Post::query(), user)
            .filter(Post::published.eq(true))
            .filter(Post::published_at.ge(from) & Post::published_at.lt(to))
            .get()
            .await?;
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
            events.push((at, event(CalendarEventKind::Post, post.title, at, url)));
        }
        for meetup in meetups {
            let url = match MeetupPolicy::update(user, &meetup).allowed() {
                true => Some(MeetupResource::url(ResourcePage::Edit(&meetup.id))?),
                false => None,
            };
            events.push((
                meetup.starts_at,
                event(CalendarEventKind::Meetup, meetup.title, meetup.starts_at, url),
            ));
        }
        events.sort_by_key(|(at, _)| *at);

        Ok(CalendarProps {
            month: first.format("%Y-%m"),
            weeks: weeks(first, events, &zone),
        })
    }
}

/// A post's View page, or for a contributor, who opens none, the edit page of their own post.
fn post_url(user: &User, post: &Post) -> laravel::Result<Option<String>> {
    if PostPolicy::view(user, post) {
        return PostResource::url(ResourcePage::View(&post.id)).map(Some);
    }
    match PostPolicy::update(user, post).allowed() {
        true => PostResource::url(ResourcePage::Edit(&post.id)).map(Some),
        false => Ok(None),
    }
}

fn event(kind: CalendarEventKind, title: String, at: Timestamp, url: Option<String>) -> CalendarEvent {
    CalendarEvent {
        kind,
        title,
        at: at.to_string(),
        url,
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
