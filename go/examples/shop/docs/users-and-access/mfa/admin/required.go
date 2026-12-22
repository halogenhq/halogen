package admin

//#region users-and-access/mfa/required
import "halogenhq.dev/halogen/accounts"

// RequiredFactors asks every user to set up an authenticator app.
func RequiredFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		Required()
}

//#endregion users-and-access/mfa/required
