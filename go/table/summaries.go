package table

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"regexp"
	"slices"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Summarizer is a summary of a TextColumn's values, which the list shows
// under the column over the records of its page and over all the records
// that its search, filters and tab match: a Sum, an Average, a Count, a
// Range or a CustomSummary. An IconColumn takes a Count.
type Summarizer interface {
	summary() summary
}

type summary struct {
	kind     schema.SummaryKind
	label    string
	labelKey *i18n.Label
	locale   string
	icons    bool
	problem  error
	// A custom summary's name, its aggregate and the type that reads its
	// value.
	name      string
	aggregate db.Expr
	value     reflect.Type
}

type summarizer[Self any] struct {
	self Self
	s    summary
}

// Label heads the summary's value with label, rather than its kind's word.
func (s *summarizer[Self]) Label[T i18n.Words](label T) Self {
	s.s.label, s.s.labelKey = messages.WordsOf(label)

	return s.self
}

// Locale writes the summary's value in the BCP 47 locale locale, such as
// vi-VN, rather than in the column's or the panel's. The panel fails to
// boot when locale isn't a BCP 47 language tag.
func (s *summarizer[Self]) Locale(locale string) Self {
	tag, err := localize.Tag(locale)
	if err != nil {
		s.s.problem = fmt.Errorf("the locale of the %s summary: %w", s.s.kind, err)
	}
	s.s.locale = tag

	return s.self
}

func (s *summarizer[Self]) summary() summary {
	return s.s
}

// Sum is the sum of a number column's values, 0 without any, and exact for a
// numeric.Decimal.
type Sum struct{ summarizer[*Sum] }

// NewSum returns the sum of the column's values.
func NewSum() *Sum {
	s := &Sum{}
	s.self, s.s.kind = s, schema.SummaryKindSum

	return s
}

// Average is the average of a number column's values that aren't empty. For a
// numeric.Decimal it has the values' scale, with a tie rounded away from zero.
type Average struct{ summarizer[*Average] }

// NewAverage returns the average of the column's values.
func NewAverage() *Average {
	s := &Average{}
	s.self, s.s.kind = s, schema.SummaryKindAverage

	return s
}

// Count is how many records have a value of the column.
type Count struct{ summarizer[*Count] }

// NewCount returns how many records have a value of the column.
func NewCount() *Count {
	s := &Count{}
	s.self, s.s.kind = s, schema.SummaryKindCount

	return s
}

// Icons counts the records of each value that an IconColumn draws an icon
// for, beside their total, and shows each icon with its count: true and
// false for a Boolean column, else the values that its Icons name. Only an
// IconColumn takes it.
func (s *Count) Icons() *Count {
	s.s.icons = true

	return s
}

// Range is the smallest and the largest value of a column of numbers, text
// or moments.
type Range struct{ summarizer[*Range] }

// NewRange returns the smallest and the largest of the column's values.
func NewRange() *Range {
	s := &Range{}
	s.self, s.s.kind = s, schema.SummaryKindRange

	return s
}

// CustomSummary is a summary of the column's own: what its aggregate, SQL
// over the columns of the records that it covers, gives over them. It joins
// the query that reads the column's other summaries, for the page, all the
// matching records and each group, so it costs no query of its own. A
// number or a moment shows as the column writes its values, and text as it
// is.
type CustomSummary struct{ summarizer[*CustomSummary] }

// NewCustomSummary returns the summary named name, a lowercase identifier
// such as writers, under which the list's summaries carry what aggregate
// gives, read as a T: a number, text or a moment. Its label is what the
// panel's catalog calls name, or else name in words. The panel fails to
// boot when name isn't a lowercase identifier, when T is of another type,
// and on a table that no model's query fills.
//
//	table.NewTextColumn(&p.Title).Summarize(table.NewCustomSummary[int64]("writers", db.Raw("count(distinct user_id)")))
func NewCustomSummary[T any](name string, aggregate db.Expr) *CustomSummary {
	s := &CustomSummary{}
	s.self, s.s.kind = s, schema.SummaryKindCustom
	s.s.name, s.s.aggregate, s.s.value = name, aggregate, reflect.TypeFor[T]()
	s.s.label, s.s.labelKey = messages.WordsOf(i18n.AttributeLabel(name))
	if !customName.MatchString(name) {
		s.s.problem = fmt.Errorf("the custom summary %q: a summary's name is a lowercase identifier, such as writers", name)
	}

	return s
}

