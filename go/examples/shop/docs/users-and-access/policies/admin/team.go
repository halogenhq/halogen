package admin

//#region users-and-access/policies/revoke-ai-access
import (
	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// TeamPolicy also lets an admin revoke a colleague's AI access.
func TeamPolicy() halogen.Policy[models.User, models.User] {
	member := func(*models.User) auth.Ability[models.User] { return adminsOnly() }

	return halogen.Policy[models.User, models.User]{
		ViewAny:        adminsOnly,
		Create:         adminsOnly,
		Update:         member,
		Delete:         member,
		RevokeAIAccess: member,
	}
}

//#endregion users-and-access/policies/revoke-ai-access
