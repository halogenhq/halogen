// Command socialloginwithoutlookup offers a social login in a panel whose
// user type has no FindForSocialLogin, which the compiler refuses:
// TestASocialLoginWithoutALookupDoesNotCompile builds it.
package main

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
)

type staff struct{}

func (staff) AuthIdentifier() string    { return "" }
func (staff) AuthPassword() string      { return "" }
func (staff) AuthRememberToken() string { return "" }

func viewPanel() auth.Ability[staff] {
	return func(context.Context, *staff) error { return nil }
}

func main() {
	halogen.NewPanel("admin", viewPanel).SocialLogin(accounts.NewProvider(social.GitHub))
}
