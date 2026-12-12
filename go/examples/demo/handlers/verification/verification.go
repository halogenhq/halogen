// Package verification holds the page that The Forge's verification links
// open, which the admin panel's email verification sends.
package verification

import (
	"go.laravel.com/auth"
	"go.laravel.com/web"

	accounts "halogenhq.dev/halogen/auth"

	"demo/models"
)

// Verify verifies the staff member's address from their link, and sends
// them to the panel's prompt, which brings them back to the panel page they
// asked for.
func Verify(r *web.Request) *web.Response {
	if _, err := auth.VerifyEmail[models.User](r); err != nil {
		return web.Fail(err)
	}

	return web.Redirect(accounts.VerificationPrompt(r, "/admin/verify-email"))
}
