package staff

import (
	"net/http"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/pquerna/otp/totp"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

const (
	base      = "/admin/multi-factor-authentication"
	challenge = base + "/challenge"
	setup     = base + "/set-up"
	profile   = "/admin/forge/profile"
)

func passwordStep(client *laraveltest.Client, user *models.User) *webtest.Client {
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": user.Email, "password": "password"}).AssertRedirect(challenge)
	return browser
}

func TestAuthenticatorStepsPassOnceAndOnlyInsideTheWindow(t *testing.T) {
	client := tests.New(t).TravelTo(time.Unix(1800000000, 0))
	admin := member(t, client, models.RoleAdmin)
	at := client.Now()
	answer := func(offset int) *webtest.Response {
		browser := passwordStep(client, admin)
		client.TravelTo(at.Add(time.Duration(offset) * 30 * time.Second))
		code := halogentest.AppAuthenticationCode(t, client.Context(), admin)
		client.TravelTo(at)
		return browser.PostJSON(challenge, map[string]string{"code": code, "provider": "app"})
	}
	answer(-2).AssertUnprocessable()
	answer(-1).AssertRedirect("/admin")
	answer(1).AssertRedirect("/admin")
	answer(1).AssertUnprocessable()
	answer(0).AssertUnprocessable()
	answer(0).AssertStatus(429)
}

func TestConcurrentChallengesSpendEachCodeOnce(t *testing.T) {
	client := tests.New(t).Freeze()
	admin := member(t, client, models.RoleAdmin)
	ctx := client.Context()
	const recovery = "forgeadmin-singlecode"
	digest, err := hash.Make(ctx, recovery)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[models.User]().WhereEq("id", admin.ID).Update(ctx, db.Values{
		"app_authentication_recovery_codes": crypt.NewEncrypted([]string{digest}),
	}); err != nil {
		t.Fatal(err)
	}
	for _, answer := range []map[string]string{
		{"code": halogentest.AppAuthenticationCode(t, ctx, admin)},
		{"recovery_code": recovery},
	} {
		browsers := []*webtest.Client{passwordStep(client, admin), passwordStep(client, admin)}
		status := make([]int, len(browsers))
		var requests sync.WaitGroup
		for i, browser := range browsers {
			requests.Go(func() {
				status[i] = browser.WithContext(db.Concurrent).PostJSON(challenge, answer).Status
			})
		}
		requests.Wait()
		slices.Sort(status)
		if !slices.Equal(status, []int{http.StatusFound, http.StatusUnprocessableEntity}) {
			t.Fatalf("concurrent challenges returned %v", status)
		}
	}
}

func TestAPendingChallengeExpiresAndNeedsTheSamePassword(t *testing.T) {
	client := tests.New(t).Freeze()
	admin := member(t, client, models.RoleAdmin)
	browser := passwordStep(client, admin)
	client.Travel(11 * time.Minute)
	browser.Get(challenge).AssertRedirect("/admin/login")
	browser = passwordStep(client, admin)
	if _, err := model.Query[models.User]().WhereEq("id", admin.ID).Update(client.Context(), db.Values{"password": "changed"}); err != nil {
		t.Fatal(err)
	}
	browser.Get(challenge).AssertRedirect("/admin/login")
}

func TestAHostSessionMustPassTheChallengeBeforeSeeingTheRequestedPage(t *testing.T) {
	client := tests.New(t).Freeze()
	admin := member(t, client, models.RoleAdmin)
	browser := client.ActingAs(admin).Client.WithoutRedirects()
	browser.GetJSON("/admin/forge/posts").AssertForbidden()
	browser.Get("/admin/forge/posts").AssertRedirect(challenge)
	browser.Get(challenge).AssertOK().AssertProp("isLoggedIn", true).AssertProp("auth.user", nil)
	code := halogentest.AppAuthenticationCode(t, client.Context(), admin)
	browser.PostJSON(challenge, map[string]string{"code": code}).AssertRedirect("/admin/forge/posts")
	browser.Get("/admin/forge/posts").AssertOK()
	passwordStep(client, admin).PostJSON(challenge, map[string]string{"code": code}).AssertUnprocessable()
}

func TestAnAdminResetsAColleagueWhoThenMustSetUpAFactor(t *testing.T) {
	client := tests.New(t).Freeze()
	editor := member(t, client, models.RoleEditor)
	admin := member(t, client, models.RoleAdmin)
	const reset = "reset-multi-factor-authentication"
	browser := as(client, admin).From("/admin/forge/staff").WithoutRedirects()
	browser.Get(staffURL(editor)+"/edit").AssertOK().AssertProp("record.multi_factor_authentication", true)
	halogentest.CallAction(as(client, editor), staffURL(admin), reset, nil).AssertForbidden()
	halogentest.CallAction(browser, staffURL(admin), reset, nil).AssertForbidden()
	halogentest.CallAction(browser, staffURL(editor), reset, nil).AssertRedirect("/admin/forge/staff")
	editor = member(t, client, models.RoleEditor)
	if editor.AppAuthenticationSecret != nil || editor.HasEmailAuthentication {
		t.Fatal("editor still has a second factor")
	}
	signed := client.Client.NewBrowser().WithoutRedirects()
	signed.PostJSON("/admin/login", map[string]string{"email": editor.Email, "password": "password"}).AssertRedirect("/admin")
	signed.GetJSON("/admin/forge/posts").AssertForbidden()
	signed.Get("/admin/forge/posts").AssertRedirect(setup)
	signed.Get(setup).AssertOK().AssertInertia("Halogen/Auth/SetUpRequiredMultiFactorAuthentication").
		AssertProp("multiFactorAuthentication.isRequired", true).AssertProp("continueUrl", nil)
	emails := mailtest.New(client)
	signed.From(setup).PostJSON(base+"/email/codes", nil).AssertRedirect(setup)
	code := halogentest.EmailAuthenticationCode(t, emails, editor)
	signed.From(setup).PostJSON(base+"/email", map[string]string{"code": code}).AssertRedirect(setup)
	signed.Get(setup).AssertOK().AssertProp("multiFactorAuthentication.email.isEnabled", true).
		AssertProp("continueUrl", "http://example.com/admin/forge/posts")
	signed.Get("/admin/forge/posts").AssertOK()
}

func TestTheProfileShowsRecoveryCodesOnlyOnce(t *testing.T) {
	client := tests.New(t).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()
	author := member(t, client, models.RoleAuthor)
	browser.PostJSON("/admin/login", map[string]string{"email": author.Email, "password": "password"}).AssertRedirect("/admin")
	browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.isRequired", false)
	const app = "/admin/forge/multi-factor-authentication/app"
	key := browser.GetJSON(app+"/create").AssertOK().AssertHeader("Cache-Control", "no-store").JSON[map[string]string]()
	if !strings.HasPrefix(key["url"], "otpauth://totp/") {
		t.Fatal("missing authenticator URL")
	}
	code, err := totp.GenerateCode(key["secret"], client.Now())
	if err != nil {
		t.Fatal(err)
	}
	browser.From(profile).PostJSON(app, map[string]string{"code": code}).AssertRedirect(profile)
	page := browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.app.isEnabled", true).
		AssertProp("multiFactorAuthentication.app.recoveryCodesRemaining", 8)
	codes := page.Flash[[]string]("recoveryCodes")
	author = member(t, client, models.RoleAuthor)
	if len(codes) != 8 || author.AppAuthenticationSecret.Value != key["secret"] || !hash.Check(codes[0], author.AppAuthenticationRecoveryCodes.Value[0]) {
		t.Fatal("setup did not store the secret and recovery hashes")
	}
	browser.Get(profile).AssertOK().AssertFlashMissing("recoveryCodes")
	browser.From(profile).PostJSON(app+"/recovery-codes", map[string]string{"recovery_code": codes[0]}).AssertRedirect(profile)
	fresh := browser.Get(profile).AssertOK().Flash[[]string]("recoveryCodes")
	browser.From(profile).DeleteJSON(app, map[string]string{"recovery_code": codes[1]}).AssertUnprocessable()
	browser.From(profile).DeleteJSON(app, map[string]string{"recovery_code": fresh[0]}).AssertRedirect(profile)
	browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.app.isEnabled", false)
}

func TestEmailCodesAreBoundToTheBrowserExpireAndAreReplaced(t *testing.T) {
	client := tests.New(t).Freeze()
	emails := mailtest.New(client)
	author := member(t, client, models.RoleAuthor)
	if _, err := model.Query[models.User]().WhereEq("id", author.ID).Update(client.Context(), db.Values{"has_email_authentication": true}); err != nil {
		t.Fatal(err)
	}
	browser := passwordStep(client, author)
	for range 2 {
		browser.Get(challenge).AssertOK().AssertProp("provider", "email")
	}
	emails.AssertQueuedTimes[auth.EmailAuthenticationCode](1)
	code := halogentest.EmailAuthenticationCode(t, emails, author)
	passwordStep(client, author).PostJSON(challenge, map[string]string{"code": code}).AssertUnprocessable()
	client.Travel(5 * time.Minute)
	browser.PostJSON(challenge, map[string]string{"code": code}).AssertUnprocessable()
	resend := func() *webtest.Response {
		return browser.From(challenge).PostJSON(challenge+"/codes", map[string]string{"provider": "email"})
	}
	resend().AssertRedirect(challenge)
	resend().AssertRedirect(challenge)
	resend().AssertStatus(429)
	emails.AssertQueuedTimes[auth.EmailAuthenticationCode](3)
	browser.PostJSON(challenge, map[string]string{"code": halogentest.EmailAuthenticationCode(t, emails, author)}).AssertRedirect("/admin")
	browser.Get("/admin/forge").AssertOK()
}
