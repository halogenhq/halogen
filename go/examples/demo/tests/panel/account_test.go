package panel

import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestTheProfileLeadsTheUserMenuAndSavesTheStaffMembersOwnDetails(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")

	panel := author.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel")
	if panel.UserMenu == nil || len(panel.UserMenu.Groups) == 0 || panel.UserMenu.Groups[0][0].Label != "Profile" ||
		*panel.UserMenu.Groups[0][0].URL != "/admin/forge/profile" || panel.UserMenu.Groups[0][0].Icon != "circle-user" {
		t.Fatalf("the user menu is %+v, not led by the profile", panel.UserMenu)
	}
	for _, group := range panel.Navigation {
		for _, item := range group.Items {
			if item.Label == "Profile" {
				t.Errorf("the profile is in the sidebar too")
			}
		}
	}

	page := author.Get("/admin/forge/profile").AssertOK()
	if !page.Prop[bool]("isProfile") {
		t.Error("the profile isn't the panel's profile")
	}
	record := page.Prop[map[string]any]("record")
	if record["name"] != "An Pham" || record["email"] != "author@example.com" || record["locale"] != "en" {
		t.Errorf("the profile shows %v", record)
	}

	saved := author.WithHeader("Referer", "/admin/forge/profile").PatchJSON("/admin/forge/profile", map[string]any{
		"name": "An Pham Thi", "email": "someone@example.com", "avatar": nil, "bio": "Writes about Rust.", "locale": "vi",
	}).AssertOK()
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Profile saved.")
	user, err := model.Query[models.User]().WhereEq("email", "author@example.com").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if user.Name != "An Pham Thi" || user.Locale != "vi" || user.Bio == nil || *user.Bio != "Writes about Rust." {
		t.Errorf("the profile saved %+v", user)
	}
}

func TestAPasswordUpdateKeepsThisSessionAndEndsTheOthers(t *testing.T) {
	client := tests.New(t)
	logIn := func() *webtest.Client {
		browser := client.Client.NewBrowser()
		browser.WithoutRedirects().PostJSON("/admin/login", map[string]any{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
		return browser
	}
	this, other := logIn(), logIn()

	this.PutJSON("/admin/forge/password", map[string]any{
		"current_password": "password", "password": "new-password", "password_confirmation": "other-password",
	}).AssertUnprocessable()
	updated := this.WithHeader("Referer", "/admin/forge/profile").PutJSON("/admin/forge/password", map[string]any{
		"current_password": "password", "password": "new-password", "password_confirmation": "new-password",
	}).AssertOK()
	halogentest.AssertNotified(t, updated, schema.StatusSuccess, "Password updated.")
	this.Get("/admin/forge").AssertOK()
	other.WithoutRedirects().Get("/admin/forge").AssertRedirect("/admin/login")

	guest := client.Client.NewBrowser()
	guest.WithoutRedirects().PostJSON("/admin/login", map[string]any{"email": "author@example.com", "password": "new-password"}).AssertRedirect("/admin")
}

func TestTheProfilesCurrentPasswordBudgetRunsOutWithAToast(t *testing.T) {
	client := tests.New(t)
	author := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "author")
	wrong := map[string]any{"current_password": "wrong", "password": "new-password", "password_confirmation": "new-password"}
	for range 5 {
		author.PutJSON("/admin/forge/password", wrong).AssertUnprocessable()
	}

	author.PutJSON("/admin/forge/password", wrong).AssertStatus(429)
	page := author.Get("/admin/forge/profile").AssertOK()
	halogentest.AssertNotified(t, page, schema.StatusDanger, "Too many attempts")
}

func TestAStaffMemberResetsAForgottenPasswordByTheLinkMailedToThem(t *testing.T) {
	client := tests.New(t)
	mail := mailtest.New(client)
	guest := client.Client.NewBrowser()

	login := guest.Get("/admin/login").AssertOK()
	if url := login.Prop[*string]("requestPasswordResetUrl"); url == nil || !strings.HasSuffix(*url, "/admin/forgot-password") {
		t.Fatalf("the login page links %v to the password reset", url)
	}
	guest.Get("/admin/forgot-password").AssertOK()
	guest.WithHeader("Referer", "/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": "author@example.com"}).AssertOK()

	queued := mail.Queued[auth.ResetPasswordEmail]()
	if len(queued) != 1 {
		t.Fatalf("%d reset emails are queued", len(queued))
	}
	link, err := url.Parse(queued[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	token := strings.Split(strings.Trim(link.Path, "/"), "/")[1]
	opened := guest.Get(link.Path + "?" + link.RawQuery).AssertOK()
	if opened.Prop[bool]("isExpired") || opened.Prop[string]("login") != "author@example.com" || opened.Prop[string]("token") != token {
		t.Fatalf("the link opens an expired page or another login's")
	}

	reset := map[string]any{"email": "author@example.com", "token": token, "password": "new-password", "password_confirmation": "new-password"}
	guest.WithoutRedirects().PostJSON("/admin/reset-password", reset).AssertRedirect("/admin/login")
	guest.WithoutRedirects().PostJSON("/admin/login", map[string]any{"email": "author@example.com", "password": "new-password"}).AssertRedirect("/admin")

	// The link works once.
	if !client.Client.NewBrowser().Get(link.Path + "?" + link.RawQuery).AssertOK().Prop[bool]("isExpired") {
		t.Error("a used link still resets the password")
	}
}

func TestAResetLinkGoesToNoOneThePanelKeepsOut(t *testing.T) {
	client := tests.New(t)
	mail := mailtest.New(client)
	guest := client.Client.NewBrowser()

	guest.WithHeader("Referer", "/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": "nobody@example.com"}).AssertOK()
	mail.AssertNothingSent()
	if len(mail.Queued[auth.ResetPasswordEmail]()) != 0 {
		t.Error("an unknown address gets a reset link")
	}
}
