package admin

//#region panels/collaboration/discussions-4
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ShippingDesk is what the shipping desk shows of the day's work.
type ShippingDesk struct {
	ToShip int `json:"to_ship"`
}

// admins lets the shop's admins tidy up the desk's discussion.
func admins() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// ShippingDeskPage is the desk where the team talks the day's parcels over.
func ShippingDeskPage() *halogen.Page[ShippingDesk, models.User] {
	orders := Orders()

	return halogen.NewPage[ShippingDesk]("Shipping desk", policies.ViewPanel).
		NavigationIcon(schema.IconTruck).
		Form(func(d *ShippingDesk) *form.Form {
			return form.New(entries.NewTextEntry(&d.ToShip).Label("Orders to ship"))
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*ShippingDesk, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			toShip, err := scoped.WhereEq("status", models.OrderStatusProcessing).Count(ctx)
			if err != nil {
				return nil, err
			}
			return &ShippingDesk{ToShip: toShip}, nil
		}).
		Discussions().
		ModerateDiscussionFor(admins)
}

//#endregion panels/collaboration/discussions-4
