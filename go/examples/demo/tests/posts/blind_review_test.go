package posts

import (
	"context"
	"fmt"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A hostile configuration: posts that keep the key of their author from scripts, and show the author all the same in
// their table, their View page, their search, a value that a function computes and their title.
func blind() *halogen.Panel[models.User] {
	signed := func(p *models.Post) string { return fmt.Sprintf("Signed %d", p.UserID) }
	posts := panels.NewResource[models.Post]().
		Slug("blind-posts").
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
			return query.With("user")
		}).
		Policy(Policy[models.Post]{
			ViewAny: policies.ViewAnyPosts,
			Create:  policies.CreatePost,
			View:    policies.ViewPost,
			Update:  policies.UpdatePost,
			Delete:  policies.DeletePost,
		}).
		RecordTitleFunc(signed).
		Form(func(p *models.Post) *form.Form {
			return form.New(form.NewTextInput(&p.Title).Required(), form.NewSelect(&p.UserID).Relationship(&p.User, "name").Required())
		}).
		Infolist(func(p *models.Post) *infolist.Infolist {
			return infolist.New(
				infolist.NewTextEntry(&p.Title),
				infolist.NewRelationshipTextEntry(&p.User, "name"),
				infolist.NewRelationshipTextEntry(&p.Category, "name"),
				infolist.NewComputedTextEntry("byline", signed),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Sortable().Searchable(),
				table.NewRelationshipTextColumn(&p.User, "name").Sortable().Searchable(),
				table.NewRelationshipTextColumn(&p.Category, "name").Sortable(),
				table.NewComputedTextColumn("byline", signed),
			).
				Filters(table.NewRelationshipSelectFilter(&p.User, "name")).
				Groups(table.NewRelationshipGroup(&p.User, "name"))
		}).
		ToolbarActions(action.NewBulkAction(stamp{}), action.NewBulkAction(mailStamp{})).
		API(func(p *models.Post) *api.Access {
			return api.NewReadAccess().BulkAction[stamp]().BulkAction[mailStamp]().WithoutFields(&p.UserID)
		})

	staff := panels.NewResource[models.User]().WithoutTenantScope().WithoutCreatePage().
		Policy(Policy[models.User]{
			ViewAny: policies.ViewAnyStaff, Create: policies.InviteStaff, View: policies.ViewStaffMember,
			Update: policies.UpdateStaffMember, Delete: policies.DeleteStaffMember,
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })

	return halogen.NewPanel("blind", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Tenant[models.Publication]().
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		API(api.New()).
		Resources(posts, staff)
}

type stamp struct{}

func (stamp) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d
}

func (stamp) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (stamp) Handle(context.Context, *models.Post, *models.User, struct{}) error { return nil }

type mailStamp struct{ stamp }

func (mailStamp) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Queued()
}

func signedPost(t *testing.T) (*laraveltest.Client, *halogentest.API, models.Post) {
	t.Helper()
	client := tests.New(t, laraveltest.Queue("database"), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, blind())
	}))
	ctx := client.Context()
	post := models.Post{
		PublicationID: tests.Forge(t, ctx).ID, UserID: tests.Hire(t, ctx, models.RoleAuthor, "lan@forge.example").ID,
		Title: "Zephyr 1.92 lands", Slug: "zephyr-1-92-lands", CategoryID: &filedUnder(t, ctx, "Zephyr news").ID,
	}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	scripted := halogentest.NewAPI(t, client, "blind", "/blind/forge/api", tests.Staff(t, ctx, models.RoleAdmin)).Scopes(ai.ScopeRead, ai.ScopeActions)

	return client, scripted, post
}

func assertUnsigned(t *testing.T, answer *webtest.Response) {
	t.Helper()
	for _, told := range []string{"Lan Pham", `"user`, "Signed"} {
		if body := answer.Body; strings.Contains(body, told) {
			t.Errorf("the answer tells %q of the author: %s", told, body)
		}
	}
}

func TestAScriptReadsNoAuthorWhoseKeyIsKeptOut(t *testing.T) {
	_, scripted, post := signedPost(t)

	listed := scripted.Request(http.MethodGet, "/blind-posts?search=Zephyr", nil).AssertOK()
	page := listed.JSON[struct {
		Data []map[string]any `json:"data"`
	}]()
	if len(page.Data) != 1 || page.Data[0]["category__name"] != "Zephyr news" {
		t.Errorf("the list reads %v", page.Data)
	}
	assertUnsigned(t, listed)

	read := scripted.Get("blind-posts", post.ID).AssertOK()
	if record := read.JSON[map[string]any](); record["title"] != post.Title || record["category__name"] != "Zephyr news" {
		t.Errorf("the record reads %v", record)
	}
	assertUnsigned(t, read)

	found := scripted.Request(http.MethodGet, "/blind-posts?search=Lan+Pham", nil).AssertOK().JSON[struct {
		Total int `json:"total"`
	}]()
	if found.Total != 0 {
		t.Errorf("a search for the author finds %d posts", found.Total)
	}
	for _, query := range []string{"sort=user__name", "sort=byline", "group=user__name", "filter%5Buser%5D=1"} {
		halogentest.AssertProblemStatus(t, scripted.Request(http.MethodGet, "/blind-posts?"+query, nil), http.StatusUnprocessableEntity)
	}
}

func TestAScriptsRunNamesNoTitleThatMayTellWhatIsKeptOut(t *testing.T) {
	client, scripted, post := signedPost(t)
	selection := map[string]any{"selection": map[string]any{"keys": []string{strconv.FormatInt(post.ID, 10)}}}
	type ran struct {
		Records []schema.RecordOutcome `json:"records"`
	}
	assertUntitled := func(outcomes ran) {
		t.Helper()
		if len(outcomes.Records) != 1 || outcomes.Records[0].Outcome != schema.OutcomeSucceeded || slices.ContainsFunc(outcomes.Records, func(outcome schema.RecordOutcome) bool { return outcome.Title != nil }) {
			t.Errorf("the run tells %+v", outcomes.Records)
		}
	}

	assertUntitled(scripted.Action[stamp](selection).AssertOK().JSON[ran]())

	started := scripted.Action[mailStamp](selection)
	halogentest.AssertRunQueued(t, started)
	client.Command("queue:work --stop-when-empty").AssertSuccessful()
	assertUntitled(scripted.Run(started.Header.Get("Location")).AssertOK().JSON[ran]())
}
