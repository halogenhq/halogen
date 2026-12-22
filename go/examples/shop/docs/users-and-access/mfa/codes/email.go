package admin

//#region users-and-access/mfa/code-expiry
import (
	"time"

	"halogenhq.dev/halogen/accounts"
)

// EmailFactors mails a code that lasts ten minutes.
func EmailFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		Email(accounts.NewEmailAuthentication().CodeExpiry(10 * time.Minute))
}

//#endregion users-and-access/mfa/code-expiry
