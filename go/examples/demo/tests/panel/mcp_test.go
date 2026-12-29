package panel

import (
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/laraveltest"
	"go.opentelemetry.io/otel/attribute"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// The newsroom's MCP server under The Forge, /admin/forge/mcp, past its
// resource server: what it tells an AI client about itself, the tools that it
// lists to the caller alone, the panel's own URL, which runs no call, the scope
// that a narrowed token steps up to, the calls a minute that it lets in, the
// span of each call, and MCP's own checks of each request.

const newsroomMCP = "/admin/forge/mcp"

func clientOf(t *testing.T, client *laraveltest.Client, role models.Role) *halogentest.MCP {
	t.Helper()

	return halogentest.NewMCP(t, client, "admin", newsroomMCP, tests.Staff(t, client.Context(), role))
}

// The viewers create nothing, so a viewer's client lists no create-record. An
// update that the list offers, since a post's own policy decides it, refuses a
// post that the viewer didn't write.
func TestAViewersClientCreatesNothingAndUpdatesNoColleaguesPost(t *testing.T) {
	client := tests.New(t)
	mcp := clientOf(t, client, models.RoleViewer).Scopes(ai.Scopes()...)

	mcp.Tools().AssertListed("describe-resources", "list-records", "get-record", "search-records").AssertNotListed("create-record")
	post := mcp.Tool("list-records", map[string]any{"resource": "posts", "per_page": 1}).AssertOK().Structured[struct {
		Records []struct {
			Key     string `json:"key"`
			Version any    `json:"version"`
		} `json:"records"`
	}]().Records[0]
	mcp.Tool("update-record", map[string]any{"resource": "posts", "key": post.Key, "version": post.Version, "values": map[string]any{"title": "Hijacked"}}).
		AssertToolError("forbidden")
}

type described struct {
	Resources []struct {
		Resource string   `json:"resource"`
		Tools    []string `json:"tools"`
	} `json:"resources"`
	PanelActions []struct {
		Name     string `json:"name"`
		Confirms bool   `json:"confirms"`
	} `json:"panelActions"`
}

// A title's roles answer the panel's checks, so the panel's own URL, outside
// both titles, runs no call: an admin's client reads the staff under a title,
// as the Staff page does.
func TestOutsideATitleTheServerRunsNoCall(t *testing.T) {
	client := tests.New(t)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	outside := halogentest.NewMCP(t, client, "admin", "/admin/mcp", admin)

	refused := outside.Call("tools/list", nil).AssertStatus(http.StatusForbidden)
	if !strings.Contains(refused.Body, "under the URL of one of yours") {
		t.Errorf("the refusal doesn't say where to call: %s", refused.Body)
	}
	outside.Tool("list-records", map[string]any{"resource": "staff"}).AssertStatus(http.StatusForbidden)
	clientOf(t, client, models.RoleAdmin).Tool("list-records", map[string]any{"resource": "staff"}).AssertOK()
}

func TestThe121stCallInAMinuteWaits(t *testing.T) {
	client := tests.New(t).FreezeSecond()
	mcp := clientOf(t, client, models.RoleEditor)
	describe := func() *halogentest.MCPToolResult {
		return mcp.Tool("describe-resources", map[string]any{"resource": "staff"})
	}

	for range 120 {
		describe().AssertOK()
	}
	refused := describe().AssertToolError("rate_limited")
	if wait := refused.Structured[struct {
		RetryAfter int `json:"retryAfter"`
	}]().RetryAfter; wait < 1 {
		t.Errorf("the client waits %d seconds", wait)
	}

	// Listing the tools doesn't count, and the limit gives calls back as time
	// passes.
	mcp.Tools()
	client.Travel(time.Minute)
	describe().AssertOK()
}

func TestThe31stWriteInAMinuteWaitsWhileTheReadsGoOn(t *testing.T) {
	client := tests.New(t).FreezeSecond()
	mcp := clientOf(t, client, models.RoleEditor).Scopes(ai.Scopes()...)
	run := func() *halogentest.MCPToolResult {
		return mcp.Tool("run-action", map[string]any{"action": "drop-database"})
	}

	for range 30 {
		run().AssertToolError("not_found")
	}
	run().AssertToolError("rate_limited")
	mcp.Tool("describe-resources", map[string]any{"resource": "staff"}).AssertOK()
}

func TestEachCallOpensASpanOfItsToolAndResourceWithoutItsArguments(t *testing.T) {
	recorder := tracetest.NewSpanRecorder()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.TracerProvider = sdktrace.NewTracerProvider(sdktrace.WithSpanProcessor(recorder))
	}))
	mcp := clientOf(t, client, models.RoleEditor)
	const secret = "Embargoed hire"
	recorder.Reset()

	mcp.Tool("list-records", map[string]any{"resource": "staff", "search": secret}).AssertOK()
	mcp.Tool("list-records", map[string]any{"resource": secret}).AssertToolError("not_found")

	var calls [][]attribute.KeyValue
	for _, span := range recorder.Ended() {
		if span.Name() == "halogen.mcp" {
			calls = append(calls, span.Attributes())
		}
		if span.Name() == "halogen.mcp" || strings.HasPrefix(span.Name(), "halogen.") {
			for _, held := range span.Attributes() {
				if strings.Contains(held.Value.AsString(), secret) {
					t.Errorf("the span %s holds %s", span.Name(), held.Value.AsString())
				}
			}
		}
	}
	tool := attribute.String("halogen.tool", "list-records")
	if len(calls) != 2 || !slices.Equal(calls[0], []attribute.KeyValue{tool, attribute.String("halogen.resource", "staff")}) || !slices.Equal(calls[1], []attribute.KeyValue{tool}) {
		t.Errorf("the calls' spans hold %v", calls)
	}
}