var customName = regexp.MustCompile(`^[a-z][a-z0-9_]*$`)

// Summarize shows the summaries of the column's values under it, in order:
// a Sum or an Average of a number column, a Count of any column, and a
// Range of numbers, text or moments. A column that VisibleFor withholds
// from a user isn't summarized for them.
func (c *TextColumn) Summarize(summarizers ...Summarizer) *TextColumn {
	for _, summarizer := range summarizers {
		c.summaries = append(c.summaries, summarizer.summary())
	}

	return c
}

// Summarize shows the summaries of the column's values under it, as a
// [TextColumn.Summarize] does, such as the Sum of a stock that each row's
// input corrects. A write refreshes them.
func (c *TextInputColumn) Summarize(summarizers ...Summarizer) *TextInputColumn {
	for _, summarizer := range summarizers {
		c.summaries = append(c.summaries, summarizer.summary())
	}

	return c
}

// Summarize shows the summaries of the column's numbers under it, as a
// [TextColumn.Summarize] does. They are of the numbers alone, not of the
// maximums that fill the bars.
func (c *ProgressColumn) Summarize(summarizers ...Summarizer) *ProgressColumn {
	for _, summarizer := range summarizers {
		c.summaries = append(c.summaries, summarizer.summary())
	}

	return c
}

func (c *TextColumn) bindSummaries(field bind.Field) ([]schema.Summarizer, []bind.Summary, error) {
	summarizers, summaries, err := bindSummaries(field, c.kind, c.summaries)
	if c.cells.currency == nil {
		return summarizers, summaries, err
	}
	problems := []error{err}
	for _, s := range c.summaries {
		if slices.Contains([]schema.SummaryKind{schema.SummaryKindSum, schema.SummaryKindAverage, schema.SummaryKindRange}, s.kind) {
			problems = append(problems, fmt.Errorf("the %s column's MoneyFunc gives each record its own currency, and amounts of several currencies have no %s: drop the summary, or summarize a column that holds the amounts in one currency", field.Column, s.kind))
		}
	}

	return summarizers, summaries, errors.Join(problems...)
}

