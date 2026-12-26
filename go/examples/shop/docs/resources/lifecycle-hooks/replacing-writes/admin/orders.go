// Package admin holds the samples of the page "Lifecycle hooks and writes"
// (docs/resources/lifecycle-hooks.md) that a panel's package holds.
package admin

//#region resources/lifecycle-hooks/replacing-writes-1
import (
	"context"
	"errors"
	"strconv"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders gives an order that the team enters the next number, as the
// store's own orders take.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		CreateRecordFunc(func(ctx context.Context, order *models.Order) (*models.Order, error) {
			number, err := nextNumber(ctx)
			if err != nil {
				return nil, err
			}
			order.Number = number
			return order, model.Create(ctx, order)
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// nextNumber is the number after the last order's.
func nextNumber(ctx context.Context) (string, error) {
	last, err := model.Query[models.Order]().OrderByDesc("id").First(ctx)
	if _, missing := errors.AsType[*db.NotFoundError](err); err != nil && !missing {
		return "", err
	}
	number, err := strconv.ParseUint(last.Number, 10, 64)
	if err != nil {
		number = 10_000
	}

	return strconv.FormatUint(number+1, 10), nil
}

//#endregion resources/lifecycle-hooks/replacing-writes-1

var panels = halogen.For[models.User]()
