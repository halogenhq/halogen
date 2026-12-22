package admin

//#region users-and-access/mfa/brand-name
import "halogenhq.dev/halogen/accounts"

// BrandedCodes shows the panel as Shop admin in the authenticator app.
func BrandedCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().BrandName("Shop admin")
}

//#endregion users-and-access/mfa/brand-name
