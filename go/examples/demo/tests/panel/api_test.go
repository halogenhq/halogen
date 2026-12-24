package panel

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/bootstrap"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The newsroom's HTTP API, /admin/{publication}/api: what it opens to the
// newsroom's scripts and what it keeps from them, a title that the token's
// staff member doesn't work for, the paths and methods that it has no route
// for, and the checks that every call passes before a handler: the panel's
// ability, the token's scopes, the user's policies and the limits.

const forgeAPI = "/admin/forge/api"

func TestTheAPIDescribesWhatTheNewsroomOpensToItsScripts(t *testing.T) {
	client := tests.New(t)
	response := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, client.Context(), models.RoleEditor)).OpenAPI().AssertOK()
	document := response.JSON[struct {
		OpenAPI string `json:"openapi"`
		Info    struct {
			Title string `json:"title"`
		} `json:"info"`
		Servers []struct {
			URL string `json:"url"`
		} `json:"servers"`
		Paths map[string]map[string]struct {
			Responses map[string]any `json:"responses"`
		} `json:"paths"`
		Components struct {
			Schemas map[string]struct {
				Properties map[string]jsontext.Value `json:"properties"`
			} `json:"schemas"`
		} `json:"components"`
	}]()
	if document.OpenAPI != "3.1.0" || document.Info.Title != "The Forge API" {
		t.Errorf("the document is OpenAPI %s, titled %s", document.OpenAPI, document.Info.Title)
	}
	if len(document.Servers) != 1 || document.Servers[0].URL != "http://example.com/admin/{tenant}/api" {
		t.Errorf("the document's servers are %+v", document.Servers)
	}
	has := func(path, method string) bool {
		_, ok := document.Paths[path][method]
		return ok
	}
	// The weekly digest reads the posts and the search-engine script
	// rewrites them, never what a writer is paid.
	if !has("/posts", "get") || has("/posts", "post") || !has("/posts/{key}", "get") || !has("/posts/{key}", "patch") || has("/posts/{key}", "delete") {
		t.Errorf("the posts' paths are %v and %v", document.Paths["/posts"], document.Paths["/posts/{key}"])
	}
	if strings.Contains(response.Body, `"fee"`) {
		t.Error("the document names the posts' fee")
	}
	// What the digest reads has the types of the posts' columns. The words
	// are counted by a function, which may read the fee.
	row, record := document.Components.Schemas["posts.row"].Properties, document.Components.Schemas["posts.record"].Properties
	for name, read := range map[string]struct {
		in   map[string]jsontext.Value
		want string
	}{
		"title":          {row, `{"type":"string"}`},
		"user__name":     {row, `{"type":["null","string"]}`},
		"comments_count": {row, `{"minimum":0,"type":"integer"}`},
		"slug":           {record, `{"type":"string"}`},
	} {
		described := read.in[name].Clone()
		if err := described.Canonicalize(); err != nil || string(described) != read.want {
			t.Errorf("%s reads %s, not %s: %v", name, described, read.want, err)
		}
	}
	if _, ok := record["word_count"]; ok {
		t.Error("the record holds the words that a function counts")
	}
	for _, rest := range strings.Split(response.Body, `"$ref":"#/components/schemas/`)[1:] {
		name, _, _ := strings.Cut(rest, `"`)
		if _, ok := document.Components.Schemas[name]; !ok {
			t.Errorf("the document has no schema %s", name)
		}
	}
	// The venue's screen reads a meetup's programme under the meetup alone.
	if !has("/meetups/{parent_key}/agenda-items/{key}", "get") || document.Paths["/agenda-items"] != nil {
		t.Error("the agenda isn't read under its meetup alone")
	}
	// The moderators' sweep approves and flags comments in bulk.
	for _, action := range []string{"approve-selected", "mark-selected-as-spam"} {
		if !has("/comments/actions/"+action, "post") {
			t.Errorf("the sweep can't run %s", action)
		}
	}
	// The newsletter's send is queued, and its run is read at its own URL.
	if document.Paths["/issues/actions/send-issue"]["post"].Responses["202"] == nil || !has("/runs/{id}", "get") {
		t.Error("the send isn't queued at its run's URL")
	}
	// The readers' list stays out of every script's reach.
	for path := range document.Paths {
		if strings.HasPrefix(path, "/subscribers") {
			t.Errorf("the document opens %s", path)
		}
	}
}

