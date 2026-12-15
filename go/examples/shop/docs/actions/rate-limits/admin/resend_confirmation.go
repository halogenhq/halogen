// Package admin holds the order confirmation that a user resends three
// times an hour, of the Go edition's page "Limit how often an action runs"
// (docs/go/actions/rate-limits.md).
package admin

//#region actions/rate-limits/1
import (
	"context"
	"errors"
	"fmt"
	"math"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/mail"
	"go.laravel.com/model"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// ResendConfirmation emails the customer their order's confirmation again.
type ResendConfirmation struct{}

// Definition lets one user resend an order's confirmation three times an
// hour, and words the toast of a fourth attempt.
func (ResendConfirmation) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Resend confirmation").
		Icon(schema.IconMailCheck).
		RateLimit(rate.PerHour(3)).
		RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
			return halogen.NewNotification("Three confirmations an hour").
				Body(fmt.Sprintf("Resend this one in %d minutes.", int(math.Ceil(wait.Minutes())))).
				Status(schema.StatusWarning)
		})
}

// Authorize lets the whole team resend a confirmation.
func (ResendConfirmation) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

// Handle queues the confirmation to the order's customer.
func (ResendConfirmation) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	customer, err := model.Find[models.Customer](ctx, order.CustomerID)
	if _, missing := errors.AsType[*db.NotFoundError](err); missing {
		return action.Danger("This order has no customer to write to."), nil
	}
	if err != nil {
		return nil, err
	}
	message := mail.Message{
		Subject: "Your order #" + order.Number,
		Text:    fmt.Sprintf("We have your order #%s for $%s.", order.Number, order.Total),
	}
	if err := mail.To(mail.Addr(customer.Email, customer.Name)).Queue(ctx, message); err != nil {
		return nil, err
	}

	return action.Success("Confirmation sent to " + customer.Email + "."), nil
}

//#endregion actions/rate-limits/1
