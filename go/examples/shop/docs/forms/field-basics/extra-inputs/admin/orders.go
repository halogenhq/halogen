// Package admin holds the samples of the page "Add inputs the record doesn't
// store" (docs/forms/fields.md) that a panel's package holds.
package admin

//#region forms/field-basics/extra-inputs-1
import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderInput is what the order form asks besides the order's columns.
type OrderInput struct {
	// SendConfirmation emails the customer a confirmation of the order.
	SendConfirmation bool `json:"send_confirmation"`
}

// Orders is the customers' orders, whose create form asks whether to email
// the customer.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		FormWithExtra(func(o *models.Order, in *OrderInput) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Searchable().Required(),
				form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewToggle(&in.SendConfirmation).
					Label("Email the customer a confirmation").
					Default(true).
					VisibleOn(schema.OperationCreate),
			)
		}).
		AfterCreate(sendConfirmation).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// sendConfirmation mails the customer their order's confirmation, unless the
// team turned it off.
func sendConfirmation(ctx context.Context, order *models.Order) error {
	if !form.Extra[OrderInput](ctx).SendConfirmation {
		return nil
	}
	customer, err := model.Find[models.Customer](ctx, order.CustomerID)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return nil
	}
	if err != nil {
		return err
	}
	message := mail.Message{
		Subject: "Your order #" + order.Number,
		Text:    fmt.Sprintf("Hi %s,\n\nThanks for your order.", customer.Name),
	}

	return mail.To(mail.Addr(customer.Email, customer.Name)).Queue(ctx, message)
}

//#endregion forms/field-basics/extra-inputs-1

var panels = halogen.For[models.User]()
