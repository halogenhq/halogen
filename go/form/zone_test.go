package form_test

import (
	"context"
	"testing"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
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
	rules := bound.Inputs[0].RulesOn(halogen.OperationCreate, false)
	bounds := rules[len(rules)-2:]
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	inHanoi := i18n.WithTimezone(context.Background(), hanoi)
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
