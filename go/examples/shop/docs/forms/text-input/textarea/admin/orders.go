// Package admin holds the forms/text-input examples for Go Shop.
package admin

//#region forms/text-input/textarea-1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets packers edit instructions on existing orders.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		WithoutCreatePage().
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
				form.NewTextarea(&o.Notes).Rows(3).Autosize().MaxLength(1000).
					HelperText("Gift wrapping or delivery instructions for the packer.").
					BelowContent(form.NewCharacterCountSlot()),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/text-input/textarea-1

//#region forms/text-input/textarea-3

// FiveLines builds the order form.
func FiveLines(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(5),
	)
}

//#endregion forms/text-input/textarea-3

//#region forms/text-input/textarea-4

// GrowingNotes builds the order form.
func GrowingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(2).Autosize(),
	)
}

//#endregion forms/text-input/textarea-4

//#region forms/text-input/textarea-5

// NarrowNotes builds the order form.
func NarrowNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Cols(60),
	)
}

//#endregion forms/text-input/textarea-5

//#region forms/text-input/textarea-6

// PackingNotes builds the order form.
func PackingNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Rows(12).WithoutGrammarly(),
	)
}

//#endregion forms/text-input/textarea-6

//#region forms/text-input/textarea-7

// TrimmedNotes builds the order form.
func TrimmedNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Trim(),
	)
}

//#endregion forms/text-input/textarea-7

//#region forms/text-input/textarea-8

// GiftMessage builds the order form.
func GiftMessage(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).WithoutTrim(),
	)
}

//#endregion forms/text-input/textarea-8

//#region forms/text-input/textarea-9

// CleanNotes builds the order form.
func CleanNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).StripCharacters("\u200b"),
	)
}

//#endregion forms/text-input/textarea-9

//#region forms/text-input/textarea-10

// DeliveryNotes builds the order form.
func DeliveryNotes(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry),
		form.NewTextarea(&o.Notes).DeriveFrom(&o.ShippingCountry, schema.DeriveTransformTrim),
	)
}

//#endregion forms/text-input/textarea-10

//#region forms/text-input/textarea-11

// Reception builds the order form.
func Reception(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).Default("Leave at the front desk."),
	)
}

//#endregion forms/text-input/textarea-11

//#region forms/text-input/textarea-12

// PhoneOrder builds the order form.
func PhoneOrder(o *models.Order) *form.Form {
	return form.New(
		form.NewTextarea(&o.Notes).DefaultFunc(func(ctx context.Context) (string, error) {
			return "Taken by " + auth.User[models.User](ctx).Name + " by phone.", nil
		}),
	)
}

//#endregion forms/text-input/textarea-12

var panels = halogen.For[models.User]()
