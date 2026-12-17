package validate_test

import (
	"errors"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type meetup struct {
	Title  db.JSON[any] `json:"title"`
	Status string       `json:"status"`
}

// The status is required while the title reads Meetup.
func meetups(t *testing.T, title func(m *meetup) *form.TextInput) []bind.Input {
	t.Helper()
	probe, m := bind.NewProbe[meetup]()
	status := form.NewTextInput(&m.Status).Required().VisibleWhen(form.Field(&m.Title).Eq("Meetup"))
	bound, err := form.New(title(m), status).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}

	return bound.Inputs
}

func failures(t *testing.T, inputs []bind.Input, body string) map[string][]string {
	t.Helper()
	ctx := bind.WithContentLocales(run("").Context(), schema.FormLocales{
		Available: []schema.ContentLocale{{Code: "en", Label: "English"}, {Code: "vi", Label: "Vietnamese"}},
		Active:    "en",
	})
	_, err := validate.Input[meetup](ctx, sent(t, body), inputs)
	if err == nil {
		return nil
	}
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		t.Fatal(err)
	}
	failed := map[string][]string{}
	for _, field := range invalid.Fields {
		failed[field.Field] = field.Messages
	}

	return failed
}

func TestEachContentLocaleTakesTheFieldsRulesUnderItsName(t *testing.T) {
	inputs := meetups(t, func(m *meetup) *form.TextInput {
		return form.NewTextInput(&m.Title).Translatable().Required().MaxLength(5)
	})
	failed := failures(t, inputs, `{"title":{"vi":"Xin chào"}}`)
	if got := failed["title.en"]; len(got) != 1 || got[0] != "The title (English) field is required." {
		t.Errorf("the first locale fails with %q", got)
	}
	if got := failed["title.vi"]; len(got) != 1 || got[0] != "The title (Vietnamese) field must not be greater than 5 characters." {
		t.Errorf("another locale fails with %q", got)
	}
	if failed := failures(t, inputs, `{"title":{"en":"Hello"}}`); failed != nil {
		t.Errorf("only the first locale is required, and a save fails with %v", failed)
	}
	if failed := failures(t, inputs, `{"title":"Hello"}`); len(failed["title"]) != 1 {
		t.Errorf("a value that isn't a map of locales fails with %v", failed)
	}
}

func TestAFieldRequiresTheLocalesThatItNames(t *testing.T) {
	inputs := meetups(t, func(m *meetup) *form.TextInput {
		return form.NewTextInput(&m.Title).Translatable().RequiredLocales("en", "vi")
	})
	failed := failures(t, inputs, `{"title":{"en":"Hello"}}`)
	if len(failed) != 1 || failed["title.vi"] == nil {
		t.Errorf("a save without its Vietnamese title fails with %v", failed)
	}
}

func TestAnExpressionReadsATranslatableFieldInTheFirstLocale(t *testing.T) {
	inputs := meetups(t, func(m *meetup) *form.TextInput { return form.NewTextInput(&m.Title).Translatable() })
	if failed := failures(t, inputs, `{"title":{"en":"Meetup","vi":"Gặp mặt"}}`); failed["status"] == nil {
		t.Errorf("the status shows over the English title, and a save without it passes: %v", failed)
	}
	if failed := failures(t, inputs, `{"title":{"en":"Talk","vi":"Meetup"}}`); failed != nil {
		t.Errorf("the status hides over the English title whatever the Vietnamese one, and a save fails with %v", failed)
	}
}