func TestACallToAToolThatTheServerDoesntHaveIsAnInvalidRequest(t *testing.T) {
	client := tests.New(t)

	clientOf(t, client, models.RoleEditor).Call("tools/call", map[string]any{"name": "drop-database", "arguments": map[string]any{}}).AssertErrorCode(-32602)
}

func TestAClientMustTakeAnEventStream(t *testing.T) {
	client := tests.New(t)
	clientOf(t, client, models.RoleEditor).WithHeader("Accept", "application/json").Call("tools/list", nil).AssertStatus(http.StatusBadRequest)
}

func TestAnEditorsAgentPurgesTheWebsitesCacheOnceSheConfirmsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	generation := func() int64 {
		t.Helper()
		held, _, err := cache.Get[int64](ctx, admin.PageCacheGeneration)
		if err != nil {
			t.Fatal(err)
		}
		return held
	}
	before := generation()
	mcp := clientOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions)

	mcp.Tools().AssertListed("run-action")
	if actions := mcp.Tool("describe-resources", nil).AssertOK().Structured[described]().PanelActions; len(actions) != 1 || actions[0].Name != "purge-cache" || !actions[0].Confirms {
		t.Errorf("the panel's actions are %+v", actions)
	}
	purge := map[string]any{"action": "purge-cache"}
	asked := mcp.Tool("run-action", purge)
	// The editor reads Vietnamese, as her client's question does.
	if message := asked.AssertInputRequired(); message != "Xóa bộ nhớ đệm của trang web?" {
		t.Errorf("the client asks %q", message)
	}
	if generation() != before {
		t.Error("the cache is purged before she answers")
	}
	mcp.Accept(asked).AssertOK().AssertStructured(map[string]any{"resource": nil, "action": "purge-cache", "outcomes": []any{}})
	if after := generation(); after != before+1 {
		t.Errorf("the cache is at its generation %d, not %d", after, before+1)
	}

	// An action of the panel's pages asks for actions over every resource,
	// which a token narrowed to the staff lacks.
	clientOf(t, client, models.RoleEditor).Scopes(ai.ScopeRead, ai.ScopeActions).Only("staff").Tool("run-action", purge).AssertForbidden()
	// A viewer's agent neither reads of it nor runs it, by the page's own
	// check.
	viewer := clientOf(t, client, models.RoleViewer).Scopes(ai.ScopeRead, ai.ScopeActions)
	if actions := viewer.Tool("describe-resources", nil).AssertOK().Structured[described]().PanelActions; len(actions) > 0 {
		t.Errorf("a viewer's agent reads of %+v", actions)
	}
	viewer.Tool("run-action", purge).AssertToolError("forbidden")
	if after := generation(); after != before+1 {
		t.Errorf("a refused purge moved the cache to %d", after)
	}
}
