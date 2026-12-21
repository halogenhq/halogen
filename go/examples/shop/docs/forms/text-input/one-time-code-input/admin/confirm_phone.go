// Package admin holds the customer phone confirmation samples for OneTimeCodeInput.
package admin

//#region forms/text-input/one-time-code-input-1
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// PhoneCode holds the code the customer received.
type PhoneCode struct {
	Code string `json:"code"`
}

// PhoneFields asks for all six digits.
func PhoneFields(in *PhoneCode) []form.Component {
	return []form.Component{form.NewOneTimeCodeInput(&in.Code).Required()}
}

// ConfirmPhone checks the customer's code through the shop's verification service.
type ConfirmPhone struct {
	Verify func(context.Context, *models.Customer, string) error
}

// Definition asks for the code in the customer action's modal.
func (ConfirmPhone) Definition(d *action.Definition[models.Customer, PhoneCode]) *action.Definition[models.Customer, PhoneCode] {
	return d.Schema(PhoneFields)
}

// Authorize requires permission to update the customer.
func (ConfirmPhone) Authorize(ctx context.Context, user *models.User, customer *models.Customer) error {
	return policies.UpdateCustomer(customer)(ctx, user)
}

// Handle passes the validated text to the verifier.
func (a ConfirmPhone) Handle(ctx context.Context, customer *models.Customer, _ *models.User, in PhoneCode) (*action.Result, error) {
	if err := a.Verify(ctx, customer, in.Code); err != nil {
		return nil, err
	}
	return action.Success("Phone confirmed."), nil
}

//#endregion forms/text-input/one-time-code-input-1

//#region forms/text-input/one-time-code-input-2

// EightDigits accepts an optional eight-digit code.
func EightDigits(in *PhoneCode) []form.Component {
	return []form.Component{form.NewOneTimeCodeInput(&in.Code).Length(8)}
}

//#endregion forms/text-input/one-time-code-input-2

//#region forms/text-input/one-time-code-input-3

// SubmitCode sends a complete code without a second click.
func SubmitCode(in *PhoneCode) []form.Component {
	return []form.Component{form.NewOneTimeCodeInput(&in.Code).Required().SubmitOnCompletion()}
}

//#endregion forms/text-input/one-time-code-input-3
