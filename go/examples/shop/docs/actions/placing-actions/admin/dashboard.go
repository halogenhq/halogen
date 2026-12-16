package admin

//#region actions/placing-actions/3
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ArchiveSoldOut takes the active products that sold out off the store.
type ArchiveSoldOut struct{}

// Definition asks the admin to confirm before the products leave the store.
func (ArchiveSoldOut) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Archive sold-out products").
		Icon(schema.IconArchive).
		RequiresConfirmation()
}

// Authorize keeps the catalog to admins.
func (ArchiveSoldOut) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin changes the catalog.")
	}

	return nil
}

// Handle archives the active products with no units left.
func (ArchiveSoldOut) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	count, err := model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		WhereEq("stock", 0).
		Update(ctx, db.Values{"status": models.ProductStatusArchived})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Archived %d products.", count)), nil
}

// ShopDashboard is the panel's home page, whose header archives the
// products that sold out.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		HeaderActions(action.NewPageAction(ArchiveSoldOut{})).
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion actions/placing-actions/3
