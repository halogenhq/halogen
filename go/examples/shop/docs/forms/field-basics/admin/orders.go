package admin

import (
	"context"
	"time"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/models"
)

//#region forms/field-basics/2

// OrderNumberForm labels the order's number for what it is.
func OrderNumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Label("Order number"))
}

//#endregion forms/field-basics/2

//#region forms/field-basics/7

// ShippingCountryHintForm says beside the label where the country is for.
func ShippingCountryHintForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.ShippingCountry).Hint("Where the parcel goes"))
}

//#endregion forms/field-basics/7

//#region forms/field-basics/8

// StoreNumberForm marks the order's number as the store's, with a lock.
func StoreNumberForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Number).Hint("Set by the store").HintIcon(schema.IconLock))
}

//#endregion forms/field-basics/8

//#region forms/field-basics/10

// ExplainedNumberForm explains, on the lock's hover and focus, who numbers
// the orders.
func ExplainedNumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			HintIcon(schema.IconLock).
			HintIconTooltip("The store numbers orders as customers place them."),
	)
}

//#endregion forms/field-basics/10

//#region forms/field-basics/14

// NumberOnCreateForm requires the number on the create page and keeps it
// as it is on the edit page.
func NumberOnCreateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			RequiredOn(schema.OperationCreate).
			DisabledOn(schema.OperationEdit),
	)
}

//#endregion forms/field-basics/14

//#region forms/field-basics/18

// PlacedNowForm starts a new order as placed at the moment the page opens.
func PlacedNowForm(o *models.Order) *form.Form {
	return form.New(
		form.NewDateTimePicker(&o.PlacedAt).DefaultFunc(func(ctx context.Context) (time.Time, error) {
			return date.Now(ctx), nil
		}),
	)
}

//#endregion forms/field-basics/18

//#region forms/field-basics/19

// ShippedAtForm leaves the ship date off the create page, since an order
// hasn't shipped.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(form.NewDateTimePicker(&o.ShippedAt).HiddenOn(schema.OperationCreate))
}

//#endregion forms/field-basics/19

//#region forms/field-basics/20

// NumberOnCreateAndViewForm shows the number on the create and View pages
// alone.
func NumberOnCreateAndViewForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Required().VisibleOn(schema.OperationCreate, schema.OperationView),
	)
}

//#endregion forms/field-basics/20

//#region forms/field-basics/22

// CustomerOnCreateForm chooses the order's customer on the create page and
// keeps them on the edit page.
func CustomerOnCreateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required().
			DisabledOn(schema.OperationEdit),
	)
}

//#endregion forms/field-basics/22

//#region forms/field-basics/23

// PaidTotalForm shows what the customer paid, which the form never changes.
func PaidTotalForm(o *models.Order) *form.Form {
	return form.New(form.NewTextInput(&o.Total).Prefix("$").ReadOnly())
}

//#endregion forms/field-basics/23

//#region forms/field-basics/25

// SpannedForm puts the number and the total side by side above notes that
// span both columns.
func SpannedForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.Total).Prefix("$").ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpan(2),
	).Columns(2)
}

//#endregion forms/field-basics/25

//#region forms/field-basics/26

// FullRowNotesForm puts the notes on a row of their own below the number
// and the shipping country.
func FullRowNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.ShippingCountry).ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
	).Columns(2)
}

//#endregion forms/field-basics/26

//#region forms/field-basics/27

// TotalOnTheRightForm starts the total in the second column, leaving the
// first one empty.
func TotalOnTheRightForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number),
		form.NewTextInput(&o.Total).
			Prefix("$").
			ColumnSpan(1).
			ColumnStart(schema.NewResponsive(2)),
	).Columns(2)
}

//#endregion forms/field-basics/27

//#region forms/field-basics/28

// TotalFirstForm draws the total before the number, which the keyboard
// still reaches first.
func TotalFirstForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.Total).
			Prefix("$").
			ColumnSpan(1).
			ColumnOrder(schema.NewResponsive(-1)),
		form.NewTextInput(&o.ShippingCountry).ColumnSpan(1),
	).Columns(2)
}

//#endregion forms/field-basics/28

//#region forms/field-basics/29

// CustomerCountryForm fills the shipping country from the chosen customer.
func CustomerCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, &o.Customer.Name).
			Label("Customer").
			Required(),
		form.NewTextInput(&o.ShippingCountry).HintAction(action.NewFormAction(shop.UseCustomerCountry{})),
	)
}

//#endregion forms/field-basics/29

func GiftMessage(o *models.Order) *form.Form {
	return form.New(
		//#region forms/fields/gifts
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes).
			Label("Gift message").
			HiddenWhen(form.Field(&o.GiftWrap).Eq(false)).
			RequiredWhen(form.Field(&o.GiftWrap).IsTrue()),
	//#endregion forms/fields/gifts
	)
}
