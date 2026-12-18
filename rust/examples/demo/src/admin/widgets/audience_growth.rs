use halogen::i18n::Catalog;
use halogen::widgets::{ChartWidget, Context, Interval, Trend, Widget};
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::models::{Subscriber, User};

/// The readers who subscribed each month of the last year, or each year of the last ten,
/// as the chart's filter picks, above the subscribers.
#[derive(Widget)]
pub struct AudienceGrowth;

/// How far back the audience's growth goes.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum GrowthPeriod {
    /// Each month of the last twelve.
    #[default]
    #[label(Newsroom::Last12Months)]
    LastYear,
    /// Each year of the last ten.
    #[label(Newsroom::ByYear)]
    Yearly,
}

impl Widget for AudienceGrowth {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    fn heading(_context: &Context<'_, Self>) -> Option<String> {
        Some(Newsroom::AudienceGrowth.message())
    }

    async fn content(context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let period = context.chart_filter::<GrowthPeriod>();
        let subscribers = Trend::of(context.scope::<Subscriber>(Subscriber::query()), Subscriber::created_at);
        let buckets = match period {
            GrowthPeriod::LastYear => subscribers.per(Interval::Month).last(12),
            GrowthPeriod::Yearly => subscribers.per(Interval::Year).last(10),
        }
        .count()
        .await?;
        Ok(ChartWidget::area()
            .trend(Newsroom::Subscribers.message(), &buckets)
            .filter(&period))
    }
}