func bindSummaries(field bind.Field, kind columnKind, declared []summary) ([]schema.Summarizer, []bind.Summary, error) {
	if len(declared) == 0 {
		return nil, nil, nil
	}
	if kind != kindField {
		return nil, nil, fmt.Errorf("the %s column summarizes values that aren't a column of the model: summarize a column's own values", field.Column)
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	var problems []error
	seen := map[string]bool{}
	summarizers := make([]schema.Summarizer, 0, len(declared))
	summaries := make([]bind.Summary, 0, len(declared))
	for _, s := range declared {
		problems = append(problems, s.problem)
		if s.icons {
			problems = append(problems, fmt.Errorf("the %s column counts its icons, which only an IconColumn draws: drop Icons", field.Column))
		}
		named := cmp.Or(s.name, string(s.kind))
		if seen[named] {
			problems = append(problems, fmt.Errorf("the %s column summarizes its values with two %s summaries: keep one", field.Column, named))
		}
		seen[named] = true
		number := isNumber(held)
		switch s.kind {
		case schema.SummaryKindCustom:
			value := s.value
			if value.Kind() == reflect.Pointer {
				value = value.Elem()
			}
			if !isNumber(value) && value.Kind() != reflect.String && !isMoment(value) {
				problems = append(problems, fmt.Errorf("the %s column's %s summary reads a %s, which is no number, text or moment", field.Column, s.name, s.value))
			}
			summarizers = append(summarizers, s.schema())
			summaries = append(summaries, bind.Summary{Kind: s.kind, Type: value, Integer: isInteger(value), Name: s.name, Aggregate: s.aggregate, Label: bind.MessageOf(s.labelKey)})
			continue
		case schema.SummaryKindSum, schema.SummaryKindAverage:
			if !number {
				problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no number, which its %s summary needs", field.Column, field.Type, s.kind))
			}
		case schema.SummaryKindRange:
			if !number && held.Kind() != reflect.String && !isMoment(field.Type) {
				problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no number, text or moment, which its range summary needs", field.Column, field.Type))
			}
		}
		summarizers = append(summarizers, s.schema())
		summaries = append(summaries, bind.Summary{Kind: s.kind, Type: held, Integer: isInteger(held), Label: bind.MessageOf(s.labelKey)})
	}

	return summarizers, summaries, errors.Join(problems...)
}

func (s summary) schema() schema.Summarizer {
	summarizer := schema.Summarizer{Kind: s.kind}
	if s.label != "" {
		summarizer.Label = new(s.label)
	}
	if s.locale != "" {
		summarizer.Locale = new(s.locale)
	}
	if s.icons {
		summarizer.Icons = new(true)
	}
	if s.name != "" {
		summarizer.Name = new(s.name)
		if value := s.value; value.Kind() == reflect.String || value.Kind() == reflect.Pointer && value.Elem().Kind() == reflect.String {
			summarizer.Plain = new(true)
		}
	}

	return summarizer
}

// Summarize counts the records that have a value under the column, over
// the records of its page and over all the records that its search,
// filters and tab match, and in each group's row, as a TextColumn's
// summaries do. With the Count's Icons, it counts the records of each value
// apart and shows each icon with its count. The panel fails to boot when
// the column counts twice, or counts its icons while IconFunc gives each
// record its own.
func (c *IconColumn) Summarize(count *Count) *IconColumn {
	c.summaries = append(c.summaries, count.summary())

	return c
}

func (c *IconColumn) bindSummaries(field bind.Field, values []jsontext.Value) ([]schema.Summarizer, []bind.Summary, error) {
	if len(c.summaries) == 0 {
		return nil, nil, nil
	}
	var problems []error
	switch {
	case c.kind != kindField:
		problems = append(problems, fmt.Errorf("the %s column counts values that aren't a column of the model: count a column's own values", field.Column))
	case bind.IsList(field.Type):
		problems = append(problems, fmt.Errorf("the %s column holds a list, whose items a count can't tell apart", field.Column))
	case len(c.summaries) > 1:
		problems = append(problems, fmt.Errorf("the %s column summarizes its values with two count summaries: keep one", field.Column))
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	summarizers := make([]schema.Summarizer, 0, len(c.summaries))
	summaries := make([]bind.Summary, 0, len(c.summaries))
	for _, s := range c.summaries {
		problems = append(problems, s.problem)
		summary := bind.Summary{Kind: s.kind, Type: held, Label: bind.MessageOf(s.labelKey)}
		if s.icons {
			if c.cells.icon != nil {
				problems = append(problems, fmt.Errorf("the %s column counts its icons, which IconFunc gives each record: name each value's icon with Icons", field.Column))
			}
			for _, value := range values {
				decoded := reflect.New(held)
				if err := json.Unmarshal(value, decoded.Interface()); err != nil {
					problems = append(problems, fmt.Errorf("the %s column counts the icon of %s, which isn't a value of its column: %w", field.Column, value, err))
					continue
				}
				summary.Icons = append(summary.Icons, bind.CountedIcon{Value: decoded.Elem().Interface(), JSON: value})
			}
		}
		summarizers = append(summarizers, s.schema())
		summaries = append(summaries, summary)
	}

	return summarizers, summaries, errors.Join(problems...)
}

func isNumber(t reflect.Type) bool {
	_, ok := rows.KindOf(t)

	return ok
}

func isInteger(t reflect.Type) bool {
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return true
	}

	return false
}
