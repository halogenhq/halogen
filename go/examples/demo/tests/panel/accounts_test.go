package panel

import (
	"context"
	"testing"
	"time"

	"go.laravel.com/auth/social"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

func TestAccountsRegistrationValidatesAllFieldsBeforeCreatingAContributor(t *testing.T) {
	client := tests.New(t)
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.PostJSON("/write/register", map[string]string{"email": "missing-domain"}).AssertUnprocessable().AssertInvalid("name", "email", "password")
	guest.PostJSON("/write/register", map[string]string{"name": "Mai", "email": "AUTHOR@example.com", "password": "example-pass", "password_confirmation": "example-pass"}).AssertUnprocessable().AssertInvalid("email")
	guest.Get("/write/register").AssertOK()
}

func TestTheSignUpSpeaksThePortalsWords(t *testing.T) {
	tests.New(t).Client.NewBrowser().Get("/write/register").AssertOK().
		AssertProp("form.components.0.component", "Callout").
		AssertProp("form.components.0.heading", "Cộng tác viết bài").
		AssertProp("form.components.0.description", "Sau khi bạn xác minh địa chỉ email, biên tập viên sẽ thêm bạn vào các ấn phẩm mà bạn viết cho.").
		AssertProp("form.components.1.name", "name").
		AssertProp("form.components.1.helperText", "Tên in dưới các bài viết của bạn.")
}

func TestAccountsContributorSignsUpAndVerifiesInThePortal(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	events := eventtest.New(client)
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.Get("/admin/auth/github/redirect").AssertNotFound()
	// Without a portal login page, /write/login matches /write/{tenant}.
	guest.Get("/write/login").AssertRedirect("/login")
	guest.Get("/write/register").AssertOK().AssertProp("loginUrl", "http://example.com/write")
	body := map[string]string{"name": "Mai Ly", "email": "Mai@example.test", "password": "example-pass", "password_confirmation": "no"}
	guest.PostJSON("/write/register", body).AssertUnprocessable().AssertInvalid("password")
	body["password_confirmation"] = body["password"]
	guest.PostJSON("/write/register", body).AssertRedirect("/write/verify-email")
	client.Client.NewBrowser().PostJSON("/write/register", body).AssertUnprocessable().AssertInvalid("email")
	user, err := model.Query[models.User]().WhereEq("email", "mai@example.test").First(client.Context())
	if err != nil || user.Role != models.RoleContributor || user.EmailVerifiedAt != nil || user.Locale != "vi" {
		t.Fatalf("contributor registration failed: %v", err)
	}
	halogentest.AssertSecurityEvent(t, events, func(e auth.Registered) bool { return e.Panel == "/write" && e.Actor == user.AuthIdentifier() })
	guest.Get("/write/verify-email").AssertRedirect("/write/verify-email")
	guest.Get(halogentest.VerificationLink(t, emails, user.Email)).AssertRedirect("/write/verify-email")
	guest.Get("/write/verify-email").AssertRedirect("/write")
	guest.Get("/write").AssertForbidden()
}

func TestAccountsEmailChangeWaitsForVerificationAndCanBeReverted(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	emails := mailtest.New(client)
	author := client.Client.NewBrowser().WithoutRedirects()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	profile := map[string]any{"name": "An Pham", "email": "other@example.test", "locale": "en", "avatar": nil, "bio": nil}
	const page = "/admin/forge/profile"
	author.PatchJSON(page, profile).AssertUnprocessable().AssertInvalid("current_password")
	profile["current_password"] = "wrong"
	author.PatchJSON(page, profile).AssertUnprocessable().AssertInvalid("current_password")
	emails.AssertQueuedTimes[auth.EmailChangeLink](0)
	profile["current_password"] = "password"
	author.WithHeader("Referer", page).PatchJSON(page, profile).AssertRedirect(page)
	verify, revert := halogentest.EmailChangeLinks(t, emails, "author@example.com", "other@example.test")
	halogentest.AssertSecurityEvent(t, events, func(e auth.EmailChangeRequested) bool { return e.Actor == "3" })
	author.Get(page).AssertOK().AssertProp("record.email", "author@example.com")
	author.Get(verify + "&extra=1").AssertForbidden()
	halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "viewer").Get(verify).AssertForbidden()
	author.Get(verify).AssertRedirect("/admin")
	author.Get(page).AssertOK().AssertProp("record.email", "other@example.test")
	halogentest.AssertSecurityEvent(t, events, func(e auth.EmailChanged) bool { return e.Actor == "3" })
	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")
	halogentest.AssertSecurityEvent(t, events, func(e auth.EmailChangeReverted) bool { return e.Actor == "3" })
	author.Get(verify).AssertRedirect("/admin")
	author.Get(page).AssertOK().AssertProp("record.email", "author@example.com")
}

func TestAccountsSocialLoginLinksVerifiedStaffAndKeepsTheirSecondFactor(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"GITHUB_CLIENT_ID": "test", "GITHUB_CLIENT_SECRET": "test", "GITHUB_REDIRECT_URI": "/admin/auth/github/callback"}))
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.Get("/admin/login").AssertOK().AssertProp("socialProviders.0.label", "GitHub").AssertProp("socialProviders.0.url", "http://example.com/admin/auth/github/redirect")
	guest.Get("/admin/auth/google/redirect").AssertNotFound()
	callback := func(email string, verified bool) *webtest.Response {
		return guest.WithContext(func(ctx context.Context) context.Context {
			return social.Fake(ctx, social.GitHub, &social.Profile{ID: "42", Provider: social.GitHub, Email: email, EmailVerified: verified})
		}).Get("/admin/auth/github/callback")
	}
	callback("author@example.com", false).AssertRedirect("/admin/login")
	callback("unknown@example.com", true).AssertRedirect("/admin/login")
	callback("test@example.com", true).AssertRedirect("/admin/multi-factor-authentication/challenge")
	callback("author@example.com", true).AssertRedirect("/admin")
	guest.Get("/admin/forge").AssertOK().AssertProp("auth.user.name", "An Pham (Author)")
}

