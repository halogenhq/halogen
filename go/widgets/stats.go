package widgets

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/progress"
	"halogenhq.dev/halogen/schema"
)

// StatsOverview is a row of stats, each a figure with its label.
type StatsOverview struct {
	stats      []*Stat
	emptyState *EmptyState
}

// NewStatsOverview returns stats as a row.
func NewStatsOverview(stats ...*Stat) *StatsOverview {
	return &StatsOverview{stats: stats}
}

// EmptyState sets what the row shows when it has no stat.
func (s *StatsOverview) EmptyState(empty *EmptyState) *StatsOverview {
	s.emptyState = empty

	return s
}

// Schema returns the row as the contract describes it, with its
// labels in the language of ctx.
func (s *StatsOverview) Schema(ctx context.Context) schema.StatsOverview {
	overview := schema.StatsOverview{Stats: make([]schema.Stat, 0, len(s.stats))}
	for _, stat := range s.stats {
		shown := stat.stat
		// An aggregate's stat reads its label as it reads its value.
		if label := stat.label.Message(ctx); label != "" {
			shown.Label = label
		}
		shown.Description = messageOrNil(ctx, stat.description)
		overview.Stats = append(overview.Stats, shown)
	}
	if s.emptyState != nil {
		overview.EmptyState = new(s.emptyState.schema(ctx))
	}

	return overview
}

func messageOrNil(ctx context.Context, label i18n.Label) *string {
	if message := label.Message(ctx); message != "" {
		return &message
	}

	return nil
}

func (*StatsOverview) component() string   { return "StatsOverviewWidget" }
func (*StatsOverview) whenVisible() bool   { return false }
func (*StatsOverview) model() reflect.Type { return nil }

func (*StatsOverview) columnSpan() schema.Responsive[schema.ColumnSpan] {
	return schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}
}

func (s *StatsOverview) data(ctx context.Context, _ bind.WidgetRun) (any, error) {
	var problems []error
	for _, stat := range s.stats {
		problems = append(problems, stat.problems...)
	}
	if err := errors.Join(problems...); err != nil {
		return nil, err
	}

	overview := s.Schema(ctx)
	overview.IconNodes = icons.Of(overview)

	return overview, nil
}

// Stat is a figure with its label, and what tells more of it: an icon, a
// description, a link to the records it counts, colors and a sparkline. A
// setter that takes what isn't valid, such as a currency that isn't a code,
// fails the widget's data.
type Stat struct {
	stat        schema.Stat
	label       i18n.Label
	description i18n.Label
	problems    []error
}

// NewStat returns the stat labelled label, whose value is a number or a
// Formatted value, which the browser writes in the user's locale and a moment
// in their time zone, or a text, shown as it is.
func NewStat[V Number | ~string | Formatted, T i18n.Words](label T, value V) *Stat {
	words, _ := messages.WordsOf(label)
	stat := &Stat{stat: schema.Stat{Label: words}, label: i18n.LabelOf(label)}
	if formatted, ok := any(value).(Formatted); ok {
		stat.stat.Value, stat.stat.ValueFormat = formatted.value.Value, &formatted.value.Format
	} else {
		stat.stat.Value = wire(value)
	}

	return stat
}

// Formatted is a value that the browser writes in the user's locale, and a
// moment in their time zone, so that no server words it: a stat's value, as
// in NewStat("Newest backup", Since(newest)), or a value of its description,
// through DescriptionValue.
type Formatted struct {
	value schema.FormattedValue
}

// Date returns the date of at, as in "Mar 4, 2026".
func Date(at time.Time) Formatted { return moment(at, schema.DateFormatDate) }

// DateTime returns the date and the time of at, as in "Mar 4, 2026, 2:30 PM".
func DateTime(at time.Time) Formatted { return moment(at, schema.DateFormatDateTime) }

// Time returns the time of at, as in "2:30 PM".
func Time(at time.Time) Formatted { return moment(at, schema.DateFormatTime) }

// Since returns how long ago at was, or how far ahead it is, as in
// "3 hours ago".
func Since(at time.Time) Formatted { return moment(at, schema.DateFormatSince) }

