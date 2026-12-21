// Package verification holds the samples for docs/users-and-access/registration.md.
package verification

//#region users-and-access/registration/email-verification-3
import (
	"go.laravel.com/auth"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"shop/models"
)

// Verify verifies the member's address from their link, and sends them to
// the panel's prompt, which brings them back to the page they asked for.
func Verify(r *web.Request) *web.Response {
	if _, err := auth.VerifyEmail[models.User](r); err != nil {
		return web.Fail(err)
	}

	return web.Redirect(urls.To(r, "/admin/verify-email"))
}

//#endregion users-and-access/registration/email-verification-3
