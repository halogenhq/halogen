package form_test

import (
	"context"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

func TestAPickerWithoutAZoneBoundsItsDaysInTheRequestsZone(t *testing.T) {
	first, err := date.Parse("2026-03-05")
	if err != nil {
		t.Fatal(err)
	}
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewDateTimePicker(&s.PublishedAt).MinDate(first).MaxDate(first))
	})
	if err != nil {
		t.Fatal(err)
	}
	rules := bound.Inputs[0].RulesOn(schema.OperationCreate, false)
	bounds := rules[len(rules)-2:]
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	inHanoi := localize.WithTimezone(context.Background(), hanoi)
	passes := func(ctx context.Context, instant time.Time) bool {
		for _, bound := range bounds {
			if bound.Validate(ctx, validation.Field{Path: "published_at", Value: instant, Present: true}) != nil {
				return false
			}
		}
		return true
	}

	// 18:00 UTC on the 4th is 01:00 on the 5th in Hanoi, and 18:00 UTC on
	// the 5th is the 6th there.
	early, late := time.Date(2026, 3, 4, 18, 0, 0, 0, time.UTC), time.Date(2026, 3, 5, 18, 0, 0, 0, time.UTC)
	if !passes(inHanoi, early) || passes(inHanoi, late) {
		t.Error("the bounds aren't Hanoi's days")
	}
	if passes(context.Background(), early) || !passes(context.Background(), late) {
		t.Error("outside a request, the bounds aren't UTC's days")
	}
}

func TestAPickerWithoutAZoneChecksItsDisabledDaysAndStepsInTheRequestsZone(t *testing.T) {
	fifth, err := date.Parse("2026-03-05")
	if err != nil {
		t.Fatal(err)
	}
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	newYork, err := i18n.LoadZone("America/New_York")
	if err != nil {
		t.Fatal(err)
	}
	kolkata, err := i18n.LoadZone("Asia/Kolkata")
	if err != nil {
		t.Fatal(err)
	}
	passes := func(ctx context.Context, configure func(*form.DateTimePicker) *form.DateTimePicker, instant time.Time) bool {
		t.Helper()
		bound, err := bindForm(t, func(s *story) *form.Form { return form.New(configure(form.NewDateTimePicker(&s.PublishedAt))) })
		if err != nil {
			t.Fatal(err)
		}
		for _, rule := range bound.Inputs[0].RulesOn(schema.OperationCreate, false) {
			if rule.Validate(ctx, validation.Field{Path: "published_at", Value: instant, Present: true}) != nil {
				return false
			}
		}
		return true
	}
	inHanoi, inNewYork := localize.WithTimezone(context.Background(), hanoi), localize.WithTimezone(context.Background(), newYork)
	inKolkata := localize.WithTimezone(context.Background(), kolkata)
	disabled := func(picker *form.DateTimePicker) *form.DateTimePicker { return picker.DisabledDates(fifth) }
	stepped := func(picker *form.DateTimePicker) *form.DateTimePicker { return picker.MinutesStep(45) }
	dateOnly := func(picker *form.DateTimePicker) *form.DateTimePicker {
		return picker.DisabledDates(fifth).WithoutTime()
	}

	// 18:00 UTC on the 4th is 01:00 on the 5th in Hanoi, and 18:00 UTC on
	// the 5th is the 6th there.
	early, late := time.Date(2026, 3, 4, 18, 0, 0, 0, time.UTC), time.Date(2026, 3, 5, 18, 0, 0, 0, time.UTC)
	if passes(inHanoi, disabled, early) || !passes(inHanoi, disabled, late) {
		t.Error("the disabled day isn't Hanoi's")
	}
	if !passes(context.Background(), disabled, early) || passes(context.Background(), disabled, late) {
		t.Error("outside a request, the disabled day isn't UTC's")
	}
	// 18:00 UTC is 23:30 in Kolkata.
	if passes(inKolkata, stepped, early) || !passes(inKolkata, stepped, early.Add(30*time.Minute)) {
		t.Error("the minutes' step isn't on Kolkata's clock")
	}
	// A date that a picker without its time writes is midnight UTC, the
	// evening before in New York.
	if passes(inNewYork, dateOnly, time.Date(2026, 3, 5, 0, 0, 0, 0, time.UTC)) {
		t.Error("a date's disabled day shifts with the request's time zone")
	}
}
