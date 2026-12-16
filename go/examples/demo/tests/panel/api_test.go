package panel

import (
	"fmt"
	"net/http"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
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

// The limits count each token's calls, and its writes apart, before any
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
