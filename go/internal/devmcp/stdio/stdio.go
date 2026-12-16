// Package stdio serves the tools of package devmcp over the Model Context
// Protocol, with the official SDK. Only halogen:mcp imports it, under its
// build tag, so that no other build of an application holds the SDK.
package stdio

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"log/slog"

	"github.com/modelcontextprotocol/go-sdk/mcp"

	"halogenhq.dev/halogen/internal/development"
	"halogenhq.dev/halogen/internal/devmcp"
)

// Serve answers the client at the other end of transport until it closes it,
// over the application of ctx. It lists no tool where the server is closed,
// and answers a call of one with the reason.
func Serve(ctx context.Context, transport mcp.Transport) error {
	definition := devmcp.Define()
	isOpen := devmcp.IsOpen(ctx)
	instructions := definition.Instructions
	if !isOpen {
		instructions = definition.Closed
	}
	server := mcp.NewServer(
		&mcp.Implementation{Name: "halogen", Title: "Halogen", Version: development.Version(), WebsiteURL: "https://halogenhq.dev"},
		&mcp.ServerOptions{
			Instructions: instructions,
			Logger:       slog.New(slog.DiscardHandler),
			Capabilities: &mcp.ServerCapabilities{Tools: &mcp.ToolCapabilities{}},
		},
	)
	if isOpen {
		for _, tool := range definition.Tools {
			server.AddTool(listed(tool), func(requested context.Context, request *mcp.CallToolRequest) (*mcp.CallToolResult, error) {
				return call(ctx, requested, tool, jsontext.Value(request.Params.Arguments)), nil
			})
		}
	} else {
		server.AddReceivingMiddleware(refusing(definition))
	}
	err := server.Run(ctx, transport)
	if errors.Is(err, context.Canceled) {
		return nil
	}

	return err
}

func listed(tool devmcp.Tool) *mcp.Tool {
	return &mcp.Tool{
		Name:         tool.Name,
		Title:        tool.Title,
		Description:  tool.Description,
		InputSchema:  tool.InputSchema,
		OutputSchema: tool.OutputSchema,
		Annotations: &mcp.ToolAnnotations{
			ReadOnlyHint:    tool.Annotations.ReadOnly,
			DestructiveHint: new(tool.Annotations.Destructive),
			IdempotentHint:  tool.Annotations.Idempotent,
			OpenWorldHint:   new(tool.Annotations.OpenWorld),
		},
	}
}

// The SDK's context ends with the request, but holds no application.
func call(app, requested context.Context, tool devmcp.Tool, arguments jsontext.Value) *mcp.CallToolResult {
	ctx, cancel := context.WithCancel(app)
	defer cancel()
	defer context.AfterFunc(requested, cancel)()
	answer, err := tool.Call(ctx, arguments)
	if err != nil {
		return refused(err)
	}

	return &mcp.CallToolResult{
		Content:           []mcp.Content{&mcp.TextContent{Text: string(answer)}},
		StructuredContent: answer,
	}
}

func refused(err error) *mcp.CallToolResult {
	return &mcp.CallToolResult{Content: []mcp.Content{&mcp.TextContent{Text: err.Error()}}, IsError: true}
}

func refusing(definition devmcp.Definition) mcp.Middleware {
	return func(next mcp.MethodHandler) mcp.MethodHandler {
		return func(ctx context.Context, method string, request mcp.Request) (mcp.Result, error) {
			if call, ok := request.(*mcp.CallToolRequest); ok {
				if _, known := devmcp.Find(call.Params.Name); known {
					return refused(development.Refusal(definition.Closed)), nil
				}
			}

			return next(ctx, method, request)
		}
	}
}
