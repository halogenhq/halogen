// Package admin holds the samples for docs/users/multi-factor-authentication.md.
package admin

//#region users-and-access/mfa/custom-provider
import (
	"context"
	"net/url"

	"go.laravel.com/db"
	"go.laravel.com/httpclient"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// KeyFobs asks the staff for the code on their key fob.
type KeyFobs struct{}

// ID names the provider in URLs.
func (KeyFobs) ID() string { return "key-fob" }

// Label names the provider on the profile and in the challenge.
func (KeyFobs) Label(context.Context) string { return "Key fob" }

// IsEnabled reports whether user carries a fob.
func (KeyFobs) IsEnabled(user *models.User) bool { return user.KeyFobSerial != nil }

// Input asks for six digits.
func (KeyFobs) Input() schema.MultiFactorChallengeInput {
	return schema.MultiFactorChallengeInput{Type: schema.MultiFactorChallengeInputTypeCode, Length: new(6)}
}

// Prepare has nothing to send.
func (KeyFobs) Prepare(context.Context, accounts.Challenge[models.User]) (accounts.Prepared, error) {
	return accounts.Prepared{}, nil
}

// Verify asks the fobs' service about the code.
func (KeyFobs) Verify(ctx context.Context, challenge accounts.Challenge[models.User], answer string) (bool, error) {
	response, err := httpclient.Form(url.Values{"user": {challenge.User.Email}, "code": {answer}}).
		Post(ctx, "https://fobs.example.com/verify")
	if err != nil {
		return false, err
	}

	return response.Successful(), nil
}

// Disable revokes the user's fob and forgets its number.
func (KeyFobs) Disable(ctx context.Context, user *models.User) error {
	_, err := httpclient.Form(url.Values{"user": {user.Email}}).
		EnsureSuccessful().
		Post(ctx, "https://fobs.example.com/revoke")
	if err != nil {
		return err
	}

	return model.Update(ctx, user, db.Values{"key_fob_serial": nil})
}

// Actions adds the button that replaces a lost fob.
func (KeyFobs) Actions() []accounts.PanelAction {
	return []accounts.PanelAction{action.NewPanelAction(ReportLostFob{})}
}

//#endregion users-and-access/mfa/custom-provider
