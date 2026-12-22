package admin

//#region panels/notifications/queue-to-database
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellAdmins tells every admin that product sold out, each in their own
// language.
func TellAdmins(ctx context.Context, product *models.Product) error {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return err
	}
	recipients := make([]auth.Authenticatable, len(admins))
	for i := range admins {
		recipients[i] = &admins[i]
	}

	return halogen.NewNotification(product.Name+" sold out").
		Status(schema.StatusDanger).
		QueueToDatabase(ctx, recipients...)
}

//#endregion panels/notifications/queue-to-database
