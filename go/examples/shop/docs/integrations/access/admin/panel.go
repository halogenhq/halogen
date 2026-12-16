// Package admin holds the panel and the grant for "Give clients scoped
// access".
package admin

//#region integrations/access/1
import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// AccessTokens keeps the tokens that the team creates, each for a month at
// most.
var AccessTokens = ai.NewAccessTokens("halogen_access_tokens").
	Prefix("shop_").
	MaxLifetime(30 * 24 * time.Hour)

// Panel lets a client with a token read the orders and the products.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(AccessTokens).
		MCP(mcp.New()).
		DatabaseNotifications(Notifications).
		Resources(Orders(), Customers(), OrderItems(), Products(), Categories(), Tags())
}

//#endregion integrations/access/1
