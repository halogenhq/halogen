package form_test

import (
	"context"
	"errors"
	"net/http/httptest"
	"reflect"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/laraveltest"
	"go.laravel.com/numeric"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// meetup is a meetup's columns that the pickers and the slider write.
type meetup struct {
	ID       int64           `json:"id"`
	StartsAt *time.Time      `json:"starts_at"`
	EndsAt   *time.Time      `json:"ends_at"`
	OpensOn  date.Date       `json:"opens_on"`
	DoorsAt  time.Time       `json:"doors_at"`
	Fee      numeric.Decimal `json:"fee"`
}

func bindMeetup(t *testing.T, build func(m *meetup) *form.Form) bind.Form {
	t.Helper()
	probe, m := bind.NewProbe[meetup]()
	bound, err := build(m).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound
}

// at returns the context of an application whose clock reads now.
func at(t *testing.T, now time.Time) context.Context {
	t.Helper()

	return laraveltest.New(t, laravel.Options{}).TravelTo(now).Context()
}

// failure returns the rule that fails on value among input's, by its name,
// with its :date, or "" when every rule passes.
func failure(ctx context.Context, input bind.Input, value any) (string, string) {
	for _, rule := range input.Rules {
		var failed *validation.Failure
		if errors.As(rule.Validate(ctx, validation.Field{Path: input.Field.Column, Value: value, Present: true}), &failed) {
			return failed.Rule, failed.Replace["date"]
		}
	}

	return "", ""
}

func TestAPickerComparesItsValueWithTodayAndNowInItsZone(t *testing.T) {
	bound := bindMeetup(t, func(m *meetup) *form.Form {
		return form.New(
			form.NewDateTimePicker(&m.StartsAt).AfterDate(form.RelativeDateNow),
			form.NewDateTimePicker(&m.OpensOn).AfterDate(form.RelativeDateToday),
			form.NewDateTimePicker(&m.DoorsAt).WithoutTimezone().BeforeDate(form.RelativeDateNow),
		)
	})
	// 18:00 UTC on the 4th is 01:00 on the 5th in Hanoi.
	now := time.Date(2026, 3, 4, 18, 0, 0, 0, time.UTC)
	ctx := at(t, now)
	hanoi, err := i18n.LoadZone("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	inHanoi := i18n.WithTimezone(ctx, hanoi)
	fifth, err := date.Parse("2026-03-05")
	if err != nil {
		t.Fatal(err)
	}
	for _, test := range []struct {
		ctx   context.Context
		input bind.Input
		value any
		rule  string
		date  string
	}{
		{ctx, bound.Inputs[0], now.Add(time.Minute), "", ""},
		{ctx, bound.Inputs[0], now.Add(-time.Minute), "after_date", "now"},
		{ctx, bound.Inputs[1], fifth, "", ""},
		{inHanoi, bound.Inputs[1], fifth, "after_date", "today"},
		{inHanoi, bound.Inputs[2], "2026-03-05T00:59:00", "", ""},
		{inHanoi, bound.Inputs[2], "2026-03-05T01:01:00", "before_date", "now"},
		{ctx, bound.Inputs[2], "2026-03-04T18:01:00", "before_date", "now"},
	} {
		if rule, date := failure(test.ctx, test.input, test.value); rule != test.rule || date != test.date {
			t.Errorf("the %s picker answers %v with %q of %q, not %q of %q", test.input.Field.Column, test.value, rule, date, test.rule, test.date)
		}
	}
}

// meetupErrors validates body against the create rules of the form that
// build returns, as a resource validates a create.
func meetupErrors(t *testing.T, build func(m *meetup) *form.Form, body string) map[string][]string {
	t.Helper()
	bound := bindMeetup(t, build)
	scratch := reflect.ValueOf(new(meetup))
	var rules []validation.FieldRules
	for _, input := range bound.Inputs {
		rules = append(rules, fieldRules{field: input.Field.In(scratch), rules: input.RulesOn(schema.OperationCreate, false), label: input.Attribute})
	}
	request := httptest.NewRequest("POST", "/meetups", strings.NewReader(body))
	request.Header.Set("Content-Type", "application/json")
	err := web.NewRequest(request).ValidateInto(scratch.Interface(), rules...)
	messages := map[string][]string{}
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		for field, list := range invalid.Fields.All() {
			messages[field] = list
		}
	} else if err != nil {
		t.Fatal(err)
	}

	return messages
}

func TestAPickerComparesItsMomentWithAnotherPickers(t *testing.T) {
	build := func(m *meetup) *form.Form {
		return form.New(form.NewDateTimePicker(&m.StartsAt), form.NewDateTimePicker(&m.EndsAt).After(&m.StartsAt))
	}
	for body, want := range map[string]map[string][]string{
		`{"starts_at": "2026-03-05T18:00:00Z", "ends_at": "2026-03-05T21:00:00Z"}`: {},
		`{"starts_at": "2026-03-05T18:00:00Z", "ends_at": "2026-03-05T18:00:00Z"}`: {
			"ends_at": {"The ends at field must be a date after starts at."},
		},
	} {
		if got := meetupErrors(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
}

func TestARangeOfNullableEndsRequiresEachWhileTheOtherIsFilled(t *testing.T) {
	build := func(m *meetup) *form.Form {
		return form.New(form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).Label("When"))
	}
	for body, want := range map[string]map[string][]string{
		`{"starts_at": null, "ends_at": null}`:                                     {},
		`{"starts_at": "2026-03-05T18:00:00Z", "ends_at": "2026-03-05T21:00:00Z"}`: {},
		`{"starts_at": "2026-03-05T18:00:00Z", "ends_at": null}`: {
			"ends_at": {"The ends at field is required when starts at is present."},
		},
		`{"starts_at": null, "ends_at": "2026-03-05T21:00:00Z"}`: {
			"starts_at": {"The starts at field is required when ends at is present."},
		},
	} {
		if got := meetupErrors(t, build, body); !equalErrors(got, want) {
			t.Errorf("%s answers %v, not %v", body, got, want)
		}
	}
	bound := bindMeetup(t, build)
	if got := component(t, bound, 0)["children"].([]any)[0].(map[string]any)["requiredWhen"]; got != nil {
		t.Errorf("the browser requires the start when %v", got)
	}
}

func TestAPickersSecondsFollowThePanelUnlessItOrItsStepsSay(t *testing.T) {
	bound := bindMeetup(t, func(m *meetup) *form.Form {
		return form.New(
			form.NewDateTimePicker(&m.StartsAt),
			form.NewDateTimePicker(&m.EndsAt).Seconds(),
			form.NewDateTimePicker(&m.DoorsAt).MinutesStep(15),
			form.NewDateRangePicker(&m.StartsAt, &m.EndsAt).Label("When").HiddenOn(schema.OperationCreate, schema.OperationEdit),
		)
	})
	withoutSeconds := bind.WithFormDefaults(context.Background(), bind.FormDefaults{WithoutSeconds: true})
	adjusted, err := bind.Adjust(withoutSeconds, bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	bound.Schema = adjusted
	ends := component(t, bound, 3)["children"].([]any)
	for i, want := range []any{true, nil, true, true, true} {
		var got any
		if i < 3 {
			got = component(t, bound, i)["withoutSeconds"]
		} else {
			got = ends[i-3].(map[string]any)["withoutSeconds"]
		}
		if got != want {
			t.Errorf("picker %d leaves out its seconds: %v, not %v", i, got, want)
		}
	}
}

func TestASliderSlidesADecimal(t *testing.T) {
	input := bindMeetup(t, func(m *meetup) *form.Form {
		return form.New(form.NewSlider(&m.Fee).MinValue(0).MaxValue(50).Step(0.5))
	}).Inputs[0]
	for value, want := range map[string]string{"12.5": "", "50.5": "between"} {
		decimal, err := numeric.Parse(value)
		if err != nil {
			t.Fatal(err)
		}
		if rule, _ := failure(context.Background(), input, decimal); rule != want {
			t.Errorf("the slider answers %s with %q, not %q", value, rule, want)
		}
	}
}
