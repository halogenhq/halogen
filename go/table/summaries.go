package table

import (
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Summarizer is a summary of a TextColumn's values, which the list shows
// under the column over the records of its page and over all the records
// that its search, filters and tab match: a Sum, an Average, a Count or a
// Range.
type Summarizer interface {
	summary() summary
}

// summary is what a Summarizer keeps: what it computes, and its label and
// locale.
type summary struct {
	kind     schema.SummaryKind
	label    string
	labelKey *i18n.Label
	locale   string
	problem  error
}

// summarizer is what every summary shares, over the summary type S, which
// each setter returns.
type summarizer[S any] struct {
	self S
	s    summary
}

// Label heads the summary's value with label, words or a catalog's label,
// rather than its kind's word.
func (s *summarizer[S]) Label[T i18n.Words](label T) S {
	s.s.label, s.s.labelKey = i18n.WordsOf(label)

	return s.self
}

// Locale writes the summary's value in the BCP 47 locale locale, such as
// vi-VN, rather than in the column's or the panel's. The panel fails to
// boot when locale isn't a BCP 47 language tag.
func (s *summarizer[S]) Locale(locale string) S {
	if err := i18n.CheckTag(locale); err != nil {
		s.s.problem = fmt.Errorf("the locale of the %s summary: %w", s.s.kind, err)
	}
	s.s.locale = locale

	return s.self
}

func (s *summarizer[S]) summary() summary {
	return s.s
}

// Sum is the sum of a number column's values, 0 without any.
type Sum struct{ summarizer[*Sum] }

// NewSum returns the sum of the column's values.
func NewSum() *Sum {
	s := &Sum{}
	s.self, s.s.kind = s, schema.SummaryKindSum

	return s
}

// Average is the average of a number column's values that aren't empty.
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

// Range is the smallest and the largest value of a column of numbers, text
// or moments.
type Range struct{ summarizer[*Range] }

// NewRange returns the smallest and the largest of the column's values.
func NewRange() *Range {
	s := &Range{}
	s.self, s.s.kind = s, schema.SummaryKindRange

	return s
}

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

// bindSummaries returns the column's summaries over field, a column of the
// model, for the table's schema and for the list that computes them.
func (c *TextColumn) bindSummaries(field bind.Field) ([]schema.Summarizer, []bind.Summary, error) {
	if len(c.summaries) == 0 {
		return nil, nil, nil
	}
	if c.kind != kindField {
		return nil, nil, fmt.Errorf("the %s column summarizes values that aren't a column of the model: summarize a column's own values", field.Column)
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	var problems []error
	seen := map[schema.SummaryKind]bool{}
	summarizers := make([]schema.Summarizer, 0, len(c.summaries))
	summaries := make([]bind.Summary, 0, len(c.summaries))
	for _, s := range c.summaries {
		problems = append(problems, s.problem)
		if seen[s.kind] {
			problems = append(problems, fmt.Errorf("the %s column summarizes its values with two %s summaries: keep one", field.Column, s.kind))
		}
		seen[s.kind] = true
		number := isNumber(held)
		switch s.kind {
		case schema.SummaryKindSum, schema.SummaryKindAverage:
			if !number {
				problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no number, which its %s summary needs", field.Column, field.Type, s.kind))
			}
		case schema.SummaryKindRange:
			if !number && held.Kind() != reflect.String && !isMoment(field.Type) {
				problems = append(problems, fmt.Errorf("the %s column, whose type is %s, holds no number, text or moment, which its range summary needs", field.Column, field.Type))
			}
		}
		summarizer := schema.Summarizer{Kind: s.kind}
		if s.label != "" {
			summarizer.Label = new(s.label)
		}
		if s.locale != "" {
			summarizer.Locale = new(s.locale)
		}
		summarizers = append(summarizers, summarizer)
		summaries = append(summaries, bind.Summary{Kind: s.kind, Type: held, Integer: isInteger(held), Label: bind.MessageOf(s.labelKey)})
	}

	return summarizers, summaries, errors.Join(problems...)
}

// isNumber reports whether t holds an integer or a float.
func isNumber(t reflect.Type) bool {
	return isInteger(t) || t.Kind() == reflect.Float32 || t.Kind() == reflect.Float64
}

// isInteger reports whether t holds an integer.
func isInteger(t reflect.Type) bool {
	switch t.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return true
	}

	return false
}
