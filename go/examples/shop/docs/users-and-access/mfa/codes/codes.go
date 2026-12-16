// Package admin holds the settings of the authenticator app's codes, of the
// Go edition's page "Configure multi-factor authentication"
// (docs/go/users-and-access/mfa.md).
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
