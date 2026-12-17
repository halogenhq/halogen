package halogen_test

import (
	"context"
	"fmt"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

// namedTopics keeps a workshop's topics, each of which needs a name, as its editor saves them.
type namedTopics struct {
	workshopTopics
	checkedFor *[]string
}

func (n namedTopics) Check(ctx context.Context, _ *workshop, topics []topic, check *form.Check) error {
	*n.checkedFor = append(*n.checkedFor, fmt.Sprintf("%d creates %t", auth.User[user](ctx).ID, check.Creates))
	var invalid validation.Errors
	for i, topic := range topics {
		if topic.Name == "" {
			invalid.Add(fmt.Sprintf("%s.%d", check.Field, i), "Name the topic.")
		}
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func TestARelatedValueChecksItsValueBesideTheFieldsRulesAsTheUserTypes(t *testing.T) {
	var checkedFor []string
	workshops := panels.NewResource[workshop]().Policy(open[workshop]()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", namedTopics{checkedFor: &checkedFor}),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", everyone).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&user{ID: 1}).WithPrecognition()
	unnamed := map[string]any{"title": "Systems", "topics": []any{map[string]any{"id": 1, "name": "Rust"}, map[string]any{"id": 2, "name": ""}}}

	editor.PostJSON("/admin/workshops", unnamed).AssertUnprocessable().AssertInvalidMessage("topics.1", "Name the topic.")
	editor.WithHeader("Precognition-Validate-Only", "title").PostJSON("/admin/workshops", unnamed).AssertSuccessfulPrecognition()
	unnamed["title"] = ""
	editor.PostJSON("/admin/workshops", unnamed).AssertUnprocessable().AssertInvalid("title").AssertValid("topics.1")
	named := map[string]any{"title": "Systems", "topics": []any{map[string]any{"id": 1, "name": "Rust"}}}
	editor.PostJSON("/admin/workshops", named).AssertSuccessfulPrecognition()
	if want := []string{"1 creates true", "1 creates true"}; fmt.Sprint(checkedFor) != fmt.Sprint(want) {
		t.Errorf("the topics are checked for %v, not %v", checkedFor, want)
	}
}
