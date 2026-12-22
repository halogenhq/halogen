// Package admin holds the panel and the grants for "Access Tokens".
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

//#region integrations/access/1

// AccessTokens keeps the tokens that the team creates, each for a month at
// most.
var AccessTokens = ai.NewAccessTokens("halogen_access_tokens").
	Prefix("shop_").
	MaxLifetime(30 * 24 * time.Hour)

// WithTokens lets a client with a token call the panel's MCP server.
func WithTokens(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.AccessTokens(AccessTokens).MCP(mcp.New())
}

//#endregion integrations/access/1

// Panel serves Shop's resources to the clients, for the tests that boot it.
func Panel() *halogen.Panel[models.User] {
	return WithTokens(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags()))
}