func TestATitleThatTheStaffMemberDoesntWorkForIsA404(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)

	halogentest.AssertProblemStatus(t, halogentest.NewAPI(t, client, "admin", "/admin/anvil/api", author).OpenAPI(), http.StatusNotFound)
}

func TestTheReadersHaveNoRouteAndAPathTakesOnlyItsMethods(t *testing.T) {
	client := tests.New(t)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, client.Context(), models.RoleAdmin)).Scopes(ai.Scopes()...)

	// Subscribers open nothing: their list is a path that the API has no
	// route for.
	halogentest.AssertProblemStatus(t, api.Index("subscribers"), http.StatusNotFound)
	put := api.Request(http.MethodPut, "/posts", map[string]any{})
	halogentest.AssertProblemStatus(t, put, http.StatusMethodNotAllowed)
	put.AssertHeader("Allow", "GET, HEAD, POST")
	halogentest.AssertProblemStatus(t, api.Request(http.MethodDelete, "/runs/01JF", nil), http.StatusMethodNotAllowed)
	halogentest.AssertProblemStatus(t, api.Request(http.MethodGet, "/runs/01JF", nil), http.StatusNotFound)
}

// A token narrowed to the comments reads no post, whatever the user reads in
// the panel, and the challenge names what it lacks.
func TestATokenNarrowedToTheCommentsReadsNoPost(t *testing.T) {
	client := tests.New(t)
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, tests.Staff(t, client.Context(), models.RoleEditor)).Only("comments")

	refused := api.Index("posts")
	halogentest.AssertProblemStatus(t, refused, http.StatusForbidden)
	if challenge := refused.Header.Get("WWW-Authenticate"); !strings.Contains(challenge, `error="insufficient_scope"`) || !strings.Contains(challenge, `resource_metadata="http://example.com/.well-known/oauth-protected-resource/admin/forge/api"`) {
		t.Errorf("the refusal challenges with %q", challenge)
	}
	api.Index("comments").AssertOK()
}

// A viewer's token that holds write still writes nothing that the viewer's
// policy keeps from them, and the refusal is on the trail.
func TestAWriteTokenWritesNothingThatThePolicyRefuses(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	viewer := tests.Staff(t, ctx, models.RoleViewer)
	post, err := model.Query[models.Post]().WhereEq("publication_id", tests.Forge(t, ctx).ID).WhereNe("user_id", viewer.ID).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	api := halogentest.NewAPI(t, client, "admin", forgeAPI, viewer).Scopes(ai.ScopeRead, ai.ScopeWrite)

	halogentest.AssertProblemStatus(t, api.WithHeader("If-Match", "*").Patch("posts", post.ID, map[string]any{"seo_title": "Not mine to edit"}), http.StatusForbidden)
	path := forgeAPI + "/posts/" + strconv.FormatInt(post.ID, 10)
	halogentest.AssertSecurityEvent(t, events, func(e halogen.AuthorizationDenied) bool {
		return e.Panel == "/admin" && e.Actor == fmt.Sprint(viewer.ID) && e.Origin.Kind == schema.ActivityOriginKindAPI && e.Method == http.MethodPatch && e.Path == path
	})
	if after := client.Find[models.Post](post.ID); after.SEOTitle != nil && *after.SEOTitle == "Not mine to edit" {
		t.Error("the viewer's token rewrote the post")
	}
}

// The panel's ability comes before any handler: an author's token opens
// nothing of the desk, which lets the editors in alone.
func TestAnAPITokenOpensNoPanelThatDeniesItsUser(t *testing.T) {
	client := tests.NewOf(t, withDesk())
	ctx := client.Context()

	halogentest.AssertProblemStatus(t, halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleAuthor)).OpenAPI(), http.StatusForbidden)
	halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleEditor)).OpenAPI().AssertOK()
}

