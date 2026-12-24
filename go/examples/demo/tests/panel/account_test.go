package panel

import (
	"net/url"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// Their address isn't verified, and the password is "password".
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
	if err := model.Attach(ctx, &forge, user); err != nil {
		t.Fatal(err)
	}

	return &user
}

func TestTheProfileLeadsTheUserMenuAndSavesTheStaffMembersOwnDetails(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	author := tests.As(t, client, models.RoleAuthor)

	panel := author.Get("/admin/forge").AssertOK().Prop[schema.Panel]("panel")
	if panel.UserMenu == nil || len(panel.UserMenu.Groups) == 0 || panel.UserMenu.Groups[0][0].Label != "Profile" ||
		*panel.UserMenu.Groups[0][0].URL != "/admin/forge/profile" || panel.UserMenu.Groups[0][0].Icon != schema.IconCircleUser {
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
	halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Profile saved")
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
	halogentest.AssertNotified(t, updated, schema.StatusSuccess, "Password updated")
	this.Get("/admin/forge").AssertOK()
	other.WithoutRedirects().Get("/admin/forge").AssertRedirect("/admin/login")

	guest := client.Client.NewBrowser()
	guest.WithoutRedirects().PostJSON("/admin/login", map[string]any{"email": "author@example.com", "password": "new-password"}).AssertRedirect("/admin")
}

func TestTheProfilesCurrentPasswordBudgetRunsOutWithAToast(t *testing.T) {
	client := tests.New(t)
	author := tests.As(t, client, models.RoleAuthor)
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
	if opened.Prop[bool]("isExpired") || opened.Prop[string]("email") != "author@example.com" || opened.Prop[string]("token") != token {
		t.Fatalf("the link opens an expired page or another address's")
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
	halogentest.AssertNotified(t, browser.Get("/admin/verify-email").AssertOK(), schema.StatusSuccess, "New link sent")

	links := mail.Queued[auth.VerificationEmail]()
	if len(links) != 1 || !links[0].HasTo(uma.Email) {
		t.Fatalf("the links queued are %+v", links)
	}
	link, err := url.Parse(links[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	browser.Get(link.Path + "?" + link.RawQuery).AssertRedirectContains("/admin/forge/posts?page=2")
	verified := client.Find[models.User](uma.ID)
	if verified.EmailVerifiedAt == nil {
		t.Error("the link left the address unverified")
	}
	browser.Get("/admin/forge/posts").AssertOK()
}

func TestAVerificationLinkWorksForItsUserAddressAndPanelAlone(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	events := eventtest.New(client)
	uma := invitee(t, client)
	bob := tests.Hire(t, client.Context(), models.RoleAuthor, "bob@example.test")
	bob.EmailVerifiedAt = nil
	if err := model.Save(client.Context(), bob); err != nil {
		t.Fatal(err)
	}
	as := conformance.ActAsFirst[models.User](t, client.Context(), "email")
	open := func(email, link string) *webtest.Response {
		return as(client.Client.NewBrowser(), email).WithoutRedirects().Get(link)
	}
	send := func() string {
		as(client.Client.NewBrowser(), uma.Email).WithoutRedirects().PostJSON("/admin/verify-email", map[string]any{})
		return halogentest.VerificationLink(t, emails, uma.Email)
	}
	link := send()
	if strings.Contains(link, "uma") {
		t.Errorf("the link names the user: %s", link)
	}

	client.Client.NewBrowser().WithoutRedirects().Get(link).AssertRedirect("/admin/login")
	open(bob.Email, link).AssertRedirect("/admin/verify-email")
	open(uma.Email, link+"0").AssertRedirect("/admin/verify-email")
	open(uma.Email, "/admin/verify-email/verify").AssertRedirect("/admin/verify-email")
	open(uma.Email, strings.Replace(link, "/admin/", "/write/", 1)).AssertRedirect("/write/verify-email")

	move := func(email string) {
		if _, err := model.Query[models.User]().Where("id", "=", uma.ID).Update(client.Context(), db.Values{"email": email}); err != nil {
			t.Fatal(err)
		}
	}
	move("uma@example.org")
	open("uma@example.org", link).AssertRedirect("/admin/verify-email")
	move(uma.Email)
	client.Travel(61 * time.Minute)
	open(uma.Email, link).AssertRedirect("/admin/verify-email")
	for _, id := range []int64{uma.ID, bob.ID} {
		if client.Find[models.User](id).EmailVerifiedAt != nil {
			t.Fatalf("a link that doesn't work verified the user %d", id)
		}
	}

	// Again once the address is verified, which changes nothing.
	link = send()
	open(uma.Email, link).AssertRedirect("/admin")
	client.Travel(time.Minute)
	open(uma.Email, link).AssertRedirect("/admin")
	if client.Find[models.User](uma.ID).EmailVerifiedAt == nil {
		t.Error("the link left the address unverified")
	}
	events.AssertDispatchedTimes[auth.EmailVerified[models.User]](1)
}

func TestTheVerificationLinkOpensSixTimesAMinute(t *testing.T) {
	client := tests.New(t)
	uma := invitee(t, client)
	browser := conformance.ActAsFirst[models.User](t, client.Context(), "email")(client.Client.NewBrowser(), uma.Email).WithoutRedirects()

	for range 6 {
		browser.Get("/admin/verify-email/verify").AssertRedirect("/admin/verify-email")
	}
	browser.Get("/admin/verify-email/verify").AssertStatus(429)
}

func TestTheVerificationPromptSendsTwoLinksAMinute(t *testing.T) {
	client := tests.New(t)
	mail := mailtest.New(client)
	uma := invitee(t, client)
	as := conformance.ActAsFirst[models.User](t, client.Context(), "email")
	resend := func() *webtest.Response {
		return as(client.Client.NewBrowser(), uma.Email).WithoutRedirects().WithHeader("Referer", "/admin/verify-email").
			PostJSON("/admin/verify-email", map[string]any{})
	}

	resend().AssertRedirect("/admin/verify-email")
	resend().AssertRedirect("/admin/verify-email")
	resend().AssertStatus(429)
	mail.AssertQueuedTimes[auth.VerificationEmail](2)

	author := tests.As(t, client, models.RoleAuthor).WithoutRedirects()
	author.PostJSON("/admin/verify-email", map[string]any{}).AssertRedirect("/admin")
	mail.AssertQueuedTimes[auth.VerificationEmail](2)
}
