package admin

import (
	"context"

	"go.laravel.com/mail"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
)

// EmailSelectedSubscribers writes one message to the selection.
type EmailSelectedSubscribers struct{}

// EmailSubscribersInput is the newsletter desk's message.
type EmailSubscribersInput struct {
	Subject string `json:"subject"`
	Message string `json:"message"`
}

// Definition collects the message once.
func (EmailSelectedSubscribers) Definition(d *action.Definition[models.Subscriber, EmailSubscribersInput]) *action.Definition[models.Subscriber, EmailSubscribersInput] {
	return d.Label(newsroom.Words.Label("subscribers.email_selected")).Schema(func(in *EmailSubscribersInput) []form.Component {
		return []form.Component{form.NewTextInput(&in.Subject).Required().MaxLength(150), form.NewTextarea(&in.Message).Required().Rows(6)}
	}).ModalSubmitActionLabel(newsroom.Words.Label("subscribers.send")).Queued()
}

// Authorize checks the newsletter desk's access to each reader.
func (EmailSelectedSubscribers) Authorize(ctx context.Context, u *models.User, s *models.Subscriber) error {
	return policies.ManageSubscriber(s)(ctx, u)
}

// Handle copies readers blind so they never see one another's address.
func (EmailSelectedSubscribers) Handle(ctx context.Context, records []*models.Subscriber, u *models.User, input EmailSubscribersInput) (*action.Result, error) {
	readers := make([]mail.Recipient, len(records))
	for i, s := range records {
		readers[i] = mail.Addr(s.Email)
	}
	if err := mail.To(u).BCC(readers...).Queue(ctx, mail.Message{Subject: input.Subject, Text: input.Message}); err != nil {
		return nil, err
	}
	return action.Success(newsroom.Words.MessageCount(ctx, "subscribers.emailed", len(records), nil)), nil
}
