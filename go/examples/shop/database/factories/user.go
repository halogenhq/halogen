// Package factories makes the models that Shop's tests write: a member of
// the team, a customer, an order, a category and a product, as Laravel for
// Go's factories make them.
package factories

//#region getting-started/tutorial/set-up-4
import (
	"go.laravel.com/factory"

	"shop/models"
)

// User makes an admin whose password is "password", unless a state says
// otherwise.
var User = factory.New(func(fake *factory.Faker) models.User {
	return models.User{
		Name:            fake.Name(),
		Email:           fake.Unique().Email(),
		EmailVerifiedAt: new(fake.Now()),
		Password:        fake.Password(),
		Role:            models.RoleAdmin,
	}
})

// Staff makes the user one of the staff.
func Staff(_ *factory.Faker, user *models.User) {
	user.Role = models.RoleStaff
}

//#endregion getting-started/tutorial/set-up-4
