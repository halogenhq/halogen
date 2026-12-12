package widgets

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"math"
	"reflect"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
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

// Schema returns the row as the contract describes it.
func (s *StatsOverview) Schema() schema.StatsOverview {
	overview := schema.StatsOverview{Stats: make([]schema.Stat, 0, len(s.stats))}
	for _, stat := range s.stats {
		overview.Stats = append(overview.Stats, stat.stat)
	}
	if s.emptyState != nil {
		overview.EmptyState = new(s.emptyState.state)
	}

	return overview
}

func (*StatsOverview) component() string   { return "StatsOverviewWidget" }
func (*StatsOverview) whenVisible() bool   { return false }
func (*StatsOverview) model() reflect.Type { return nil }

// columnSpan is every column of the grid, as the stats lay out side by side.
func (*StatsOverview) columnSpan() schema.Responsive[schema.ColumnSpan] {
	return schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)}
}

func (s *StatsOverview) data(context.Context, bind.WidgetRun) (any, error) {
	return s.Schema(), nil
}

// Stat is a figure with its label, and what tells more of it: an icon, a
// description, a link to the records it counts, colors and a sparkline.
type Stat struct {
	stat schema.Stat
}

// NewStat returns the stat labelled label, whose value is a number, which
// the browser formats in the user's locale, or a text, shown as it is.
func NewStat[V Number | ~string](label string, value V) *Stat {
	return &Stat{stat: schema.Stat{Label: label, Value: wire(value)}}
}

// Number is a number that a stat shows or a trend adds up.
type Number interface {
	~int | ~int8 | ~int16 | ~int32 | ~int64 | ~uint | ~uint8 | ~uint16 | ~uint32 | ~uint64 | ~float32 | ~float64
}

// wire returns value as JSON: an integer past what a JavaScript number holds
// exactly as its text, as every other integer the panel sends.
func wire(value any) jsontext.Value {
	switch number := reflect.ValueOf(value); {
	case number.CanInt() && (number.Int() > 1<<53 || number.Int() < -(1<<53)):
		return jsontext.Value(strconv.Quote(strconv.FormatInt(number.Int(), 10)))
	case number.CanUint() && number.Uint() > 1<<53:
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

// URL links the stat to url, as the list of the records it counts.
func (s *Stat) URL(url string) *Stat {
	s.stat.URL = &url

	return s
}

// Description sets the text under the stat's value.
func (s *Stat) Description(description string) *Stat {
	s.stat.Description = &description

	return s
}

// DescriptionIcon sets the icon beside the stat's description.
func (s *Stat) DescriptionIcon(icon schema.Icon) *Stat {
	s.stat.DescriptionIcon = icon

	return s
}

// Money formats the value as an amount of currency, an ISO 4217 code such
// as "EUR".
func (s *Stat) Money(currency string) *Stat {
	code := strings.ToUpper(currency)
	s.numeric().Currency = &code

	return s
}

// Locale formats the value in locale, a BCP 47 tag such as "vi", rather
// than the user's.
func (s *Stat) Locale(locale string) *Stat {
	s.numeric().Locale = &locale

	return s
}

// Color sets the stat's color.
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

// numeric returns the stat's number format, which it starts.
func (s *Stat) numeric() *schema.NumberFormat {
	if s.stat.Numeric == nil {
		s.stat.Numeric = &schema.NumberFormat{}
	}

	return s.stat.Numeric
}

// EmptyState is what a chart or a stats overview shows when it has nothing
// to show: a heading, with a description, an icon and a link to the page
// where its data comes from.
type EmptyState struct {
	state schema.WidgetEmptyState
}

// NewEmptyState returns the empty state headed heading.
func NewEmptyState(heading string) *EmptyState {
	return &EmptyState{state: schema.WidgetEmptyState{Heading: heading}}
}

// Description sets the text under the heading.
func (e *EmptyState) Description(description string) *EmptyState {
	e.state.Description = &description

	return e
}

// Icon sets the icon above the heading.
func (e *EmptyState) Icon(icon schema.Icon) *EmptyState {
	e.state.Icon = icon

	return e
}

// Action links the empty state to url, labelled label.
func (e *EmptyState) Action(label, url string) *EmptyState {
	e.state.Action = &schema.WidgetLink{Label: label, URL: url}

	return e
}
