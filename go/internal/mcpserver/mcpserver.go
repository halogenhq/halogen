// Package mcpserver serves a panel's MCP server over the protocol's stateless
// streamable HTTP transport, with the official SDK. Only package mcp imports
// it, for a host whose panel has an MCP server.
package mcpserver

import (
	"context"
	"encoding/json"
	"errors"
	"log/slog"
	"net/http"
	"slices"
	"strings"
	"sync/atomic"
	"time"

	"github.com/google/uuid"
	"github.com/modelcontextprotocol/go-sdk/jsonrpc"
	"github.com/modelcontextprotocol/go-sdk/mcp"

	"halogenhq.dev/halogen/internal/mcpwire"
)

const (
	tasksExtension = "io.modelcontextprotocol/tasks"
	uiExtension    = "io.modelcontextprotocol/ui"
	documentType   = "text/html;profile=mcp-app"
	// The first protocol whose results ask the user something.
	statelessProtocol = "2026-07-28"
	sessionHeader     = "Mcp-Session-Id"
	// How the session's ID of a client that draws starts. It opens nothing
	// that a client couldn't declare itself, so it is neither signed nor
	// stored.
	drawingSession = "screens."
)

// Serve answers the request of r with panel, as JSON, into w, which holds the
// whole answer.
func Serve(w http.ResponseWriter, r *http.Request, panel mcpwire.Server) {
	client := &drawing{kept: strings.HasPrefix(r.Header.Get(sessionHeader), drawingSession)}
	server := newServer(panel, client)
	mcp.NewStreamableHTTPHandler(func(*http.Request) *mcp.Server { return server }, &mcp.StreamableHTTPOptions{
		Stateless:    true,
		JSONResponse: true,
		Logger:       slog.New(slog.DiscardHandler),
		// A panel behind a proxy on its own machine answers to its public host. The panel checks the request's
		// Origin, and its credential is a bearer token, which a browser never sends on its own.
		DisableLocalhostProtection: true,
	}).ServeHTTP(w, r)
	if client.declared.Load() {
		w.Header().Set(sessionHeader, drawingSession+uuid.NewString())
	}
}

// drawing is what a request says of whether its client draws the server's
// documents. A client older than statelessProtocol says so once, at
// initialize, and sends the session's ID back with each later request.
type drawing struct {
	kept     bool
	declared atomic.Bool
}

func (d *drawing) by(request interface {
	ProtocolVersion() string
	ClientCapabilities() *mcp.ClientCapabilities
}) bool {
	return request.ProtocolVersion() < statelessProtocol && d.kept || drawsDocuments(request.ClientCapabilities())
}

func drawsDocuments(capabilities *mcp.ClientCapabilities) bool {
	if capabilities == nil {
		return false
	}
	declared, _ := capabilities.Extensions[uiExtension].(map[string]any)
	types, _ := declared["mimeTypes"].([]any)

	return slices.Contains(types, any(documentType))
}

func newServer(panel mcpwire.Server, client *drawing) *mcp.Server {
	info := panel.Info()
	implementation := &mcp.Implementation{Name: info.Name, Title: info.Title, Version: info.Version, WebsiteURL: info.Website}
	if info.Icon != "" {
		implementation.Icons = []mcp.Icon{{Source: info.Icon}}
	}
	capabilities := &mcp.ServerCapabilities{Tools: &mcp.ToolCapabilities{}}
	capabilities.AddExtension(tasksExtension, nil)
	server := mcp.NewServer(implementation, &mcp.ServerOptions{
		Instructions: info.Instructions,
		Capabilities: capabilities,
		Logger:       slog.New(slog.DiscardHandler),
	})
	server.AddReceivingMiddleware(answering(panel, client))
	for method, answer := range map[string]func(ctx context.Context, session *mcp.ServerSession, params *taskParams) (mcp.Result, error){
		"tasks/get": func(_ context.Context, _ *mcp.ServerSession, params *taskParams) (mcp.Result, error) {
			task, err := panel.Task(params.TaskID)
			if err != nil {
				return nil, wireError(err)
			}
			return taskResult("complete", task), nil
		},
		"tasks/cancel": func(_ context.Context, _ *mcp.ServerSession, params *taskParams) (mcp.Result, error) {
			if err := panel.CancelTask(params.TaskID); err != nil {
				return nil, wireError(err)
			}
			return &acknowledged{ResultType: "complete"}, nil
		},
	} {
		if err := mcp.AddReceivingCustomMethod(server, method, following(answer)); err != nil {
			panic(err)
		}
	}

	return server
}

