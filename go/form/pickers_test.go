package form_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

func TestATimeFallsOnItsStepsWithinItsBounds(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTimePicker(&i.SendAt).MinutesStep(30).MinTime("07:00").MaxTime("10:00"))
	}).Inputs[0]
	for at, want := range map[string]string{
		"08:30:00": "",
		"08:15:00": "The value field's minutes must be a multiple of 30.",
		"08:30:05": "The value field must be a time in whole minutes.",
		"06:30:00": "The value field must be a time after or equal to 07:00:00.",
		"10:30:00": "The value field must be a time before or equal to 10:00:00.",
	} {
		got := messages(t, input, &at)
		if want == "" && len(got) > 0 || want != "" && !slices.Contains(got, want) {
			t.Errorf("the picker answers %s with %v, not %q", at, got, want)
		}
	}
}

func TestATimeColumnStartsTheFormAsHoursMinutesAndSecondsOnEveryEngine(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTimePicker(&i.SendAt))
	}).Inputs[0]
	for stored, want := range map[string]string{
		// PostgreSQL and SQLite, then MySQL and MariaDB, whose time(6) keeps
		// the fractional seconds.
		`"18:30:00"`:        `"18:30:00"`,
		`"18:30:00.000000"`: `"18:30:00"`,
		`null`:              `null`,
	} {
		shown, err := input.Format(jsontext.Value(stored))
		if err != nil {
			t.Fatal(err)
		}
		if string(shown) != want {
			t.Errorf("the picker shows %s as %s, not %s", stored, shown, want)
		}
	}
}

func TestAPickerRefusesAStepOutOfItsUnit(t *testing.T) {
	_, err := bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateTimePicker(&i.LaunchAt).MinutesStep(60))
	})
	if err == nil || !strings.Contains(err.Error(), "minutes step is 60, which isn't from 1 to 59") {
		t.Errorf("the error is %v", err)
	}
}

func TestAWallTimeKeepsItsClockWhateverTheZone(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateTimePicker(&i.LaunchAt).WithoutTimezone())
	}).Inputs[0]
	shown, err := input.Format(jsontext.Value(`"2026-11-02T19:30:00Z"`))
	if err != nil {
		t.Fatal(err)
	}
	if string(shown) != `"2026-11-02T19:30:00"` {
		t.Errorf("the picker shows %s", shown)
	}
	column := reflect.New(reflect.TypeFor[*time.Time]()).Elem()
	if err := input.Dehydrate(reflect.ValueOf(new("2026-11-02T19:30:00")), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(*time.Time); got == nil || !got.Equal(time.Date(2026, 11, 2, 19, 30, 0, 0, time.UTC)) {
		t.Errorf("the save writes %v", got)
	}
}

func TestADateRangeTakesTwoMomentsOfOneKind(t *testing.T) {
	_, err := bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.EndsOn).Label("When"))
	})
	if err == nil || !strings.Contains(err.Error(), "different kinds of moments") {
		t.Errorf("the error is %v", err)
	}
}

func TestADateRangeIsLabelledFromItsStartUnlessLabelSaysOtherwise(t *testing.T) {
	for label, build := range map[string]func(i *issue) *form.Form{
		"Starts at": func(i *issue) *form.Form {
			return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt))
		},
		"When": func(i *issue) *form.Form {
			return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt).Label("When"))
		},
	} {
		bound := mustBindIssue(t, build)
		if got := string(bound.Schema.Components[0].Props["label"]); got != `"`+label+`"` {
			t.Errorf("the range is labelled %s, not %q", got, label)
		}
	}
}

func TestADateRangeTakesTheConditionsAndAbilitiesOfAField(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt).
			VisibleOn(schema.OperationEdit).
			RequiredWhen(form.Field(&i.LaunchAt).Filled()).
			DisabledWhen(form.Field(&i.TrackOpens).IsTrue()).
			VisibleFor(everyone).
			EditableFor(nobody), form.NewToggle(&i.TrackOpens))
	})
	rangePicker := component(t, bound, 0)
	if !reflect.DeepEqual(rangePicker["hiddenOn"], []any{"create", "view"}) {
		t.Errorf("the range is hidden on %v", rangePicker["hiddenOn"])
	}
	for i, input := range bound.Inputs[:2] {
		child, _ := rangePicker["children"].([]any)[i].(map[string]any)
		if child["requiredWhen"] == nil || child["disabledWhen"] == nil {
			t.Errorf("the %s end is %v", input.Field.Column, child)
		}
		if input.Writes(schema.OperationCreate) || !input.Writes(schema.OperationEdit) {
			t.Errorf("the %s end is written on the create page, or not on the edit page", input.Field.Column)
		}
		if input.Conditions.RequiredWhen == nil || input.Conditions.DisabledWhen == nil || input.VisibleFor == nil || input.EditableFor == nil {
			t.Errorf("the server doesn't ask what the %s end is by: %+v", input.Field.Column, input)
		}
	}
	gated := slices.ContainsFunc(bound.Adjustments, func(adjustment bind.Adjustment) bool {
		return adjustment.VisibleFor != nil && slices.Equal(adjustment.Path, []int{0})
	})
	if !gated {
		t.Error("a denied user sees an empty range")
	}
	disabled := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt).Disabled())
	})
	for _, input := range disabled.Inputs {
		if input.Writes(schema.OperationEdit) {
			t.Errorf("the disabled %s end is written", input.Field.Column)
		}
	}
}

