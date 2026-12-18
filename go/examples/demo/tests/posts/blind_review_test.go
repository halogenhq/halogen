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
	"halogenhq.dev/halogen/assistant"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A hostile configuration: posts that keep the key of their author from scripts and AI clients, and show the author all
// the same in their table, their View page, their searches, a value that a function computes and their title.
func blind() *halogen.Panel[models.User] {
	signed := func(_ context.Context, p *models.Post) string { return fmt.Sprintf("Signed %d", p.UserID) }
	posts := panels.NewResource[models.Post]().
		Slug("blind-posts").
		TenantOwnershipRelationship(func(p *models.Post) *int64 { return &p.PublicationID }).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Post], _ *models.User) *model.Builder[models.Post] {
			return query.With("user")
		}).
		Policy(Policy[models.Post]{
			ViewAny: policies.Posts.ViewAny,
			Create:  policies.Posts.Create,
			View:    policies.Posts.View,
			Update:  policies.Posts.Update,
			Delete:  policies.Posts.Delete,
		}).
		RecordTitleFunc(signed).
		GloballySearchableAttributes(func(p *models.Post) []any {
			return []any{&p.Title, halogen.GlobalSearchRelationship(&p.User, func(u *models.User) *string { return &u.Name })}
		}).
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
		}).
		AI(func(p *models.Post) *ai.Access {
			return ai.NewReadAccess().BulkAction[stamp]().WithoutFields(&p.UserID)
		})

	staff := panels.NewResource[models.User]().WithoutTenantScope().WithoutCreatePage().
		Policy(Policy[models.User]{
			ViewAny: policies.Users.ViewAny, Create: policies.Admin.InviteStaff, View: policies.Users.View,
			Update: policies.Users.Update, Delete: policies.Users.Delete,
		}).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Name).Required()) }).
		Table(func(u *models.User) *table.Table { return table.New(table.NewTextColumn(&u.Name)) })

	return halogen.NewPanel("blind", policies.Admin.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Tenant[models.Publication]().
		AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).
		API(api.New()).
		MCP(mcp.New()).
		Conversations(admin.Conversations).
		Assistant(assistant.New()).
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

func TestAnAgentReadsNoAuthorWhoseKeyIsKeptOut(t *testing.T) {
	client, _, post := signedPost(t)
	agent := halogentest.NewMCP(t, client, "blind", "/blind/forge/mcp", tests.Staff(t, client.Context(), models.RoleAdmin)).
		Scopes(ai.ScopeRead, ai.ScopeActions).Only("blind-posts")
	blind := func(arguments map[string]any) map[string]any {
		arguments["resource"] = "blind-posts"
		return arguments
	}

	described := agent.Tool("describe-resources", blind(map[string]any{})).AssertOK()
	resources := described.Structured[struct {
		Resources []struct {
			Sorts   []string `json:"sorts"`
			Groups  []any    `json:"groups"`
			Filters struct {
				Properties map[string]any `json:"properties"`
			} `json:"filters"`
			Search struct {
				Columns []string `json:"columns"`
			} `json:"search"`
		} `json:"resources"`
	}]().Resources
	if len(resources) != 1 {
		t.Fatalf("the posts are described as %+v", resources)
	}
	if told := resources[0]; !slices.Equal(told.Sorts, []string{"title", "category__name"}) || len(told.Groups) > 0 || len(told.Filters.Properties) > 0 || !slices.Equal(told.Search.Columns, []string{"title"}) {
		t.Errorf("the posts' list is described as %+v", told)
	}
	assertUnsigned(t, described.Response)

	listed := agent.Tool("list-records", blind(map[string]any{"search": "Zephyr"})).AssertOK().AssertStructured(map[string]any{
		"count": 1, "records": []any{map[string]any{"attributes": map[string]any{"title": post.Title, "category__name": "Zephyr news"}}},
	})
	assertUnsigned(t, listed.Response)
	read := agent.Tool("get-record", blind(map[string]any{"key": post.ID})).AssertOK().
		AssertStructured(map[string]any{"attributes": map[string]any{"category__name": "Zephyr news"}})
	if related := read.Structured[struct {
		Related []any `json:"related"`
	}]().Related; len(related) > 0 {
		t.Errorf("the post relates %v", related)
	}
	assertUnsigned(t, read.Response)
	ran := agent.Tool("run-action", blind(map[string]any{"action": "stamp", "selection": map[string]any{"keys": []int64{post.ID}}})).AssertOK()
	assertUnsigned(t, ran.Response)

	// A match, an order or a group would tell the author as well as their name does.
	agent.Tool("list-records", blind(map[string]any{"search": "Lan Pham"})).AssertOK().AssertStructured(map[string]any{"count": 0})
	type found struct {
		Results []map[string]any `json:"results"`
	}
	if hits := agent.Tool("search-records", map[string]any{"query": "Lan Pham"}).AssertOK().Structured[found]().Results; len(hits) > 0 {
		t.Errorf("a search for the author finds %v", hits)
	}
	hits := agent.Tool("search-records", map[string]any{"query": "Zephyr 1.92"}).AssertOK()
	if results := hits.Structured[found]().Results; len(results) != 1 {
		t.Errorf("a search for the title finds %v", results)
	}
	assertUnsigned(t, hits.Response)
	for _, asked := range []map[string]any{
		{"sort": "user__name"}, {"sort": "byline"}, {"group": "user__name"}, {"filters": map[string]any{"user": post.UserID}},
	} {
		agent.Tool("list-records", blind(asked)).AssertToolError("invalid")
	}
}

func TestTheAssistantSendsItsProviderNoAuthorWhoseKeyIsKeptOut(t *testing.T) {
	client, _, post := signedPost(t)
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("list-records", map[string]any{"resource": "blind-posts", "search": "Zephyr"}),
		halogentest.CallReply("get-record", map[string]any{"resource": "blind-posts", "key": post.ID}),
		halogentest.TextReply("It's the Zephyr release."),
	)

	halogentest.NewAssistant(t, client, "/blind/forge", tests.Staff(t, client.Context(), models.RoleAdmin)).
		Send("Who wrote the Zephyr post?").
		AssertToolCalled("get-record").
		AssertText("It's the Zephyr release.")

	// The last step sends every result of the run.
	provider.AssertSent(func(step assistant.StepRequest) bool {
		if len(step.Messages) < 5 {
			return false
		}
		for _, told := range []string{"Lan Pham", "Signed", `"user_id`} {
			if halogentest.StepContains(step, told) {
				t.Errorf("the provider was sent %q of the author", told)
			}
		}

		return halogentest.StepContains(step, post.Title)
	})
}

// The blind panel names no provider, and the environment of the tests none either.
func TestAnAssistantWithoutAProviderIsOfferedNowhere(t *testing.T) {
	client, _, _ := signedPost(t)
	admin := tests.AsUser(client, tests.Staff(t, client.Context(), models.RoleAdmin))

	admin.Get("/blind/forge/blind-posts").AssertOK().AssertPropMissing("panel.assistant")
	admin.GetJSON("/blind/forge/assistant/conversations").AssertNotFound()
}