// The limits count each user's calls, and their writes apart, before any
// handler, with Retry-After on the call over them.
func TestTheAPIsLimitsCountCallsAndWritesApart(t *testing.T) {
	client := tests.NewOf(t, withDesk())
	ctx := client.Context()
	reader := halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleEditor))
	for range 3 {
		reader.OpenAPI().AssertOK()
	}
	over := reader.OpenAPI()
	halogentest.AssertProblemStatus(t, over, http.StatusTooManyRequests)
	if over.Header.Get("Retry-After") == "" {
		t.Error("the 429 doesn't say when to retry")
	}

	writer := halogentest.NewAPI(t, client, "desk", "/desk/api", tests.Staff(t, ctx, models.RoleAdmin)).Scopes(ai.Scopes()...)
	halogentest.AssertProblemStatus(t, writer.Request(http.MethodPost, "/openapi.json", map[string]any{}), http.StatusMethodNotAllowed)
	halogentest.AssertProblemStatus(t, writer.Request(http.MethodPost, "/openapi.json", map[string]any{}), http.StatusTooManyRequests)
	writer.OpenAPI().AssertOK()
}

// CountDrafts counts the drafts of the desk, up to a number. No page and no
// menu shows it: a script alone runs it.
type CountDrafts struct{}

type CountDraftsInput struct {
	Most int `json:"most"`
}

func (CountDrafts) Definition(d *action.Definition[struct{}, CountDraftsInput]) *action.Definition[struct{}, CountDraftsInput] {
	return d.RateLimit(rate.PerMinute(2)).Schema(func(input *CountDraftsInput) []form.Component {
		return []form.Component{form.NewTextInput(&input.Most).Required().MinValue(1)}
	})
}

func (CountDrafts) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("The admins count the drafts.")
	}

	return nil
}

func (CountDrafts) Handle(ctx context.Context, _ *models.User, input CountDraftsInput) (*action.Result, error) {
	count, err := model.Query[models.Post]().WhereEq("published", false).Count(ctx)
	if err != nil {
		return nil, err
	}

	return action.Success("Counted.").Data(map[string]int{"drafts": min(count, input.Most)}), nil
}

// EraseDrafts asks for the password, which no script has.
type EraseDrafts struct{}

func (EraseDrafts) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (EraseDrafts) Authorize(context.Context, *models.User) error { return nil }

func (EraseDrafts) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return nil, errors.New("no script confirms a password")
}

// A panel without pages has no other action than its resources' and those that
// it adds itself, which pass every check that a page's do.
func TestAPanelWithoutUIRunsItsOwnActionForWhomItsPolicyAllows(t *testing.T) {
	options := bootstrap.Options()
	options.Packages = append(options.Packages, halogen.NewPanel("scripts", policies.ViewPanel).WithoutUI().
		AccessTokens(admin.AccessTokens).
		DatabaseNotifications(admin.Notifications).
		Actions(action.NewPanelAction(CountDrafts{}), action.NewPanelAction(EraseDrafts{})).
		API(api.New().Action[CountDrafts]().Action[EraseDrafts]()))
	client := tests.NewOf(t, options)
	ctx := client.Context()
	of := func(role models.Role) *halogentest.API {
		return halogentest.NewAPI(t, client, "scripts", "/scripts/api", tests.Staff(t, ctx, role))
	}
	most := func(number int) map[string]any { return map[string]any{"input": map[string]any{"most": number}} }

	admin := of(models.RoleAdmin).Scopes(ai.ScopeActions)
	if counted := admin.Action[CountDrafts](most(1)).AssertOK().Body; counted != `{"data":{"drafts":1}}` {
		t.Errorf("the count answers %s", counted)
	}
	halogentest.AssertProblem(t, admin.Action[CountDrafts](most(0)), http.StatusUnprocessableEntity, "/input/most")
	halogentest.AssertProblemStatus(t, admin.Action[CountDrafts](most(1)), http.StatusTooManyRequests)
	halogentest.AssertProblemStatus(t, admin.Action[EraseDrafts](map[string]any{}), http.StatusLocked)
	halogentest.AssertProblemStatus(t, of(models.RoleEditor).Scopes(ai.ScopeActions).Action[CountDrafts](most(1)), http.StatusForbidden)
	halogentest.AssertProblemStatus(t, of(models.RoleAdmin).Scopes(ai.ScopeRead).Action[CountDrafts](most(1)), http.StatusForbidden)
}