func moment(at time.Time, format schema.DateFormat) Formatted {
	return Formatted{value: schema.FormattedValue{
		Value:  jsontext.Value(strconv.Quote(at.UTC().Format(time.RFC3339Nano))),
		Format: schema.ValueFormat{Type: schema.ValueFormatTypeMoment, Format: format},
	}}
}

// Bytes returns a size of bytes, in the largest unit of 1,000 that keeps it
// at one or more, as in "1.2 GB".
func Bytes(bytes int64) Formatted {
	return Formatted{value: schema.FormattedValue{
		Value:  wire(bytes),
		Format: schema.ValueFormat{Type: schema.ValueFormatTypeBytes},
	}}
}

// Duration returns a length of time in its two largest units, as in
// "1 min, 30 sec".
func Duration(length time.Duration) Formatted {
	return Formatted{value: schema.FormattedValue{
		Value:  wire(length.Seconds()),
		Format: schema.ValueFormat{Type: schema.ValueFormatTypeDuration},
	}}
}

// Number is a number that a stat shows or a trend adds up.
type Number interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~float32 | ~float64
}

const maxSafeInteger = 1<<53 - 1

func wire(value any) jsontext.Value {
	switch number := reflect.ValueOf(value); {
	case number.CanInt() && (number.Int() > maxSafeInteger || number.Int() < -maxSafeInteger):
		return jsontext.Value(strconv.Quote(strconv.FormatInt(number.Int(), 10)))
	case number.CanUint() && number.Uint() > maxSafeInteger:
		return jsontext.Value(strconv.Quote(strconv.FormatUint(number.Uint(), 10)))
	case number.CanFloat() && (math.IsNaN(number.Float()) || math.IsInf(number.Float(), 0)):
		return jsontext.Value("null")
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return jsontext.Value("null")
	}

	return encoded
}

// Icon sets the icon beside the stat's label.
func (s *Stat) Icon(icon schema.Icon) *Stat {
	s.stat.Icon = icon

	return s
}

// URL links the stat to url, such as the list of the records it counts,
// which a ListURL gives typed by its resource.
func (s *Stat) URL(url string) *Stat {
	s.stat.URL = &url

	return s
}

// Description sets the text under the stat's value.
func (s *Stat) Description[T i18n.Words](description T) *Stat {
	s.description = i18n.LabelOf(description)

	return s
}

// DescriptionIcon sets the icon beside the stat's description.
func (s *Stat) DescriptionIcon(icon schema.Icon) *Stat {
	s.stat.DescriptionIcon = icon

	return s
}

// DescriptionValue writes value in place of :name in the description, in
// the user's locale and a moment in their time zone, as :newest in
// "Newest :newest". The description keeps a :name that
// neither gives.
func (s *Stat) DescriptionValue(name string, value Formatted) *Stat {
	if s.stat.DescriptionValues == nil {
		s.stat.DescriptionValues = map[string]schema.FormattedValue{}
	}
	s.stat.DescriptionValues[name] = value.value

	return s
}

// Money formats the value as an amount of currency, an ISO 4217 code such
// as "EUR", in the page's formatting locale. A Formatted value takes none.
func (s *Stat) Money(currency string) *Stat {
	code, err := localize.CheckCurrency(currency)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("the currency of the %s stat: %w", s.stat.Label, err))
	}
	s.numberFormat("Money").Currency = &code

	return s
}

// MinorUnits reads the value and its Target in the minor unit of the Money's
// currency, as a sum of a column stored in cents: 500 shows as $5.00 in US
// dollars and as ¥500 in yen. A value without a currency shows as it is, and a
// Formatted value takes none.
func (s *Stat) MinorUnits() *Stat {
	s.numberFormat("MinorUnits").MinorUnits = new(true)

	return s
}

// Locale formats the value in locale, a BCP 47 tag such as "vi-VN", rather
// than in the page's formatting locale. A Formatted value takes none.
func (s *Stat) Locale(locale string) *Stat {
	tag, err := localize.Tag(locale)
	if err != nil {
		s.problems = append(s.problems, fmt.Errorf("the locale of the %s stat: %w", s.stat.Label, err))
	}
	s.numberFormat("Locale").Locale = &tag

	return s
}

