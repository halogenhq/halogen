package admin_test

import (
	"context"
	"testing"

	"go.laravel.com/mailtest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

const challenge = "/admin/multi-factor-authentication/challenge"

// TestAMemberTurnsOnEmailCodesAndAnswersThemAtLogin turns email codes on
// from the profile, then logs in again, which asks for the code that the
// panel mails.
func TestAMemberTurnsOnEmailCodesAndAnswersThemAtLogin(t *testing.T) {
	client := tests.New(t).Freeze()
	emails := mailtest.New(client)
	staff := client.Create(factories.User.State(factories.Staff))
	browser := halogentest.WithPasswordConfirmed(client.ActingAs(&staff), &staff).Client.From("/admin/profile").WithoutRedirects()
	browser.PostJSON("/admin/multi-factor-authentication/email/codes", nil).AssertRedirect("/admin/profile")
	code := halogentest.EmailAuthenticationCode(t, emails, staff)
	browser.PostJSON("/admin/multi-factor-authentication/email", map[string]string{"code": code}).AssertRedirect("/admin/profile")

	login := client.Client.NewBrowser().WithoutRedirects()
	login.PostJSON("/admin/login", map[string]string{"email": staff.Email, "password": "password"}).AssertRedirect(challenge)
	login.Get(challenge).AssertOK().AssertProp("provider", "email")
	login.PostJSON(challenge, map[string]string{"code": halogentest.EmailAuthenticationCode(t, emails, staff)}).AssertRedirect("/admin")
	login.Get("/admin").AssertOK()
}

// TestAMemberPastTheChallengeOpensThePanel acts as a member with email
// codes on who already answered one.
func TestAMemberPastTheChallengeOpensThePanel(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User, func(user *models.User) { user.HasEmailAuthentication = true })
	client.ActingAs(&admin).Client.WithoutRedirects().Get("/admin").AssertRedirect(challenge)
	client.WithContext(func(ctx context.Context) context.Context {
		return halogentest.WithMultiFactorChallengePassed(ctx, &admin)
	}).Get("/admin").AssertOK()
}