// feedPost is a post as a feed reads it, with fields that the panel shows to
// the admins alone, each in another place.
type feedPost struct {
	ID         int64   `json:"id"`
	Title      string  `json:"title"`
	Slug       string  `json:"slug"`
	Stage      string  `json:"stage"`
	Fee        *int64  `json:"fee"`
	ReviewerID *int64  `json:"reviewer_id"`
	SEOTitle   *string `json:"seo_title"`
}

func TestARepresentationLeavesOutWhatEachPartOfThePanelHidesFromItsUser(t *testing.T) {
	admins := policies.ViewFee
	posts := halogen.For[models.User]().NewResource[models.Post]().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, View: policies.ViewPost, Update: policies.UpdatePost, Delete: policies.DeletePost,
		}).
		Form(func(p *models.Post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title),
				form.NewTextInput(&p.Slug).VisibleFor(admins),
				form.NewSection("Planning").VisibleFor(admins).Schema(entries.NewTextEntry(&p.Stage)),
			)
		}).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Fee).VisibleFor(admins)).
				Expand(entries.New(entries.NewTextEntry(&p.SEOTitle).VisibleFor(admins)))
		}).
		Infolist(func(p *models.Post) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&p.Title), entries.NewTextEntry(&p.ReviewerID).VisibleFor(admins))
		}).
		API(func(*models.Post) *api.Access {
			return api.NewReadAccess().Representation(func(p *models.Post) feedPost {
				return feedPost{p.ID, p.Title, p.Slug, string(p.Stage), p.Fee, p.ReviewerID, p.SEOTitle}
			})
		})
	options := bootstrap.Options()
	options.Packages = append(options.Packages, halogen.NewPanel("feed", policies.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).
		DatabaseNotifications(admin.Notifications).
		Resources(posts).
		API(api.New()))
	client := tests.NewOf(t, options)
	ctx := client.Context()
	post, err := model.Query[models.Post]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	attributes := func(role models.Role) [][]string {
		feed := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, ctx, role))
		read := feed.Get("posts", post.ID).AssertOK().JSON[map[string]any]()
		listed := feed.Index("posts").AssertOK().JSON[struct {
			Data []map[string]any `json:"data"`
		}]()
		if len(listed.Data) == 0 {
			t.Fatal("the list is empty")
		}

		return [][]string{slices.Sorted(maps.Keys(read)), slices.Sorted(maps.Keys(listed.Data[0]))}
	}

	for _, read := range attributes(models.RoleEditor) {
		if !slices.Equal(read, []string{"id", "title"}) {
			t.Errorf("an editor's script reads %v", read)
		}
	}
	for _, read := range attributes(models.RoleAdmin) {
		if !slices.Equal(read, []string{"fee", "id", "reviewer_id", "seo_title", "slug", "stage", "title"}) {
			t.Errorf("an admin's script reads %v", read)
		}
	}
}

// StampSelected runs on the selected posts and changes nothing.
type StampSelected struct{}

func (StampSelected) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Stamp")
}

func (StampSelected) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (StampSelected) Handle(context.Context, *models.Post, *models.User, struct{}) error { return nil }

// StampLater is StampSelected in a job.
type StampLater struct{}

func (StampLater) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Stamp later").Queued()
}

func (StampLater) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (StampLater) Handle(context.Context, *models.Post, *models.User, struct{}) error { return nil }

// HideSelected swaps who may view the selected posts.
type HideSelected struct{}

func (HideSelected) Definition(d *action.Definition[models.Post, struct{}]) *action.Definition[models.Post, struct{}] {
	return d.Label("Hide")
}

func (HideSelected) Authorize(context.Context, *models.User, *models.Post) error { return nil }

func (HideSelected) Handle(ctx context.Context, post *models.Post, _ *models.User, _ struct{}) error {
	post.Published = !post.Published

	return model.Save(ctx, post)
}

// CountStamps runs on no record.
type CountStamps struct{}

func (CountStamps) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Count the stamps")
}

func (CountStamps) Authorize(context.Context, *models.User) error { return nil }

func (CountStamps) Handle(context.Context, *models.User, struct{}) (*action.Result, error) {
	return action.None().Data(3), nil
}

