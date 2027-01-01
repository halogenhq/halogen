package posts

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// takesAPitch allows a pitch alone. As it lets the first request in, an editor elsewhere commissions the post.
func takesAPitch(ctx context.Context, post *models.Post) error {
	if post.Stage != models.StagePitch {
		return auth.Deny("The post is commissioned.")
	}
	_, err := model.Query[models.Post]().WhereEq("id", post.ID).Update(ctx, db.Values{"stage": models.StageDraft})

	return err
}

func whilePitched(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, _ *models.User) error { return takesAPitch(ctx, post) }
}

type commission struct{ runs *int }

func (commission) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (commission) Authorize(ctx context.Context, _ *models.User, post *models.Post) error {
	return takesAPitch(ctx, post)
}

func (a commission) Handle(context.Context, *models.Post, *models.User, struct{}) (*action.Result, error) {
	*a.runs++

	return action.None(), nil
}

type note struct{}

func (note) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (note) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (note) Handle(context.Context, *models.Post, *models.User, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type noteAll struct{ note }

func (noteAll) Handle(context.Context, *models.Post, *models.User, struct{}) error { return nil }

type retitled struct {
	Title string `json:"title"`
}

// retitle is a record page that a post's own Update lets an editor save.
func retitle() *halogen.RecordPage[retitled, models.Post, models.User] {
	return panels.NewRecordPage[retitled, models.Post]("Retitle").
		Form(func(d *retitled) *form.Form { return form.New(form.NewTextInput(&d.Title).Required()) }).
		MountFunc(func(_ context.Context, _ *models.User, post *models.Post) (*retitled, error) {
			return &retitled{Title: post.Title}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, post *models.Post, data retitled) (*halogen.Notification, error) {
			return nil, model.Update(ctx, post, db.Values{"title": data.Title})
		})
}

func pitches(runs *int) laraveltest.Option {
	return laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("pitches", policies.ViewPanel).
			Renderer(react.New()).
			Tenant[models.Publication]().
			DatabaseTransactions().
			Resources(panels.NewResource[models.Post]().
				TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
				WithoutVersionCheck().
				Policy(Policy[models.Post]{
					ViewAny: policies.ViewAnyPosts,
					Create:  policies.CreatePost,
					View:    policies.ViewPost,
					Update:  whilePitched,
					Delete:  whilePitched,
				}).
				Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
				Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
				RecordActions(action.NewRecordAction(commission{runs}), action.NewRecordAction(note{}), action.NewDeleteAction()).
				ToolbarActions(action.NewBulkAction(noteAll{})).
				RecordSubNavigation(panels.NewSubNavigation[models.Post]().View().Edit().Page(retitle()))))
	})
}

func TestAWriteIsAuthorizedOnThePostAsItIsStored(t *testing.T) {
	var runs int
	client := tests.New(t, pitches(&runs))
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	pitch := func() {
		if _, err := model.Query[models.Post]().WhereEq("id", 5).Update(client.Context(), db.Values{"stage": models.StagePitch}); err != nil {
			t.Fatal(err)
		}
	}

	pitch()
	halogentest.CallAction(editor, "/pitches/forge/posts/5", "commission", nil).AssertForbidden()
	if runs != 0 {
		t.Error("the action ran on a post that another editor commissioned")
	}

	pitch()
	halogentest.CallAction(editor, "/pitches/forge/posts/5", "delete", nil).AssertForbidden()
	client.Find[models.Post](5)

	pitch()
	editor.From("/pitches/forge/posts/5/edit").WithHeader("If-Match", "*").PatchJSON("/pitches/forge/posts/5", map[string]any{"title": "Overwritten"})
	if post := client.Find[models.Post](5); post.Title == "Overwritten" {
		t.Error("a save wrote a post that another editor commissioned")
	}

	pitch()
	retitled := "/pitches/forge/posts/5/retitle"
	editor.From(retitled).WithHeader("If-Match", "*").PatchJSON(retitled, map[string]any{"title": "Overwritten"})
	if post := client.Find[models.Post](5); post.Title == "Overwritten" {
		t.Error("a record page's save wrote a post that another editor commissioned")
	}
}

// publishesFirst lets the save in, and as it does an editor elsewhere
// publishes the post, which disables its title's cell.
func publishesFirst(post *models.Post) auth.Ability[models.User] {
	return func(ctx context.Context, _ *models.User) error {
		_, err := model.Query[models.Post]().WhereEq("id", post.ID).Update(ctx, db.Values{"published": true})
		return err
	}
}

func TestACellIsDisabledOrNotOnThePostAsItIsStored(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("cells", policies.ViewPanel).
			Renderer(react.New()).
			Tenant[models.Publication]().
			Resources(panels.NewResource[models.Post]().
				TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
				WithoutVersionCheck().
				Policy(Policy[models.Post]{
					ViewAny: policies.ViewAnyPosts,
					Create:  policies.CreatePost,
					View:    policies.ViewPost,
					Update:  publishesFirst,
					Delete:  policies.DeletePost,
				}).
				Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
				Table(func(p *models.Post) *table.Table {
					return table.New(table.NewTextInputColumn(&p.Title).DisabledFunc(func(p *models.Post) bool { return p.Published }))
				})))
	}))
	if _, err := model.Query[models.Post]().WhereEq("id", 5).Update(client.Context(), db.Values{"published": false}); err != nil {
		t.Fatal(err)
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	halogentest.UpdateColumn(editor, "/cells/forge/posts/5", "title", "Overwritten", nil).AssertForbidden()
	if post := client.Find[models.Post](5); post.Title == "Overwritten" {
		t.Error("a cell wrote a post that another editor published")
	}
}

func TestARunLocksThePostThatItRunsOn(t *testing.T) {
	log, listen := listening()
	client := tests.New(t, pitches(new(int)), listen)
	if db.From(client.Context()).Dialect() == db.SQLite {
		t.Skip("SQLite locks the database, not a row.")
	}
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	locks := func() int {
		count := 0
		for _, sql := range log.take() {
			if reads(sql, "posts") && strings.HasSuffix(sql, "for update") {
				count++
			}
		}
		return count
	}
	log.take()

	halogentest.CallAction(editor, "/pitches/forge/posts/5", "note", nil).AssertFound()
	if count := locks(); count != 1 {
		t.Errorf("the run on a post locked it %d times", count)
	}
	halogentest.CallBulkAction(editor, "/pitches/forge/posts", "note-all", []any{4, 5}, nil).AssertFound()
	if count := locks(); count != 2 {
		t.Errorf("the run on two posts took %d locks", count)
	}
}
