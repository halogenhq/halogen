use std::marker::PhantomData;

use halogen::form::Form;
use halogen::widgets::{Context, EmptyState, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{Color, Icon};
use laravel::queue::{self, QueueSizes};
use laravel::time::{Timestamp, ToSpan};

use crate::{Operations, OperationsPolicy, OperationsUser};

/// What waits and runs on each queue.
#[halogen::page(
    slug = "queues",
    title = "Queues",
    policy = OperationsPolicy::view_any,
    navigation_icon = Icon::Layers,
    navigation_sort = 1
)]
impl<U: OperationsUser> halogen::Page for QueuesPage<U> {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_widgets(widgets: Widgets<U>) -> Widgets<U> {
        widgets.add_with::<QueueSizesWidget<U>>(|widget| widget.poll(10.seconds()))
    }
}

/// A card for each connection's own queue and for each that the plugin's `queues` names.
#[derive(Widget)]
pub struct QueueSizesWidget<U>(PhantomData<fn() -> U>);

impl<U: OperationsUser> Widget for QueueSizesWidget<U> {
    type User = U;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        let plugin = halogen::plugin::<Operations>().await?;
        let manager = queue::manager();
        let mut cards = Vec::new();
        for (connection, queue) in watched(&plugin.queues) {
            let label = format!("{queue} on {connection}");
            cards.push(match manager.sizes(&connection, &queue).await {
                Ok(Some(sizes)) => card(label, &sizes),
                Ok(None) => Stat::new(label, "Not counted").description("The connection's driver counts no jobs."),
                // One connection that doesn't answer leaves the others' cards.
                Err(error) => {
                    laravel::report(error);
                    Stat::new(label, "No answer")
                        .description("The connection can't be read. The log has the error.")
                        .icon(Icon::CircleX)
                        .color(Color::Danger)
                }
            });
        }
        Ok(StatsOverviewWidget::new(cards).empty_state(
            EmptyState::new("No queue keeps its jobs")
                .description("Each connection runs a job as it's dispatched, or discards it.")
                .icon(Icon::Layers),
        ))
    }
}

// Each connection that keeps jobs with its own queue, then the named queues that aren't one of those.
fn watched(named: &[(String, String)]) -> Vec<(String, String)> {
    let connections = &laravel::config().queue.connections;
    let mut queues: Vec<(String, String)> = connections
        .iter()
        .filter(|(_, connection)| !matches!(connection.driver(), "sync" | "discard"))
        .map(|(name, connection)| (name.clone(), connection.queue().to_owned()))
        .collect();
    for queue in named {
        if !queues.contains(queue) {
            queues.push(queue.clone());
        }
    }
    queues
}

fn card(label: String, sizes: &QueueSizes) -> Stat {
    let mut parts = vec![
        format!("{} delayed", sizes.delayed),
        format!("{} running", sizes.reserved),
    ];
    if let Some(oldest) = sizes.oldest_pending {
        parts.push(format!("oldest waits {}", age(oldest, laravel::now().timestamp())));
    }
    if sizes.approximate {
        parts.push("estimated".to_owned());
    }
    Stat::new(label, sizes.pending)
        .description(parts.join(", "))
        .icon(Icon::Layers)
}

fn age(since: Timestamp, now: Timestamp) -> String {
    let seconds = (now.as_second() - since.as_second()).max(0);
    match seconds {
        0..60 => format!("{seconds} s"),
        60..3_600 => format!("{} min", seconds / 60),
        3_600..86_400 => format!("{} h", seconds / 3_600),
        _ => format!("{} d", seconds / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_age_is_told_in_its_largest_unit() {
        let now = Timestamp::from_second(1_000_000).unwrap();
        let ago = |seconds: i64| age(Timestamp::from_second(1_000_000 - seconds).unwrap(), now);
        assert_eq!(
            [ago(-5), ago(59), ago(60), ago(7_200), ago(200_000)],
            ["0 s", "59 s", "1 min", "2 h", "2 d"]
        );
    }
}
