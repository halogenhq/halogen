//go:build halogen_dev_mcp

package console

import (
	"context"
	"errors"
	"slices"

	"github.com/modelcontextprotocol/go-sdk/mcp"
	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/console"

	"halogenhq.dev/halogen/internal/devmcp/stdio"
)

func developmentCommands() []laravel.Command {
	return []laravel.Command{MCP{}}
}

// MCP is halogen:mcp, which serves Halogen's docs and the panels'
// declarations to a coding agent over the standard input and output. It
// reads and never writes, and answers only where APP_ENV is local or
// testing. Only a build with the tag halogen_dev_mcp has it.
type MCP struct{}

// Name returns the command's name.
func (MCP) Name() string { return "halogen:mcp" }

// Description returns the command's summary.
func (MCP) Description() string {
	return "Serve Halogen's docs and the panels' declarations to a coding agent"
}

// Run answers the agent until it closes the standard input.
func (MCP) Run(ctx context.Context, _ *console.Console) error {
	if slices.ContainsFunc(config.From(ctx).Log.Channels, func(channel config.LogChannel) bool { return channel.Name == "stdout" }) {
		return errors.New("`halogen:mcp` answers on the standard output, where the application writes its log: start it with `LOG_CHANNEL=stderr`")
	}

	return stdio.Serve(ctx, &mcp.StdioTransport{})
}
