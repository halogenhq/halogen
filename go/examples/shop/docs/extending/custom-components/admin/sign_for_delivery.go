package admin

//#region extending/custom-components/action-upload
import (
	"context"
	"fmt"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// SignInput holds the token of the signature that the customer draws.
type SignInput struct {
	Signature string `json:"signature"`
}

// SignForDelivery keeps the customer's signature for an order.
type SignForDelivery struct{}

// Definition asks for the signature in a component of the application.
func (SignForDelivery) Definition(d *action.Definition[models.Order, SignInput]) *action.Definition[models.Order, SignInput] {
	return d.Schema(func(in *SignInput) []form.Component {
		return []form.Component{
			form.NewCustomField(&in.Signature, "SignatureBox").
				Uploads(form.NewFileRules().Image().MaxSize(512)).
				Required(),
		}
	})
}

// Authorize lets those who ship the order take its signature.
func (SignForDelivery) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle stores the signature beside the order.
func (SignForDelivery) Handle(ctx context.Context, order *models.Order, _ *models.User, input SignInput) (*action.Result, error) {
	signature, err := form.TakeUpload(ctx, input.Signature)
	if err != nil {
		return nil, err
	}
	file, err := signature.Open(ctx)
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	if err := storage.Use("local").WriteStream(ctx, fmt.Sprintf("signatures/%d.png", order.ID), file); err != nil {
		return nil, err
	}

	return action.Success("Delivery signed."), nil
}

//#endregion extending/custom-components/action-upload