// stamping is a panel whose API lists every post and shows its staff only the published ones.
func stamping(t *testing.T) (scripts *halogentest.API, published, draft models.Post) {
	t.Helper()
	posts := halogen.For[models.User]().NewResource[models.Post]().WithoutCreatePage().
		Policy(halogen.Policy[models.Post, models.User]{
			ViewAny: policies.ViewAnyPosts, Create: policies.CreatePost, Update: policies.UpdatePost, Delete: policies.DeletePost,
			View: func(post *models.Post) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(post.Published) }
			},
		}).
		RecordTitleAttribute(func(p *models.Post) *string { return &p.Title }).
		Form(func(p *models.Post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
		Table(func(p *models.Post) *table.Table {
			return table.New(table.NewTextColumn(&p.Slug))
		}).
		IndexHeaderActions(action.NewResourceAction(CountStamps{})).
		ToolbarActions(action.NewBulkAction(StampSelected{}), action.NewBulkAction(StampLater{}), action.NewBulkAction(HideSelected{})).
		API(func(*models.Post) *api.Access {
			return api.NewReadAccess().Action[CountStamps]().BulkAction[StampSelected]().BulkAction[StampLater]().BulkAction[HideSelected]()
		})
	options := bootstrap.Options()
	options.Packages = append(options.Packages, halogen.NewPanel("stamps", policies.ViewPanel).
		Renderer(halogentest.NewFixtureRenderer()).
		AccessTokens(admin.AccessTokens).
		DatabaseNotifications(admin.Notifications).
		Resources(posts).
		API(api.New()))
	client := tests.NewOf(t, options)
	ctx := client.Context()
	for _, wanted := range []struct {
		published bool
		into      *models.Post
	}{{true, &published}, {false, &draft}} {
		found, err := model.Query[models.Post]().WhereEq("published", wanted.published).First(ctx)
		if err != nil {
			t.Fatal(err)
		}
		*wanted.into = found
	}

	return halogentest.NewAPI(t, client, "stamps", "/stamps/api", tests.Staff(t, ctx, models.RoleAdmin)).Scopes(ai.ScopeRead, ai.ScopeActions), published, draft
}

type stamped struct {
	Status  string                 `json:"status"`
	Records []schema.RecordOutcome `json:"records"`
}

func TestAnActionOnNoRecordTakesAnEmptySelection(t *testing.T) {
	scripts, _, _ := stamping(t)
	for _, body := range []map[string]any{{}, {"selection": map[string]any{}}, {"selection": map[string]any{"keys": []string{}}, "script": "sweep"}} {
		ran := scripts.Request(http.MethodPost, "/posts/actions/count-stamps", body).AssertOK().JSON[schema.ActionRunResult]()
		if string(ran.Data) != "3" || len(ran.Records) != 0 {
			t.Errorf("%v answers %+v", body, ran)
		}
	}
}

func TestABulkRunNamesOnlyTheRecordsThatItsUserMayView(t *testing.T) {
	scripts, published, draft := stamping(t)
	halogentest.AssertProblemStatus(t, scripts.Get("posts", draft.ID), http.StatusForbidden)
	selection := map[string]any{"selection": map[string]any{"keys": []string{fmt.Sprint(published.ID), fmt.Sprint(draft.ID)}}}
	assertNames := func(of stamped) {
		t.Helper()
		if len(of.Records) != 2 {
			t.Fatalf("the run answers %+v", of)
		}
		if title := of.Records[0].Title; title == nil || *title != published.Title {
			t.Errorf("the published post's title is %v", title)
		}
		if title := of.Records[1].Title; title != nil {
			t.Errorf("the draft's title is %q", *title)
		}
		for _, record := range of.Records {
			if record.Outcome != schema.OutcomeSucceeded {
				t.Errorf("the run answers %+v", record)
			}
		}
	}

	assertNames(scripts.Request(http.MethodPost, "/posts/actions/stamp-selected", selection).AssertOK().JSON[stamped]())

	started := scripts.Request(http.MethodPost, "/posts/actions/stamp-later", selection).AssertStatus(http.StatusAccepted)
	assertNames(scripts.Run(started.Header.Get("Location")).AssertOK().JSON[stamped]())

	// What they may view as they ask, whatever the run makes of it.
	assertNames(scripts.Request(http.MethodPost, "/posts/actions/hide-selected", selection).AssertOK().JSON[stamped]())
}
