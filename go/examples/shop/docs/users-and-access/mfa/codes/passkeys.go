package admin

//#region users-and-access/mfa/passkeys
import "halogenhq.dev/halogen/accounts"

// PasskeyFactors lets each user add passkeys.
func PasskeyFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		Passkeys(accounts.NewPasskeyAuthentication())
}

//#endregion users-and-access/mfa/passkeys
