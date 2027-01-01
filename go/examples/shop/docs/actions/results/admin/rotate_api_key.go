package admin

//#region actions/results-and-undo/reveal
import (
	"context"
	"fmt"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// RotateAPIKey replaces the key that a customer orders with.
type RotateAPIKey struct{}

func (RotateAPIKey) Definition(d *action.Definition[models.Customer, struct{}]) *action.Definition[models.Customer, struct{}] {
	return d.Label("Rotate API key").RequiresConfirmation().Reveals()
}

func (RotateAPIKey) Authorize(ctx context.Context, user *models.User, customer *models.Customer) error {
	return policies.UpdateCustomer(customer)(ctx, user)
}

func (RotateAPIKey) Handle(ctx context.Context, customer *models.Customer, _ *models.User, _ struct{}) (*action.Result, error) {
	id, secret, err := rotateKey(ctx, customer)
	if err != nil {
		return nil, err
	}

	return action.Reveal(action.NewRevealedValues("API key rotated").
		Description("Copy the key now. The old one stopped working.").
		Value("Key ID", id).
		Value("API key", secret)), nil
}

//#endregion actions/results-and-undo/reveal

// rotateKey stands for the service that stores the key's hash.
func rotateKey(_ context.Context, customer *models.Customer) (id, secret string, err error) {
	return fmt.Sprintf("customer-%d", customer.ID), str.Random(40), nil
}
