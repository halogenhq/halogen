use std::future::Future;

use halogen::custom::CustomPage;
use halogen::{Badge, HasLabel, Icon};
use laravel::auth::{Ability, Access};
use laravel::time::{Dates, Timestamp, ToSpan, civil, today};
use serde::Serialize;

use crate::admin::navigation::Desk;
use crate::admin::resources::PostResource;
use crate::models::{Meetup, Post, User};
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
    /// `post` or `meetup`.
    pub kind: String,
    pub title: String,
    /// When it happens, in RFC 3339.
    pub at: String,
}

/// The month's published posts and meetups, which no schema page renders, on a page that the
/// `Calendar` component of the demo's asset module renders inside the panel's layout.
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

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    /// The meetups of the next seven days, which organisers and writers plan around.
    fn navigation_badge(_user: &User) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async {
            let from = start(today())?;
            let to = start(today().plus(7.days()))?;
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
        let first = today().first_of_month();
        let (from, to) = (start(first)?, start(first.plus(1.month()))?);
        let posts = PostResource::query(Post::query(), user)
            .filter(Post::published.eq(true))
            .filter(Post::published_at.ge(from) & Post::published_at.lt(to))
            .order_by(Post::published_at.asc())
            .get()
            .await?;
        let meetups = Meetup::query()
            .filter(Meetup::starts_at.ge(from) & Meetup::starts_at.lt(to))
            .order_by(Meetup::starts_at.asc())
            .get()
            .await?;
        let posts = posts.into_iter().filter_map(|post| {
            let at = post.published_at?;
            Some(CalendarEvent {
                kind: "post".to_owned(),
                title: post.title,
                at: at.to_string(),
            })
        });
        let meetups = meetups.into_iter().map(|meetup| CalendarEvent {
            kind: "meetup".to_owned(),
            title: meetup.title,
            at: meetup.starts_at.to_string(),
        });
        Ok(CalendarProps {
            month: first.format("%Y-%m"),
            events: posts.chain(meetups).collect(),
        })
    }
}

fn start(day: civil::Date) -> laravel::Result<Timestamp> {
    Ok(day.at(0, 0, 0, 0).in_tz("UTC")?.timestamp())
}
