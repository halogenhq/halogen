package admin

//#region users-and-access/mfa/provider-action
import (
	"context"
	"net/url"

	"go.laravel.com/auth"
	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/action"

	"shop/models"
)

// ReportLostFob sends the user another fob.
type ReportLostFob struct{}

// Definition asks for confirmation.
func (ReportLostFob) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresConfirmation()
}

// Authorize shows the action to the users who carry a fob.
func (ReportLostFob) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(user.KeyFobSerial != nil)
}

// Handle asks the fobs' service for another one.
func (ReportLostFob) Handle(ctx context.Context, user *models.User, _ struct{}) (*action.Result, error) {
	_, err := httpclient.Form(url.Values{"user": {user.Email}}).
		EnsureSuccessful().
		Post(ctx, "https://fobs.example.com/replace")
	if err != nil {
		return nil, err
	}

	return action.Success("A new fob is on its way."), nil
}

//#endregion users-and-access/mfa/provider-action
