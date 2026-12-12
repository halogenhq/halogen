package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

type preferences struct {
	Theme string `json:"theme"`
}

func TestAPageTakesNoSlugOfAResourceOrOfThePanelsOwn(t *testing.T) {
	tags := halogen.NewResource[tag, user]().
		Policy(open[tag]()).
		Slug("tags").
		Table(func(p *tag) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
	page := func(title string) *halogen.Page[preferences, user] {
		return halogen.NewPage[preferences, user](title, everyone).
			Form(func(p *preferences) *form.Form { return form.New(form.NewTextInput(&p.Theme)) })
	}

	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(tags).
		Pages(page("Tags"), page("Password"), page("Preferences"), page("Preferences")))
	for _, slug := range []string{"tags", "password", "preferences"} {
		if !strings.Contains(message, "the "+slug+" page's slug is taken") {
			t.Errorf("the boot doesn't refuse the %s page: %s", slug, message)
		}
	}
}

func TestAPageNeedsATitleAndAnAbility(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).
		Renderer(halogentest.NewFixtureRenderer()).
		Pages(halogen.NewPage[preferences, user]("", everyone), halogen.NewPage[preferences, user]("Preferences", nil)))
	if !strings.Contains(message, "a schema page has no title") || !strings.Contains(message, "the preferences page has no access ability") {
		t.Errorf("the boot fails with %s", message)
	}
}
