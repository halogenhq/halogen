package admin

//#region actions/bulk-actions/4
import (
	"context"
	"fmt"

	"go.laravel.com/mail"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// EmailCustomers queues one message to the selected customers.
type EmailCustomers struct{}

// Message holds the subject and text of a store notice.
type Message struct {
	Subject string `json:"subject"`
	Text    string `json:"text"`
}

// Definition collects the message once for the selection.
func (EmailCustomers) Definition(d *action.Definition[models.Customer, Message]) *action.Definition[models.Customer, Message] {
	return d.Label("Email").Icon(schema.IconMail).Schema(func(in *Message) []form.Component {
		return []form.Component{
			form.NewTextInput(&in.Subject).Required().MaxLength(150),
			form.NewTextarea(&in.Text).Required(),
		}
	})
}

// Authorize checks each customer before adding their address.
func (EmailCustomers) Authorize(ctx context.Context, user *models.User, c *models.Customer) error {
	return policies.UpdateCustomer(c)(ctx, user)
}

// Handle keeps the customers' addresses private with blind copies.
func (EmailCustomers) Handle(ctx context.Context, customers []*models.Customer, user *models.User, in Message) (*action.Result, error) {
	recipients := make([]mail.Recipient, len(customers))
	for i, c := range customers {
		recipients[i] = mail.Addr(c.Email)
	}
	if err := mail.To(user).BCC(recipients...).Queue(ctx, mail.Message{Subject: in.Subject, Text: in.Text}); err != nil {
		return nil, err
	}
	return action.Success(fmt.Sprintf("Customers queued for delivery: %d.", len(customers))), nil
}

//#endregion actions/bulk-actions/4
