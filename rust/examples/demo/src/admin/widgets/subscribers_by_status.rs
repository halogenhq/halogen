use halogen::HasOptions;
use halogen::widgets::{ChartWidget, Context, Dataset, Widget};

use crate::models::{Subscriber, SubscriberStatus, User};

/// The readers in each state of the double opt-in, above the subscribers.
#[derive(Widget)]
pub struct SubscribersByStatus;

impl Widget for SubscribersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Subscribers by status");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let mut counts = Vec::with_capacity(SubscriberStatus::VALUES.len());
        for status in SubscriberStatus::VALUES {
            let count = context
                .scope::<Subscriber>(Subscriber::query())
                .filter(Subscriber::status.eq(*status))
                .count()
                .await?;
            counts.push(count as f64);
        }
        Ok(ChartWidget::pie()
            .labels(SubscriberStatus::options().into_iter().map(|(_, label)| label.text()))
            .dataset(Dataset::new("Subscribers", counts)))
    }
}