func TestEachEndOfADateRangeTakesALabelOfItsOwn(t *testing.T) {
	labelled := func(build func(i *issue) *form.Form) []string {
		t.Helper()
		var children []struct {
			Label string `json:"label"`
		}
		if err := json.Unmarshal(mustBindIssue(t, build).Schema.Components[0].Props["children"], &children); err != nil {
			t.Fatal(err)
		}
		var labels []string
		for _, child := range children {
			labels = append(labels, child.Label)
		}
		return labels
	}
	if got := labelled(func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt).Label("Days").StartLabel("From").EndLabel("To"))
	}); !slices.Equal(got, []string{"From", "To"}) {
		t.Errorf("the ends are labelled %q", got)
	}
	if got := labelled(func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt))
	}); !slices.Equal(got, []string{"Starts at", "Launch at"}) {
		t.Errorf("the ends are named %q, not after their columns", got)
	}

	ends := langtest.Words{"From": "Từ", "To": "Đến"}
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewDateRangePicker(&i.StartsAt, &i.LaunchAt).StartLabel("From").EndLabel("To"))
	})
	adjusted, err := bind.Adjust(ends.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	var children []struct {
		Label string `json:"label"`
	}
	if err := json.Unmarshal(adjusted.Components[0].Props["children"], &children); err != nil {
		t.Fatal(err)
	}
	if len(children) != 2 || children[0].Label != "Từ" || children[1].Label != "Đến" {
		t.Errorf("the ends read %+v in vi", children)
	}
	vi := ends.In(t, "vi")
	if got := []string{bound.Inputs[0].AttributeIn(vi), bound.Inputs[1].AttributeIn(vi)}; !slices.Equal(got, []string{"từ", "đến"}) {
		t.Errorf("the validation messages name the ends %q in vi", got)
	}
}

func TestASliderRangeStaysWithinItsBoundsInOrder(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewSlider(&i.FeeRange).MinValue(0).MaxValue(500).Step(25))
	}).Inputs[0]
	for _, test := range []struct {
		value [2]float64
		want  string
	}{
		{[2]float64{100, 250}, ""},
		{[2]float64{0, 600}, "The value field must be a range within 0 and 500."},
		{[2]float64{300, 200}, "The value field's low end must not be above its high end."},
	} {
		got := messages(t, input, &test.value)
		if test.want == "" && len(got) > 0 || test.want != "" && !slices.Contains(got, test.want) {
			t.Errorf("the slider answers %v with %v, not %q", test.value, got, test.want)
		}
	}
	column := reflect.New(reflect.TypeFor[*db.JSON[[2]float64]]()).Elem()
	if err := input.Dehydrate(reflect.ValueOf(&[2]float64{100, 250}), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(*db.JSON[[2]float64]); got == nil || got.V != [2]float64{100, 250} {
		t.Errorf("the save writes %v", got)
	}
}

func TestAColorInANotationTakesThatNotationAlone(t *testing.T) {
	bound := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewColorPicker(&i.AccentColor).Format(schema.ColorFormatOKLCH))
	})
	for color, valid := range map[string]bool{"oklch(70% 0.1 200)": true, "#f97316": false, "oklch(nope)": false} {
		if got := messages(t, bound.Inputs[0], &color); (len(got) == 0) != valid {
			t.Errorf("the picker answers %q with %v", color, got)
		}
	}
}

func TestAnIconPickerTakesTheIconsThatItOffers(t *testing.T) {
	all := mustBindIssue(t, func(i *issue) *form.Form { return form.New(form.NewIconPicker(&i.Keywords)) }).Inputs[0]
	only := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewIconPicker(&i.Keywords).Only(schema.IconMic, "custom:forge-anvil"))
	}).Inputs[0]
	for icon, valid := range map[string][2]bool{
		"mic":                {true, true},
		"newspaper":          {true, false},
		"custom:forge-anvil": {false, true},
		"no-such-icon":       {false, false},
	} {
		for n, input := range []bind.Input{all, only} {
			if got := messages(t, input, &icon); (len(got) == 0) != valid[n] {
				t.Errorf("picker %d answers %q with %v", n, icon, got)
			}
		}
	}
	if _, err := bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewIconPicker(&i.Keywords).Only(schema.IconMic).Default(schema.IconNewspaper))
	}); err == nil {
		t.Error("the picker starts with an icon that it doesn't offer")
	}
}

func TestACodeEditorOnJSONWritesTheJSONThatItShows(t *testing.T) {
	input := mustBindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewCodeEditor(&i.Markup))
	}).Inputs[0]
	if got := messages(t, input, new(`{"@type":`)); len(got) == 0 {
		t.Error("the editor takes text that isn't JSON")
	}
	column := reflect.New(reflect.TypeFor[*db.JSON[jsontext.Value]]()).Elem()
	if err := input.Dehydrate(reflect.ValueOf(new(`{"@type": "Article"}`)), column); err != nil {
		t.Fatal(err)
	}
	if got := column.Interface().(*db.JSON[jsontext.Value]); got == nil || string(got.V) != `{"@type": "Article"}` {
		t.Errorf("the save writes %v", got)
	}
	shown, err := input.Format(jsontext.Value(`{"@type":"Article"}`))
	if err != nil {
		t.Fatal(err)
	}
	if string(shown) != `"{\n  \"@type\": \"Article\"\n}"` {
		t.Errorf("the editor shows %s", shown)
	}
}