// answering answers the methods of tools itself. The SDK's own list is sorted by name and refuses the call of a tool
// that it doesn't hold, where a panel's has an order, and a call of a tool outside the client's reach says what it
// lacks.
func answering(panel mcpwire.Server, client *drawing) mcp.Middleware {
	return func(next mcp.MethodHandler) mcp.MethodHandler {
		return func(ctx context.Context, method string, request mcp.Request) (mcp.Result, error) {
			switch request := request.(type) {
			case *mcp.ListToolsRequest:
				return list(panel, request, client.by(request))
			case *mcp.CallToolRequest:
				return call(panel, request, client.by(request))
			case *mcp.ListResourcesRequest:
				if client.by(request) {
					return documents(panel)
				}
			case *mcp.ReadResourceRequest:
				if mcp.HasParams(request) && client.by(request) {
					return document(panel, request.Params.URI)
				}
			}
			result, err := next(ctx, method, request)
			switch result := result.(type) {
			case *mcp.InitializeResult:
				declared := request.(*mcp.ServerRequest[*mcp.InitializeParams]).Params.Capabilities
				if err == nil && drawsDocuments(declared) && panel.ShowsScreens() {
					client.declared.Store(true)
					offerDocuments(result.Capabilities)
				}
			case *mcp.DiscoverResult:
				if err == nil && drawsDocuments(request.(*mcp.ServerRequest[*mcp.DiscoverParams]).ClientCapabilities()) && panel.ShowsScreens() {
					offerDocuments(result.Capabilities)
				}
			}

			return result, err
		}
	}
}

// offerDocuments says what the server has for a client that draws, to such a
// client alone.
func offerDocuments(capabilities *mcp.ServerCapabilities) {
	capabilities.AddExtension(uiExtension, nil)
	capabilities.Resources = &mcp.ResourceCapabilities{}
}

// A listing differs by user and credential, so no client or proxy reuses one.
func list(panel mcpwire.Server, request *mcp.ListToolsRequest, draws bool) (mcp.Result, error) {
	if mcp.HasParams(request) && request.Params.Cursor != "" {
		return nil, &jsonrpc.Error{Code: jsonrpc.CodeInvalidParams, Message: "The tools are on one page: send no cursor."}
	}
	tools, err := panel.Tools(draws)
	if err != nil {
		return nil, wireError(err)
	}
	listed := &mcp.ListToolsResult{Tools: make([]*mcp.Tool, 0, len(tools)), Cacheable: mcp.Cacheable{CacheScope: "private"}}
	for _, tool := range tools {
		hints := &mcp.ToolAnnotations{ReadOnlyHint: tool.ReadOnly, IdempotentHint: tool.Idempotent, OpenWorldHint: new(false)}
		if !tool.ReadOnly {
			hints.DestructiveHint = new(tool.Destructive)
		}
		definition := &mcp.Tool{Name: tool.Name, Title: tool.Title, Description: tool.Description, InputSchema: tool.Input, Annotations: hints}
		if tool.Output != nil {
			definition.OutputSchema = tool.Output
		}
		if tool.Document != "" {
			definition.Meta = mcp.Meta{"ui": map[string]any{"resourceUri": tool.Document}}
		}
		listed.Tools = append(listed.Tools, definition)
	}

	return listed, nil
}

// The document is the same for everybody, and its address changes with it.
func documents(panel mcpwire.Server) (mcp.Result, error) {
	listed := &mcp.ListResourcesResult{Resources: []*mcp.Resource{}, Cacheable: mcp.Cacheable{CacheScope: "private"}}
	document, err := panel.Document("")
	if err != nil {
		return nil, wireError(err)
	}
	if document != nil {
		listed.Resources = append(listed.Resources, &mcp.Resource{
			URI: document.URI, Name: document.Name, Title: document.Title, Description: document.Description, MIMEType: documentType,
		})
	}

	return listed, nil
}

func document(panel mcpwire.Server, uri string) (mcp.Result, error) {
	document, err := panel.Document(uri)
	if err != nil {
		return nil, wireError(err)
	}
	if document == nil {
		return nil, mcp.ResourceNotFoundError(uri)
	}

	return &mcp.ReadResourceResult{
		Contents: []*mcp.ResourceContents{{
			URI: uri, MIMEType: documentType, Text: document.HTML, Meta: mcp.Meta{"ui": map[string]any{"prefersBorder": true}},
		}},
		Cacheable: mcp.Cacheable{CacheScope: "private"},
	}, nil
}

func call(panel mcpwire.Server, request *mcp.CallToolRequest, draws bool) (mcp.Result, error) {
	if !mcp.HasParams(request) {
		return nil, &jsonrpc.Error{Code: jsonrpc.CodeInvalidParams, Message: "Name the tool that the call runs."}
	}
	params := request.Params
	asked := mcpwire.Call{
		Tool:           params.Name,
		Arguments:      []byte(params.Arguments),
		State:          params.RequestState,
		Answers:        map[string]mcpwire.Answer{},
		TakesQuestions: request.ProtocolVersion() >= statelessProtocol,
		Draws:          draws,
	}
	for id, response := range params.InputResponses {
		if elicited, ok := response.(*mcp.ElicitResult); ok {
			asked.Answers[id] = mcpwire.Answer{Accepted: elicited.Action == "accept", Content: elicited.Content}
		}
	}
	if capabilities := request.ClientCapabilities(); capabilities != nil {
		asked.Elicitation = elicitationOf(capabilities.Elicitation)
		asked.TakesTasks = followsTasks(capabilities)
	}
	result, err := panel.Call(asked)
	if err != nil {
		return nil, wireError(err)
	}
	if result.Task != nil {
		return taskResult("task", *result.Task), nil
	}

	return toolResult(result), nil
}

