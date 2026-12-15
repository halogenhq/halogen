package halogen_test

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/table"
)

// rename saves a post's edit in place of the model's update.
func rename(context.Context, *post, db.Values) error { return nil }

func TestAnEditOfTheEditPageTakesNoSaveFunc(t *testing.T) {
	posts := func() *halogen.Resource[post, user] {
		return halogen.NewResource[post, user]().Policy(open[post]()).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
			RecordActions(action.NewEditAction().SaveFunc(rename))
	}

	if err := hooks(posts()).Boot(); err == nil || !strings.Contains(err.Error(), "hold the Edit action with a SaveFunc, which replaces the write of the modal") {
		t.Errorf("an Edit that opens the edit page boots with %v", err)
	}
	if err := hooks(posts().Simple()).Boot(); err != nil {
		t.Errorf("a simple resource's Edit with a SaveFunc boots with %v", err)
	}
	wrong := halogen.NewResource[post, user]().Policy(open[post]()).Simple().
		Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RecordActions(action.NewDeleteAction().DeleteFunc(func(context.Context, *user) error { return nil }))
	if err := hooks(wrong).Boot(); err == nil || !strings.Contains(err.Error(), "its DeleteFunc's write is of type func(context.Context, *halogen_test.user) error: the records are post") {
		t.Errorf("a DeleteFunc over another model boots with %v", err)
	}
}

func TestAResourcesURLActionOpensFromAHeaderOnNoRecord(t *testing.T) {
	pending := func() *action.ResourceURLAction[user] {
		return action.NewResourceURLAction[user]("Pending").URLFunc(func(context.Context, *user) (string, error) { return "/admin/posts", nil })
	}
	posts := func() *halogen.Resource[post, user] {
		return halogen.NewResource[post, user]().Policy(open[post]()).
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
