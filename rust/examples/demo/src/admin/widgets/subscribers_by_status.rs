use halogen::i18n::Catalog;
use halogen::widgets::{ChartWidget, Context, Partition, Widget};

use crate::admin::newsroom::Newsroom;
use crate::models::{Subscriber, User};

/// The readers in each state of the double opt-in, above the subscribers.
#[derive(Widget)]
pub struct SubscribersByStatus;

impl Widget for SubscribersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::SubscribersByStatus.message())
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let subscribers = context.scope::<Subscriber>(Subscriber::query());
        let statuses = Partition::of(subscribers, Subscriber::status).count().await?;
        Ok(ChartWidget::pie().partition(Newsroom::Subscribers.message(), &statuses))
    }
}
