package comments

import (
	"context"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/tests"
)

// closeThread runs on the post whose comments a manager lists, for an editor-in-chief alone.
type closeThread struct{}

func (closeThread) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Close the thread")
}

func (closeThread) Authorize(_ context.Context, user *models.User, _ *models.Post) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

func (closeThread) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Closed"), model.Update(ctx, post, db.Values{"title": "Closed"})
}

type sweepThread struct{}

func (sweepThread) Authorize(context.Context, *models.User) error { return nil }

func (sweepThread) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (sweepThread) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return nil, nil
}

func TestAManagersHeaderRunsTheOwnersActions(t *testing.T) {
	titles := func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	names := func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).Table(titles).
		Scope(func(query *model.Builder[models.Post]) *model.Builder[models.Post] { return query.Where("id", "!=", 1) }).
		RelationManagers(panels.NewRelationManager(func(p *models.Post) *[]models.Comment { return &p.Comments }).Table(names).
			HeaderActions(
				action.NewCreateAction(),
				action.NewRecordAction(closeThread{}),
				action.NewURLAction[models.Post]("Read").URLFunc(func(_ context.Context, p *models.Post) (string, error) { return "https://example.com/" + p.Slug, nil }),
			))
	replies := panels.NewResource[models.Comment]().WithoutTenantScope().Policy(open[models.Comment]()).Table(names)
	client := fixture(t, posts, replies)
	admin, writer := tests.As(t, client, models.RoleAdmin), tests.As(t, client, models.RoleAuthor)
	post := client.Find[models.Post](5)
	const record = "/fixture/posts/5"
	manager := halogentest.NewRelationManager(record, "comments")
	read := func(browser *webtest.Client, page string) schema.RelationManagerTable {
		return halogentest.ReadRelationManager(t, browser.Get(page).AssertOK(), "comments").Table
	}

	// The View page's manager is read-only, and keeps the owner's actions alone.
	for page, want := range map[string]string{manager.PageURL(): "create close-thread read", manager.ViewPageURL(): "close-thread read"} {
		shown := read(admin, page)
		var held []string
		for _, item := range shown.Resource.Table.HeaderActions {
			held = append(held, item.Action.Name)
		}
		if got := strings.Join(held, " "); got != want {
			t.Errorf("the header of %s holds %q, want %q", page, got, want)
		}
		if url := shown.HeaderActionStates["read"].URL; len(shown.HeaderActionStates) != 2 || url == nil || *url != "https://example.com/"+post.Slug {
			t.Errorf("the owner's actions of %s have the states %+v", page, shown.HeaderActionStates)
		}
	}
	denied := read(writer, manager.ViewPageURL())
	if _, ok := denied.HeaderActionStates["close-thread"]; ok || len(denied.Resource.Table.HeaderActions) != 1 {
		t.Errorf("a writer sees %+v", denied.Resource.Table.HeaderActions)
	}

	halogentest.CallAction(writer, record, "close-thread", nil).AssertForbidden()
	halogentest.CallAction(admin, "/fixture/posts/1", "close-thread", nil).AssertNotFound()
	halogentest.CallAction(admin.WithoutRedirects(), record, "close-thread", nil).AssertFound()
	if title := client.Find[models.Post](5).Title; title != "Closed" {
		t.Errorf("the run left the post %q", title)
	}
}

func TestAManagersHeaderRefusesWhatTheOwnerCantRun(t *testing.T) {
	names := func(c *models.Comment) *table.Table { return table.New(table.NewTextColumn(&c.AuthorName)) }
	posts := panels.NewResource[models.Post]().WithoutTenantScope().Policy(open[models.Post]()).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
		RelationManagers(panels.NewRelationManager(func(p *models.Post) *[]models.Comment { return &p.Comments }).Table(names).
			HeaderActions(action.NewResourceAction(sweepThread{}), action.NewActionGroup(action.NewRecordAction(closeThread{}))))
	replies := panels.NewResource[models.Comment]().WithoutTenantScope().Policy(open[models.Comment]()).Table(names)
	err := halogen.NewPanel("fixture", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(posts, replies).Check()
	if err == nil {
		t.Fatal("the panel boots")
	}
	for _, want := range []string{
		"its header holds the sweep-thread action: a relation manager's header takes",
		"a record action or an action.NewURLAction over the owner, a Post",
		"its header has a group of actions: a relation manager's header shows each of its actions beside the others, so take them out of the group",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}
