package schema

import (
	"encoding/json/jsontext"
	"strconv"
	"strings"
)

// Chart is the data of a `ChartWidget`: a value of each dataset per label, or for a scatter or
// bubble chart, each dataset's points. A pie, doughnut or polar area chart shows its first dataset,
// a slice per label.
type Chart struct {
	// Collapsible is whether the viewer may collapse the chart's drawing.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Curve is how a line or an area joins its values: with straight lines unless set.
	Curve Curve `json:"curve,omitzero"`
	// Datasets is the series of values, each a line, a set of bars or a pie.
	Datasets []ChartDataset `json:"datasets"`
	// EmptyState is what shows in the drawing's place when there are no values.
	EmptyState *WidgetEmptyState `json:"emptyState,omitzero"`
	// Filter is the chart's filter, whose options the viewer picks from to reload the chart.
	Filter *ChartFilter `json:"filter,omitzero"`
	// Horizontal is whether the bars lie along the horizontal axis, with the labels down the side.
	Horizontal *bool `json:"horizontal,omitzero"`
	// IconNodes is the drawing of the empty state's icon.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Interval is the span of each bucket of time, when the labels are the starts of buckets. The
	// labels are then ISO 8601 dates, as `2026-12-03`, or for a minute or an hour, times in UTC, as
	// `2026-12-03T10:00:00Z`, which the renderer writes in the page's locale and time zone.
	Interval Interval `json:"interval,omitzero"`
	// Labels is the labels along the category axis, around a radar, or of a pie's slices.
	Labels []string `json:"labels"`
	// Locale is the BCP 47 locale that writes the buckets' dates and the values, as in `"vi-VN"`,
	// rather than the page's formatting locale. The value axis's own `locale` comes first.
	Locale *string `json:"locale,omitzero"`
	// MaxHeight is the tallest the drawing grows, in pixels.
	MaxHeight *int64 `json:"maxHeight,omitzero"`
	// Partial is whether the last label's bucket is still in progress, as today's is, which the
	// renderer marks.
	Partial *bool `json:"partial,omitzero"`
	// Stacked is whether the datasets' values stack on each other rather than stand side by side.
	Stacked *bool `json:"stacked,omitzero"`
	// Type is how the chart draws its data.
	Type ChartType `json:"type"`
	// YAxis is how the value axis writes its numbers.
	YAxis *NumberFormat `json:"yAxis,omitzero"`
}

// ChartDataset is a series of a chart, with a value per label, or with points.
type ChartDataset struct {
	// Color is its color, or the next of the theme's chart colors.
	Color Color `json:"color,omitzero"`
	// Data is the values, one for each label.
	Data []float64 `json:"data,omitzero"`
	// Label is the series' name, in the legend and the table of values.
	Label string `json:"label"`
	// Points is the points of a scatter or bubble chart.
	Points []ChartPoint `json:"points,omitzero"`
	// URLs is the list of the records behind each value or point, in their order, nil for one without a
	// list. Absent when none has one that the user may open.
	URLs []*string `json:"urls,omitzero"`
}

// ChartFilter is a chart's filter: the option that the chart shows, and the options that the viewer
// picks from, which the query string carries as `{widget}[filter]=value`.
type ChartFilter struct {
	// Options is the options, in order.
	Options []ChartFilterOption `json:"options"`
	// Value is the value of the option that the chart shows.
	Value string `json:"value"`
}

// ChartFilterOption is an option of a chart's filter.
type ChartFilterOption struct {
	// Label is what the viewer reads.
	Label string `json:"label"`
	// Value is what the query string carries.
	Value string `json:"value"`
}

// ChartPoint is a point of a scatter or bubble chart.
type ChartPoint struct {
	// R is a bubble's size, relative to the other bubbles'.
	R *float64 `json:"r,omitzero"`
	// X is its value along the horizontal axis.
	X float64 `json:"x"`
	// Y is its value along the vertical axis.
	Y float64 `json:"y"`
}

// ChartType is the kind of a `ChartWidget`'s chart.
type ChartType string

