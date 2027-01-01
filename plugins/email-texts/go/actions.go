package emailtexts

import (
	"context"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/lang"
	"go.laravel.com/mail"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// TestInput is where a test goes.
type TestInput struct {
	Address string `json:"address"`
}

// SendTest sends what goes out in a language, over the sample's values and with
// a mark before its subject.
type SendTest[U User] struct {
	plugin *Plugin[U]
	email  *declaration
}

// Definition asks for the address.
func (SendTest[U]) Definition(d *action.Definition[LanguageText, TestInput]) *action.Definition[LanguageText, TestInput] {
	return d.Label("Send a test").PastLabel("Sent a test").Icon(schema.IconSend).
		Schema(func(in *TestInput) []form.Component {
			return []form.Component{
				form.NewTextInput(&in.Address).Label("Send to").HelperText("It sends the text that goes out, with made-up values. Unsaved changes aren't in it.").Email().Required(),
			}
		}).
		FillFunc(func(ctx context.Context, _ *LanguageText) (TestInput, error) {
			return TestInput{Address: testAddress(auth.User[U](ctx))}, nil
		}).
		RateLimit(rate.PerMinute(10)).
		WithoutDatabaseTransactions()
}

// Authorize lets the users who send a test send one.
func (SendTest[U]) Authorize(ctx context.Context, user *U, _ *LanguageText) error {
	return Test[U]()(ctx, user)
}

// Handle sends the test at once, so that the page says when the mailer refuses
// it.
func (s SendTest[U]) Handle(ctx context.Context, text *LanguageText, _ *U, input TestInput) (*action.Result, error) {
	scopes, err := s.plugin.scopes(ctx)
	if err != nil {
		return nil, err
	}
	sample, err := s.email.sample(lang.WithLocale(ctx, text.Locale))
	if err == nil {
		err = mail.To(mail.Addr(input.Address)).Locale(text.Locale).Send(withPurpose(ctx, purpose{scopes: scopes}), sample)
	}
	if err != nil {
		laravel.Report(ctx, err)

		return action.Notify(halogen.NewNotification("The test can't be sent.").Body("The application's log says why.").Status(schema.StatusDanger)), nil
	}

	return action.Success(lang.Get(ctx, "The test is on its way to :address.", "address", input.Address)), nil
}

// ResetText takes the team's text of a language away, so that the default goes
// out.
type ResetText[U User] struct {
	plugin *Plugin[U]
	email  *declaration
}

// Definition asks before the action runs.
func (ResetText[U]) Definition(d *action.Definition[LanguageText, struct{}]) *action.Definition[LanguageText, struct{}] {
	return d.Label("Reset to default").PastLabel("Reset to default").Icon(schema.IconRotateCcw).
		RequiresConfirmation().
		ModalDescription("The default text goes out from the next email, and this one is gone.").
		VisibleFunc(func(text *LanguageText) bool { return text.State != StateDefault })
}

// Authorize lets the users who change the texts reset one.
func (ResetText[U]) Authorize(ctx context.Context, user *U, _ *LanguageText) error {
	return Manage[U]()(ctx, user)
}

// Handle removes the text.
func (r ResetText[U]) Handle(ctx context.Context, text *LanguageText, _ *U, _ struct{}) (*action.Result, error) {
	scope, err := r.plugin.scope(ctx)
	if err == nil && text.own != nil {
		err = reset(ctx, scope, text.own)
	}
	if err != nil {
		return nil, err
	}

	return action.Success(lang.Get(ctx, "The default text goes out again.")), nil
}
