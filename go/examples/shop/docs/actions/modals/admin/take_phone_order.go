package admin

//#region actions/modals/5
import (
	"context"
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// PhoneOrderInput is an order that a customer places by phone.
type PhoneOrderInput struct {
	Number          string          `json:"number"`
	Total           numeric.Decimal `json:"total"`
	ShippingCountry string          `json:"shipping_country"`
	PlacedAt        time.Time       `json:"placed_at"`
}

// TakePhoneOrder places an order for a customer who calls the store, over
// two steps, and opens the order's edit page. Orders is the panel's orders
// resource.
type TakePhoneOrder struct {
	Orders *halogen.Resource[models.Order, models.User]
}

// Definition asks for the order, then for its shipping.
func (TakePhoneOrder) Definition(d *action.Definition[models.Customer, PhoneOrderInput]) *action.Definition[models.Customer, PhoneOrderInput] {
	return d.Icon(schema.IconPhone).
		Schema(func(in *PhoneOrderInput) []form.Component {
			return []form.Component{
				form.NewWizard().
					Step(form.NewStep("Order").Schema(
						form.NewTextInput(&in.Number).Prefix("#").Required().MaxLength(20),
						form.NewTextInput(&in.Total).Prefix("$").Required().MinValue(0),
					)).
					Step(form.NewStep("Shipping").Schema(
						form.NewTextInput(&in.ShippingCountry).Required().MaxLength(100),
						form.NewDateTimePicker(&in.PlacedAt).Required(),
					)),
			}
		}).
		ModalSubmitActionLabel("Place order")
}

// Authorize lets everyone in the panel take an order.
func (TakePhoneOrder) Authorize(context.Context, *models.User, *models.Customer) error {
	return nil
}

// Handle places the order and opens it.
func (t TakePhoneOrder) Handle(ctx context.Context, customer *models.Customer, _ *models.User, input PhoneOrderInput) (*action.Result, error) {
	order := models.Order{
		CustomerID:      customer.ID,
		Number:          input.Number,
		Total:           input.Total,
		ShippingCountry: input.ShippingCountry,
		PlacedAt:        input.PlacedAt,
	}
	if err := model.Create(ctx, &order); err != nil {
		return nil, err
	}
	edit, err := t.Orders.EditURL(ctx, &order)
	if err != nil {
		return nil, err
	}

	return action.Success("Order placed.").Redirect(edit), nil
}

//#endregion actions/modals/5
