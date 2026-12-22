package admin

//#region users-and-access/policies/lists
import (
	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// CategoryPolicy also decides who arranges, exports and imports the list, and
// who shares its views.
func CategoryPolicy() halogen.Policy[models.Category, models.User] {
	return halogen.Policy[models.Category, models.User]{
		ViewAny:    policies.ViewAnyCategories,
		Create:     policies.CreateCategory,
		Update:     policies.UpdateCategory,
		Delete:     policies.DeleteCategory,
		Reorder:    adminsOnly,
		Export:     adminsOnly,
		Import:     adminsOnly,
		ShareViews: adminsOnly,
	}
}

//#endregion users-and-access/policies/lists
