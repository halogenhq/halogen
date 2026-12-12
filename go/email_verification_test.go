package halogen_test

import (
	"context"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/routing"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// address is the profile of a reader, whose save changes their address
// and so unverifies it.
type address struct {
	Email string `json:"email"`
}

// verifyingPanel returns a fake of the mail, and a browser of who at a panel
// that verifies email addresses, whose links open the application's own
// route.
func verifyingPanel(t *testing.T) (*mailtest.Fake, func(who *reader) *webtest.Client) {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	// The guard hands the handlers a copy of the user, so a save changes the
	// reader whom the test acts as.
	acting := map[int64]*reader{}
	profile := halogen.NewPage[address, reader]("Profile", func() auth.Ability[reader] { return readers() }).
		Form(func(p *address) *form.Form { return form.New(form.NewTextInput(&p.Email).Email()) }).
		MountFunc(func(_ context.Context, who *reader) (*address, error) { return &address{Email: who.Email}, nil }).
		SubmitFunc(func(_ context.Context, who *reader, data address) (*halogen.Notification, error) {
			if data.Email != who.Email {
				acting[who.ID].Email, acting[who.ID].Verified = data.Email, false
			}
			return nil, nil
		})
	panel := halogen.NewPanel("admin", readers()).Renderer(renderer).EmailVerification().Profile(profile)
	client := laraveltest.New(t, laravel.Options{
		Routes: laravel.Routes{Web: func(route *routing.Router, _ *config.Config) {
			route.Get("/email/verify/{id}/{hash}", func(*web.Request) *web.Response { return web.Text("verified") }).Name("verification.verify")
		}},
		Packages: []laravel.Package{panel, renderer},
	})

	return mailtest.New(client), func(who *reader) *webtest.Client {
		acting[who.ID] = who
		return client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, who) })
	}
}

func TestAnUnverifiedUserGetsThePromptFromEveryPanelRoute(t *testing.T) {
	_, as := verifyingPanel(t)
	uma := &reader{ID: 1, Email: "uma@example.test"}

	as(uma).WithoutRedirects().Get("/admin").AssertRedirect("/admin/verify-email")
	as(uma).WithHeader("Accept", "application/json").Get("/admin").AssertForbidden()
	prompt := as(uma).Get("/admin/verify-email").AssertOK()
	if email := prompt.Prop[string]("email"); email != "uma@example.test" {
		t.Errorf("the prompt names %s", email)
	}
	if user := prompt.Prop[*schema.PanelUser]("auth.user"); user != nil {
		t.Errorf("the prompt shares the unverified user %+v", user)
	}

	ada := &reader{ID: 2, Email: "ada@example.test", Verified: true}
	as(ada).WithoutRedirects().Get("/admin/verify-email").AssertRedirect("/admin")
	as(ada).Get("/admin").AssertOK()
}

func TestTheVerifiedUserGoesBackToThePageTheyAskedFor(t *testing.T) {
	_, as := verifyingPanel(t)
	uma := &reader{ID: 1, Email: "uma@example.test"}
	browser := as(uma).WithoutRedirects()

	browser.Get("/admin?tab=mine").AssertRedirect("/admin/verify-email")
	uma.Verified = true
	browser.Get("/admin/verify-email").AssertRedirectContains("/admin?tab=mine")
}

func TestThePromptSendsTwoLinksAMinute(t *testing.T) {
	mail, as := verifyingPanel(t)
	uma := &reader{ID: 1, Email: "uma@example.test"}
	resend := func() *webtest.Response {
		return as(uma).WithoutRedirects().WithHeader("Referer", "/admin/verify-email").PostJSON("/admin/verify-email", map[string]any{})
	}

	resend().AssertRedirect("/admin/verify-email")
	resend().AssertRedirect("/admin/verify-email")
	resend().AssertStatus(429)
	links := mail.Queued[auth.VerificationEmail]()
	if len(links) != 2 {
		t.Fatalf("%d links are queued", len(links))
	}
	if !strings.Contains(links[0].Mailable.URL, "/email/verify/1/") {
		t.Errorf("the link is %s", links[0].Mailable.URL)
	}

	ada := &reader{ID: 2, Email: "ada@example.test", Verified: true}
	as(ada).WithoutRedirects().PostJSON("/admin/verify-email", map[string]any{}).AssertRedirect("/admin")
	mail.AssertQueuedTimes[auth.VerificationEmail](2)
}

func TestAProfileSaveThatUnverifiesTheAddressSendsALinkToTheNewOne(t *testing.T) {
	mail, as := verifyingPanel(t)
	ada := &reader{ID: 2, Email: "ada@example.test", Verified: true}
	browser := as(ada).WithoutRedirects()

	browser.WithHeader("Referer", "/admin/profile").PatchJSON("/admin/profile", map[string]any{"email": "ada@example.test"}).AssertRedirect("/admin/profile")
	browser.Get("/admin/profile").AssertOK()
	browser.WithHeader("Referer", "/admin/profile").PatchJSON("/admin/profile", map[string]any{"email": "lovelace@example.test"}).AssertRedirect("/admin/profile")
	browser.Get("/admin/profile").AssertRedirect("/admin/verify-email")
	browser.Get("/admin/verify-email").AssertRedirect("/admin/verify-email")
	links := mail.Queued[auth.VerificationEmail]()
	if len(links) != 1 || !links[0].HasTo("lovelace@example.test") {
		t.Fatalf("the links queued are %+v", links)
	}
	prompt := as(ada).Get("/admin/verify-email").AssertOK()
	if email := prompt.Prop[string]("email"); email != "lovelace@example.test" {
		t.Errorf("the prompt names %s", email)
	}
}

func TestAPanelThatVerifiesAddressesNeedsAUserWhoseAddressCanBeVerified(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone()).EmailVerification())
	for _, problem := range []string{
		"halogen: the admin panel verifies email addresses, but user isn't an auth.MustVerifyEmail: give it HasVerifiedEmail and EmailForVerification methods with value receivers",
		"halogen: the admin panel verifies email addresses by email, but user isn't a mail.Recipient: give it a MailAddress method",
	} {
		if !strings.Contains(message, problem) {
			t.Errorf("the boot error doesn't say %q:\n%s", problem, message)
		}
	}
}
