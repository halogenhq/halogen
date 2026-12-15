// Package admin holds the store's account controls in Customize the user menu.
package admin

//#region panels/user-menu/1
import (
	"context"
	"fmt"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel puts the storefront and order cleanup in separate menu groups.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		UserMenuItems(
			navigation.NewMenuItem[models.User]("Storefront").URL("https://shop.example.com").Icon(schema.IconStore).OpenURLInNewTab(),
			navigation.NewMenuItem[models.User]("Help center").URL("https://help.shop.example.com").Icon(schema.IconLifeBuoy).OpenURLInNewTab(),
		).
		UserMenuItems(navigation.NewActionMenuItem[models.User](action.NewUserMenuAction(CancelUnpaidOrders{})))
}

// CancelUnpaidOrders closes orders that have waited over a week for payment.
type CancelUnpaidOrders struct{}

// Definition asks the admin to confirm the cutoff.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").Icon(schema.IconCircleX).Color("danger").
		RequiresConfirmation().ModalDescription("Cancel orders pending for more than 7 days.")
}

// Authorize reserves cancellation for admins.
func (CancelUnpaidOrders) Authorize(_ context.Context, u *models.User) error {
	return auth.Allow(u.Role == models.RoleAdmin)
}

// Handle checks payment status in the update itself.
func (CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	count, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).
		Where("placed_at", "<", date.Now(ctx).Add(-7*24*time.Hour)).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled, "lock_version": db.Raw("lock_version + 1")})
	if err != nil {
		return nil, err
	}
	return action.Success(fmt.Sprintf("Orders cancelled: %d", count)), nil
}

//#endregion panels/user-menu/1
