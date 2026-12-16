package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

func postTitles(p *post) *table.Table {
	return table.New(table.NewTextColumn(&p.Title))
}

type postInput struct {
	Notify bool   `json:"notify"`
	Cover  string `json:"cover"`
	// Title has the name of the post's column.
	Title string `json:"title"`
}

func TestAnExtraInputStoresNothingOfTheRecord(t *testing.T) {
	with := func(fields func(p *post, in *postInput) []form.Component) error {
		return hooks(panels.NewResource[post]().Policy(open[post]()).
			FormWithExtra(func(p *post, in *postInput) *form.Form { return form.New(fields(p, in)...) }).
			Table(postTitles)).Boot()
	}
	if err := with(func(p *post, in *postInput) []form.Component {
		return []form.Component{form.NewTextInput(&p.Title), form.NewToggle(&in.Notify).VisibleWhen(form.Field(&p.Title).Filled())}
	}); err != nil {
		t.Errorf("a form with an extra input boots with %v", err)
	}

	for problem, fields := range map[string]func(p *post, in *postInput) []form.Component{
		"the extra input's title field has the name of a column of halogen_test.post": func(_ *post, in *postInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Title)}
		},
		"the extra input's cover field can't be unique": func(_ *post, in *postInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Cover).Unique()}
		},
		"the extra input's cover field takes files": func(_ *post, in *postInput) []form.Component {
			return []form.Component{form.NewFileUpload(&in.Cover)}
		},
	} {
		if err := with(fields); err == nil || !strings.Contains(err.Error(), problem) {
			t.Errorf("want %q, got %v", problem, err)
		}
	}

	if err := hooks(panels.NewResource[post]().Policy(open[post]()).
		FormWithExtra(func(p *post, _ *bool) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(postTitles)).Boot(); err == nil ||
		!strings.Contains(err.Error(), "its extra input is a bool: take a struct") {
		t.Errorf("an extra input that is no struct boots with %v", err)
	}
}

func TestAFormWithoutAnExtraInputRefusesAPointerElsewhere(t *testing.T) {
	var in postInput
	resource := panels.NewResource[post]().Policy(open[post]()).
		FormWithExtra(func(p *post, _ *postInput) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Form(func(*post) *form.Form { return form.New(form.NewToggle(&in.Notify)) })
	if err := hooks(resource).Boot(); err == nil {
		t.Error("a field of no probe boots")
	}

	defer func() {
		if recovered, _ := recover().(string); !strings.Contains(recovered, "call form.Extra[halogen_test.postInput] in a create, save or fill hook") {
			t.Errorf("Extra outside a hook says %q", recovered)
		}
	}()
	form.Extra[postInput](t.Context())
}
