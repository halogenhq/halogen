package admin

import (
	"context"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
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
	return form.New(form.NewTextInput(&o.Number).Hint("Set by the store").HintIcon("lock"))
}

//#endregion forms/field-basics/8

//#region forms/field-basics/10

// ExplainedNumberForm explains, on the lock's hover and focus, who numbers
// the orders.
func ExplainedNumberForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			HintIcon("lock").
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
			RequiredOn(halogen.OperationCreate).
			DisabledOn(halogen.OperationEdit),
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

// ShippedAtForm leaves the ship date off the create page, since a new order
// hasn't shipped.
func ShippedAtForm(o *models.Order) *form.Form {
	return form.New(form.NewDateTimePicker(&o.ShippedAt).HiddenOn(halogen.OperationCreate))
}

//#endregion forms/field-basics/19

//#region forms/field-basics/20

// NumberOnCreateAndViewForm shows the number on the create and View pages
// alone.
func NumberOnCreateAndViewForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).VisibleOn(halogen.OperationCreate, halogen.OperationView),
	)
}

//#endregion forms/field-basics/20

//#region forms/field-basics/22

// CustomerOnCreateForm chooses the order's customer on the create page and
// keeps them on the edit page.
func CustomerOnCreateForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, "name").
			DisabledOn(halogen.OperationEdit),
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

// TotalOnTheRightForm starts the total in the third column, leaving a gap
// after the number.
func TotalOnTheRightForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).ColumnSpan(1),
		form.NewTextInput(&o.Total).
			Prefix("$").
			ColumnSpan(1).
			ColumnStart(schema.NewResponsive(3)),
		form.NewTextInput(&o.ShippingCountry).ColumnSpanFull(),
	).Columns(3)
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

// UseCustomerCountry fills an order's shipping country from its customer's.
type UseCustomerCountry struct{}

// Definition keeps the label that the type's name gives.
func (UseCustomerCountry) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d
}

// Authorize lets those who may take an order, or change this one, run it.
func (UseCustomerCountry) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order == nil {
		return policies.CreateOrder()(ctx, user)
	}

	return policies.UpdateOrder(order)(ctx, user)
}

// Handle sets the shipping country to the chosen customer's, if any.
func (UseCustomerCountry) Handle(ctx context.Context, state *form.State, o *models.Order, _ *models.User) (*action.Result, error) {
	id, chosen := state.Get(&o.CustomerID)
	if !chosen {
		return action.None(), nil
	}
	customer, err := model.Find[models.Customer](ctx, id)
	if db.IsNotFound(err) {
		return action.None(), nil
	}
	if err != nil {
		return nil, err
	}
	state.Set(&o.ShippingCountry, customer.Country)

	return action.None(), nil
}

// CustomerCountryForm places the action beside the shipping country's hint.
func CustomerCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry).HintAction(action.NewFormAction(UseCustomerCountry{})),
	)
}

//#endregion forms/field-basics/29
