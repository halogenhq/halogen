package staff

import (
	"encoding/base64"
	"encoding/json"
	"encoding/json/jsontext"
	"net/http"
	"slices"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/google/uuid"
	"github.com/pquerna/otp/totp"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

const (
	base      = "/admin/multi-factor-authentication"
	challenge = base + "/challenge"
	setup     = base + "/set-up"
	profile   = "/admin/forge/profile"
	confirm   = "/admin/confirm-password"
)

func passwordStep(client *laraveltest.Client, user *models.User) *webtest.Client {
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]string{"email": user.Email, "password": "password"}).AssertRedirect(challenge)
	return browser
}

func TestAuthenticatorStepsPassOnceAndOnlyInsideTheWindow(t *testing.T) {
	client := tests.New(t).TravelTo(time.Unix(1800000000, 0))
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	at := client.Now()
	answer := func(offset int) *webtest.Response {
		browser := passwordStep(client, admin)
		client.TravelTo(at.Add(time.Duration(offset) * 30 * time.Second))
		code := halogentest.AppAuthenticationCode(t, client.Context(), admin)
		client.TravelTo(at)
		return browser.PostJSON(challenge, map[string]string{"code": code, "provider": "app"})
	}
	events := eventtest.New(client)
	answer(-2).AssertUnprocessable()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.SecondFactorFailed) bool {
		return e.Panel == "/admin" && e.Actor == admin.AuthIdentifier() && e.Factor == "app" && e.IP != ""
	})
	answer(-1).AssertRedirect("/admin")
	answer(1).AssertRedirect("/admin")
	answer(1).AssertUnprocessable()
	answer(0).AssertUnprocessable()
	answer(0).AssertStatus(429)
}

func TestALoginTellsItsFirstWrongAnswerFromTheNext(t *testing.T) {
	client := tests.New(t)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	events := eventtest.New(client)
	for range 2 {
		browser := passwordStep(client, admin)
		for range 2 {
			browser.PostJSON(challenge, map[string]string{"recovery_code": "another-code"}).AssertUnprocessable()
		}
	}
	var repeated []bool
	for _, e := range events.Dispatched[halogen.SecondFactorFailed]() {
		repeated = append(repeated, e.Repeated)
	}
	if want := []bool{false, true, false, true}; !slices.Equal(repeated, want) {
		t.Errorf("the wrong answers say that they repeat as %v, not %v", repeated, want)
	}
}

func TestConcurrentChallengesSpendEachCodeOnce(t *testing.T) {
	client := tests.New(t).Freeze()
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	ctx := client.Context()
	// The single recovery code that the seed gives the admin.
	const recovery = "forgeadmin-singlecode"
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
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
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
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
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
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	admin := tests.Staff(t, client.Context(), models.RoleAdmin)
	const reset = "reset-multi-factor-authentication"
	browser := tests.AsUser(client.NewBrowser(), admin).From("/admin/forge/staff").WithoutRedirects()
	browser.Get(staffURL(editor)+"/edit").AssertOK().AssertProp("record.multi_factor_authentication", true)
	halogentest.CallAction(tests.AsUser(client.NewBrowser(), editor), staffURL(admin), reset, nil).AssertForbidden()
	halogentest.CallAction(browser, staffURL(admin), reset, nil).AssertForbidden()
	halogentest.CallAction(browser, staffURL(editor), reset, nil).AssertRedirect("/admin/forge/staff")
	editor = tests.Staff(t, client.Context(), models.RoleEditor)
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

	// Their login stood for the confirmation until they had a factor to confirm with.
	signed.GetJSON(base + "/app/create").AssertStatus(http.StatusLocked)
}

