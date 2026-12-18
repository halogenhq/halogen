// Package admin holds the samples of integrations/screens: the assistant's
// screens, which the team shares and which show the host's widgets.
package admin

//#region integrations/screens/assistant
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShareScreens lets the admins share the screens that they save with the
// rest of the team.
func ShareScreens() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// WithScreens keeps the conversations and the screens that the team saves,
// and offers the weekly revenue to a screen.
func WithScreens(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.
		Conversations(assistant.NewConversations("halogen_conversations")).
		Screens(assistant.NewScreens("halogen_screens")).
		Assistant(assistant.New().
			ShareScreensFor(ShareScreens).
			Widgets(halogenwidgets.New(widgets.RevenuePerWeek{})))
}

//#endregion integrations/screens/assistant
