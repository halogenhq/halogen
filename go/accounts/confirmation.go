package accounts

import (
	"context"
	"net/http"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
)

// PasswordConfirmed records a successful password or second-factor check.
type PasswordConfirmed struct{ Panel, Actor, IP string }

// PasswordConfirmationFailed records a refused confirmation.
type PasswordConfirmationFailed struct{ Panel, Actor, IP string }

// RequirePasswordConfirmation protects a page or an action until the user
// confirms their password, within the panel's PasswordConfirmation window:
// the panel sends them to confirm, then back. Outside a panel request it
// refuses with a 423.
func RequirePasswordConfirmation(ctx context.Context) error {
	scope := accountsession.From(ctx)
	if scope == nil {
		return web.Errorf(http.StatusLocked, "Password confirmation required")
	}
	if scope.Recent {
		return nil
	}

	return scope.Require(scope.Request.WithContext(ctx), "")
}
