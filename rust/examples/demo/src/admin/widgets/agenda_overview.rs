use halogen::i18n::Catalog;
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use halogen::{Color, Icon};
use laravel::time::SignedDuration;

use crate::admin::newsroom::Newsroom;
use crate::models::{AgendaItem, User};

/// A meetup's programme at a glance, above its Agenda page: its slots, how many of them their
/// speakers agreed to, and when the last one ends, which the venue's booking has to cover.
#[derive(Widget)]
pub struct AgendaOverview;

impl Widget for AgendaOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        // The Agenda page's resource is bound to its meetup, so the scope keeps to that meetup's slots.
        let slots = context.scope::<AgendaItem>(AgendaItem::query()).get().await?;
        let confirmed = slots.iter().filter(|slot| slot.confirmed).count();
        let mut stats = vec![
            Stat::new(Newsroom::Slots.message(), slots.len()).icon(Icon::ListOrdered),
            Stat::new(Newsroom::Confirmed.message(), confirmed)
                .icon(Icon::CircleCheck)
                .color(if confirmed == slots.len() {
                    Color::Success
                } else {
                    Color::Warning
                }),
        ];
        let ends = slots
            .iter()
            .map(|slot| {
                let minutes = slot.minutes.unwrap_or_default();
                slot.starts_at.wrapping_add(SignedDuration::from_mins(minutes.into()))
            })
            .max();
        if let Some(ends) = ends {
            stats.push(Stat::new(Newsroom::EndsAt.message(), ends.strftime("%H:%M").to_string()).icon(Icon::Clock));
        }
        Ok(StatsOverviewWidget::new(stats))
    }
}
