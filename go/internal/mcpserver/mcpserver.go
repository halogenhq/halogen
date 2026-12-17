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
	"time"

	"github.com/modelcontextprotocol/go-sdk/jsonrpc"
	"github.com/modelcontextprotocol/go-sdk/mcp"

	"halogenhq.dev/halogen/internal/mcpwire"
)

const (
	tasksExtension = "io.modelcontextprotocol/tasks"
	// The first protocol whose results ask the user something.
	statelessProtocol = "2026-07-28"
)

// Serve answers the request of r with panel, as JSON.
func Serve(w http.ResponseWriter, r *http.Request, panel mcpwire.Server) {
	server := newServer(panel)
	mcp.NewStreamableHTTPHandler(func(*http.Request) *mcp.Server { return server }, &mcp.StreamableHTTPOptions{
		Stateless:    true,
		JSONResponse: true,
		Logger:       slog.New(slog.DiscardHandler),
		// A panel behind a proxy on its own machine answers to its public host. The panel checks the request's
		// Origin, and its credential is a bearer token, which a browser never sends on its own.
		DisableLocalhostProtection: true,
	}).ServeHTTP(w, r)
}

func newServer(panel mcpwire.Server) *mcp.Server {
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
	server.AddReceivingMiddleware(answering(panel))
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
func answering(panel mcpwire.Server) mcp.Middleware {
	return func(next mcp.MethodHandler) mcp.MethodHandler {
		return func(ctx context.Context, method string, request mcp.Request) (mcp.Result, error) {
			switch request := request.(type) {
			case *mcp.ListToolsRequest:
				return list(panel, request)
			case *mcp.CallToolRequest:
				return call(panel, request)
			}
			return next(ctx, method, request)
		}
	}
}

// A listing differs by user and credential, so no client or proxy reuses one.
func list(panel mcpwire.Server, request *mcp.ListToolsRequest) (mcp.Result, error) {
	if mcp.HasParams(request) && request.Params.Cursor != "" {
		return nil, &jsonrpc.Error{Code: jsonrpc.CodeInvalidParams, Message: "The tools are on one page: send no cursor."}
	}
	tools, err := panel.Tools()
	if err != nil {
		return nil, wireError(err)
	}
	listed := &mcp.ListToolsResult{Tools: make([]*mcp.Tool, 0, len(tools)), Cacheable: mcp.Cacheable{CacheScope: "private"}}
	for _, tool := range tools {
		hints := &mcp.ToolAnnotations{ReadOnlyHint: tool.ReadOnly, IdempotentHint: tool.Idempotent, OpenWorldHint: new(false)}
		if !tool.ReadOnly {
			hints.DestructiveHint = new(tool.Destructive)
		}
		listed.Tools = append(listed.Tools, &mcp.Tool{
			Name: tool.Name, Title: tool.Title, Description: tool.Description,
			InputSchema: tool.Input, OutputSchema: tool.Output, Annotations: hints,
		})
	}

	return listed, nil
}

func call(panel mcpwire.Server, request *mcp.CallToolRequest) (mcp.Result, error) {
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
