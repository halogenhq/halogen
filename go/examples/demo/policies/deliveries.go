package policies

import (
	"context"

	"go.laravel.com/auth"

	"demo/models"

	"halogenhq.dev/halogen/ability"
)

// ViewAnyDeliveries lets every staff member read the newsletter's deliveries.
var ViewAnyDeliveries = ability.New("DeliveryPolicy", "view_any", allow)

// ViewDelivery lets every staff member read an issue's delivery.
var ViewDelivery = ability.NewRecord("DeliveryPolicy", "view", func(context.Context, *models.User, *models.Delivery) error {
	return nil
})

// CreateDelivery lets the provider's script report an issue on an editor's
// token.
var CreateDelivery = ability.New("DeliveryPolicy", "create", editors("The editors write the newsletter."))

// UpdateDelivery lets the provider's script report an issue again.
var UpdateDelivery = ability.NewRecord("DeliveryPolicy", "update", func(ctx context.Context, user *models.User, _ *models.Delivery) error {
	return editors("The editors write the newsletter.")(ctx, user)
})

// DeleteDelivery lets nobody delete a delivery, which the provider reported.
var DeleteDelivery = ability.NewRecord("DeliveryPolicy", "delete", func(context.Context, *models.User, *models.Delivery) error {
	return auth.Allow(false)
})
