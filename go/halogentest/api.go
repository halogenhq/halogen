package halogentest

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"net/http/httptest"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/httpapi"
	"halogenhq.dev/halogen/internal/testhook"
)

// API is a client of a panel's HTTP API for a test, which calls it as a user
// would from a script. Its first request creates a personal access token of
// the user's, with read over every resource unless Scopes and Only say
// otherwise, or uses the one that Token hands it, and each request sends it
// as Authorization: Bearer.
//
//	api := halogentest.NewAPI(t, client, "admin", "/admin/forge/api", moderator).Scopes(ai.ScopeRead, ai.ScopeWrite)
//	read := api.Get("posts", post.ID).AssertOK()
//	halogentest.AssertProblem(t, api.WithHeader("If-Match", read.Header.Get("ETag")).Patch("posts", post.ID, map[string]any{"title": ""}), 422, "/title")
type API struct {
	t      testing.TB
	client *laraveltest.Client
	panel  string
	root   string
	user   auth.Authenticatable
	grant  ai.Grant
	header http.Header
	// The token, which the first request creates under name unless Token set it.
	token *string
	name  string
}

// NewAPI returns a client of the HTTP API at root, such as /admin/forge/api
// for a tenant's, of the panel whose ID is panel, which acts as user.
func NewAPI(t testing.TB, client *laraveltest.Client, panel, root string, user auth.Authenticatable) *API {
	return &API{t: t, client: client, panel: panel, root: strings.TrimRight(root, "/"), user: user, grant: ai.NewGrant(ai.ScopeRead), header: http.Header{}, token: new(string), name: "API client"}
}

// Scopes grants the client's token scopes, such as ai.ScopeRead and
// ai.ScopeWrite, over every resource that Only leaves it.
func (a *API) Scopes(scopes ...ai.Scope) *API {
	a.grant = ai.NewGrant(scopes...)

	return a
}

// Only narrows the client's token to the resources whose slugs are
// resources.
func (a *API) Only(resources ...string) *API {
	a.grant = a.grant.Only(resources...)

	return a
}

// OnlyTenants limits the client's token to tenants, as ai.Grant.OnlyTenants
// does: pointers to records of the panel's tenant model, such as &forge.
func (a *API) OnlyTenants[T any](tenants ...*T) *API {
	a.t.Helper()
	grant, err := a.grant.OnlyTenants(tenants...)
	if err != nil {
		a.t.Fatalf("halogentest: the token's tenants: %v", err)
	}
	a.grant = grant

	return a
}

// Token calls the API with token, such as one that the test revoked, rather
// than a personal access token of its own.
func (a *API) Token(token string) *API {
	*a.token = token

	return a
}

// WithHeader returns a copy of a that sends value in the header name, such
// as If-Match with a record's ETag. The copy shares a's token.
func (a *API) WithHeader(name, value string) *API {
	clone := *a
	clone.header = a.header.Clone()
	clone.header.Set(name, value)

	return &clone
}

// Index lists the records of the resource whose slug is resource,
// GET {api}/{resource}. It fails t when the page breaks Halogen's contract, as
// Search, Action and Run do for their answers.
func (a *API) Index(resource string) *webtest.Response {
	a.t.Helper()

	return a.valid("api.schema.json#/$defs/RecordPage", a.Request(http.MethodGet, "/"+resource, nil))
}

// Get reads the record of resource whose key is key, GET {api}/{resource}/{key}.
func (a *API) Get(resource string, key any) *webtest.Response {
	a.t.Helper()

	return a.Request(http.MethodGet, fmt.Sprintf("/%s/%v", resource, key), nil)
}

// Post creates a record of resource with body, POST {api}/{resource}.
func (a *API) Post(resource string, body any) *webtest.Response {
	a.t.Helper()

	return a.Request(http.MethodPost, "/"+resource, body)
}

// Patch updates the record of resource whose key is key with body,
// PATCH {api}/{resource}/{key}, which needs the record's ETag in If-Match.
func (a *API) Patch(resource string, key, body any) *webtest.Response {
	a.t.Helper()

	return a.Request(http.MethodPatch, fmt.Sprintf("/%s/%v", resource, key), body)
}

// Delete deletes the record of resource whose key is key,
// DELETE {api}/{resource}/{key}, which needs the record's ETag in If-Match.
func (a *API) Delete(resource string, key any) *webtest.Response {
	a.t.Helper()

	return a.Request(http.MethodDelete, fmt.Sprintf("/%s/%v", resource, key), nil)
}

// Action runs the action A with body, its selection and its input: at
// POST {api}/{resource}/actions/{name} on the one resource whose api.Access
// opens it, or at POST {api}/actions/{name} when the panel's API serves it as
// a page's or its own. It fails t when neither, or more than one resource,
// opens A.
func (a *API) Action[A any](body any) *webtest.Response {
	a.t.Helper()
	path, err := testhook.APIActionPath(a.client.Context(), a.panel, reflect.TypeFor[A]())
	if err != nil {
		a.t.Fatalf("halogentest: %v", err)
	}

	definition := "api.schema.json#/$defs/ActionRunResult"
	if strings.HasPrefix(path, "/actions/") {
		definition = "api.schema.json#/$defs/PanelActionResult"
	}

	return a.valid(definition, a.Request(http.MethodPost, path, body))
}

