package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region forms/validation/2

// ShippedAtForm requires the ship date of a shipped order.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).RequiredIf(&o.Status, models.OrderStatusShipped),
	)
}

//#endregion forms/validation/2

//#region forms/validation/6

// Orders is the customers' orders, whose status only an admin sets to
// cancelled.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required(),
			)
		}).
		RulesFunc(func(o *models.Order) *models.OrderStatus { return &o.Status },
			func(ctx context.Context, _ *models.Order) ([]validation.Rule, error) {
				if auth.User[models.User](ctx).Role == models.RoleAdmin {
					return nil, nil
				}
				return []validation.Rule{rule.NotIn(models.OrderStatusCancelled)}, nil
			}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/validation/6

//#region forms/validation/7

// ShipDateForm names the ship date in its error, and says why a shipped
// order needs one.
func ShipDateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			RequiredIf(&o.Status, models.OrderStatusShipped).
			ValidationAttribute("ship date").
			ValidationMessage(form.RuleKindRequired, "A shipped order needs its :attribute."),
	)
}

//#endregion forms/validation/7
