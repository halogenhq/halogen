use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::models::{Subscriber, User};

/// The readers in each state of the double opt-in, above the subscribers.
#[derive(Widget)]
pub struct SubscribersByStatus;

impl Widget for SubscribersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    const HEADING: Option<&'static str> = Some("Subscribers by status");

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let subscribers = context.scope::<Subscriber>(Subscriber::query());
        let statuses = Partition::of(subscribers, Subscriber::status).count().await?;
        Ok(ChartWidget::pie().partition("Subscribers", &statuses))
    }
}
