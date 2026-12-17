use std::marker::PhantomData;

use halogen::form::Form;
use halogen::i18n::Catalog;
use halogen::widgets::{Context, EmptyState, Formatted, Stat, StatsOverviewWidget, Widget, Widgets};
use halogen::{Color, Icon};
use laravel::cache;
use laravel::queue::{self, QueueSizes};
use laravel::time::ToSpan;

use crate::{Operations, OperationsPolicy, OperationsText, OperationsUser};

/// What waits and runs on each queue.
#[halogen::page(
    slug = "queues",
    title = OperationsText::QueuesTitle,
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

/// A card for the default connection's own queue and for each that the plugin's `queues` names.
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
        for (connection, queue) in watched(manager.default_connection(), &plugin.queues) {
            let label = OperationsText::QueuesLabel.message_with(&[("queue", &queue), ("connection", &connection)]);
            cards.push(match manager.sizes(&connection, &queue).await {
                Ok(Some(sizes)) => card(label, &sizes),
                Ok(None) => Stat::new(label, OperationsText::QueuesNotCounted.message())
                    .description(OperationsText::QueuesNotCountedDescription),
                // One connection that doesn't answer leaves the others' cards.
                Err(error) => {
                    report_once(&connection, &queue, error).await?;
                    Stat::new(label, OperationsText::QueuesNoAnswer.message())
                        .description(OperationsText::QueuesNoAnswerDescription)
                        .icon(Icon::CircleX)
                        .color(Color::Danger)
                }
            });
        }
        Ok(StatsOverviewWidget::new(cards).empty_state(
            EmptyState::new(OperationsText::QueuesEmptyHeading)
                .description(OperationsText::QueuesEmptyDescription)
                .icon(Icon::Layers),
        ))
    }
}

// The default connection's own queue when it keeps jobs, then the named queues that aren't it.
fn watched(default: &str, named: &[(String, String)]) -> Vec<(String, String)> {
    let config = laravel::config();
    let mut queues: Vec<(String, String)> = config
        .queue
        .connections
        .get(default)
        .filter(|connection| !matches!(connection.driver(), "sync" | "discard"))
        .map(|connection| (default.to_owned(), connection.queue().to_owned()))
        .into_iter()
        .collect();
    for queue in named {
        if !queues.contains(queue) {
            queues.push(queue.clone());
        }
    }
    queues
}

// Each tab polls the page, so a connection that stays down is reported once an hour, not on every poll.
async fn report_once(connection: &str, queue: &str, error: laravel::Error) -> laravel::Result<()> {
    if cache::add(
        &format!("halogen-operations.unread.{connection}.{queue}"),
        true,
        1.hour(),
    )
    .await?
    {
        laravel::report(error);
    }
    Ok(())
}

fn card(label: String, sizes: &QueueSizes) -> Stat {
    let replacements: &[(&str, &dyn std::fmt::Display)] = &[("delayed", &sizes.delayed), ("running", &sizes.reserved)];
    let description = if sizes.approximate {
        OperationsText::QueuesEstimated.message_with(replacements)
    } else {
        OperationsText::QueuesSizes.message_with(replacements)
    };
    let card = Stat::new(label, sizes.pending).icon(Icon::Layers);
    match sizes.oldest_pending {
        Some(oldest) => card
            .description(format!("{description} {}", OperationsText::QueuesOldest.message()))
            .description_value("oldest", Formatted::since(oldest)),
        None => card.description(description),
    }
}
