package admin

//#region users-and-access/authorization/authorization-2
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// The staff ship to a customer's address; only an admin calls them.
var viewPhone = ability.New("ContactDetailsPolicy", "view_phone", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

// ContactForm shows the customer's phone number to admins.
func ContactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Country).Required(),
		form.NewTextInput(&c.Phone).Tel().MaxLength(32).VisibleFor(viewPhone),
	)
}

//#endregion users-and-access/authorization/authorization-2
