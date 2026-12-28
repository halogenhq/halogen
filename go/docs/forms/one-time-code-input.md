# One-Time Code

Ask for a code one digit at a time and submit the form when the last box fills.

## Introduction

A one-time code input shows a box for each digit. Your team may type the digits or paste the whole code at once. If the browser offers to fill in the code, it fills in all the boxes.

Pass a text field to `form.NewOneTimeCodeInput`, so a code like `047219` keeps its first zero:

```go title="admin/confirm_phone.go" preview="A required Code field with six empty boxes."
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

```

By default, a code must have exactly six digits. If you don't call `Required`, your team may also leave the field empty.

Your action still needs to check that the code is the one you sent.

## Changing the number of digits

If you send eight digits, pass `8` to the `Length` method. This changes the number of boxes and the number of digits that the server accepts:

```go title="admin/confirm_phone.go" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."

// EightDigits accepts an optional eight-digit code.
func EightDigits(in *PhoneCode) []form.Component {
	return []form.Component{form.NewOneTimeCodeInput(&in.Code).Length(8)}
}

```

The length must be between 1 and 255. If you pass zero, the panel doesn't start.

## Submitting a complete code

By default, someone enters the code and then submits the form. If the code is the last thing you need, you may submit the form as soon as every box is filled using `SubmitOnCompletion`:

```go title="admin/confirm_phone.go"

// SubmitCode sends a complete code without a second click.
func SubmitCode(in *PhoneCode) []form.Component {
	return []form.Component{form.NewOneTimeCodeInput(&in.Code).Required().SubmitOnCompletion()}
}

```

## Available methods

A one-time code input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `NewOneTimeCodeInput` | Ask for six digits as text. |
| Digits | `Length` | Choose how many digits to show and check. |
| Submission | `SubmitOnCompletion` | Submit the form when the last box fills. |
