use std::any::TypeId;
use std::marker::PhantomData;

use laravel::time::{ExactDuration, Timestamp};
use serde::Serialize;
use serde_json::Value;

use super::widget::{Data, WidgetContent, sealed};
use crate::ModelResource;
use crate::form::to_wire;
use crate::i18n::Label;
use crate::icon_nodes;
use crate::model_column::ModelColumn;
use crate::progress::{LOWER_IS_BETTER, add_thresholds};
use crate::schema::{self, Color, ColumnSpan, DateFormat, Icon, Responsive, StatComparison, StatRange};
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
            ..schema::StatsOverview::default()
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

    fn into_data(mut self) -> laravel::Result<Data> {
        self.0.icon_nodes = icon_nodes::of(&self.0);
        Data::json(self.0)
    }
}

/// A figure of a [`StatsOverviewWidget`]: its label and value, which a number, a text or a
/// [`Formatted`] value gives. The renderer writes a number, a moment, a size and a length of time
/// in the reader's locale, and a moment in their time zone. [`Stat::of`] computes the value from a
/// query's rows, as `Stat::of(Order::query()).sum(Order::total)`. It serializes as the page
/// receives it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Stat(schema::Stat);

/// What a [`Stat`] shows: a number, a text, or a [`Formatted`] value.
#[derive(Debug, Clone, PartialEq)]
pub struct StatValue {
    value: Value,
    format: Option<schema::ValueFormat>,
}

impl<V: Into<Value>> From<V> for StatValue {
    fn from(value: V) -> Self {
        Self {
            value: to_wire(value.into()),
            format: None,
        }
    }
}

impl From<Formatted> for StatValue {
    fn from(formatted: Formatted) -> Self {
        Self {
            value: formatted.0.value,
            format: Some(formatted.0.format),
        }
    }
}

/// A value that the renderer writes in the reader's locale, and a moment in their time zone, so
/// that no server words it: a [`Stat`]'s value, as `Stat::new("Newest backup",
/// Formatted::since(newest))`, or a value of its description, through
/// [`description_value`](Stat::description_value).
#[derive(Debug, Clone, PartialEq)]
pub struct Formatted(schema::FormattedValue);

impl Formatted {
    /// The date of `at`, as in "Mar 4, 2026".
    pub fn date(at: impl Into<Timestamp>) -> Self {
        Self::moment(at.into(), DateFormat::DateOnly)
    }

    /// The date and the time of `at`, as in "Mar 4, 2026, 2:30 PM".
    pub fn date_time(at: impl Into<Timestamp>) -> Self {
        Self::moment(at.into(), DateFormat::DateAndTime)
    }

    /// The time of `at`, as in "2:30 PM".
    pub fn time(at: impl Into<Timestamp>) -> Self {
        Self::moment(at.into(), DateFormat::TimeOnly)
    }

    /// How long ago `at` was, or how far ahead it is, as in "3 hours ago".
    pub fn since(at: impl Into<Timestamp>) -> Self {
        Self::moment(at.into(), DateFormat::Since)
    }

    /// A size of `bytes`, in the largest unit of 1,000 that keeps it at one or more, as in "1.2 GB".
    pub fn bytes(bytes: u64) -> Self {
        Self(schema::FormattedValue {
            value: bytes.into(),
            format: schema::ValueFormat::Bytes,
        })
    }

    /// A length of time, such as a `std::time::Duration` or `90.seconds()` with
    /// `laravel::time::ToSpan` imported, in its two largest units, as in "1 min, 30 sec".
    pub fn duration(length: impl Into<ExactDuration>) -> Self {
        let length = *length.into();
        Self(schema::FormattedValue {
            value: match length.subsec_nanos() {
                0 => length.as_secs().into(),
                _ => length.as_secs_f64().into(),
            },
            format: schema::ValueFormat::Duration,
        })
    }

    fn moment(at: Timestamp, format: DateFormat) -> Self {
        Self(schema::FormattedValue {
            value: at.to_string().into(),
            format: schema::ValueFormat::Moment { format },
        })
    }
}

