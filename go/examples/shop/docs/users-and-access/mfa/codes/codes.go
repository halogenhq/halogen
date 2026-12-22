// Package admin holds the samples for docs/users/multi-factor-authentication.md.
package admin

//#region users-and-access/mfa/4
import "halogenhq.dev/halogen/accounts"

// RecoverableCodes gives each user ten recovery codes for a lost phone.
func RecoverableCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().
		Recoverable().
		RecoveryCodeCount(10)
}

//#endregion users-and-access/mfa/4
