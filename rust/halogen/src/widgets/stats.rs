use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::widget::{Data, WidgetContent, sealed};
use crate::ModelResource;
use crate::i18n::Label;
use crate::model_column::ModelColumn;
use crate::schema::{self, Color, ColumnSpan, Icon, Responsive, StatComparison};
use crate::table::FilterValue;

/// A widget's labelled figures, side by side, such as the number of posts and the revenue, each with
/// an optional icon, link, description, comparison and sparkline. It serializes as the page receives it.
///
/// ```ignore
/// StatsOverviewWidget::new([
///     Stat::new("Unique views", 192_100).description("32k increase").description_icon(Icon::TrendingUp),
///     Stat::of(Order::query()).label("Revenue").sum(Order::total).await?.color(Color::Success),
/// ])
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct StatsOverviewWidget(schema::StatsOverview);

impl StatsOverviewWidget {
    /// An overview of `stats`, in order.
    pub fn new(stats: impl IntoIterator<Item = Stat>) -> Self {
        Self(schema::StatsOverview {
            stats: stats.into_iter().map(|stat| stat.0).collect(),
            empty_state: None,
        })
    }

    /// What shows in the stats' place when there are none.
    pub fn empty_state(mut self, empty_state: EmptyState) -> Self {
        self.0.empty_state = Some(empty_state.into_schema());
        self
    }
}

impl sealed::Sealed for StatsOverviewWidget {}

impl WidgetContent for StatsOverviewWidget {
    const COMPONENT: &'static str = "StatsOverviewWidget";

    /// Every column, as the stats lay out side by side.
    fn column_span() -> Responsive<ColumnSpan> {
        Responsive::all(ColumnSpan::Full)
    }

    fn into_data(self) -> laravel::Result<Data> {
        Data::json(self.0)
    }
}

/// A figure of a [`StatsOverviewWidget`]: its label and value, which a number or text gives. The
/// renderer formats a number in the page's locale. [`Stat::of`] computes the value from a query's
/// rows, as `Stat::of(Order::query()).sum(Order::total)`. It serializes as the page receives it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Stat(schema::Stat);

impl Stat {
    /// A stat that shows `value` under `label`.
    pub fn new(label: impl Into<String>, value: impl Into<Value>) -> Self {
        Self(schema::Stat {
            label: label.into(),
            value: value.into(),
            ..schema::Stat::default()
        })
    }

    /// The icon beside the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.0.icon = Some(icon);
        self
    }

    /// Leads the stat to `url`, such as the list of the records it counts, which
    /// [`ListUrl`] gives typed by the resource.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.0.url = Some(url.into());
        self
    }

    /// The text under the figure, such as "32k increase": words or a catalog's key, in the request's
    /// locale.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.0.description = Some(description.into().text());
        self
    }

    /// The icon beside the description.
    pub fn description_icon(mut self, icon: Icon) -> Self {
        self.0.description_icon = Some(icon);
        self
    }

    /// Shows the value as an amount of money in `currency`, an ISO 4217 code such as `"VND"`, in the
    /// page's formatting locale, as in "₫1,250,000" or "1.250.000 ₫".
    ///
    /// # Panics
    ///
    /// When `currency` isn't three ASCII letters.
    #[track_caller]
    pub fn money(mut self, currency: &str) -> Self {
        assert!(
            crate::i18n::is_currency(currency),
            "the currency of the `{}` stat is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.0.label,
        );
        self.0.numeric.get_or_insert_default().currency = Some(currency.to_ascii_uppercase());
        self
    }

    /// Writes the value in the BCP 47 locale `locale`, such as `"vi-VN"`, rather than in the page's
    /// formatting locale, as for an amount that its readers know in one country's form.
    ///
    /// # Panics
    ///
    /// When `locale` isn't a BCP 47 language tag, such as `"vi_VN"`.
    #[track_caller]
    pub fn locale(mut self, locale: &str) -> Self {
        if let Some(problem) = crate::i18n::tag_problem(locale) {
            panic!("the locale of the `{}` stat: {problem}", self.0.label);
        }
        self.0.numeric.get_or_insert_default().locale = Some(locale.to_owned());
        self
    }

    /// The color of the description and of the sparkline, unless
    /// [`description_color`](Self::description_color) or [`chart_color`](Self::chart_color) sets
    /// one of them apart.
    pub fn color(mut self, color: Color) -> Self {
        self.0.color = Some(color);
        self
    }

    /// The color of the description and its icon.
    pub fn description_color(mut self, color: Color) -> Self {
        self.0.description_color = Some(color);
        self
    }

    /// The color of the sparkline.
    pub fn chart_color(mut self, color: Color) -> Self {
        self.0.chart_color = Some(color);
        self
    }

    /// A sparkline of `points` under the figure, such as a [`Trend`](super::Trend)'s values.
    pub fn chart(mut self, points: impl IntoIterator<Item = f64>) -> Self {
        self.0.chart = points.into_iter().collect();
        self
    }

    /// Formats the value as a number, which an aggregate's text, an exact decimal or an integer past
    /// what a JavaScript number holds, needs to show as one, unless a format is set already.
    pub(crate) fn numeric(mut self) -> Self {
        self.0.numeric.get_or_insert_with(schema::NumberFormat::default);
        self
    }

    pub(crate) fn comparison(mut self, comparison: StatComparison) -> Self {
        self.0.comparison = Some(comparison);
        self
    }
}

