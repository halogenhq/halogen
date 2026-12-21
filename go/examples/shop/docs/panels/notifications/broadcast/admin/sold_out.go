package admin

//#region panels/notifications/broadcast-4
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AnnounceSoldOut tells every admin who has the panel open that product sold
// out.
func AnnounceSoldOut(ctx context.Context, product *models.Product) error {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return err
	}
	soldOut := halogen.NewNotification(product.Name + " sold out").Status(schema.StatusDanger)
	for _, admin := range admins {
		if err := soldOut.Broadcast(ctx, admin); err != nil {
			return err
		}
	}

	return nil
}

//#endregion panels/notifications/broadcast-4

//#region panels/notifications/broadcast-5

// SoldOutNotification is the earbuds' sold-out notice, as a connected page
// shows it.
func SoldOutNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds sold out").Status(schema.StatusDanger)
}

//#endregion panels/notifications/broadcast-5
