// Package admin identifies participants in docs/panels/realtime.md.
package admin

//#region panels/realtime/presence-1
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel identifies colleagues by name, role and picture.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Broadcasting().
		UserNameFunc(func(_ context.Context, user *models.User) string {
			return fmt.Sprintf("%s (%s)", user.Name, user.Role)
		}).
		UserAvatarFunc(func(user *models.User) *string {
			return new(fmt.Sprintf("/avatars/%d.png", user.ID))
		})
}

//#endregion panels/realtime/presence-1
