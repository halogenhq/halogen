// Package mcp declares a panel's MCP server, through which AI clients such as
// Claude and ChatGPT read and write its records as one of its users.
//
// A call goes through the pages' own policies, tenants, hidden fields,
// validation and hooks. What a client may do is what the resource's AI function
// opens, the credential grants and the user's policies allow, all three.
package mcp

import (
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/mcpserver"
)

// MCP is the settings of a panel's MCP server, which Panel.MCP serves at the
// panel's /mcp.
type MCP struct {
	mcpBinding

	settings bind.MCP
}

// Its own name keeps the binding's type out of the documentation.
type mcpBinding = bind.MCPBinding

// New returns a server that takes requests from the panel's own origin and
// from clients outside a browser, 120 calls a minute from a user, of which 30
// write:
//
//	panel.AccessTokens(ai.NewAccessTokens("halogen_access_tokens")).MCP(mcp.New())
func New() *MCP {
	m := &MCP{settings: bind.MCP{RateLimit: 120, WriteRateLimit: 30, Serve: mcpserver.Serve}}
	m.mcpBinding = m.bindMCP

	return m
}

// AllowedOrigins lets pages of origins, such as "https://claude.ai", call the
// server, beside the panel's own. It refuses a request whose Origin is any
// other with a 403, since a page that rebinds its DNS name could reach the
// server otherwise.
func (m *MCP) AllowedOrigins(origins ...string) *MCP {
	for _, origin := range origins {
		m.settings.AllowedOrigins = append(m.settings.AllowedOrigins, bind.NormalizedOrigin(origin))
	}

	return m
}

// Instructions sets what a client's model reads about the application as it
// connects, after Halogen's own sentences, such as how an order ships. It
// widens nothing that a call may do.
func (m *MCP) Instructions(instructions string) *MCP {
	m.settings.Instructions = instructions

	return m
}

// RateLimit sets how many tools a user calls a minute, across their tokens and
// clients, 120 unless set. A call over it is an error that says when
// to try again.
func (m *MCP) RateLimit(perMinute int) *MCP {
	m.settings.RateLimit = perMinute

	return m
}

// WriteRateLimit sets how many of those calls may write a record or run an
// action, 30 a minute unless set.
func (m *MCP) WriteRateLimit(perMinute int) *MCP {
	m.settings.WriteRateLimit = perMinute

	return m
}

// Action opens A to a credential whose actions scope reaches every resource:
// an action that the panel's Actions adds, under its own access check, or the
// header action of one of the panel's pages, under the page's check too:
//
//	mcp.New().Action[actions.ClearCache]()
//
// The panel fails to boot when nothing of it runs A, or when several do.
func (m *MCP) Action[A any]() *MCP {
	m.settings.Actions = bind.AddActionRef(m.settings.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return m
}

// WithoutScreens leaves out show-screen, the tool that shows a table, figures
// or a record as a card in the chat of a client that draws one.
func (m *MCP) WithoutScreens() *MCP {
	m.settings.WithoutScreens = true

	return m
}

func (m *MCP) bindMCP() bind.MCP { return m.settings }