// The protocol reads an elicitation without a mode as forms alone.
func elicitationOf(declared *mcp.ElicitationCapabilities) mcpwire.Elicitation {
	switch {
	case declared == nil:
		return mcpwire.ElicitsNothing
	case declared.Form == nil && declared.URL != nil:
		return mcpwire.ElicitsURLs
	}

	return mcpwire.ElicitsForms
}

func followsTasks(capabilities *mcp.ClientCapabilities) bool {
	if capabilities == nil {
		return false
	}
	_, ok := capabilities.Extensions[tasksExtension]

	return ok
}

func toolResult(result mcpwire.Result) *mcp.CallToolResult {
	if question := result.Question; question != nil {
		form := &mcp.ElicitParams{Mode: "form", Message: question.Message, RequestedSchema: question.Schema}
		if question.URL != "" {
			form = &mcp.ElicitParams{Mode: "url", Message: question.Message, URL: question.URL}
		}
		return &mcp.CallToolResult{
			Content:       []mcp.Content{},
			InputRequests: mcp.InputRequestMap{question.ID: form},
			RequestState:  question.State,
		}
	}

	return &mcp.CallToolResult{
		Content:           []mcp.Content{&mcp.TextContent{Text: result.Text}},
		StructuredContent: json.RawMessage(result.Structured),
		IsError:           result.IsError,
		Meta:              result.Meta,
	}
}

type taskParams struct {
	mcp.ParamsBase
	TaskID string `json:"taskId"`
}

// following refuses a client that doesn't declare the extension, as its specification has it.
func following(answer func(ctx context.Context, session *mcp.ServerSession, params *taskParams) (mcp.Result, error)) func(ctx context.Context, session *mcp.ServerSession, params *taskParams) (mcp.Result, error) {
	return func(ctx context.Context, session *mcp.ServerSession, params *taskParams) (mcp.Result, error) {
		if declared := session.InitializeParams(); declared == nil || !followsTasks(declared.Capabilities) {
			required := &mcp.ClientCapabilities{}
			required.AddExtension(tasksExtension, nil)
			data, err := json.Marshal(mcp.MissingRequiredClientCapabilityData{RequiredCapabilities: required})
			if err != nil {
				return nil, err
			}
			return nil, &jsonrpc.Error{Code: mcp.CodeMissingRequiredClientCapabilities, Message: "The client declares no tasks.", Data: data}
		}
		if params == nil || params.TaskID == "" {
			return nil, &jsonrpc.Error{Code: jsonrpc.CodeInvalidParams, Message: "Name the task in taskId."}
		}

		return answer(ctx, session, params)
	}
}

// The task's members are the result's own, and a completed one holds the result of the call that started it.
type task struct {
	mcp.ResultBase
	ResultType     string              `json:"resultType"`
	TaskID         string              `json:"taskId"`
	Status         mcpwire.TaskStatus  `json:"status"`
	StatusMessage  string              `json:"statusMessage,omitempty"`
	CreatedAt      string              `json:"createdAt"`
	LastUpdatedAt  string              `json:"lastUpdatedAt"`
	TTLMs          int64               `json:"ttlMs"`
	PollIntervalMs int64               `json:"pollIntervalMs"`
	Result         *mcp.CallToolResult `json:"result,omitempty"`
}

type acknowledged struct {
	mcp.ResultBase
	ResultType string `json:"resultType"`
}

func taskResult(resultType string, of mcpwire.Task) *task {
	result := &task{
		ResultType:     resultType,
		TaskID:         of.ID,
		Status:         of.Status,
		StatusMessage:  of.Message,
		CreatedAt:      of.Created.UTC().Format(time.RFC3339),
		LastUpdatedAt:  of.Updated.UTC().Format(time.RFC3339),
		TTLMs:          of.Lifetime.Milliseconds(),
		PollIntervalMs: of.Interval.Milliseconds(),
	}
	if of.Result != nil {
		result.Result = toolResult(*of.Result)
	}

	return result
}

// Any other error's text stays on the server.
func wireError(err error) error {
	if known, ok := errors.AsType[*mcpwire.Error](err); ok {
		return &jsonrpc.Error{Code: known.Code, Message: known.Message}
	}

	return &jsonrpc.Error{Code: jsonrpc.CodeInternalError, Message: "Server Error"}
}