func TestTheActivityLogKeepsEveryChangeToAWayIn(t *testing.T) {
	client := tests.New(t).Freeze()
	ctx, emails, author := client.Context(), mailtest.New(client), tests.Staff(t, client.Context(), models.RoleAuthor)
	browser := confirmed(client, author).From(profile)
	browser.PostJSON(base+"/email/codes", nil).AssertRedirect(profile)
	code := halogentest.EmailAuthenticationCode(t, emails, author)
	browser.PostJSON(base+"/email", map[string]string{"code": code}).AssertRedirect(profile)
	author = tests.Staff(t, ctx, models.RoleAuthor)
	browser = confirmed(client, author).From(profile)
	browser.DeleteJSON(base+"/email", nil).AssertRedirect(profile)
	browser.PatchJSON(profile, map[string]any{
		"name": "An Pham", "email": "other@example.test", "locale": "en", "avatar": nil, "bio": nil, "current_password": "password",
	}).AssertRedirect(profile)
	verify, revert := halogentest.EmailChangeLinks(t, emails, author.Email, "other@example.test")
	browser.Get(verify).AssertRedirect("/admin")
	client.Client.NewBrowser().WithoutRedirects().Get(revert).AssertRedirect("/admin/login")

	for event, fields := range map[string][]string{
		"second_factor_enabled":  {"factor", "ip"},
		"second_factor_disabled": {"factor", "ip"},
		"email_change_requested": {"ip"},
		"email_changed":          {"ip"},
		"email_change_reverted":  {"ip"},
	} {
		entries, err := admin.Activity.List(ctx, halogen.ActivityQuery{Panel: "/admin", WithoutRecord: true, Events: []string{event}, Limit: 2})
		if err != nil {
			t.Fatal(err)
		}
		if len(entries) != 1 || entries[0].Actor != author.AuthIdentifier() {
			t.Fatalf("%s: got %+v", event, entries)
		}
		var kept []string
		for _, change := range entries[0].Changes {
			kept = append(kept, change.Field)
			if value := string(change.New); strings.Contains(value, code) || strings.Contains(value, "other@example.test") {
				t.Errorf("%s keeps %s", event, value)
			}
		}
		if !slices.Equal(kept, fields) {
			t.Errorf("%s keeps %v, not %v", event, kept, fields)
		}
	}
}

func TestTheProfileShowsRecoveryCodesOnlyOnce(t *testing.T) {
	client := tests.New(t).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	browser.PostJSON("/admin/login", map[string]string{"email": author.Email, "password": "password"}).AssertRedirect("/admin")
	browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.isRequired", false)
	const app = "/admin/forge/multi-factor-authentication/app"
	// The panel requires no factor of a writer, so their login doesn't stand for the confirmation.
	browser.From(profile).GetJSON(app + "/create").AssertStatus(http.StatusLocked)
	halogentest.ConfirmPassword(browser, "/admin", "password").AssertCreated()
	key := browser.GetJSON(app+"/create").AssertOK().AssertHeader("Cache-Control", "no-store").JSON[map[string]string]()
	if !strings.HasPrefix(key["url"], "otpauth://totp/") {
		t.Fatal("missing authenticator URL")
	}
	code, err := totp.GenerateCode(key["secret"], client.Now())
	if err != nil {
		t.Fatal(err)
	}
	events := eventtest.New(client)
	changed := func(factor string, enabled bool) {
		t.Helper()
		halogentest.AssertSecurityEvent(t, events, func(e halogen.SecondFactorChanged) bool {
			return e.Panel == "/admin" && e.Actor == author.AuthIdentifier() && e.Factor == factor && e.Enabled == enabled
		})
	}
	browser.From(profile).PostJSON(app, map[string]string{"code": code}).AssertRedirect(profile)
	changed("app", true)
	page := browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.app.isEnabled", true).
		AssertProp("multiFactorAuthentication.app.recoveryCodesRemaining", 8)
	codes := page.Flash[[]string]("recoveryCodes")
	author = tests.Staff(t, client.Context(), models.RoleAuthor)
	if len(codes) != 8 || author.AppAuthenticationSecret.Value != key["secret"] || !hash.Check(codes[0], author.AppAuthenticationRecoveryCodes.Value[0]) {
		t.Fatal("setup did not store the secret and recovery hashes")
	}
	browser.Get(profile).AssertOK().AssertFlashMissing("recoveryCodes")
	browser.From(profile).PostJSON(app+"/recovery-codes", nil).AssertRedirect(profile)
	fresh := browser.Get(profile).AssertOK().Flash[[]string]("recoveryCodes")

	// Without their phone, a recovery code confirms it's them, and the app then turns off without a code.
	author = tests.Staff(t, client.Context(), models.RoleAuthor)
	other := tests.AsUser(client.NewBrowser(), author).From(profile).WithoutRedirects()
	other.DeleteJSON(app, nil).AssertStatus(http.StatusLocked)
	other.Get(confirm).AssertOK().AssertProp("hasRecovery", true)
	other.PostJSON(confirm, map[string]string{"recovery_code": codes[1]}).AssertUnprocessable().AssertInvalid("recovery_code")
	other.PostJSON(confirm, map[string]string{"recovery_code": fresh[0]}).AssertCreated()
	other.DeleteJSON(app, nil).AssertRedirect(profile)
	changed("app", false)
	browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.app.isEnabled", false)
}

