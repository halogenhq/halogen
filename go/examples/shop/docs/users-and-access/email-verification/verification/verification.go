// Package verification holds the page that the verification links of the Go
// edition's page "Require verified email addresses" open
// (docs/go/users-and-access/email-verification.md).
package verification

//#region users-and-access/email-verification/3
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

//#endregion users-and-access/email-verification/3