func (s *Stat) numberFormat(setter string) *schema.NumberFormat {
	if s.stat.ValueFormat != nil {
		s.problems = append(s.problems, fmt.Errorf("the %s stat's value is a moment, a size or a length of time, which %s doesn't write: drop it", s.stat.Label, setter))
	}
	if s.stat.Numeric == nil {
		s.stat.Numeric = &schema.NumberFormat{}
	}

	return s.stat.Numeric
}

// Target fills a bar under the value toward target, a number or the text of
// an exact one, which the renderer writes as it writes the value:
//
//	widgets.NewStat("Seats reserved", reserved).Target(capacity)
//
// A target of zero draws no bar.
func (s *Stat) Target[V Number | ~string](target V) *Stat {
	s.progress().MaxValue = wire(target)

	return s
}

// Thresholds colors the bar of the Target from a share of it up, as
// table.ProgressThreshold(50, schema.ColorWarning) gives it. The highest
// share that the value reaches wins, and a later color of a share replaces
// the earlier one.
func (s *Stat) Thresholds(thresholds ...schema.ProgressThreshold) *Stat {
	s.progress().Thresholds = progress.AddThresholds(s.progress().Thresholds, thresholds)

	return s
}

// LowerIsBetter warns as the value nears the Target, for a figure that is
// worse the closer it is, such as a quota's use: schema.ColorWarning from
// 75% and schema.ColorDanger once it reaches it.
func (s *Stat) LowerIsBetter() *Stat {
	return s.Thresholds(progress.LowerIsBetter...)
}

func (s *Stat) progress() *schema.StatProgress {
	if s.stat.Progress == nil {
		s.stat.Progress = &schema.StatProgress{}
	}

	return s.stat.Progress
}

// Color sets the color of the stat's description and sparkline, unless they
// set their own, and of the Target's bar below its Thresholds.
func (s *Stat) Color(color schema.Color) *Stat {
	s.stat.Color = color

	return s
}

// DescriptionColor sets the color of the stat's description.
func (s *Stat) DescriptionColor(color schema.Color) *Stat {
	s.stat.DescriptionColor = color

	return s
}

// ChartColor sets the color of the stat's sparkline.
func (s *Stat) ChartColor(color schema.Color) *Stat {
	s.stat.ChartColor = color

	return s
}

// Chart draws points as a sparkline under the stat.
func (s *Stat) Chart(points ...float64) *Stat {
	s.stat.Chart = points

	return s
}

// EmptyState is what a chart or a stats overview shows when it has nothing
// to show: a heading, with a description, an icon and a link to the page
// where its data comes from.
type EmptyState struct {
	state       schema.WidgetEmptyState
	heading     i18n.Label
	description i18n.Label
	action      i18n.Label
}

// NewEmptyState returns the empty state headed heading.
func NewEmptyState[T i18n.Words](heading T) *EmptyState {
	return &EmptyState{heading: i18n.LabelOf(heading)}
}

// Description sets the text under the heading.
func (e *EmptyState) Description[T i18n.Words](description T) *EmptyState {
	e.description = i18n.LabelOf(description)

	return e
}

// Icon sets the icon above the heading.
func (e *EmptyState) Icon(icon schema.Icon) *EmptyState {
	e.state.Icon = icon

	return e
}

// Action links the empty state to url, labelled label.
func (e *EmptyState) Action[T i18n.Words](label T, url string) *EmptyState {
	e.action = i18n.LabelOf(label)
	e.state.Action = &schema.WidgetLink{URL: url}

	return e
}

func (e *EmptyState) schema(ctx context.Context) schema.WidgetEmptyState {
	state := e.state
	state.Heading, state.Description = e.heading.Message(ctx), messageOrNil(ctx, e.description)
	if state.Action != nil {
		state.Action = &schema.WidgetLink{Label: e.action.Message(ctx), URL: state.Action.URL}
	}

	return state
}
