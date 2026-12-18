// Package admin holds the samples of "Add the in-panel assistant".
package admin

//#region integrations/assistant/turn-on
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"

	"shop/admin"
	"shop/models"
)

// WithAssistant turns the assistant on for the team, in the store's words.
func WithAssistant(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Conversations(admin.Conversations).Assistant(assistant.New().
		Description("Ask about the orders, the customers and the catalog.").
		Suggestions("Which orders wait to ship?", "Which products run low?").
		Instructions("An order ships once it is paid. A product runs low under ten units in stock."))
}

//#endregion integrations/assistant/turn-on
