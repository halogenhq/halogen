package admin

//#region integrations/assistant/visible-for
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// UseAssistant lets the admins ask the assistant, and the rest of the team
// works in the panel's pages.
func UseAssistant() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin asks the assistant.")
	}
}

// AdminsAssistant is the assistant that the admins alone open.
func AdminsAssistant() *assistant.Assistant {
	return assistant.New().VisibleFor(UseAssistant)
}

//#endregion integrations/assistant/visible-for
