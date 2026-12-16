package admin

import (
	"context"
	"time"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/select/3

// StatusStepsForm names each open status by what happens to the order next.
func StatusStepsForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).Options(
			form.Option(string(models.OrderStatusPending), "Waiting for payment"),
			form.Option(string(models.OrderStatusProcessing), "Being packed"),
			form.Option(string(models.OrderStatusShipped), "With the carrier"),
		),
	)
}

//#endregion forms/select/3

//#region forms/select/4

// StatusForm offers every status, by its label.
func StatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...))
}

//#endregion forms/select/4

//#region forms/select/10

// StatusForUserForm starts an admin's order at Processing, since admins
// enter the orders that a customer pays by invoice, already paid, and the
// staff's at Pending.
func StatusForUserForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).
			EnumOptions(models.OrderStatuses...).
			DefaultFunc(func(ctx context.Context) (models.OrderStatus, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return models.OrderStatusProcessing, nil
				}
				return models.OrderStatusPending, nil
			}),
	)
}

//#endregion forms/select/10

//#region forms/select/15

// CustomerLookupForm waits half a second after the last key before it
// searches the customers.
func CustomerLookupForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, "name").
			SearchDebounce(500 * time.Millisecond),
	)
}

//#endregion forms/select/15

//#region forms/select/17

// statusIcons are the icons of the order's statuses, by their values.
func statusIcons() map[string]schema.Icon {
	icons := make(map[string]schema.Icon, len(models.OrderStatuses))
	for _, status := range models.OrderStatuses {
		icons[string(status)] = status.Icon()
	}

	return icons
}

// StatusIconsForm shows each status's icon before its label.
func StatusIconsForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Icons(statusIcons()))
}

//#endregion forms/select/17

//#region forms/select/18

// CarrierDeliversForm leaves Delivered to the carrier's tracking, which
// marks an order delivered, never the team.
func CarrierDeliversForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).
			EnumOptions(models.OrderStatuses...).
			DisabledOptionsFunc(func(value string) bool {
				return value == string(models.OrderStatusDelivered)
			}),
	)
}

//#endregion forms/select/18

//#region forms/select/19

// CustomerNotFoundForm sends the team to Customers when a search finds no
// one.
func CustomerNotFoundForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, "name").
			NoSearchResultsMessage("No customer by that name. Add them from Customers first."),
	)
}

//#endregion forms/select/19

//#region forms/select/23

// TruckBeforeStatusForm draws a truck before the status.
func TruckBeforeStatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).PrefixIcon(schema.IconTruck))
}

//#endregion forms/select/23

//#region forms/select/24

// TruckAfterStatusForm draws a truck after the status.
func TruckAfterStatusForm(o *models.Order) *form.Form {
	return form.New(form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).SuffixIcon(schema.IconTruck))
}

//#endregion forms/select/24