func TestEveryChangeOfASecondFactorWaitsForARecentConfirmation(t *testing.T) {
	client := tests.New(t).Freeze()
	editor := tests.Staff(t, client.Context(), models.RoleEditor)
	browser := tests.AsUser(client.NewBrowser(), editor).From(profile).WithoutRedirects()
	for _, change := range []*webtest.Response{
		browser.GetJSON(base + "/app/create"),
		browser.PostJSON(base+"/app", nil),
		browser.DeleteJSON(base+"/app", nil),
		browser.PostJSON(base+"/app/recovery-codes", nil),
		browser.PostJSON(base+"/email/codes", nil),
		browser.PostJSON(base+"/email", nil),
		browser.DeleteJSON(base+"/email", nil),
		browser.GetJSON(base + "/passkeys/create"),
		browser.PostJSON(base+"/passkeys", nil),
		browser.DeleteJSON(base+"/passkeys/laptop", nil),
	} {
		change.AssertStatus(http.StatusLocked)
	}
	if left := tests.Staff(t, client.Context(), models.RoleEditor); left.AppAuthenticationSecret == nil {
		t.Error("a refused change turned the app off")
	}
}

func TestEmailCodesAreBoundToTheBrowserExpireAndAreReplaced(t *testing.T) {
	client := tests.New(t).Freeze()
	emails := mailtest.New(client)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	if _, err := model.Query[models.User]().WhereEq("id", author.ID).Update(client.Context(), db.Values{"has_email_authentication": true}); err != nil {
		t.Fatal(err)
	}
	browser := passwordStep(client, author)
	for range 2 {
		browser.Get(challenge).AssertOK().AssertProp("provider", "email")
	}
	emails.AssertQueuedTimes[accounts.EmailAuthenticationCode](1)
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
	emails.AssertQueuedTimes[accounts.EmailAuthenticationCode](3)
	browser.PostJSON(challenge, map[string]string{"code": halogentest.EmailAuthenticationCode(t, emails, author)}).AssertRedirect("/admin")
	browser.Get("/admin/forge").AssertOK()
}

func TestAnEmailedCodeIsInItsReadersLanguage(t *testing.T) {
	client := tests.New(t)
	emails := mailtest.New(client)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	if _, err := model.Query[models.User]().WhereEq("id", author.ID).Update(client.Context(), db.Values{"has_email_authentication": true, "locale": "vi"}); err != nil {
		t.Fatal(err)
	}
	passwordStep(client, author).WithHeader("Accept-Language", "en").Get(challenge).AssertOK()
	emails.AssertQueued(func(_ accounts.EmailAuthenticationCode, email mail.QueuedEmail) bool {
		return email.Subject == "Mã đăng nhập của bạn" && strings.Contains(email.Text, "Nhập mã này để đăng nhập") && strings.Contains(email.Text, "Mã hết hạn sau 4 phút.")
	})
}

// A browser in which the member confirmed it's them.
func confirmed(client *laraveltest.Client, member *models.User) *webtest.Client {
	return tests.AsUser(halogentest.WithPasswordConfirmed(client.NewBrowser(), member), member).WithoutRedirects()
}

// Their device's authenticator, and the passkey that it added on their profile.
func withPasskey(t *testing.T, client *laraveltest.Client, role models.Role) (*halogentest.FakeAuthenticator, *models.User) {
	t.Helper()
	laptop, member := halogentest.NewFakeAuthenticator(), tests.Staff(t, client.Context(), role)
	browser := confirmed(client, member).From(profile)
	options := browser.GetJSON(base+"/passkeys/create").AssertOK().AssertHeader("Cache-Control", "no-store").JSON[jsontext.Value]()
	browser.PostJSON(base+"/passkeys", map[string]string{"name": " Work laptop ", "credential": laptop.Create(t, client.Context(), options)}).
		AssertRedirect(profile)

	return laptop, tests.Staff(t, client.Context(), role)
}

// Each visit of the page starts a ceremony, which replaces the one before it.
func passkeyOptions(browser *webtest.Client, page string) jsontext.Value {
	return browser.Get(page+"?provider=passkey").AssertOK().AssertProp("provider", "passkey").AssertProp("resendUrl", nil).
		Prop[jsontext.Value]("passkeyOptions")
}

