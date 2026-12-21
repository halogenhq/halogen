// Package admin holds the samples for docs/users-and-access/authorization.md.
package admin

//#region users-and-access/authorization/field-authorization-1
import (
	"context"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

func setsStatus() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// Orders returns the shop's order resource.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).Default(models.OrderStatusPending).EditableFor(setsStatus),
				form.NewDateTimePicker(&o.ShippedAt).VisibleFor(setsStatus),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion users-and-access/authorization/field-authorization-1

//#region users-and-access/authorization/field-authorization-2

// Shipment builds the order form.
func Shipment(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.ShippedAt).VisibleFor(setsStatus),
	)
}

//#endregion users-and-access/authorization/field-authorization-2

//#region users-and-access/authorization/field-authorization-3

// StatusSection builds the order form.
func StatusSection(o *models.Order) *form.Form {
	return form.New(
		form.NewSection("Status").VisibleFor(setsStatus).Schema(
			form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...).Default(models.OrderStatusPending),
			form.NewDateTimePicker(&o.ShippedAt),
		),
	)
}

//#endregion users-and-access/authorization/field-authorization-3

//#region users-and-access/authorization/field-authorization-4

// Placement builds the order form.
func Placement(o *models.Order) *form.Form {
	return form.New(
		form.NewHidden(&o.PlacedAt).FillOnCreateFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx).UTC(), nil
		}),
	)
}

//#endregion users-and-access/authorization/field-authorization-4

//#region users-and-access/authorization/field-authorization-5

// LockDeliveredOrders returns the shop's order resource.
func LockDeliveredOrders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, "name").Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		}).
		FormLockedFunc(func(ctx context.Context, order *models.Order) (string, error) {
			if order.Status == models.OrderStatusDelivered {
				return "This order has been delivered, so it can't change.", nil
			}
			return "", nil
		})
}

//#endregion users-and-access/authorization/field-authorization-5

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)
