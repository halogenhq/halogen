package admin

//#region users-and-access/mfa/provider
import "halogenhq.dev/halogen/accounts"

// Factors offers an authenticator app and the key fobs.
func Factors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		Provider(KeyFobs{})
}

//#endregion users-and-access/mfa/provider
