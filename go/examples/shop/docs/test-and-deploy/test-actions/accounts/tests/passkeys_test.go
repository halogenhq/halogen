package tests

//#region testing/actions-and-accounts/passkey
import (
	"context"
	"encoding/json/jsontext"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAPasskeyAddedOnTheProfileAnswersTheNextChallenge(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	laptop := halogentest.NewFakeAuthenticator()
	const factors = "/admin/multi-factor-authentication"

	browser := halogentest.WithPasswordConfirmed(client.NewBrowser(), &staff).WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &staff)
	}).From("/admin/profile").WithoutRedirects()
	options := browser.GetJSON(factors + "/passkeys/create").AssertOK().JSON[jsontext.Value]()
	browser.PostJSON(factors+"/passkeys", map[string]string{
		"name": "Work laptop", "credential": laptop.Create(t, client.Context(), options),
	}).AssertRedirect("/admin/profile")

	login := client.Client.NewBrowser().WithoutRedirects()
	login.PostJSON("/admin/login", map[string]string{"email": staff.Email, "password": "password"}).AssertRedirect(factors + "/challenge")
	asked := login.Get(factors + "/challenge?provider=passkey").AssertOK().Prop[jsontext.Value]("passkeyOptions")
	login.PostJSON(factors+"/challenge", map[string]string{
		"provider": "passkey", "code": laptop.Get(t, client.Context(), asked, 1),
	}).AssertRedirect("/admin")
}

//#endregion testing/actions-and-accounts/passkey