// The values of ChartType.
const (
	// A line through the values.
	ChartTypeLine ChartType = "line"
	// A bar for each value.
	ChartTypeBar ChartType = "bar"
	// A line with the area under it filled.
	ChartTypeArea ChartType = "area"
	// A pie with a slice for each value.
	ChartTypePie ChartType = "pie"
	// A pie with a hole in its middle.
	ChartTypeDoughnut ChartType = "doughnut"
	// A polygon for each dataset over a spoke per label.
	ChartTypeRadar ChartType = "radar"
	// A slice of the same angle per label, whose length is its value.
	ChartTypePolarArea ChartType = "polarArea"
	// A dot at each of a dataset's points.
	ChartTypeScatter ChartType = "scatter"
	// A circle at each of a dataset's points, sized by the point's third value.
	ChartTypeBubble ChartType = "bubble"
)

// Curve is how a line or an area joins its values.
type Curve string

// The values of Curve.
const (
	// Straight lines, which never suggest a value between two that didn't happen, as counts need.
	CurveLinear Curve = "linear"
	// A smooth curve through the values.
	CurveSmooth Curve = "smooth"
	// Steps, level from each value to the next.
	CurveStep Curve = "step"
)

// Interval is the span of time that each value of a chart over time counts, from the start of the
// bucket that its label names.
type Interval string

// The values of Interval.
const (
	// A minute.
	IntervalMinute Interval = "minute"
	// An hour.
	IntervalHour Interval = "hour"
	// A calendar day.
	IntervalDay Interval = "day"
	// A week, from the day that weeks start on.
	IntervalWeek Interval = "week"
	// A calendar month.
	IntervalMonth Interval = "month"
	// A calendar year.
	IntervalYear Interval = "year"
)

// Stat is one labelled figure of a stats overview.
type Stat struct {
	// Chart is the points of a sparkline under the figure.
	Chart []float64 `json:"chart,omitzero"`
	// ChartColor is the color of the sparkline.
	ChartColor Color `json:"chartColor,omitzero"`
	// Color is the color of the description and of the sparkline, unless they set their own, and of
	// the target's bar, unless its thresholds do.
	Color Color `json:"color,omitzero"`
	// Comparison is how the value compares with the one of the period before it.
	Comparison *StatComparison `json:"comparison,omitzero"`
	// Description is the text under the value.
	Description *string `json:"description,omitzero"`
	// DescriptionColor is the color of the description and its icon.
	DescriptionColor Color `json:"descriptionColor,omitzero"`
	// DescriptionIcon is the icon beside the description.
	DescriptionIcon Icon `json:"descriptionIcon,omitzero"`
	// DescriptionValues is the values that the renderer writes in place of `:name` in the
	// description, by name, as `:newest` in "Newest :newest". A `:name` that no value has stays as
	// it is.
	DescriptionValues map[string]FormattedValue `json:"descriptionValues,omitzero"`
	// Icon is the icon beside the label.
	Icon Icon `json:"icon,omitzero"`
	// Label is what the stat counts.
	Label string `json:"label"`
	// Numeric is how the renderer formats a number, such as an amount of money in a currency.
	Numeric *NumberFormat `json:"numeric,omitzero"`
	// Progress is the target that the value fills a bar toward.
	Progress *StatProgress `json:"progress,omitzero"`
	// Range is the range that the value and its comparison cover, one of `ranges`: the one that the
	// viewer picked, which the query string carries as `{widget}[range]=value`, or the stat's default.
	// The stats of one overview that offer ranges share the widget's key.
	Range StatRange `json:"range,omitzero"`
	// Ranges is the ranges that the viewer picks from to reload the widget, in order.
	Ranges []StatRange `json:"ranges,omitzero"`
	// URL is the page that the stat leads to, such as the list of the records it counts.
	URL *string `json:"url,omitzero"`
	// Value is a number, or under `numeric` the text of an exact one, as a sum of a decimal column
	// arrives, which the renderer formats in the page's locale; under `valueFormat` the timestamp or
	// the count that it writes; any other text shows as it is. It may be null.
	Value jsontext.Value `json:"value"`
	// ValueFormat is how the renderer writes `value`, a moment, a size or a length of time. A stat
	// has it or `numeric`, never both.
	ValueFormat *ValueFormat `json:"valueFormat,omitzero"`
}