impl Stat {
    /// A stat that shows `value` under `label`: a number, a text, or a [`Formatted`] value.
    pub fn new(label: impl Into<Label>, value: impl Into<StatValue>) -> Self {
        let StatValue { value, format } = value.into();
        Self(schema::Stat {
            label: label.into().text(),
            value,
            value_format: format,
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

    /// The text under the figure, such as "32k increase", in the request's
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

    /// Writes `value` in place of `:name` in the description, in the reader's locale and a moment
    /// in their time zone, as `:newest` in "Newest :newest".
    pub fn description_value(mut self, name: &str, value: Formatted) -> Self {
        self.0.description_values.insert(name.to_owned(), value.0);
        self
    }

    /// Shows the value as an amount of money in `currency`, an ISO 4217 code such as `"VND"`, in the
    /// page's formatting locale, as in "₫1,250,000" or "1.250.000 ₫".
    ///
    /// # Panics
    ///
    /// When `currency` isn't three ASCII letters, or the value is [`Formatted`].
    #[track_caller]
    pub fn money(mut self, currency: &str) -> Self {
        assert!(
            crate::i18n::is_currency(currency),
            "the currency of the `{}` stat is an ISO 4217 code, such as \"EUR\", not {currency:?}",
            self.0.label,
        );
        self.number_format("money").currency = Some(currency.to_ascii_uppercase());
        self
    }

    /// Reads the value and its [`target`](Self::target) in the minor unit of the [`money`](Self::money)'s
    /// currency, as a sum of a column stored in cents: 500 shows as $5.00 in US dollars and as ¥500 in
    /// yen. A value without a currency shows as it is.
    ///
    /// # Panics
    ///
    /// When the value is [`Formatted`].
    #[track_caller]
    pub fn minor_units(mut self) -> Self {
        self.number_format("minor_units").minor_units = true;
        self
    }

    /// Writes the value in the BCP 47 locale `locale`, such as `"vi-VN"`, rather than in the page's
    /// formatting locale, as for an amount that its readers know in one country's form.
    ///
    /// # Panics
    ///
    /// When `locale` isn't a BCP 47 language tag, or the value is [`Formatted`].
    #[track_caller]
    pub fn locale(mut self, locale: &str) -> Self {
        let tag = match crate::i18n::tag_of(locale) {
            Ok(tag) => tag,
            Err(problem) => panic!("the locale of the `{}` stat: {problem}", self.0.label),
        };
        self.number_format("locale").locale = Some(tag);
        self
    }

    #[track_caller]
    fn number_format(&mut self, setter: &str) -> &mut schema::NumberFormat {
        assert!(
            self.0.value_format.is_none(),
            "the `{}` stat's value is a moment, a size or a length of time, which `{setter}` doesn't write: drop it",
            self.0.label,
        );
        self.0.numeric.get_or_insert_default()
    }

    /// The color of the description and of the sparkline, unless
    /// [`description_color`](Self::description_color) or [`chart_color`](Self::chart_color) sets
    /// one of them apart, and of the [`target`](Self::target)'s bar below its
    /// [`thresholds`](Self::thresholds).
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

    /// Fills a bar under the figure toward `target`, a number or the text of an exact one, which the
    /// renderer writes as it writes the value, as in `Stat::new("Seats reserved", 52).target(80)`. A
    /// target of `None` or of zero draws no bar.
    pub fn target(mut self, target: impl Into<Value>) -> Self {
        self.0.progress.get_or_insert_default().max_value =
            Some(to_wire(target.into())).filter(|target| !target.is_null());
        self
    }

    /// Colors the bar of the [`target`](Self::target) from a share of it up, in percent, as
    /// [`ProgressColumn::thresholds`](crate::table::ProgressColumn::thresholds) colors a column's.
    pub fn thresholds(mut self, thresholds: impl IntoIterator<Item = (u16, Color)>) -> Self {
        add_thresholds(&mut self.0.progress.get_or_insert_default().thresholds, thresholds);
        self
    }

    /// Warns as the value nears the [`target`](Self::target), for a figure that is worse the closer it
    /// is, such as a quota's use: `Color::Warning` from 75% and `Color::Danger` once it reaches it.
    pub fn lower_is_better(self) -> Self {
        self.thresholds(LOWER_IS_BETTER)
    }

    pub(crate) fn numeric(mut self) -> Self {
        self.0.numeric.get_or_insert_with(schema::NumberFormat::default);
        self
    }

    pub(crate) fn comparison(mut self, comparison: StatComparison) -> Self {
        self.0.comparison = Some(comparison);
        self
    }

    pub(crate) fn ranged(mut self, range: StatRange, ranges: Vec<StatRange>) -> Self {
        self.0.range = Some(range);
        self.0.ranges = ranges;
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
    pub fn url(self) -> laravel::Result<String> {
        let link = self.into_link();
        Ok(link.under(&(link.index)()?))
    }

    pub(super) fn into_link(mut self) -> ListLink {
        ListLink {
            index: || R::page_url(crate::ResourcePage::Index),
            resource: TypeId::of::<R>(),
            query: self.query.finish(),
        }
    }
}

// The list of a `ListUrl`, whatever its resource, which a chart keeps until it knows who reads it.
#[derive(Debug, Clone)]
pub(crate) struct ListLink {
    pub(super) index: fn() -> laravel::Result<String>,
    resource: TypeId,
    query: String,
}

impl ListLink {
    pub(super) fn under(&self, index: &str) -> String {
        if self.query.is_empty() {
            index.to_owned()
        } else {
            format!("{index}?{}", self.query)
        }
    }
}

impl PartialEq for ListLink {
    fn eq(&self, other: &Self) -> bool {
        (self.resource, &self.query) == (other.resource, &other.query)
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
    /// An empty state headed `heading`, in the request's locale.
    pub fn new(heading: impl Into<Label>) -> Self {
        Self(schema::WidgetEmptyState {
            heading: heading.into().text(),
            ..schema::WidgetEmptyState::default()
        })
    }

    /// The text under the heading, such as what to do next, in the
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
    use crate::i18n::tests::localized as application;
    use crate::widgets::widget::DataKind;

    fn data(content: impl WidgetContent) -> Value {
        match content.into_data().unwrap().0 {
            DataKind::Json(value) => value,
            DataKind::Chart(_) | DataKind::Table(_) => unreachable!("a stats overview is JSON"),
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
        let data = data(overview);
        assert_eq!(
            data["stats"],
            json!([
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
            ])
        );
        let drawn: Vec<&String> = data["iconNodes"].as_object().unwrap().keys().collect();
        assert_eq!(drawn, ["newspaper", "trending-down"]);
    }

    #[test]
    fn an_overview_without_stats_shows_its_empty_state() {
        let overview = StatsOverviewWidget::new([]).empty_state(
            EmptyState::new("No meetups held yet")
                .description("They show here once they have taken place.")
                .icon(Icon::CalendarDays)
                .action("Plan a meetup", "/admin/meetups/create"),
        );
        let data = data(overview);
        assert_eq!(data["stats"], json!([]));
        assert_eq!(
            data["emptyState"],
            json!({
                "heading": "No meetups held yet",
                "description": "They show here once they have taken place.",
                "icon": "calendar-days",
                "action": { "label": "Plan a meetup", "url": "/admin/meetups/create" },
            })
        );
    }

    #[laravel::test(app = application)]
    fn an_empty_states_words_read_in_the_requests_locale(_app: laravel::Application) {
        crate::i18n::set_locale("vi");
        let empty = EmptyState::new("Calendar")
            .description("Calendar")
            .action("Calendar", "/admin/meetups/create");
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
    fn a_stat_fills_a_bar_toward_its_target() {
        let progress = |stat: Stat| serde_json::to_value(stat.0.progress).unwrap();
        assert_eq!(progress(Stat::new("Seats", 52).target(80)), json!({ "maxValue": 80 }));
        assert_eq!(
            progress(Stat::new("Storage", 52).target("80.50").lower_is_better()),
            json!({
                "maxValue": "80.50",
                "thresholds": [{ "from": 75, "color": "warning" }, { "from": 100, "color": "danger" }],
            })
        );
        assert_eq!(progress(Stat::new("Seats", 52).target(None::<i64>)), json!({}));
    }

    #[test]
    fn a_figure_past_what_a_number_holds_in_the_browser_is_text() {
        let value = |stat: Stat| stat.0.value;
        assert_eq!(
            value(Stat::new("Views", 9_007_199_254_740_991_i64)),
            9_007_199_254_740_991_i64
        );
        assert_eq!(value(Stat::new("Views", 9_007_199_254_740_993_i64)), "9007199254740993");
        assert_eq!(
            value(Stat::new("Views", -9_007_199_254_740_993_i64)),
            "-9007199254740993"
        );
        assert_eq!(value(Stat::new("Views", u64::MAX)), "18446744073709551615");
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
    #[should_panic(expected = "the locale of the `Fees` stat: \"en_US_US\" isn't a BCP 47 language tag")]
    fn a_stats_locale_is_a_language_tag() {
        let _ = Stat::new("Fees", 0).locale("en_US_US");
    }

    #[test]
    #[should_panic(expected = "the currency of the `Fees` stat is an ISO 4217 code")]
    fn a_stats_currency_is_an_iso_code() {
        let _ = Stat::new("Fees", 0).money("dong");
    }

    #[test]
    fn a_stat_sends_a_moment_a_size_and_a_length_of_time_for_the_renderer_to_write() {
        let at: Timestamp = "2026-12-17T09:30:00Z".parse().unwrap();
        let newest = Stat::new("Newest backup", Formatted::since(at))
            .description("Takes :size, in :took")
            .description_value("size", Formatted::bytes(1_250_000_000))
            .description_value("took", Formatted::duration(std::time::Duration::from_secs(125)));
        assert_eq!(
            serde_json::to_value(newest).unwrap(),
            json!({
                "label": "Newest backup",
                "value": "2026-12-17T09:30:00Z",
                "valueFormat": { "type": "moment", "format": "since" },
                "description": "Takes :size, in :took",
                "descriptionValues": {
                    "size": { "value": 1_250_000_000, "format": { "type": "bytes" } },
                    "took": { "value": 125, "format": { "type": "duration" } },
                },
            })
        );
        let ends = Stat::new("Ends at", Formatted::time(at));
        assert_eq!(
            serde_json::to_value(ends).unwrap()["valueFormat"],
            json!({ "type": "moment", "format": "time" })
        );
    }

    #[test]
    #[should_panic(
        expected = "the `Size` stat's value is a moment, a size or a length of time, which `money` doesn't write"
    )]
    fn a_formatted_stat_takes_no_number_format() {
        let _ = Stat::new("Size", Formatted::bytes(12)).money("USD");
    }
}
