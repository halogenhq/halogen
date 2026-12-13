package panel

import (
	"net/url"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// invitee returns a new author at The Forge who hasn't verified their
// address, and logs in with the password "password".
func invitee(t *testing.T, client *laraveltest.Client) *models.User {
	t.Helper()
	ctx := client.Context()
	password, err := hash.Make(ctx, "password")
	if err != nil {
		t.Fatal(err)
	}
	user := models.User{Name: "Uma Tran", Email: "uma@example.test", Password: password, Role: models.RoleAuthor, Locale: "en"}
	if err := model.Create(ctx, &user); err != nil {
		t.Fatal(err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Attach(ctx, &forge, "users", user.ID); err != nil {
		t.Fatal(err)
	}

	return &user
}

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
		"name": "An Pham Thi", "email": "someone@example.com", "current_password": "password", "avatar": nil, "bio": "Writes about Rust.", "locale": "vi",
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

func TestAnInviteeVerifiesTheirAddressAndGoesBackToThePageTheyAskedFor(t *testing.T) {
	client := tests.New(t)
	mail := mailtest.New(client)
	uma := invitee(t, client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]any{"email": uma.Email, "password": "password"}).AssertRedirect("/admin")

	for _, path := range []string{"/admin/forge", "/admin/forge/posts/create", "/admin/forge/profile"} {
		browser.Get(path).AssertRedirect("/admin/verify-email")
	}
	browser.WithHeader("Accept", "application/json").Get("/admin/forge/posts").AssertForbidden()
	browser.Get("/admin/forge/posts?page=2").AssertRedirect("/admin/verify-email")
	prompt := browser.Get("/admin/verify-email").AssertOK()
	if email := prompt.Prop[string]("email"); email != uma.Email {
		t.Errorf("the prompt names %s", email)
	}
	browser.WithHeader("Referer", "/admin/verify-email").PostJSON("/admin/verify-email", map[string]any{}).AssertRedirect("/admin/verify-email")
	halogentest.AssertNotified(t, browser.Get("/admin/verify-email").AssertOK(), schema.StatusSuccess, "We've emailed you a new verification link.")

	links := mail.Queued[auth.VerificationEmail]()
	if len(links) != 1 || !links[0].HasTo(uma.Email) {
		t.Fatalf("the links queued are %+v", links)
	}
	link, err := url.Parse(links[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	browser.Get(link.Path + "?" + link.RawQuery).AssertRedirect("/admin/verify-email")
	browser.Get("/admin/verify-email").AssertRedirectContains("/admin/forge/posts?page=2")
	verified, err := model.Find[models.User](client.Context(), uma.ID)
	if err != nil {
		t.Fatal(err)
	}
	if verified.EmailVerifiedAt == nil {
		t.Error("the link left the address unverified")
	}
	browser.Get("/admin/forge/posts").AssertOK()
}

func TestTheVerificationPromptSendsTwoLinksAMinute(t *testing.T) {
	client := tests.New(t)
	mail := mailtest.New(client)
	uma := invitee(t, client)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "email")
	resend := func() *webtest.Response {
		return as(client.Client.NewBrowser(), uma.Email).WithoutRedirects().WithHeader("Referer", "/admin/verify-email").
			PostJSON("/admin/verify-email", map[string]any{})
	}

	resend().AssertRedirect("/admin/verify-email")
	resend().AssertRedirect("/admin/verify-email")
	resend().AssertStatus(429)
	mail.AssertQueuedTimes[auth.VerificationEmail](2)

	author := as(client.Client.NewBrowser(), "author@example.com").WithoutRedirects()
	author.PostJSON("/admin/verify-email", map[string]any{}).AssertRedirect("/admin")
	mail.AssertQueuedTimes[auth.VerificationEmail](2)
}

// loginForm returns the names, headings and text of the login form's components.
func loginForm(t *testing.T) string {
	t.Helper()
	form := tests.New(t).Get("/admin/login").AssertOK().Prop[struct {
		Components []struct {
			Name    string `json:"name"`
			Heading string `json:"heading"`
			Content string `json:"content"`
		} `json:"components"`
	}]("form")
	var shown []string
	for _, component := range form.Components {
		shown = append(shown, component.Name+component.Heading+component.Content)
	}

	return strings.Join(shown, ",")
}

func TestTheLoginPageTellsWhoeverLandsOnItThatThePanelIsTheStaffs(t *testing.T) {
	if got := loginForm(t); got != "For The Forge's staff: new colleagues set their password from the link in their invitation.,email,password,remember" {
		t.Errorf("the login's form is %s", got)
	}
}

func TestAPublicDeploymentTellsItsVisitorsWhatSharingItMeans(t *testing.T) {
	t.Setenv("DEMO_NOTICE", "The demo resets every night.")
	if got := loginForm(t); got != "The demo resets every night.,For The Forge's staff: new colleagues set their password from the link in their invitation.,email,password,remember" {
		t.Errorf("the login's form is %s", got)
	}
}