func TestAccountsConfirmationUsesThePasswordUnlessASecondFactorIsEnabled(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	emails := mailtest.New(client)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author").WithoutRedirects()
	const confirm = "/admin/confirm-password"
	author.Get(confirm).AssertOK().AssertProp("provider", nil).AssertProp("providers", []any{})
	halogentest.ConfirmPassword(author, "/admin", "wrong").AssertUnprocessable().AssertInvalid("password")
	halogentest.ConfirmPassword(author, "/admin", "password").AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e auth.PasswordConfirmed) bool { return e.Actor == "3" })
	user, err := model.Find[models.User](client.Context(), 3)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(client.Context(), &user, db.Values{"has_email_authentication": true}); err != nil {
		t.Fatal(err)
	}
	byEmail := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author").WithoutRedirects()
	byEmail.Get(confirm).AssertOK().AssertProp("provider", "email")
	byEmail.WithHeader("Referer", confirm).PostJSON(confirm+"/codes", map[string]string{"provider": "email"}).AssertRedirect(confirm)
	emails.AssertQueuedTimes[auth.EmailAuthenticationCode](2)
	code := halogentest.EmailAuthenticationCode(t, emails, &user)
	byEmail.PostJSON(confirm, map[string]string{"provider": "email", "code": code}).AssertRedirect("/admin")
	byEmail.PostJSON(confirm, map[string]string{"provider": "email", "code": code}).AssertUnprocessable().AssertInvalid("code")
}

func TestAccountsConfirmationProtectsRolesAndInvitations(t *testing.T) {
	client := tests.New(t).Freeze()
	events := eventtest.New(client)
	emails := mailtest.New(client)
	adminUser, err := model.Find[models.User](client.Context(), 1)
	if err != nil {
		t.Fatal(err)
	}
	browser := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "admin").WithoutRedirects()
	const invite = "/admin/forge/website/settings/actions/invite-staff"
	const change = "/admin/forge/staff/3/actions/change-role"
	const confirm = "/admin/confirm-password"
	invitation := map[string]any{"staff": []map[string]string{{"name": "Hoa Le", "email": "hoa@example.test", "role": "author"}}}
	browser.PostJSON(invite, invitation).AssertStatus(423)
	browser.PostJSON(change, map[string]string{"role": "viewer"}).AssertStatus(423)
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertUnprocessable().AssertInvalid("code")
	halogentest.AssertSecurityEvent(t, events, func(e auth.PasswordConfirmationFailed) bool { return e.Actor == "1" })
	browser.PostJSON(confirm, map[string]string{"provider": "app", "code": halogentest.AppAuthenticationCode(t, client.Context(), &adminUser)}).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e auth.PasswordConfirmed) bool { return e.Actor == "1" })
	browser.WithHeader("Referer", "/admin/forge/staff").PostJSON(change, map[string]string{"role": "viewer"}).AssertRedirect("/admin/forge/staff")
	changed, err := model.Find[models.User](client.Context(), 3)
	if err != nil || changed.Role != models.RoleViewer {
		t.Fatalf("role %q: %v", changed.Role, err)
	}
	browser.WithHeader("Referer", "/admin/forge/website/settings").PostJSON(invite, invitation).AssertRedirect("/admin/forge/website/settings")
	sent := emails.Queued[admin.Invitation]()
	if len(sent) != 1 || !sent[0].HasTo("hoa@example.test") || sent[0].Mailable.URL != "http://example.com/admin/forgot-password" {
		t.Fatal("expected a password setup invitation")
	}
	client.TravelTo(client.Now().Add(3 * time.Hour))
	browser.PostJSON(change, map[string]string{"role": "editor"}).AssertStatus(423)
}

func TestAccountsImpersonationChecksBothPoliciesAndRestoresTheAdmin(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	actor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")
	browser := client.Client.NewBrowser().WithoutRedirects()
	asAdmin := actor(browser, "admin")
	const staff = "/admin/forge/staff"
	asAdmin.PostJSON(staff+"/1/actions/impersonate", map[string]any{}).AssertForbidden()
	actor(client.Client.NewBrowser(), "editor").PostJSON(staff+"/3/actions/impersonate", map[string]any{}).AssertForbidden()
	run := asAdmin.WithHeader("X-Inertia", "true").PostJSON(staff+"/3/actions/impersonate", map[string]any{})
	link := halogentest.ImpersonationURL(t, run)
	asAdmin.Get(link).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e auth.ImpersonationStarted) bool { return e.Actor == "1" && e.Impersonated == "3" })
	halogentest.AssertImpersonating(t, browser.Get("/admin/forge").AssertOK(), "An Pham (Author)", "http://example.com/admin/impersonation")
	browser.Get(link).AssertForbidden()
	browser.Delete("/admin/impersonation").AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e auth.ImpersonationStopped) bool { return e.Actor == "1" && e.Impersonated == "3" })
	halogentest.AssertNotImpersonating(t, browser.Get("/admin/forge").AssertOK().AssertProp("auth.user.name", "Linh Tran (Admin)"))
}