func TestAPasskeyAnswersTheChallengeThatAskedForItAndNoEarlierOne(t *testing.T) {
	client := tests.New(t).Freeze()
	laptop, author := withPasskey(t, client, models.RoleAuthor)
	answer := func(browser *webtest.Client, options jsontext.Value, counter uint32) *webtest.Response {
		return browser.PostJSON(challenge, map[string]string{"provider": "passkey", "code": laptop.Get(t, client.Context(), options, counter)})
	}
	browser := passwordStep(client, author)
	earlier := passkeyOptions(browser, challenge)
	later := passkeyOptions(browser, challenge)
	answer(browser, earlier, 1).AssertUnprocessable().AssertInvalid("code")
	// The refused answer ended the later ceremony, which its own answer then doesn't pass.
	answer(browser, later, 1).AssertUnprocessable().AssertInvalid("code")
	browser.Get("/admin/forge").AssertRedirect("/admin/login")

	// Nor does another browser's ceremony, nor the one that a prefetch leaves out.
	other := passwordStep(client, author)
	passkeyOptions(other, challenge)
	options := passkeyOptions(browser, challenge)
	answer(other, options, 1).AssertUnprocessable()
	browser.WithHeader("Purpose", "prefetch").Get(challenge + "?provider=passkey").AssertOK().AssertPropMissing("passkeyOptions")
	answer(browser, options, 1).AssertRedirect("/admin/forge")
	browser.Get("/admin/forge").AssertOK()
	author = tests.Staff(t, client.Context(), models.RoleAuthor)
	if used := author.Passkeys.V[0].LastUsedAt; used == nil || !used.Equal(client.Now()) {
		t.Errorf("the passkey was last used at %v", used)
	}
}

func TestAPasskeySignsItsWriterInFromTheLoginPageUntilTheyRemoveIt(t *testing.T) {
	client := tests.New(t).Freeze()
	laptop, author := withPasskey(t, client, models.RoleAuthor)
	signIn := func(counter uint32) *webtest.Response {
		browser := client.NewBrowser().WithoutRedirects()
		options := browser.GetJSON("/admin/login/passkey").AssertOK().JSON[jsontext.Value]()
		response := browser.PostJSON("/admin/login/passkey", map[string]any{
			"credential": laptop.Get(t, client.Context(), options, counter), "remember": false,
		})
		if response.Status == http.StatusFound {
			browser.Get("/admin/forge").AssertOK()
		}
		return response
	}
	events := eventtest.New(client)
	signIn(1).AssertRedirect("/admin")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoggedIn) bool { return e.Actor == author.AuthIdentifier() })
	// A counter that didn't grow is a copied authenticator's.
	signIn(1).AssertUnprocessable().AssertInvalid("credential")

	confirmed(client, author).From(profile).DeleteJSON(base+"/passkeys/"+author.Passkeys.V[0].ID, nil).AssertRedirect(profile)
	halogentest.AssertSecurityEvent(t, events, func(e halogen.SecondFactorChanged) bool {
		return e.Actor == author.AuthIdentifier() && e.Factor == "passkey" && !e.Enabled
	})
	signIn(3).AssertUnprocessable().AssertInvalid("credential")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool {
		return e.Login == "passkey" && e.Reason == halogen.LoginFailureCredentials
	})
}

func TestAPasskeyOfHalogen05AnswersTheChallengeAndSignsItsWriterIn(t *testing.T) {
	client := tests.New(t).Freeze()
	ctx, author := client.Context(), tests.Staff(t, client.Context(), models.RoleAuthor)
	laptop := halogentest.NewFakeAuthenticator()
	browser := confirmed(client, author).From(profile)
	var options map[string]map[string]any
	if err := json.Unmarshal(browser.GetJSON(base + "/passkeys/create").AssertOK().JSON[jsontext.Value](), &options); err != nil {
		t.Fatal(err)
	}
	// 0.5 made the handle of the ID alone.
	former := uuid.NewSHA1(uuid.MustParse("6a7c1f0e-4d2b-5e83-9c41-0b6f2d8a73e5"), []byte(author.AuthIdentifier()))
	options["publicKey"]["user"].(map[string]any)["id"] = base64.RawURLEncoding.EncodeToString(former[:])
	asked, err := json.Marshal(options)
	if err != nil {
		t.Fatal(err)
	}
	browser.PostJSON(base+"/passkeys", map[string]string{"name": "Work laptop", "credential": laptop.Create(t, ctx, asked)}).AssertRedirect(profile)

	browser = passwordStep(client, author)
	browser.PostJSON(challenge, map[string]string{"provider": "passkey", "code": laptop.Get(t, ctx, passkeyOptions(browser, challenge), 1)}).
		AssertRedirect("/admin")
	browser = client.Client.NewBrowser().WithoutRedirects()
	login := browser.GetJSON("/admin/login/passkey").AssertOK().JSON[jsontext.Value]()
	browser.PostJSON("/admin/login/passkey", map[string]any{"credential": laptop.Get(t, ctx, login, 2), "remember": false}).AssertRedirect("/admin")
}

