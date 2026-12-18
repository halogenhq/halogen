package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type workshop struct {
	ID     int64   `json:"id"`
	Title  string  `json:"title"`
	Topics []topic `json:"topics" db:"-"`
}

type topic struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

// workshopTopics keeps a workshop's topics, which a plugin's table would hold.
type workshopTopics struct{}

func (workshopTopics) Load(_ context.Context, records []*workshop) ([][]topic, error) {
	return make([][]topic, len(records)), nil
}

func (workshopTopics) Save(context.Context, *workshop, []topic, *form.Save) (*form.Change, error) {
	return nil, nil
}

func (workshopTopics) Search(context.Context, string) ([]schema.SelectOption, error) {
	return []schema.SelectOption{{Value: "1", Label: "Rust"}}, nil
}

func (workshopTopics) Labels(_ context.Context, keys []string) ([]schema.SelectOption, error) {
	var labelled []schema.SelectOption
	for _, key := range keys {
		if key == "2" {
			labelled = append(labelled, schema.SelectOption{Value: key, Label: "Go"})
		}
	}
	return labelled, nil
}

func workshopPolicy() halogen.Policy[workshop, staffer] {
	each := func(*workshop) auth.Ability[staffer] { return staffersOnly() }

	return halogen.Policy[workshop, staffer]{ViewAny: staffersOnly, Create: staffersOnly, Update: each, Delete: each}
}

// The first staffer picks a workshop's topics.
func TestARelatedFieldSearchesItsOptionsForAUserWhoSeesItAlone(t *testing.T) {
	workshops := halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{}).VisibleFor(editorsOnly),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", staffersOnly).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	client.ActingAs(&staffer{ID: 1}).GetJSON("/admin/workshops/fields/topics/options?search=Ru").AssertOK().
		AssertJSON([]map[string]any{{"value": "1", "label": "Rust"}})
	client.ActingAs(&staffer{ID: 1}).GetJSON("/admin/workshops/fields/topics/options?values[]=2&values[]=9").AssertOK().
		AssertJSON([]map[string]any{{"value": "2", "label": "Go"}})
	client.ActingAs(&staffer{ID: 2}).GetJSON("/admin/workshops/fields/topics/options?search=Ru").AssertForbidden()
	client.ActingAs(&staffer{ID: 2}).GetJSON("/admin/workshops/fields/topics/options?values[]=2").AssertForbidden()
}

type listedWorkshops struct{}

func (listedWorkshops) Capabilities() halogen.SourceCapabilities { return halogen.SourceCapabilities{} }

func (listedWorkshops) Records(context.Context, halogen.SourceQuery, *user) (halogen.SourcePage[workshop], error) {
	return halogen.SourcePage[workshop]{}, nil
}

func TestAStoreResourceRefusesARelatedField(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(halogen.NewStoreResource[workshop, user](listedWorkshops{}, func(w *workshop) *string { return &w.Title }).
		Policy(halogen.Policy[workshop, user]{ViewAny: func() auth.Ability[user] { return everyone() }}).
		WithoutCreatePage().WithoutViewPage().
		Form(func(w *workshop) *form.Form {
			return form.New(form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{}))
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })))
	want := "its store writes the record alone, not the related value of its topics field"
	if !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}
