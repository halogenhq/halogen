package halogen_test

import (
	"context"
	"errors"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

func rename(context.Context, *post, db.Values) error { return nil }

func TestAnEditOfTheEditPageTakesNoSaveFunc(t *testing.T) {
	posts := func() *halogen.Resource[post, user] {
		return panels.NewResource[post]().Policy(open[post]()).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
			RecordActions(action.NewEditAction().SaveFunc(rename))
	}

	if err := hooks(posts()).Boot(); err == nil || !strings.Contains(err.Error(), "hold the Edit action with a SaveFunc, which replaces the write of the modal") {
		t.Errorf("an Edit that opens the edit page boots with %v", err)
	}
	if err := hooks(posts().Simple()).Boot(); err != nil {
		t.Errorf("a simple resource's Edit with a SaveFunc boots with %v", err)
	}
	wrong := panels.NewResource[post]().Policy(open[post]()).Simple().
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewDeleteAction().DeleteFunc(func(context.Context, *user) error { return nil }))
	if err := hooks(wrong).Boot(); err == nil || !strings.Contains(err.Error(), "its DeleteFunc's write is of type func(context.Context, *halogen_test.user) error: the records are post") {
		t.Errorf("a DeleteFunc over another model boots with %v", err)
	}
}

type retiring struct{ as string }

func (r retiring) retire(context.Context, *post) error { return nil }

func retire(context.Context, *post) error { return nil }

func TestDeletesThatShareAURLWriteAlike(t *testing.T) {
	type items = []action.Item
	plain := func() *action.DeleteAction { return action.NewDeleteAction() }
	with := func(write func(context.Context, *post) error) *action.DeleteAction {
		return action.NewDeleteAction().DeleteFunc(write)
	}
	closure := func(as string) func(context.Context, *post) error {
		return func(context.Context, *post) error { return errors.New(as) }
	}
	one, method := closure("one"), retiring{"one"}.retire
	posts := func(row, edit, view items) *halogen.Resource[post, user] {
		resource := panels.NewResource[post]().Policy(open[post]()).
			Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
			RecordActions(row...).ViewHeaderActions(view...)
		if edit != nil {
			resource.EditHeaderActions(edit...)
		}
		return resource
	}
	const refused = "its Delete actions share one URL, and their DeleteFunc differs"

	for name, resource := range map[string]*halogen.Resource[post, user]{
		"a header's own":                 posts(items{plain()}, items{with(retire)}, nil),
		"a group's beside a plain one":   posts(items{action.NewActionGroup(with(retire))}, items{plain()}, nil),
		"a row's beside the default":     posts(items{with(retire)}, nil, nil),
		"a View page's beside an edit's": posts(nil, items{plain()}, items{with(retire)}),
		"one closure over two values":    posts(items{with(closure("one"))}, items{with(closure("two"))}, nil),
		"one method over two receivers":  posts(items{with(retiring{"one"}.retire)}, items{with(retiring{"two"}.retire)}, nil),
	} {
		if err := hooks(resource).Boot(); err == nil || !strings.Contains(err.Error(), refused) {
			t.Errorf("%s boots with %v", name, err)
		}
	}
	for name, resource := range map[string]*halogen.Resource[post, user]{
		"one function":                 posts(items{with(retire)}, items{with(retire)}, items{with(retire)}),
		"one closure":                  posts(items{with(one)}, items{with(one)}, nil),
		"one method value":             posts(items{with(method)}, items{with(method)}, nil),
		"plain ones":                   posts(items{plain()}, items{plain()}, nil),
		"a row's alone":                posts(items{with(retire)}, items{}, nil),
		"a row's and no edit page":     posts(items{with(retire)}, nil, nil).WithoutEditPage(),
		"a row's in a simple resource": posts(items{with(retire)}, nil, nil).Simple(),
	} {
		if err := hooks(resource).Boot(); err != nil && strings.Contains(err.Error(), refused) {
			t.Errorf("%s boots with %v", name, err)
		}
	}
}

func TestAResourcesURLActionOpensFromAHeaderOnNoRecord(t *testing.T) {
	pending := func() *action.ResourceURLAction {
		return action.NewResourceURLAction("Pending").URLFunc(func(context.Context, *user) (string, error) { return "/admin/posts", nil })
	}
	posts := func() *halogen.Resource[post, user] {
		return panels.NewResource[post]().Policy(open[post]()).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })
	}

	if err := hooks(posts().IndexHeaderActions(pending())).Boot(); err != nil {
		t.Errorf("the list's header with a resource's URL action boots with %v", err)
	}
	if err := hooks(posts().RecordActions(pending())).Boot(); err == nil || !strings.Contains(err.Error(), "which opens a URL for the user on no record: show it in IndexHeaderActions or CreateHeaderActions") {
		t.Errorf("the rows with a resource's URL action boot with %v", err)
	}
	opens := action.NewURLAction[post]("Open").URLFunc(func(context.Context, *post) (string, error) { return "/", nil })
	if err := hooks(posts().IndexHeaderActions(opens)).Boot(); err == nil || !strings.Contains(err.Error(), "which opens a URL of a record") {
		t.Errorf("the list's header with a record's URL action boots with %v", err)
	}
}
