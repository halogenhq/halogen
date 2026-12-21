package admin

//#region panels/navigation/user-menu-3
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// WithIdentity adds the member's role and portrait.
func WithIdentity() *halogen.Panel[models.User] {
	return Languages().UserNameFunc(func(_ context.Context, u *models.User) string {
		return fmt.Sprintf("%s (%s)", u.Name, u.Role)
	}).UserAvatarFunc(func(u *models.User) *string {
		return new(fmt.Sprintf("/avatars/%d.png", u.ID))
	})
}

//#endregion panels/navigation/user-menu-3
