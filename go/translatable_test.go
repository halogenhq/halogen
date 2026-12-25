package halogen_test

import (
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type meetup struct {
	ID      int64        `json:"id"`
	Title   db.JSON[any] `json:"title"`
	Summary string       `json:"summary"`
}

func meetups(title func(m *meetup) form.Component) *halogen.Resource[meetup, user] {
	return panels.NewResource[meetup]().
		Policy(open[meetup]()).
		Form(func(m *meetup) *form.Form { return form.New(title(m)) }).
		Table(func(m *meetup) *table.Table { return table.New(table.NewTextColumn(&m.Summary)) })
}

func TestATranslatableFieldNeedsContentLocalesADriverAndAJSONColumn(t *testing.T) {
	translatable := meetups(func(m *meetup) form.Component {
		return form.NewTextInput(&m.Title).Translatable().RequiredLocales("fr")
	})
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(translatable))
	for _, want := range []string{
		"the admin panel's meetups resource's title field is Translatable, and the panel names no content locale",
		"the admin panel's meetups resource's title field requires a value in fr, which isn't one of the panel's content locales",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot says %q, without %q", message, want)
		}
	}

	panel := halogen.NewPanel("admin", everyone).ContentLocale("en", "English").ContentLocale("en", "").Resources(translatable)
	message = boot(t, panel)
	for _, want := range []string{
		"has no translation driver",
		"names the content locale en twice",
		"the admin panel's content locale en has no label",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot says %q, without %q", message, want)
		}
	}

	driver := halogentest.NewFakeTranslations().Translates(func(p *post) []any { return []any{&p.Title} })
	message = boot(t, halogen.NewPanel("admin", everyone).ContentLocale("en", "English").TranslationDriver(driver).Resources(translatable))
	if !strings.Contains(message, "the panel's translation driver doesn't translate the column") {
		t.Errorf("the boot says %q", message)
	}
}

func TestATextFieldOverJSONIsTranslatableAndATranslatableOneWritesJSON(t *testing.T) {
	for want, field := range map[string]func(m *meetup) form.Component{
		"the title field writes text to a JSON column, which keeps a value for each content locale: add Translatable": func(m *meetup) form.Component {
			return form.NewTextInput(&m.Title)
		},
		"the summary field is Translatable, which keeps a value for each content locale in a JSON column": func(m *meetup) form.Component {
			return form.NewTextarea(&m.Summary).Translatable()
		},
		"the title field is Translatable, and Unique can't compare a value across its locales": func(m *meetup) form.Component {
			return form.NewTextInput(&m.Title).Translatable().Unique()
		},
	} {
		if message := boot(t, halogen.NewPanel("admin", everyone).Resources(meetups(field))); !strings.Contains(message, want) {
			t.Errorf("the boot says %q, without %q", message, want)
		}
	}
}
