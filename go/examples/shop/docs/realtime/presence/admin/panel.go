// Package admin configures the team in Show who else is editing.
package admin

//#region realtime/presence/1
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel identifies colleagues by name and role.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		Broadcasting().UserNameFunc(func(_ context.Context, user *models.User) string {
		return fmt.Sprintf("%s (%s)", user.Name, user.Role)
	})
}

//#endregion realtime/presence/1
