package routes

//#region users-and-access/registration/email-verification-3
import (
	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

// verifyEmail verifies the member's address from their link, and sends them
// to the panel's prompt, which brings them back to the page they asked for.
func verifyEmail(r *web.Request) *web.Response {
	if _, err := auth.VerifyEmail[models.User](r); err != nil {
		return web.Fail(err)
	}

	return web.Redirect(accounts.VerificationPrompt(r, "/admin/verify-email"))
}

//#endregion users-and-access/registration/email-verification-3