// Search searches the records that the panel's API lets the client read,
// GET {api}/search?search=.
func (a *API) Search(search string) *webtest.Response {
	a.t.Helper()

	response := a.Request(http.MethodGet, "/search?"+url.Values{"search": {search}}.Encode(), nil)
	if response.Status != http.StatusOK {
		return response
	}
	var groups []jsontext.Value
	if err := json.Unmarshal([]byte(response.Body), &groups); err != nil {
		a.t.Fatalf("halogentest: the answer of a search: %v", err)
	}
	for _, group := range groups {
		if err := Validate("pages.schema.json#/$defs/GlobalSearchResultGroup", group); err != nil {
			a.t.Fatalf("halogentest: the answer of a search breaks the contract: %v", err)
		}
	}

	return response
}

// OpenAPI reads the API's OpenAPI document, GET {api}/openapi.json.
func (a *API) OpenAPI() *webtest.Response {
	a.t.Helper()

	return a.Request(http.MethodGet, "/openapi.json", nil)
}

// Run reads a queued run at location, the Location of its 202.
func (a *API) Run(location string) *webtest.Response {
	a.t.Helper()

	return a.valid("api.schema.json#/$defs/RunStatus", a.send(http.MethodGet, location, nil))
}

func (a *API) valid(definition string, response *webtest.Response) *webtest.Response {
	a.t.Helper()
	switch response.Status {
	case http.StatusOK:
	case http.StatusAccepted:
		definition = "api.schema.json#/$defs/AcceptedRun"
	default:
		return response
	}
	if err := Validate(definition, []byte(response.Body)); err != nil {
		a.t.Fatalf("halogentest: the answer of a %d breaks the contract: %v", response.Status, err)
	}

	return response
}

// Request sends method to path under the API, such as /posts?per_page=5,
// with body as its JSON unless it is nil.
func (a *API) Request(method, path string, body any) *webtest.Response {
	a.t.Helper()

	return a.send(method, a.root+path, body)
}

func (a *API) send(method, target string, body any) *webtest.Response {
	a.t.Helper()
	var encoded []byte
	if body != nil {
		var err error
		if encoded, err = json.Marshal(body); err != nil {
			a.t.Fatalf("halogentest: the body of %s %s: %v", method, target, err)
		}
	}
	request := httptest.NewRequest(method, target, bytes.NewReader(encoded))
	request.Header = a.header.Clone()
	request.Header.Set("Accept", "application/json")
	request.Header.Set("Authorization", "Bearer "+a.credential())
	if body != nil {
		request.Header.Set("Content-Type", "application/json")
	}

	return a.client.WithoutRedirects().Do(request)
}

func (a *API) credential() string {
	a.t.Helper()
	if *a.token == "" {
		*a.token = CreateAccessToken(a.t, a.client, a.panel, a.user, ai.TokenOptions{Name: a.name, Grant: a.grant})
	}

	return *a.token
}

// AssertProblem asserts that response is a problem of status,
// application/problem+json, whose errors name the input at pointer, such as
// /title or an action's /input/note.
func AssertProblem(t testing.TB, response *webtest.Response, status int, pointer string) {
	t.Helper()
	problem := readProblem(t, response, status)
	var pointers []string
	for _, failed := range problem.Errors {
		if failed.Pointer != "" {
			pointers = append(pointers, failed.Pointer)
		}
	}
	if !slices.Contains(pointers, pointer) {
		t.Fatalf("halogentest: expected the problem to name the input %s, but it names %v: %s", pointer, pointers, response.Body)
	}
}

// AssertProblemStatus asserts that response is a problem of status, whatever
// its inputs.
func AssertProblemStatus(t testing.TB, response *webtest.Response, status int) {
	t.Helper()
	readProblem(t, response, status)
}

// AssertPreconditionRequired asserts that the write needs the record's
// version: a 428 problem.
func AssertPreconditionRequired(t testing.TB, response *webtest.Response) {
	t.Helper()
	readProblem(t, response, http.StatusPreconditionRequired)
}

// AssertPreconditionFailed asserts that the write's If-Match names an older
// version: a 412 problem with the record as it is now, and its ETag.
func AssertPreconditionFailed(t testing.TB, response *webtest.Response) {
	t.Helper()
	problem := readProblem(t, response, http.StatusPreconditionFailed)
	if len(problem.Record) == 0 || problem.Record.Kind() != '{' {
		t.Fatalf("halogentest: expected a 412 with the record as it is now: %s", response.Body)
	}
	if response.Header.Get("ETag") == "" {
		t.Fatalf("halogentest: expected a 412 with the record's ETag")
	}
}

// AssertRunQueued asserts that the action is queued: a 202 whose Location is
// the run's, under /api/runs/.
func AssertRunQueued(t testing.TB, response *webtest.Response) {
	t.Helper()
	response.AssertStatus(http.StatusAccepted)
	if location := response.Header.Get("Location"); !strings.Contains(location, "/api/runs/") {
		t.Fatalf("halogentest: expected a 202 whose Location is a run under /api/runs/, got %q", location)
	}
}

func readProblem(t testing.TB, response *webtest.Response, status int) httpapi.Problem {
	t.Helper()
	if response.Status != status {
		t.Fatalf("halogentest: expected a %d problem, got a %d: %s", status, response.Status, response.Body)
	}
	if contentType := response.Header.Get("Content-Type"); !strings.HasPrefix(contentType, httpapi.ContentType) {
		t.Fatalf("halogentest: expected %s, got %q: %s", httpapi.ContentType, contentType, response.Body)
	}
	if err := Validate("errors.schema.json#/$defs/Problem", []byte(response.Body)); err != nil {
		t.Fatalf("halogentest: the problem of a %d breaks the contract: %v", status, err)
	}
	var problem httpapi.Problem
	if err := json.Unmarshal([]byte(response.Body), &problem); err != nil {
		t.Fatalf("halogentest: the problem of a %d: %v", status, err)
	}

	return problem
}
