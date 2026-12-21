package admin

//#region panels/notifications/database-6
import (
	"context"

	"go.laravel.com/model"
	"go.laravel.com/notification"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellSoldOut tells every admin that product sold out, from the queue.
func TellSoldOut(ctx context.Context, product *models.Product) error {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return err
	}
	recipients := make([]any, len(admins))
	for i := range admins {
		recipients[i] = &admins[i]
	}
	soldOut := halogen.NewNotification(product.Name + " sold out").Status(schema.StatusDanger)

	return notification.Queue(ctx, soldOut, recipients...)
}

//#endregion panels/notifications/database-6

//#region panels/notifications/database-7

// SoldOutNotification is the earbuds' sold-out notice, as the bell stores
// it.
func SoldOutNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds sold out").Status(schema.StatusDanger)
}

//#endregion panels/notifications/database-7
