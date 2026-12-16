package posts

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

type dateline struct {
	City *string `json:"city"`
	Note *string `json:"note"`
}

type file struct{ received *[]dateline }

func (file) Definition(d *action.Definition[models.Post, dateline]) *action.Definition[models.Post, dateline] {
	return d.Schema(func(in *dateline) []form.Component {
		return []form.Component{form.NewTextInput(&in.City), form.NewTextInput(&in.Note)}
	})
}

func (file) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (a file) Handle(_ context.Context, _ *models.Post, _ *models.User, input dateline) (*action.Result, error) {
	*a.received = append(*a.received, input)

	return action.None(), nil
}

type fileLater struct{ file }

func (a fileLater) Definition(d *action.Definition[models.Post, dateline]) *action.Definition[models.Post, dateline] {
	return a.file.Definition(d).Queued()
}

func TestAnActionReceivesTheSameInputAtOnceAndFromTheQueue(t *testing.T) {
	var received []dateline
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("desk", policies.ViewPanel).
			Renderer(react.New()).
			Tenant[models.Publication]().
			DatabaseNotifications(admin.Notifications).
			Resources(halogen.NewResource[models.Post, models.User]().
				TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
				Policy(halogen.Policy[models.Post, models.User]{
					ViewAny: policies.ViewAnyPosts,
					Create:  policies.CreatePost,
					View:    policies.ViewPost,
					Update:  policies.UpdatePost,
					Delete:  policies.DeletePost,
				}).
				Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title).Required()) }).
				Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }).
				RecordActions(action.NewRecordAction(file{&received}), action.NewRecordAction(fileLater{file{&received}}))))
	}))
	queue := queuetest.New(client)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	input := map[string]any{"city": "  Ha Noi ", "note": ""}

	halogentest.CallAction(editor, "/desk/forge/posts/5", "file", input).AssertFound()
	halogentest.CallAction(editor, "/desk/forge/posts/5", "file-later", input).AssertFound()
	for _, job := range halogentest.QueuedRun(t, queue, "posts").Jobs {
		client.Attempt(job).AssertSucceeded()
	}

	if len(received) != 2 {
		t.Fatalf("the action ran %d times", len(received))
	}
	for i, run := range []string{"at once", "from the queue"} {
		got := received[i]
		if got.City == nil || *got.City != "Ha Noi" || got.Note != nil {
			t.Errorf("the run %s received %+v", run, got)
		}
	}
}
