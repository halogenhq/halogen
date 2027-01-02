package accounts

import (
	"context"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
)

// PasswordConfirmed records a successful password or second-factor check.
type PasswordConfirmed struct{ Panel, Actor, IP string }

// PasswordConfirmationFailed records a refused confirmation.
type PasswordConfirmationFailed struct{ Panel, Actor, IP string }

// RequirePasswordConfirmation protects a page or an action until the user
// confirms their password, within the panel's PasswordConfirmation window:
// the panel sends them to confirm, then back. A form that took their
// current password in the same request confirms it too, and one whose field
// they left blank fails on that field. Outside a panel request it refuses
// with a 423.
func RequirePasswordConfirmation(ctx context.Context) error {
	scope := accountsession.From(ctx)
	if scope == nil {
		return web.Errorf(http.StatusLocked, "Password confirmation required")
	}
	if scope.Recent || scope.Given {
		return nil
	}
	if scope.Blank != nil {
		return scope.Blank
	}

	return scope.Require(scope.Request.WithContext(ctx), "")
}

// RecordLogin records that user just logged in, as the panel's own login
// page does, for an application whose own login page logs the panel's users
// in, with WithoutLogin. Call it after [auth.Login]:
//
//	if err := auth.Login(r, user, false); err != nil {
//		return web.Fail(err)
//	}
//	accounts.RecordLogin(r, user)
//
// Within the panel's PasswordConfirmation window, the login stands for a
// confirmation when the panel forces the user to set up their first second
// factor, and for a user who has neither a password nor a second factor to
// confirm with. A panel with an IdleTimeout or a LoginLifetime counts from
// it, and refuses a login without one. The first panel that the user opens
// then dispatches a LoggedIn.
func RecordLogin(r *web.Request, user auth.Authenticatable) {
	accountsession.ForgetEnd(r.Session())
	accountsession.ForgetTold(r.Session(), user)
	accountsession.PutConfirmed(r.Session(), accountsession.LoggedInKey, user, date.Now(r))
}