// StatProgress is the target of a stat's value, which a bar under the value fills toward, as a
// [ProgressColumn]'s does.
type StatProgress struct {
	// MaxValue is the target, a number or the text of an exact one, which the renderer formats as the
	// value. Without one above zero, the stat shows no bar.
	MaxValue jsontext.Value `json:"maxValue,omitzero"`
	// Thresholds is the colors of the bar from a share of its maximum up, where the highest that the
	// value reaches wins.
	Thresholds []ProgressThreshold `json:"thresholds,omitzero"`
}

// FormattedValue is a value with how the renderer writes it, in the reader's locale and a moment
// in their time zone.
type FormattedValue struct {
	// Format is how the renderer writes the value.
	Format ValueFormat `json:"format"`
	// Value is a timestamp under `moment`, a count of bytes under `bytes` and of seconds under
	// `duration`.
	Value jsontext.Value `json:"value"`
}

// ValueFormat is how the renderer writes a value that a number or a timestamp gives, in the
// reader's locale and a moment in their time zone, so that no server words it.
//
// Its branches share one struct, told apart by type.
type ValueFormat struct {
	Type ValueFormatType `json:"type"`
	// Format is how a moment shows.
	Format DateFormat `json:"format,omitzero"`
}

// ValueFormatType is the kind of a [ValueFormat].
type ValueFormatType string

// The values of ValueFormatType.
const (
	// A moment, an RFC 3339 timestamp, as `format` writes it, as in "3 hours ago".
	ValueFormatTypeMoment ValueFormatType = "moment"
	// A size, a count of bytes, in the largest unit of 1,000 that keeps it at one or more, as in
	// "1.2 GB".
	ValueFormatTypeBytes ValueFormatType = "bytes"
	// A length of time, a count of seconds, in its two largest units, as in "2 hr, 5 min".
	ValueFormatTypeDuration ValueFormatType = "duration"
)

// StatComparison is how a stat's value, an aggregate over the last `days`, compares with the same
// aggregate over the `days` before them, which the renderer words as "+12% vs the previous 30 days".
type StatComparison struct {
	// Change is the change as a fraction of the previous value, as `0.12` for 12% more, or null when
	// the previous value was zero or none.
	Change *float64 `json:"change"`
	// Days is how many days each of the two periods spans, or under a `range` of `mtd`, `qtd` or
	// `ytd`, the days of the month, the quarter or the year so far, today's included.
	Days int64 `json:"days"`
}

// StatRange is a range that a stat covers, up to the current moment: `{n}d` for the last `n` times
// 24 hours, as `30d`, which StatRangeDays gives, `mtd` for the month so far, `qtd` for the quarter
// so far and `ytd` for the year so far. The last three start at midnight in the time zone that the
// page shows its dates in.
type StatRange string

// The values of StatRange that aren't days.
const (
	// The month so far, from its first day.
	StatRangeMonthToDate StatRange = "mtd"
	// The quarter so far, from the first day of January, April, July or October.
	StatRangeQuarterToDate StatRange = "qtd"
	// The year so far, from its first day.
	StatRangeYearToDate StatRange = "ytd"
)

// StatRangeDays returns the range of the last days days, one or more, as
// "30d".
func StatRangeDays(days int) StatRange {
	return StatRange(strconv.Itoa(days) + "d")
}

// Days returns the days of a range of days, and false for any other range,
// or text that isn't a range.
func (r StatRange) Days() (int, bool) {
	digits, ok := strings.CutSuffix(string(r), "d")
	if !ok || digits == "" || digits[0] == '0' || strings.Trim(digits, "0123456789") != "" {
		return 0, false
	}
	days, err := strconv.Atoi(digits)

	return days, err == nil
}

