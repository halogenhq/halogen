package halogentest

import (
	"bytes"
	"encoding/json/v2"
	"maps"
	"net/http"
	"net/http/httptest"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ai"
)

const mcpProtocol = "2026-07-28"

// MCP is a client of a panel's MCP server for a test, which calls it as a user
// would from an AI client. Its first request creates a personal access token
// of the user's, called MCP client, with read over every resource unless
// Scopes and Only say otherwise, or uses the one that Token hands it, such as
// an OAuth access token. Each request sends MCP 2026-07-28's headers and
// _meta, and declares form elicitation unless Capabilities declares otherwise.
//
//	mcp := halogentest.NewMCP(t, client, "admin", "/admin/forge/mcp", editor).Scopes(ai.ScopeRead, ai.ScopeActions)
//	mcp.Tools().AssertListed("list-records", "run-action")
//	asked := mcp.Tool("run-action", map[string]any{"resource": "posts", "action": "publish", "keys": []int64{12}})
//	asked.AssertInputRequired()
//	mcp.Accept(asked).AssertOK()
//	mcp.Call("tools/call", map[string]any{"name": "unknown"}).AssertErrorCode(-32602)
type MCP struct {
	api          *API
	capabilities map[string]any
}

// NewMCP returns a client of the MCP server at endpoint, such as
// /admin/forge/mcp for a tenant's, of the panel whose ID is panel, which acts
// as user.
func NewMCP(t testing.TB, client *laraveltest.Client, panel, endpoint string, user auth.Authenticatable) *MCP {
	api := NewAPI(t, client, panel, endpoint, user)
	api.name = "MCP client"

	return &MCP{
		api:          api,
		capabilities: map[string]any{"elicitation": map[string]any{"form": map[string]any{}}},
	}
}

// Scopes grants the client's token scopes, such as ai.ScopeRead and
// ai.ScopeWrite, over every resource that Only leaves it.
func (m *MCP) Scopes(scopes ...ai.Scope) *MCP {
	m.api.Scopes(scopes...)

	return m
}

// Only narrows the client's token to the resources whose slugs are
// resources.
func (m *MCP) Only(resources ...string) *MCP {
	m.api.Only(resources...)

	return m
}

// OnlyTenants limits the client's token to tenants, as ai.Grant.OnlyTenants
// does: pointers to records of the panel's tenant model, such as &forge.
func (m *MCP) OnlyTenants[T any](tenants ...*T) *MCP {
	m.api.t.Helper()
	m.api.OnlyTenants(tenants...)

	return m
}

// Token calls the server with token, such as an OAuth access token that the
// test obtained, rather than a personal access token of its own.
func (m *MCP) Token(token string) *MCP {
	m.api.Token(token)

	return m
}

// Capabilities declares capabilities on each request in place of form
// elicitation alone, such as {"elicitation": {"url": {}}} for a client that
// opens URLs alone, {} for one that asks its user nothing, or
// {"extensions": {"io.modelcontextprotocol/tasks": {}}} for one that polls
// tasks.
func (m *MCP) Capabilities(capabilities map[string]any) *MCP {
	m.capabilities = capabilities

	return m
}

// WithHeader returns a copy of m that sends value in the header name in place
// of the one that the protocol asks for, such as a Mcp-Method that disagrees
// with the body. The copy shares m's token.
func (m *MCP) WithHeader(name, value string) *MCP {
	clone := *m
	clone.api = m.api.WithHeader(name, value)

	return &clone
}

// MCPResponse is the server's answer to a call, a JSON-RPC response.
type MCPResponse struct {
	*webtest.Response
	t testing.TB
}