/// The URL of the list of the resource `R`, with the tab and the filters that it opens with, which a
/// [`Stat`] leads to: `ListUrl::<CommentResource>::new().tab("pending").url()?`.
pub struct ListUrl<R> {
    query: form_urlencoded::Serializer<'static, String>,
    resource: PhantomData<fn() -> R>,
}

impl<R> std::fmt::Debug for ListUrl<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ListUrl").finish_non_exhaustive()
    }
}

impl<R: ModelResource> ListUrl<R> {
    /// The list, as it opens by default.
    pub fn new() -> Self {
        Self {
            query: form_urlencoded::Serializer::new(String::new()),
            resource: PhantomData,
        }
    }

    /// Opens the list's tab `name`, as `?tab=name`.
    pub fn tab(mut self, name: &str) -> Self {
        self.query.append_pair("tab", name);
        self
    }

    /// Sets the list's filter on `column` to `value`.
    pub fn filter<C: ModelColumn<R::Model>>(self, column: C, value: impl Into<FilterValue>) -> Self {
        self.filter_named(column.name(), value)
    }

    /// Sets the list's filter `name` to `value`, for a filter named apart from a column, such as a
    /// query filter.
    pub fn filter_named(mut self, name: &str, value: impl Into<FilterValue>) -> Self {
        for (key, value) in value.into().query_pairs(&format!("filter[{name}]")) {
            self.query.append_pair(&key, &value);
        }
        self
    }

    /// The absolute URL of the list.
    ///
    /// # Errors
    ///
    /// Fails when no panel of the resource's users is registered.
    pub fn url(mut self) -> laravel::Result<String> {
        let index = R::page_url(crate::ResourcePage::Index)?;
        let query = self.query.finish();
        Ok(match query.is_empty() {
            true => index,
            false => format!("{index}?{query}"),
        })
    }
}

impl<R: ModelResource> Default for ListUrl<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// What a chart or a stats overview shows when it has nothing to show: a heading, with a
/// description, an icon and a link to the page where its data comes from.
///
/// ```ignore
/// EmptyState::new("No meetups held yet")
///     .description("The venue's meetups show here once they have taken place.")
///     .icon(Icon::CalendarDays)
///     .action("Plan a meetup", MeetupResource::url(ResourcePage::Create)?)
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmptyState(schema::WidgetEmptyState);

impl EmptyState {
    /// An empty state headed `heading`: words or a catalog's key, in the request's locale.
    pub fn new(heading: impl Into<Label>) -> Self {
        Self(schema::WidgetEmptyState {
            heading: heading.into().text(),
            ..schema::WidgetEmptyState::default()
        })
    }