func TestAPasskeyWhoseCounterDoesntGrowIsACopys(t *testing.T) {
	client := tests.New(t).Freeze()
	laptop, author := withPasskey(t, client, models.RoleAuthor)
	answer := func(counter uint32) *webtest.Response {
		browser := passwordStep(client, author)
		return browser.PostJSON(challenge, map[string]string{
			"provider": "passkey", "code": laptop.Get(t, client.Context(), passkeyOptions(browser, challenge), counter),
		})
	}
	answer(5).AssertRedirect("/admin")
	answer(5).AssertUnprocessable()
	answer(4).AssertUnprocessable()
	client.Travel(time.Minute)
	answer(6).AssertRedirect("/admin")
}

func TestAPasskeyIsAddedOnceInTheBrowserThatAskedForItAndRemoved(t *testing.T) {
	client := tests.New(t).Freeze()
	laptop, author := withPasskey(t, client, models.RoleAuthor)
	ctx := client.Context()
	browser := confirmed(client, author).From(profile)
	asked := func() jsontext.Value {
		return browser.GetJSON(base + "/passkeys/create").AssertOK().JSON[jsontext.Value]()
	}
	add := func(browser *webtest.Client, device *halogentest.FakeAuthenticator, options jsontext.Value) *webtest.Response {
		return browser.PostJSON(base+"/passkeys", map[string]string{"name": "Phone", "credential": device.Create(t, ctx, options)})
	}
	id := author.Passkeys.V[0].ID
	browser.Get(profile).AssertOK().AssertProp("multiFactorAuthentication.passkeys.0.id", id).
		AssertProp("multiFactorAuthentication.passkeys.0.name", "Work laptop")

	add(browser, laptop, asked()).AssertUnprocessable().AssertInvalid("credential")
	phone := halogentest.NewFakeAuthenticatorWithID([]byte("phone"))
	options := asked()
	add(confirmed(client, author), phone, options).AssertUnprocessable()
	add(browser, phone, options).AssertRedirect(profile)
	client.Travel(time.Minute)
	add(browser, halogentest.NewFakeAuthenticatorWithID([]byte("tablet")), options).AssertUnprocessable()

	browser.DeleteJSON(base+"/passkeys/unknown", nil).AssertNotFound()
	browser.DeleteJSON(base+"/passkeys/"+id, nil).AssertRedirect(profile)
	author = tests.Staff(t, ctx, models.RoleAuthor)
	if left := author.Passkeys.V; len(left) != 1 || left[0].Name != "Phone" {
		t.Errorf("left the passkeys %v", left)
	}
	login := passwordStep(client, author)
	login.PostJSON(challenge, map[string]string{"provider": "passkey", "code": laptop.Get(t, ctx, passkeyOptions(login, challenge), 1)}).AssertUnprocessable()
	client.Travel(time.Minute)
	browser.DeleteJSON(base+"/passkeys/"+author.Passkeys.V[0].ID, nil).AssertRedirect(profile)
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/login", map[string]string{"email": author.Email, "password": "password"}).AssertRedirect("/admin")
}

func TestAPasskeyConfirmsThePasswordOncePerCeremony(t *testing.T) {
	client := tests.New(t).Freeze()
	laptop, author := withPasskey(t, client, models.RoleAuthor)
	browser := tests.AsUser(client.NewBrowser(), author).WithoutRedirects()
	answer := map[string]string{"provider": "passkey", "code": laptop.Get(t, client.Context(), passkeyOptions(browser, confirm), 1)}
	browser.PostJSON(confirm, answer).AssertCreated()
	browser.PostJSON(confirm, answer).AssertUnprocessable().AssertInvalid("code")
	browser.PostJSON(confirm+"/codes", map[string]string{"provider": "passkey"}).AssertNotFound()
}
