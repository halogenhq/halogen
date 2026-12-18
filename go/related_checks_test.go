package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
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
	*n.checkedFor = append(*n.checkedFor, fmt.Sprintf("%d creates %t", auth.User[staffer](ctx).ID, check.Creates))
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
	workshops := halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
		Form(func(w *workshop) *form.Form {
			return form.New(
				form.NewTextInput(&w.Title).Required(),
				form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", namedTopics{checkedFor: &checkedFor}),
			)
		}).
		Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) })
	panel := halogen.NewPanel("admin", staffersOnly).
		Renderer(halogentest.NewFixtureRenderer()).
		AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
		Resources(workshops)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1}).WithPrecognition()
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

func TestACopyLeavesOutARelatedValueThatItsFormKeeps(t *testing.T) {
	workshops := func(fields func(w *workshop) []form.Component) *halogen.Resource[workshop, staffer] {
		return halogen.For[staffer]().NewResource[workshop]().Policy(workshopPolicy()).
			Form(func(w *workshop) *form.Form { return form.New(fields(w)...) }).
			Table(func(w *workshop) *table.Table { return table.New(table.NewTextColumn(&w.Title)) }).
			RecordActions(action.NewReplicateAction().ExcludedAttributes(func(w *workshop) []any { return []any{&w.Topics} }))
	}
	check := func(resource *halogen.Resource[workshop, staffer]) error {
		return halogen.NewPanel("admin", staffersOnly).
			Renderer(halogentest.NewFixtureRenderer()).
			AssetModules(testModule(halogen.CustomElements{}).Components("TopicsInput")).
			Resources(resource).
			Check()
	}

	keeps := workshops(func(w *workshop) []form.Component {
		return []form.Component{form.NewTextInput(&w.Title).Required(), form.NewRelatedCustomField[workshop](&w.Topics, "TopicsInput", workshopTopics{})}
	})
	if err := check(keeps); err != nil {
		t.Errorf("a copy without the form's topics stops the boot: %v", err)
	}
	lacks := workshops(func(w *workshop) []form.Component { return []form.Component{form.NewTextInput(&w.Title).Required()} })
	want := "whose ExcludedAttributes leaves the related value topics out of its copies, but no field of the form keeps one under that name"
	if err := check(lacks); err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a copy without topics that the form doesn't keep boots with %v", err)
	}
}