// IsValid reports whether r is a range that the contract describes.
func (r StatRange) IsValid() bool {
	_, days := r.Days()

	return days || r == StatRangeMonthToDate || r == StatRangeQuarterToDate || r == StatRangeYearToDate
}

// StatsOverview is the data of a `StatsOverviewWidget`.
type StatsOverview struct {
	// EmptyState is what shows in their place when there are none.
	EmptyState *WidgetEmptyState `json:"emptyState,omitzero"`
	// IconNodes is the drawings of the stats' icons.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Stats is the stats, in order.
	Stats []Stat `json:"stats"`
}

// WidgetEmptyState is what a widget shows when it has nothing to show: a heading, with a
// description, an icon and a link to where its data comes from.
type WidgetEmptyState struct {
	// Action is the link under the description.
	Action *WidgetLink `json:"action,omitzero"`
	// Description is the text under the heading, such as what to do next.
	Description *string `json:"description,omitzero"`
	// Heading is what has nothing to show, as in "No meetups held yet".
	Heading string `json:"heading"`
	// Icon is the icon above the heading.
	Icon Icon `json:"icon,omitzero"`
}

// WidgetLink is a link of a widget to a page of the panel.
type WidgetLink struct {
	// Label is the link's text.
	Label string `json:"label"`
	// URL is where it leads.
	URL string `json:"url"`
}

// IconAlias is a place where the panel shows an icon of its own, which a panel's `icons` replaces,
// named as Filament's icon aliases are.
type IconAlias string

// The values of IconAlias.
const (
	// The dashboard's item in the sidebar.
	IconAliasDashboardNavigationItem IconAlias = "dashboardNavigationItem"
	// The chevron of a collapsible group of the sidebar.
	IconAliasSidebarGroupCollapseButton IconAlias = "sidebarGroupCollapseButton"
	// The bell in the header that opens the database notifications.
	IconAliasTopbarOpenDatabaseNotificationsButton IconAlias = "topbarOpenDatabaseNotificationsButton"
	// The user menu's light theme.
	IconAliasThemeSwitcherLightButton IconAlias = "themeSwitcherLightButton"
	// The user menu's dark theme.
	IconAliasThemeSwitcherDarkButton IconAlias = "themeSwitcherDarkButton"
	// The user menu's system theme.
	IconAliasThemeSwitcherSystemButton IconAlias = "themeSwitcherSystemButton"
	// The user menu's logout.
	IconAliasUserMenuLogoutButton IconAlias = "userMenuLogoutButton"
	// A table's search field.
	IconAliasTablesSearchField IconAlias = "tablesSearchField"
	// The button that opens a table's filters.
	IconAliasTablesFiltersTriggerButton IconAlias = "tablesFiltersTriggerButton"
	// The create action.
	IconAliasCreateAction IconAlias = "createAction"
	// The view action.
	IconAliasViewAction IconAlias = "viewAction"
	// The edit action.
	IconAliasEditAction IconAlias = "editAction"
	// The delete action, of a record and of the selected records.
	IconAliasDeleteAction IconAlias = "deleteAction"
	// A relation manager's attach action.
	IconAliasAttachAction IconAlias = "attachAction"
	// A relation manager's detach action.
	IconAliasDetachAction IconAlias = "detachAction"
	// A relation manager's associate action.
	IconAliasAssociateAction IconAlias = "associateAction"
	// A relation manager's dissociate action.
	IconAliasDissociateAction IconAlias = "dissociateAction"
	// A resource's export action.
	IconAliasExportAction IconAlias = "exportAction"
	// A resource's import action.
	IconAliasImportAction IconAlias = "importAction"
	// The restore action of a resource that soft-deletes its records, of a record and of the
	// selected records.
	IconAliasRestoreAction IconAlias = "restoreAction"
	// The action that deletes a record in the trash for good, of a record and of the selected
	// records.
	IconAliasForceDeleteAction IconAlias = "forceDeleteAction"
)
