// Package admin holds a login page for two networks, for the Go
// edition's page "Customize account forms"
// (docs/go/users-and-access/customize-auth-pages.md).
package admin

//#region users-and-access/customize-auth-pages/4
import (
	"slices"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
)

// The office's and the warehouse's addresses.
var shopNetwork = []string{"203.0.113.10", "203.0.113.20"}

// TeamLogin returns the panel's login page, which takes logins from the
// shop's own network alone.
func TeamLogin() *accounts.Page[struct{}, accounts.LoginFields] {
	return accounts.NewLogin[struct{}]().AuthenticateFunc(fromShopNetwork)
}

func fromShopNetwork(r *web.Request, _ struct{}) error {
	if slices.Contains(shopNetwork, r.IP()) {
		return nil
	}

	return &web.InputError{Fields: validation.Errors{
		{Field: "email", Messages: []string{"Log in from the office or the warehouse."}},
	}}
}

//#endregion users-and-access/customize-auth-pages/4
