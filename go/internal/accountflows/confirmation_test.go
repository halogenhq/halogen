package accountflows

import (
	"net/url"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/users"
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

func TestAConfirmationReturnsToThePagesOfAPanelAtARoot(t *testing.T) {
	for from, want := range map[string]string{
		"https://example.test/orders?sort=name": "/orders?sort=name",
		"https://example.test/":                 "/",
		"https://example.test//evil.test/page":  "/",
		"":                                      "/",
	} {
		if got := returnTo("/", from, "", "", ""); got != want {
			t.Errorf("return from %q = %q, want %q", from, got, want)
		}
	}
}

func TestProblemsCollectInvalidSettingsBeforeMountingRoutes(t *testing.T) {
	type member struct{ auth.Authenticatable }
	flows := New(users.Of[member]())
	flows.GuestAccess = true
	flows.Impersonation = true
	flows.EmailChangeVerification = true
	flows.ConfirmationTimeout = 0
	flows.SocialProviders = []*accounts.Provider{accounts.NewProvider(social.GitHub), accounts.NewProvider(social.GitHub), accounts.NewProvider("not a provider"), accounts.NewProvider(social.Google).Params(url.Values{"state": {"1"}, "prompt": {"select_account"}}), nil}
	if problems := flows.Problems(true, "email"); len(problems) != 8 {
		t.Errorf("expected eight configuration errors, got %v", problems)
	}
	empty := New(users.Of[member]())
	empty.SocialProviders = []*accounts.Provider{}
	if problems := empty.Problems(false, "email"); len(problems) != 1 {
		t.Errorf("SocialLogin needs a provider, got %v", problems)
	}
}
