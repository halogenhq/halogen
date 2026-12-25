// Package admin holds the forms/field-basics examples for Go Shop.
package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders returns the shop's order resource.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				//#region forms/field-basics/hidden-1
				form.NewHidden(&o.UserID).FillOnCreateFunc(func(ctx context.Context) (*int64, error) {
					return &auth.User[models.User](ctx).ID, nil
				}),
				//#endregion forms/field-basics/hidden-1
				form.NewTextInput(&o.Number).Required().MaxLength(20).Unique(),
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

//#region forms/field-basics/hidden-2

// ManualForm builds the product form.
func ManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).AcceptedFileTypes("application/pdf").StoreFileNamesIn(&p.ManualName),
		form.NewHidden(&p.ManualName),
	)
}

//#endregion forms/field-basics/hidden-2

//#region forms/field-basics/hidden-3

// CounterForm builds the order form.
func CounterForm(o *models.Order) *form.Form {
	return form.New(
		form.NewHidden(&o.ShippingMethod).Default(models.ShippingMethodPickup),
	)
}

//#endregion forms/field-basics/hidden-3

var panels = halogen.For[models.User]()

func PhoneNotes(o *models.Order) *form.Form {
	return form.New(
		//#region forms/hidden/notes
		form.NewHidden(&o.Notes).DefaultFunc(func(ctx context.Context) (*string, error) {
			return new("Taken by " + auth.User[models.User](ctx).Name), nil
		}),
	//#endregion forms/hidden/notes
	)
}
