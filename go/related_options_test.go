package halogen_test

import (
	"context"
	"slices"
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
	ID     int64    `json:"id"`
	Title  string   `json:"title"`
	Topics []topic  `json:"topics" db:"-"`
	Levels []string `json:"levels" db:"-"`
}

type topic struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

// topicProps is what the component draws of a topic beside its label.
type topicProps struct {
	Lessons int `json:"lessons"`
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
	return []schema.SelectOption{{Value: "1", Label: "Rust", Props: topicProps{Lessons: 12}}}, nil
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
		AssertJSON([]map[string]any{{"value": "1", "label": "Rust", "props": map[string]any{"lessons": 12}}})
	client.ActingAs(&staffer{ID: 1}).GetJSON("/admin/workshops/fields/topics/options?values[]=2&values[]=9").AssertOK().
		AssertJSON([]map[string]any{{"value": "2", "label": "Go"}})
	client.ActingAs(&staffer{ID: 2}).GetJSON("/admin/workshops/fields/topics/options?search=Ru").AssertForbidden()
	client.ActingAs(&staffer{ID: 2}).GetJSON("/admin/workshops/fields/topics/options?values[]=2").AssertForbidden()
}

// searchedTopicNames are workshopTopicNames that finds one of them.
type searchedTopicNames struct{ workshopTopicNames }

func (searchedTopicNames) Search(context.Context, string) ([]schema.SelectOption, error) {
	return []schema.SelectOption{{Value: "Rust", Label: "Rust"}}, nil
}

func (searchedTopicNames) Labels(_ context.Context, keys []string) ([]schema.SelectOption, error) {
	if !slices.Contains(keys, "Rust") {
		return nil, nil
	}

	return []schema.SelectOption{{Value: "Rust", Label: "Rust"}}, nil
}

func TestATagsInputTakesATagThatItDoesntSuggestFromWhomItsAbilityAllowsAlone(t *testing.T) {
	workshops := halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedTagsInput[workshop](&w.Levels, searchedTopicNames{}).Suggestions("Go").NewTagsFor(editorsOnly),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

	editor.Get("/admin/workshops/create").AssertOK().
		AssertProp("resource.form.components.1.searchResults", true).
		AssertPropMissing("resource.form.components.1.withoutNewTags")
	writer.Get("/admin/workshops/create").AssertOK().AssertProp("resource.form.components.1.withoutNewTags", true)
	writer.GetJSON("/admin/workshops/fields/levels/options?search=Ru").AssertOK().
		AssertJSON([]map[string]any{{"value": "Rust", "label": "Rust"}})

	tags := func(tags ...string) map[string]any { return map[string]any{"title": "Systems", "levels": tags} }
	writer.WithPrecognition().PostJSON("/admin/workshops", tags("Go", "Rust")).AssertSuccessfulPrecognition()
	writer.WithPrecognition().PostJSON("/admin/workshops", tags("Go", "Zig")).AssertUnprocessable().
		AssertInvalidMessage("levels.1", "The selected levels is invalid.")
	editor.WithPrecognition().PostJSON("/admin/workshops", tags("Go", "Zig")).AssertSuccessfulPrecognition()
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

// workshopLevels keeps the levels that a workshop teaches, which a plugin's table would hold, and offers them for each
// request: only the first staffer teaches a masterclass.
type workshopLevels struct{}

func (workshopLevels) Load(_ context.Context, records []*workshop) ([][]string, error) {
	return make([][]string, len(records)), nil
}

func (workshopLevels) Save(context.Context, *workshop, []string, *form.Save) (*form.Change, error) {
	return nil, nil
}

func (workshopLevels) Options(ctx context.Context, _ *workshop) (schema.CheckboxListOptions, error) {
	options := schema.CheckboxListOptions{
		Options: []schema.SelectOption{{Value: "open", Label: "Open"}},
		OptionGroups: []schema.OptionGroup{{Label: "Hands-on", Options: []schema.SelectOption{
			{Value: "beginner", Label: "Beginner"},
			{Value: "masterclass", Label: "Masterclass", Description: new("By invitation")},
		}}},
	}
	if auth.User[staffer](ctx).ID != 1 {
		options.DisabledOptions = []string{"masterclass"}
	}

	return options, nil
}

func TestARelatedCheckboxListOffersItsOptionsForEachRequestAndKeepsTheSaveToThem(t *testing.T) {
	workshops := halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCheckboxList[workshop](&w.Levels, workshopLevels{}).Searchable(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{}).VisibleFor(editorsOnly),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", staffersOnly).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	organizer, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

	organizer.GetJSON("/admin/workshops/fields/levels/options").AssertOK().AssertJSON(map[string]any{
		"options": []map[string]any{{"value": "open", "label": "Open"}},
		"optionGroups": []map[string]any{{"label": "Hands-on", "options": []map[string]any{
			{"value": "beginner", "label": "Beginner"},
			{"value": "masterclass", "label": "Masterclass", "description": "By invitation"},
		}}},
	})
	writer.GetJSON("/admin/workshops/fields/levels/options").AssertOK().AssertJSONPath("disabledOptions", []any{"masterclass"})

	levels := func(levels ...string) map[string]any { return map[string]any{"title": "Systems", "levels": levels} }
	writer.WithPrecognition().PostJSON("/admin/workshops", levels("open", "beginner")).AssertSuccessfulPrecognition()
	writer.WithPrecognition().PostJSON("/admin/workshops", levels("masterclass")).AssertUnprocessable().
		AssertInvalidMessage("levels", "The selected levels is invalid.")
	writer.WithPrecognition().PostJSON("/admin/workshops", levels("expert")).AssertUnprocessable().AssertInvalid("levels")
	organizer.WithPrecognition().PostJSON("/admin/workshops", levels("masterclass")).AssertSuccessfulPrecognition()
}

func TestARelatedCheckboxListNeedsAValueThatOffersOptions(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(halogen.For[user]().NewResource[workshop]().
		Policy(open[workshop]()).
		Form(func(w *workshop) *form.Form {
			return form.New(form.NewRelatedCheckboxList[workshop](&w.Levels, workshopTopicNames{}))
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })))
	want := "the levels checkbox list offers the options of its related value, which offers none: implement form.RelatedOptioner"
	if !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
}

// workshopTopicNames keeps a workshop's topics by name, and offers no options.
type workshopTopicNames struct{}

func (workshopTopicNames) Load(_ context.Context, records []*workshop) ([][]string, error) {
	return make([][]string, len(records)), nil
}

func (workshopTopicNames) Save(context.Context, *workshop, []string, *form.Save) (*form.Change, error) {
	return nil, nil
}