    /// The text under the heading, such as what to do next: words or a catalog's key, in the
    /// request's locale.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.0.description = Some(description.into().text());
        self
    }

    /// The icon above the heading.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.0.icon = Some(icon);
        self
    }

    /// A link labelled `label` to `url`, a page of the panel, such as a resource's create page that
    /// `PostResource::url(ResourcePage::Create)` gives.
    pub fn action(mut self, label: impl Into<Label>, url: impl Into<String>) -> Self {
        self.0.action = Some(schema::WidgetLink {
            label: label.into().text(),
            url: url.into(),
        });
        self
    }

    pub(crate) fn into_schema(self) -> schema::WidgetEmptyState {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::i18n::TestCatalog;
    use crate::widgets::widget::DataKind;

    fn data(content: impl WidgetContent) -> Value {
        match content.into_data().unwrap().0 {
            DataKind::Json(value) => value,
            DataKind::Table(_) => unreachable!("a stats overview isn't a table"),
        }
    }

    #[test]
    fn a_stats_overview_lists_its_stats_in_order() {
        let overview = StatsOverviewWidget::new([
            Stat::new("Posts", 12)
                .icon(Icon::Newspaper)
                .url("/admin/posts?tab=published")
                .description("Published")
                .color(Color::Success),
            Stat::new("Bounce rate", "21%")
                .description_icon(Icon::TrendingDown)
                .description_color(Color::Danger)
                .chart([3.0, 1.5])
                .chart_color(Color::Gray),
        ]);
        assert_eq!(
            data(overview),
            json!({
                "stats": [
                    {
                        "label": "Posts",
                        "value": 12,
                        "icon": "newspaper",
                        "url": "/admin/posts?tab=published",
                        "description": "Published",
                        "color": "success",
                    },
                    {
                        "label": "Bounce rate",
                        "value": "21%",
                        "descriptionIcon": "trending-down",
                        "descriptionColor": "danger",
                        "chart": [3.0, 1.5],
                        "chartColor": "gray",
                    },
                ],
            })
        );
    }

    #[test]
    fn an_overview_without_stats_shows_its_empty_state() {
        let overview = StatsOverviewWidget::new([]).empty_state(
            EmptyState::new("No meetups held yet")
                .description("They show here once they have taken place.")
                .icon(Icon::CalendarDays)
                .action("Plan a meetup", "/admin/meetups/create"),
        );
        assert_eq!(
            data(overview),
            json!({
                "stats": [],
                "emptyState": {
                    "heading": "No meetups held yet",
                    "description": "They show here once they have taken place.",
                    "icon": "calendar-days",
                    "action": { "label": "Plan a meetup", "url": "/admin/meetups/create" },
                },
            })
        );
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    fn an_empty_states_words_read_in_the_requests_locale(_app: laravel::Application) {
        crate::i18n::set_locale("vi");
        let empty = EmptyState::new(TestCatalog::Calendar)
            .description(TestCatalog::Calendar)
            .action(TestCatalog::Calendar, "/admin/meetups/create");
        assert_eq!(
            serde_json::to_value(empty.into_schema()).unwrap(),
            json!({
                "heading": "Lịch",
                "description": "Lịch",
                "action": { "label": "Lịch", "url": "/admin/meetups/create" },
            })
        );
    }

    #[test]
    fn a_stat_shows_money_in_its_currency() {
        let fees = serde_json::to_value(Stat::new("Fees", 0).money("vnd")).unwrap();
        assert_eq!(
            fees,
            json!({ "label": "Fees", "value": 0, "numeric": { "currency": "VND" } })
        );
    }

    #[test]
    fn a_stat_pins_its_locale_beside_its_currency() {
        let fees = serde_json::to_value(Stat::new("Fees", 0).locale("vi-VN").money("VND")).unwrap();
        assert_eq!(fees["numeric"], json!({ "currency": "VND", "locale": "vi-VN" }));
    }

    #[test]
    #[should_panic(expected = "the locale of the `Fees` stat: \"vi_VN\" isn't a BCP 47 language tag")]
    fn a_stats_locale_is_a_language_tag() {
        let _ = Stat::new("Fees", 0).locale("vi_VN");
    }

    #[test]
    #[should_panic(expected = "the currency of the `Fees` stat is an ISO 4217 code")]
    fn a_stats_currency_is_an_iso_code() {
        let _ = Stat::new("Fees", 0).money("dong");
    }
}
