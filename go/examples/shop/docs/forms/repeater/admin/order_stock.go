package admin

//#region forms/repeater/31
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// StockedItemsForm takes the units of each line that a save adds out of the
// stock, and puts those of a line that it removes back.
func StockedItemsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHasManyRepeater(&o.Items).
			Schema(stockedItemFields).
			AfterCreate(func(ctx context.Context, item *models.OrderItem) error {
				return restock(ctx, item.ProductID, -item.Quantity)
			}).
			AfterDelete(func(ctx context.Context, item *models.OrderItem) error {
				return restock(ctx, item.ProductID, item.Quantity)
			}),
	)
}

func stockedItemFields(i *models.OrderItem) []form.Component {
	return []form.Component{
		form.NewSelect(&i.ProductID).Relationship(&i.Product, &i.Product.Name).Label("Product").Required(),
		form.NewTextInput(&i.Quantity).Required().MinValue(1),
		form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
	}
}

func restock(ctx context.Context, productID int64, units int32) error {
	_, err := model.Query[models.Product]().WhereEq("id", productID).Increment(ctx, "stock", int64(units))

	return err
}

//#endregion forms/repeater/31
