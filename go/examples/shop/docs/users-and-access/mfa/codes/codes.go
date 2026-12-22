// Package admin holds the samples for docs/users/multi-factor-authentication.md.
package admin

//#region users-and-access/mfa/4
import "halogenhq.dev/halogen/accounts"

// AppCodes shows the panel as Shop admin in the authenticator app, with ten
// recovery codes for a lost device.
func AppCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().
		Recoverable().
		RecoveryCodeCount(10).
		BrandName("Shop admin")
}

//#endregion users-and-access/mfa/4
