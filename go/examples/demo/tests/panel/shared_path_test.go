package panel

import (
	"net/url"
	"strconv"
	"testing"

	"github.com/reearth/ygo/crdt"
	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// Two panels may share a path on two hosts, here the staff's and the writers', each with its posts at /posts.

const (
	staffHost   = "http://staff.example.com"
	writersHost = "http://writers.example.com"
)

func atOnePath(t *testing.T, writers halogen.PanelResource[models.User]) (*laraveltest.Client, *webtest.Client) {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	panel := func(id string, resource halogen.PanelResource[models.User]) laravel.Package {
		return halogen.NewPanel(id, policies.ViewPanel).
			Path("/").Domain(id + ".example.com").
			Renderer(renderer).
			SavedViews(admin.SavedViews).
			DatabaseNotifications(admin.Notifications).
			Discussions(admin.Discussions).
			CollaborationDrafts(admin.Drafts).
			Broadcasting().
			ActivityLog(admin.Activity).ActivityLogPage(policies.ViewActivity).
			Resources(resource)
	}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel("staff", hostedPosts()), panel("writers", writers))
	}))

	return client, tests.As(t, client, models.RoleAdmin).WithoutRedirects()
}

func hostedPosts() *halogen.Resource[models.Post, models.User] {
	return halogen.For[models.User]().NewResource[models.Post]().
		Discussions().
		Restorable().
		Policy(halogen.Policy[models.Post, models.User]{ViewAny: policies.ViewAnyPosts, View: policies.ViewPost, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost}).
		Form(func(p *models.Post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewRichEditor(&p.Content).Collaborative())
		}).
		Table(func(p *models.Post) *table.Table { return table.New(table.NewTextColumn(&p.Title).Searchable()) })
}

func TestTwoPanelsAtOnePathKeepTheirRowsApart(t *testing.T) {
	client, browser := atOnePath(t, hostedPosts())
	posts := halogentest.ResourceAt(staffHost + "/posts")
	post := client.Find[models.Post](1)
	doc := crdt.New()
	doc.Transact(func(txn *crdt.Transaction) { txn.GetText("default").Insert(txn, 0, "Begin small.", nil) })

	halogentest.PostMessage(browser, staffHost+"/posts/1", halogentest.NewMessageInput("Hold this one.")).AssertCreated()
	posts.SaveView(t, browser, halogentest.View{Name: "On hold", Query: "search=rust"}).AssertFound()
	halogentest.StartDraft(browser, staffHost+"/posts/1", "content", crdt.EncodeStateAsUpdateV1(doc, nil)).AssertSuccessful()
	posts.Update(t, browser, 1, map[string]any{"title": post.Title + ", revised"}).AssertFound()

	for host, holds := range map[string]bool{staffHost: true, writersHost: false} {
		thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(browser, host+"/posts/1").AssertOK())
		if (len(thread.Messages) == 1) != holds {
			t.Errorf("%s shows the messages %+v", host, thread.Messages)
		}
		views := halogentest.SavedViews(t, browser.Get(host+"/posts").AssertOK())
		if (len(views.Views) == 1) != holds {
			t.Errorf("%s shows the views %+v", host, views.Views)
		}
		if draft := halogentest.ReadDraft(t, halogentest.CollaborationDraft(browser, host+"/posts/1", "content")); (draft != nil) != holds {
			t.Errorf("%s shows a draft of %d bytes", host, len(draft))
		}
		timeline := browser.Get(host + "/posts/1").AssertOK().ReloadOnly("activity").AssertOK().Prop[schema.ActivityPage]("activity")
		if (len(timeline.Data) > 0) != holds {
			t.Errorf("%s shows the activity %+v", host, timeline.Data)
		}
		log := browser.Get(host + "/activity").AssertOK().Prop[struct {
			Data []any `json:"data"`
		}]("records")
		if (len(log.Data) > 0) != holds {
			t.Errorf("%s logs %d entries", host, len(log.Data))
		}
	}
}

func TestAPanelRestoresTheChangesOfItsOwnRowsAlone(t *testing.T) {
	client, browser := atOnePath(t, hostedPosts())
	posts := halogentest.ResourceAt(staffHost + "/posts")
	title := client.Find[models.Post](1).Title
	posts.Update(t, browser, 1, map[string]any{"title": title + ", revised"}).AssertFound()

	entries := browser.Get(staffHost + "/posts/1").AssertOK().ReloadOnly("activity").AssertOK().Prop[schema.ActivityPage]("activity").Data
	if len(entries) == 0 || entries[0].RestoreURL == nil {
		t.Fatalf("the timeline offers no restore: %+v", entries)
	}
	restore, err := url.Parse(*entries[0].RestoreURL)
	if err != nil {
		t.Fatal(err)
	}
	browser.GetJSON(writersHost + restore.Path).AssertNotFound()
	preview := browser.GetJSON(staffHost + restore.Path).AssertOK().JSON[schema.ActivityRestorePreview]()
	browser.WithHeader("If-Match", string(*preview.Version)).PostJSON(staffHost+restore.Path, map[string]any{"fields": []string{"title"}}).AssertFound()
	if restored := client.Find[models.Post](1).Title; restored != title {
		t.Errorf("the restore left the title %q", restored)
	}
	entries = browser.Get(staffHost + "/posts/1").AssertOK().ReloadOnly("activity").AssertOK().Prop[schema.ActivityPage]("activity").Data
	if entries[0].RestoredFrom == nil {
		t.Errorf("the restore's entry names no source: %+v", entries[0])
	}
}

func TestAPrunedPanelLeavesTheRowsOfAnotherAtItsPath(t *testing.T) {
	tags := halogen.For[models.User]().NewResource[models.Tag]().Slug("posts").
		Discussions().
		Policy(halogen.Policy[models.Tag, models.User]{ViewAny: policies.ViewAnyTags, Create: policies.CreateTag, Update: policies.UpdateTag, Delete: policies.DeleteTag}).
		Form(func(m *models.Tag) *form.Form { return form.New(form.NewTextInput(&m.Name).Required()) }).
		Table(func(m *models.Tag) *table.Table { return table.New(table.NewTextColumn(&m.Name)) })
	client, browser := atOnePath(t, tags)
	last, err := model.Query[models.Tag]().OrderByDesc("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	post := staffHost + "/posts/" + strconv.FormatInt(last.ID+1, 10)

	halogentest.PostMessage(browser, post, halogentest.NewMessageInput("Hold this one.")).AssertCreated()
	client.Command("halogen:prune").AssertSuccessful()

	if thread := halogentest.ReadDiscussionThread(t, halogentest.Discussion(browser, post).AssertOK()); len(thread.Messages) != 1 {
		t.Errorf("the prune left the messages %+v", thread.Messages)
	}
}
