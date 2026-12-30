use halogen::widgets::{ChartWidget, Context, ListUrl, Partition, Widget};
use laravel::lang;

use crate::admin::resources::SubscriberResource;
use crate::models::{Subscriber, User};

/// The readers in each state of the double opt-in, above the subscribers.
#[derive(Widget)]
pub struct SubscribersByStatus;

impl Widget for SubscribersByStatus {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(lang::get!("Subscribers by status"))
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let subscribers = context.scope::<Subscriber>(Subscriber::query());
        let statuses = Partition::of(subscribers, Subscriber::status)
            .url_with(|status| ListUrl::<SubscriberResource>::new().filter(Subscriber::status, status))
            .count()
            .await?;
        Ok(ChartWidget::pie().partition(lang::get!("Subscribers"), &statuses))
    }
}