// Call calls method with params, which may be nil.
func (m *MCP) Call(method string, params map[string]any) *MCPResponse {
	t := m.api.t
	t.Helper()
	params = maps.Clone(params)
	if params == nil {
		params = map[string]any{}
	}
	meta, _ := params["_meta"].(map[string]any)
	meta = maps.Clone(meta)
	if meta == nil {
		meta = map[string]any{}
	}
	for name, value := range map[string]any{
		"io.modelcontextprotocol/protocolVersion":    mcpProtocol,
		"io.modelcontextprotocol/clientCapabilities": m.capabilities,
	} {
		if _, ok := meta[name]; !ok {
			meta[name] = value
		}
	}
	params["_meta"] = meta
	body, err := json.Marshal(map[string]any{"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
	if err != nil {
		t.Fatalf("halogentest: the params of %s: %v", method, err)
	}
	request := httptest.NewRequest(http.MethodPost, m.api.root, bytes.NewReader(body))
	for name, value := range map[string]string{
		"Accept":               "application/json, text/event-stream",
		"Content-Type":         "application/json",
		"Authorization":        "Bearer " + m.api.credential(),
		"Mcp-Protocol-Version": mcpProtocol,
		"Mcp-Method":           method,
	} {
		request.Header.Set(name, value)
	}
	for _, of := range []string{"name", "uri", "taskId"} {
		if name, ok := params[of].(string); ok {
			request.Header.Set("Mcp-Name", name)
			break
		}
	}
	maps.Copy(request.Header, m.api.header)

	return &MCPResponse{m.api.client.WithoutRedirects().Do(request), t}
}

// Discover asks the server what it is and what it offers, server/discover.
func (m *MCP) Discover() *MCPResponse {
	m.api.t.Helper()

	return m.Call("server/discover", nil)
}

// Task reads the task whose ID is id, as a client polls it, tasks/get.
func (m *MCP) Task(id string) *MCPResponse {
	m.api.t.Helper()

	return m.Call("tasks/get", map[string]any{"taskId": id})
}

// CancelTask cancels the task whose ID is id, tasks/cancel.
func (m *MCP) CancelTask(id string) *MCPResponse {
	m.api.t.Helper()

	return m.Call("tasks/cancel", map[string]any{"taskId": id})
}

// MCPTools is what a server lists to a client.
type MCPTools struct {
	*MCPResponse
	listed []map[string]any
}

// Tools lists the tools that the client reaches, tools/list. It fails the
// test when the server doesn't list them.
func (m *MCP) Tools() *MCPTools {
	m.api.t.Helper()
	response := m.Call("tools/list", nil).AssertOK()
	tools, ok := response.Result()["tools"].([]any)
	if !ok {
		m.api.t.Fatalf("halogentest: tools/list answered no tools: %s", response.Body)
	}
	listed := make([]map[string]any, len(tools))
	for i, tool := range tools {
		listed[i], _ = tool.(map[string]any)
	}

	return &MCPTools{response, listed}
}

// Tool calls the tool name with arguments, tools/call.
func (m *MCP) Tool(name string, arguments map[string]any) *MCPToolResult {
	m.api.t.Helper()
	if arguments == nil {
		arguments = map[string]any{}
	}

	return m.callTool(map[string]any{"name": name, "arguments": arguments})
}

func (m *MCP) callTool(params map[string]any) *MCPToolResult {
	m.api.t.Helper()

	return &MCPToolResult{m.Call("tools/call", params), params}
}

// Accept calls the tool of asked, which asked the user to confirm it, again
// with the same arguments, the state that it gave the client to echo and the
// user's yes.
func (m *MCP) Accept(asked *MCPToolResult) *MCPToolResult {
	m.api.t.Helper()

	return m.Answer(asked, map[string]any{"action": "accept", "content": map[string]any{"confirm": true}})
}

// Decline calls the tool of asked again, as Accept does, with the user's no.
func (m *MCP) Decline(asked *MCPToolResult) *MCPToolResult {
	m.api.t.Helper()

	return m.Answer(asked, map[string]any{"action": "decline"})
}

// Cancel calls the tool of asked again, as Accept does, for a user who closed
// the question without an answer.
func (m *MCP) Cancel(asked *MCPToolResult) *MCPToolResult {
	m.api.t.Helper()

	return m.Answer(asked, map[string]any{"action": "cancel"})
}

// Answer calls the tool of asked again with answer, an elicitation's result,
// and the state that it gave the client to echo. It fails the test when asked
// asked nothing.
func (m *MCP) Answer(asked *MCPToolResult, answer map[string]any) *MCPToolResult {
	m.api.t.Helper()
	params := maps.Clone(asked.params)
	params["inputResponses"] = map[string]any{"confirm": answer}
	params["requestState"] = asked.RequestState()

	return m.callTool(params)
}

type rpcAnswer struct {
	Result map[string]any `json:"result"`
	Error  *struct {
		Code    int64  `json:"code"`
		Message string `json:"message"`
	} `json:"error"`
}

func (r *MCPResponse) answer() rpcAnswer {
	r.t.Helper()
	var answer rpcAnswer
	if err := json.Unmarshal([]byte(r.Body), &answer); err != nil {
		r.t.Fatalf("halogentest: expected a JSON-RPC response, got a %d: %s", r.Status, r.Body)
	}

	return answer
}

// AssertOK asserts that the call succeeded: a 200 with a JSON-RPC result.
func (r *MCPResponse) AssertOK() *MCPResponse {
	r.t.Helper()
	r.AssertStatus(http.StatusOK)
	if answer := r.answer(); answer.Error != nil || answer.Result == nil {
		r.t.Fatalf("halogentest: expected a JSON-RPC result, got %s", r.Body)
	}

	return r
}

// AssertErrorCode asserts that the server refused the call with the JSON-RPC
// error code, such as -32602 for an unknown tool.
func (r *MCPResponse) AssertErrorCode(code int64) *MCPResponse {
	r.t.Helper()
	if answer := r.answer(); answer.Error == nil || answer.Error.Code != code {
		r.t.Fatalf("halogentest: expected the JSON-RPC error %d, got %s", code, r.Body)
	}

	return r
}

// Result returns the JSON-RPC result, and fails the test when the answer holds
// none.
func (r *MCPResponse) Result() map[string]any {
	r.t.Helper()
	answer := r.answer()
	if answer.Result == nil {
		r.t.Fatalf("halogentest: expected a JSON-RPC result, got %s", r.Body)
	}

	return answer.Result
}

// Names returns the tools' names, in the server's order.
func (l *MCPTools) Names() []string {
	names := make([]string, len(l.listed))
	for i, tool := range l.listed {
		names[i], _ = tool["name"].(string)
	}

	return names
}

// AssertListed asserts that the server lists each of tools.
func (l *MCPTools) AssertListed(tools ...string) *MCPTools {
	l.t.Helper()
	for _, tool := range tools {
		if names := l.Names(); !slices.Contains(names, tool) {
			l.t.Fatalf("halogentest: expected %s among the tools, got %v", tool, names)
		}
	}

	return l
}

// AssertNotListed asserts that the server lists none of tools.
func (l *MCPTools) AssertNotListed(tools ...string) *MCPTools {
	l.t.Helper()
	for _, tool := range tools {
		if names := l.Names(); slices.Contains(names, tool) {
			l.t.Fatalf("halogentest: expected no %s among the tools, got %v", tool, names)
		}
	}

	return l
}

// Definition returns tool as the server lists it, with its input and output
// schemas, and fails the test when the server doesn't list it.
func (l *MCPTools) Definition(tool string) map[string]any {
	l.t.Helper()
	l.AssertListed(tool)

	return l.listed[slices.Index(l.Names(), tool)]
}

// MCPToolResult is what a tool answered.
type MCPToolResult struct {
	*MCPResponse
	params map[string]any
}

func at(value any, path ...string) any {
	for _, name := range path {
		object, _ := value.(map[string]any)
		value = object[name]
	}

	return value
}

// AssertOK asserts that the tool answered without an error, and without a
// question for the user.
func (r *MCPToolResult) AssertOK() *MCPToolResult {
	r.t.Helper()
	r.MCPResponse.AssertOK()
	result := r.Result()
	if result["isError"] == true || result["resultType"] == "input_required" {
		r.t.Fatalf("halogentest: expected the tool's answer, got %s", r.Body)
	}

	return r
}

// AssertInputRequired asserts that the call asks the user first, with a form
// of one required boolean and a state to echo, and returns the form's
// message.
func (r *MCPToolResult) AssertInputRequired() string {
	r.t.Helper()
	r.MCPResponse.AssertOK()
	result := r.Result()
	request := at(result, "inputRequests", "confirm")
	_, hasState := result["requestState"].(string)
	required, _ := at(request, "params", "requestedSchema", "required").([]any)
	if result["resultType"] != "input_required" || !hasState || at(request, "method") != "elicitation/create" ||
		at(request, "params", "mode") != "form" || !slices.Equal(required, []any{"confirm"}) ||
		at(request, "params", "requestedSchema", "properties", "confirm", "type") != "boolean" {
		r.t.Fatalf("halogentest: expected a form that asks the user to confirm, got %s", r.Body)
	}
	message, _ := at(request, "params", "message").(string)

	return message
}

// AssertInputRequiredAt asserts that the call asks the user to open url, a
// page of the panel.
func (r *MCPToolResult) AssertInputRequiredAt(url string) *MCPToolResult {
	r.t.Helper()
	r.MCPResponse.AssertOK()
	result := r.Result()
	request := at(result, "inputRequests", "confirm", "params")
	if result["resultType"] != "input_required" || at(request, "mode") != "url" || at(request, "url") != url {
		r.t.Fatalf("halogentest: expected a URL elicitation of %s, got %s", url, r.Body)
	}

	return r
}

// RequestState returns the state that the call gave the client to echo, and
// fails the test when it gave none.
func (r *MCPToolResult) RequestState() string {
	r.t.Helper()
	state, ok := r.Result()["requestState"].(string)
	if !ok {
		r.t.Fatalf("halogentest: expected a requestState, got %s", r.Body)
	}

	return state
}

// AssertTaskStarted asserts that the call started a task, which follows a
// queued run of an action, and returns the task's ID. Task and CancelTask
// find it where the queue keeps its batches, such as in the database, and
// AssertActionQueued reads the run from a fake, which keeps none.
func (r *MCPToolResult) AssertTaskStarted() string {
	r.t.Helper()
	r.MCPResponse.AssertOK()
	result := r.Result()
	id, _ := result["taskId"].(string)
	if result["resultType"] != "task" || result["status"] != "working" || id == "" {
		r.t.Fatalf("halogentest: expected a task that started, got %s", r.Body)
	}

	return id
}

// AssertToolError asserts that the tool answered the error code, such as
// not_found, forbidden, invalid, stale or rate_limited, which the model reads
// and corrects itself from.
func (r *MCPToolResult) AssertToolError(code string) *MCPToolResult {
	r.t.Helper()
	r.MCPResponse.AssertOK()
	result := r.Result()
	if result["isError"] != true || at(result, "structuredContent", "error") != code {
		r.t.Fatalf("halogentest: expected the tool error %s, got %s", code, r.Body)
	}

	return r
}

// AssertStructured asserts that the result's structuredContent holds
// expected, with any other keys, as AssertJSON reads a body.
func (r *MCPToolResult) AssertStructured(expected any) *MCPToolResult {
	r.t.Helper()
	r.AssertJSON(map[string]any{"result": map[string]any{"structuredContent": expected}})

	return r
}

// AssertUntrusted asserts that text, such as a record's value, comes in the
// result's text only within the boundary that marks the application's data.
func (r *MCPToolResult) AssertUntrusted(text string) *MCPToolResult {
	r.t.Helper()
	content := r.Text()
	_, rest, _ := strings.Cut(content, "\n<untrusted-data-")
	_, rest, _ = strings.Cut(rest, "\n")
	inside, _, _ := strings.Cut(rest, "\n</untrusted-data-")
	if !strings.Contains(inside, text) || strings.Count(content, text) != strings.Count(inside, text) {
		r.t.Fatalf("halogentest: expected %q within the untrusted data and nowhere else, got %s", text, content)
	}

	return r
}

// Structured returns the result's structuredContent as a T, such as a struct
// of what the test reads of a page of records.
func (r *MCPToolResult) Structured[T any]() T {
	r.t.Helper()
	var answer struct {
		Result struct {
			Structured *T `json:"structuredContent"`
		} `json:"result"`
	}
	if err := json.Unmarshal([]byte(r.Body), &answer); err != nil || answer.Result.Structured == nil {
		r.t.Fatalf("halogentest: expected a structuredContent of %T, got %s: %v", *new(T), r.Body, err)
	}

	return *answer.Result.Structured
}

// Text returns the result's text, and fails the test when it has none.
func (r *MCPToolResult) Text() string {
	r.t.Helper()
	content, _ := r.Result()["content"].([]any)
	if len(content) > 0 {
		if text, ok := at(content[0], "text").(string); ok {
			return text
		}
	}
	r.t.Fatalf("halogentest: expected a text, got %s", r.Body)

	return ""
}
