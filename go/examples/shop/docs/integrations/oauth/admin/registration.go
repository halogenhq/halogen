package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"

	"shop/models"
)

//#region integrations/oauth/dynamic-registration

// WithRegistration lets a client register itself.
func WithRegistration(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.OAuth(ai.NewOAuthServer("halogen_oauth").DynamicClientRegistration())
}

//#endregion integrations/oauth/dynamic-registration
