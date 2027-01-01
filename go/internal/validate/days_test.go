package validate_test

import (
	"errors"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type booking struct {
	StartsAt *time.Time `json:"starts_at"`
	ClosesAt *time.Time `json:"closes_at"`
}

func TestPickersWithoutATimeCompareTheirDays(t *testing.T) {
	picks := func(rule func(starts *form.DateTimePicker, b *booking) *form.DateTimePicker) func(b *booking) *form.Form {
		return func(b *booking) *form.Form {
			return form.New(rule(form.NewDatePicker(&b.StartsAt), b), form.NewDatePicker(&b.ClosesAt))
		}
	}
	after := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.After(&b.ClosesAt) })
	afterOrEqual := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.AfterOrEqual(&b.ClosesAt) })
	before := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.Before(&b.ClosesAt) })
	beforeOrEqual := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.BeforeOrEqual(&b.ClosesAt) })
	same := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.Same(&b.ClosesAt) })
	different := picks(func(d *form.DateTimePicker, b *booking) *form.DateTimePicker { return d.Different(&b.ClosesAt) })
	spans := func(b *booking) *form.Form {
		return form.New(form.NewDateRangePicker(&b.StartsAt, &b.ClosesAt).WithoutTime())
	}
	timed := func(b *booking) *form.Form {
		return form.New(form.NewDatePicker(&b.StartsAt).Before(&b.ClosesAt), form.NewDateTimePicker(&b.ClosesAt))
	}

	// The record keeps 16:05 behind the day that nobody picked anew.
	const stored = "2026-03-20T16:05:00Z"
	for name, test := range map[string]struct {
		form           func(b *booking) *form.Form
		starts, closes string
		refused        string
	}{
		"after or equal, the day itself":       {afterOrEqual, "2026-03-20", stored, ""},
		"after or equal, the day before":       {afterOrEqual, "2026-03-19", stored, "starts_at"},
		"after, later on the day":              {after, "2026-03-20T18:00:00Z", stored, "starts_at"},
		"after, the next day":                  {after, "2026-03-21", stored, ""},
		"before, the day itself":               {before, "2026-03-20", stored, "starts_at"},
		"before, the day before":               {before, "2026-03-19", stored, ""},
		"before or equal, later on the day":    {beforeOrEqual, "2026-03-20T18:00:00Z", stored, ""},
		"before or equal, the next day":        {beforeOrEqual, "2026-03-21", stored, "starts_at"},
		"same, the day itself":                 {same, "2026-03-20", stored, ""},
		"same, the next day":                   {same, "2026-03-21", stored, "starts_at"},
		"different, the day itself":            {different, "2026-03-20", stored, "starts_at"},
		"different, the next day":              {different, "2026-03-21", stored, ""},
		"a range that ends on its first day":   {spans, stored, "2026-03-20", ""},
		"a range that ends before it starts":   {spans, stored, "2026-03-19", "closes_at"},
		"a day beside a field that has a time": {timed, "2026-03-20", stored, ""},
	} {
		t.Run(name, func(t *testing.T) {
			probe, b := bind.NewProbe[booking]()
			bound, err := test.form(b).BindForm(probe)
			if err != nil {
				t.Fatal(err)
			}
			_, err = modal[booking](run("").Context(), sent(t, `{"starts_at":"`+test.starts+`","closes_at":"`+test.closes+`"}`), bound.Inputs)
			refused := ""
			if invalid, ok := errors.AsType[*web.InputError](err); ok {
				refused = invalid.Fields[0].Field
			} else if err != nil {
				t.Fatal(err)
			}
			if refused != test.refused {
				t.Errorf("%s with %s: %q is refused, not %q: %v", test.starts, test.closes, refused, test.refused, err)
			}
		})
	}
}

type shift struct {
	Starts db.JSON[[]spell] `json:"starts"`
}

type spell struct {
	From *time.Time `json:"from"`
}

func TestAPickedDayIsWrittenAsItsMidnight(t *testing.T) {
	probe, b := bind.NewProbe[booking]()
	bound, err := form.New(form.NewDatePicker(&b.StartsAt), form.NewDatePicker(&b.ClosesAt).WithoutTimezone()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	midnight := time.Date(2026, 3, 20, 0, 0, 0, 0, time.UTC)
	written, err := modal[booking](run("").Context(), sent(t, `{"starts_at":"2026-03-20","closes_at":"2026-03-20"}`), bound.Inputs)
	if err != nil {
		t.Fatal(err)
	}
	if !written.StartsAt.Equal(midnight) || !written.ClosesAt.Equal(midnight) {
		t.Errorf("the form writes %v and %v, not %v", written.StartsAt, written.ClosesAt, midnight)
	}
}

func TestADistinctPickerWithoutATimeComparesItsDays(t *testing.T) {
	probe, s := bind.NewProbe[shift]()
	bound, err := form.New(form.NewRepeater(&s.Starts).Schema(func(s *spell) []form.Component {
		return []form.Component{form.NewDatePicker(&s.From).Distinct()}
	})).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	_, err = modal[shift](run("").Context(), sent(t, `{"starts":[{"from":"2026-03-20T16:05:00Z"},{"from":"2026-03-20"}]}`), bound.Inputs)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || invalid.Fields[0].Field != "starts.1.from" {
		t.Errorf("the second item of a day comes to %v", err)
	}
}
