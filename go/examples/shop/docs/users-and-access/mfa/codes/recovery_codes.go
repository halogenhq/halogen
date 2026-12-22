package admin

//#region users-and-access/mfa/without-recovery-code-regeneration
import "halogenhq.dev/halogen/accounts"

// KeptCodes gives recovery codes that the user can't replace.
func KeptCodes() *accounts.AppAuthentication {
	return accounts.NewAppAuthentication().
		Recoverable().
		WithoutRecoveryCodeRegeneration()
}

//#endregion users-and-access/mfa/without-recovery-code-regeneration
