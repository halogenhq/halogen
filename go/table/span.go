package table

import (
	"fmt"
	"reflect"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The columns that place a record in time on a calendar or a planner, and how it shows there.
type span struct {
	site              callsite.Site
	layout            string
	start, end, title any
	color             schema.Color
	colorOf           func(record any) schema.Color
	colorModel        reflect.Type
	withoutMoves      bool
}

func (s *span) colorBy[M any](color func(record *M) schema.Color) {
	s.colorModel = reflect.TypeFor[M]()
	s.colorOf = func(record any) schema.Color { return color(rows.As[M](record)) }
}

func (s *span) bind(probe *bind.Probe) (bound bind.Span, title string, err error) {
	start, days, err := s.moment(probe, s.start)
	if err != nil {
		return bound, "", err
	}
	if s.colorOf != nil && s.colorModel != probe.Type() {
		return bound, "", fmt.Errorf("its %s's ColorFunc reads a *%s, but the table lists %s: write it over *%s", s.layout, s.colorModel.Name(), probe.Model(), probe.Model())
	}
	bound = bind.Span{Start: start.Column, Days: days, Color: s.colorOf, Editable: map[string]bind.Editable{}}
	if !s.withoutMoves {
		bound.Editable[start.Column] = bind.Editable{Label: start.Label()}
	}
	if s.end != nil {
		end, endDays, err := s.moment(probe, s.end)
		if err != nil {
			return bound, "", err
		}
		if endDays != days {
			return bound, "", fmt.Errorf("its %s starts a record at %s and ends it at %s, one a date and the other an instant: give it two of a kind", s.layout, start.Column, end.Column)
		}
		bound.End = end.Column
		if !s.withoutMoves {
			bound.Editable[end.Column] = bind.Editable{Label: end.Label()}
		}
	}
	if s.title != nil {
		named, err := probe.Resolve(s.title)
		if err != nil {
			return bound, "", fmt.Errorf("its %s's title: %w", s.layout, err)
		}
		title = named.Column
	}

	return bound, title, nil
}

func (s *span) moment(probe *bind.Probe, ptr any) (field bind.Field, days bool, err error) {
	if field, err = probe.Resolve(ptr); err != nil {
		return field, false, fmt.Errorf("its %s: %w", s.layout, err)
	}
	held := field.Type
	if held.Kind() == reflect.Pointer {
		held = held.Elem()
	}
	days = held == reflect.TypeFor[date.Date]()
	if !days && held != reflect.TypeFor[time.Time]() {
		return field, false, fmt.Errorf("its %s reads the %s column, whose type %s is neither a time.Time nor a date.Date", s.layout, field.Column, field.Type)
	}

	return field, days, nil
}

func onlyTrue(on bool) *bool {
	if !on {
		return nil
	}

	return &on
}
