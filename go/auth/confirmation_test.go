package auth

import (
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
)

func TestConfirmationReturnsToThePanelAndReopensOnlyTheListsOwnAction(t *testing.T) {
	const run = "/admin/staff/3/actions/change-role"
	for from, want := range map[string]string{
		"":                  "/admin",
		"/administer":       "/admin",
		"/admin/../another": "/admin",
		"/admin/staff/3":    "/admin/staff/3",
		"https://example.test/admin/staff?sort=name&record=8&action=edit": "/admin/staff?sort=name&action=change-role&record=3",
	} {
		if got := returnTo("/admin", from, run, "change-role", "3"); got != want {
			t.Errorf("return from %q = %q, want %q", from, got, want)
		}
	}
}

func TestAccountProblemsCollectInvalidSettingsBeforeMountingRoutes(t *testing.T) {
	type member struct{ auth.Authenticatable }
	accounts := NewAccounts[member](struct{}{}, nil)
	accounts.GuestAccess()
	accounts.Impersonation()
	accounts.EmailChangeVerification()
	accounts.PasswordConfirmation(-time.Second)
	accounts.SocialLogin(nil, NewProvider(social.GitHub), NewProvider(social.GitHub), NewProvider("not a provider"))
	if problems := accounts.AccountProblems(true, "email"); len(problems) != 7 {
		t.Errorf("expected seven configuration errors, got %v", problems)
	}
	empty := NewAccounts[member](struct{}{}, nil)
	empty.SocialLogin(nil)
	if problems := empty.AccountProblems(false, "email"); len(problems) != 1 {
		t.Errorf("SocialLogin needs a provider, got %v", problems)
	}
}
