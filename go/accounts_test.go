package halogen_test

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/config"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mail"
	"go.laravel.com/mailtest"
	"go.laravel.com/queue"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/table"
)

// colleague logs in with a username and gets their email elsewhere, which The Forge's staff don't.
type colleague struct {
	ID            int64  `json:"id"`
	Username      string `json:"username"`
	Email         string `json:"email"`
	OutsideTeam   bool   `json:"-"`
	Password      string `json:"-"`
	RememberToken string `json:"-"`

	TwoFactor *auth.TwoFactorCredentials `json:"-"`
}

func (c colleague) TwoFactorAccount() string                         { return c.Username }
func (c colleague) TwoFactorCredentials() *auth.TwoFactorCredentials { return c.TwoFactor }

func (c colleague) AuthIdentifier() string     { return strconv.FormatInt(c.ID, 10) }
func (c colleague) AuthPassword() string       { return c.Password }
func (c colleague) AuthRememberToken() string  { return c.RememberToken }
func (c *colleague) MailAddress() mail.Address { return mail.Address{Email: c.Email} }

func (*colleague) FindForSocialLogin(_ context.Context, profile *social.Profile) (*colleague, error) {
	switch profile.ID {
	case "1":
		return newColleague(1, "ada"), nil
	case "2":
		return eve(), nil
	case "3":
		return sam(), nil
	case "4":
		return mia(), nil
	}
	return nil, nil
}

func newColleague(id int64, username string) *colleague {
	return &colleague{
		ID: id, Username: username, Email: username + "@example.com",
		// "password", with the fewest rounds.
		Password: "$2y$04$/rGE.HeQ77SzipRofmaSX.SlJfeUVEcgQZUQwsXq2Ocp0PsNHQ.Gm",
	}
}

// eve is a colleague whom the admin panel keeps out, and the site's lets in.
func eve() *colleague {
	eve := newColleague(2, "eve")
	eve.OutsideTeam = true

	return eve
}

// sam only logs in with a social provider or the application's single sign-on.
func sam() *colleague {
	sam := newColleague(3, "sam")
	sam.Password = ""

	return sam
}

var miasCredentials = sync.OnceValue(func() *auth.TwoFactorCredentials {
	credentials, err := auth.GenerateTwoFactorCredentials(context.Background())
	if err != nil {
		panic(err)
	}

	return &credentials
})

// mia turned on Laravel's own second factor.
func mia() *colleague {
	mia := newColleague(4, "mia")
	mia.TwoFactor = miasCredentials()

	return mia
}

// logOutOtherDevices logs the colleague out of their other devices, once they confirmed it's them.
type logOutOtherDevices struct{}

func (logOutOtherDevices) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (logOutOtherDevices) Authorize(context.Context, *colleague) error { return nil }

func (logOutOtherDevices) Handle(context.Context, *colleague, struct{}) (*action.Result, error) {
	return action.Success("Logged out."), nil
}

// singleSignOn is the application's own login.
func singleSignOn(r *web.Request) *web.Response {
	if err := auth.Login(r, sam(), false); err != nil {
		return web.Fail(err)
	}
	accounts.RecordLogin(r, sam())

	return web.Redirect("/admin")
}

// showTwoFactorChallenge is the application's page that asks for the code of Laravel's own second factor.
func showTwoFactorChallenge(r *web.Request) *web.Response {
	user, err := auth.ChallengedUser[colleague](r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(user)
}

func twoFactorChallenge(r *web.Request) *web.Response {
	input, err := r.Bind[struct {
		Code string `json:"code"`
	}]()
	if err != nil {
		return web.Fail(err)
	}
	if err := auth.CompleteTwoFactorChallenge(r, input.Code); err != nil {
		return web.Fail(err)
	}
	accounts.RecordLogin(r, auth.User[colleague](r))

	return auth.RedirectIntended("/")
}

// applicationLogin is the application's own login page.
func applicationLogin(r *web.Request) *web.Response {
	input, err := r.Bind[struct {
		Username string `json:"username"`
		Password string `json:"password"`
	}]()
	if err != nil {
		return web.Fail(err)
	}
	if err := auth.Attempt(r, input.Username, input.Password, false); err != nil {
		return web.Fail(err)
	}

	return web.Redirect("/")
}

// colleagues keeps the users in memory.
type colleagues struct {
	mu   sync.Mutex
	rows []*colleague
}

func (c *colleagues) find(matches func(*colleague) bool) (*colleague, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	i := slices.IndexFunc(c.rows, matches)
	if i < 0 {
		return nil, nil
	}
	found := *c.rows[i]

	return &found, nil
}

func (c *colleagues) Find(_ context.Context, id string) (*colleague, error) {
	return c.find(func(row *colleague) bool { return row.AuthIdentifier() == id })
}

func (c *colleagues) FindForLogin(_ context.Context, login string) (*colleague, error) {
	// As Laravel refuses the credentials in its later versions.
	if login == "gus" {
		return nil, &web.InputError{Fields: validation.Errors{{Field: "username", Messages: []string{"These credentials do not match our records."}}}}
	}
	return c.find(func(row *colleague) bool { return row.Username == login })
}

func (c *colleagues) FindByEmail(_ context.Context, email string) (*colleague, error) {
	return c.find(func(row *colleague) bool { return row.Email == email })
}

func (c *colleagues) change(user *colleague, change func(*colleague)) error {
	change(user)
	c.mu.Lock()
	defer c.mu.Unlock()
	for _, row := range c.rows {
		if row.ID == user.ID {
			change(row)
		}
	}

	return nil
}

func (c *colleagues) UpdatePassword(_ context.Context, user *colleague, hash string) error {
	return c.change(user, func(row *colleague) { row.Password = hash })
}

func (c *colleagues) UpdateRememberToken(_ context.Context, user *colleague, token string) error {
	return c.change(user, func(row *colleague) { row.RememberToken = token })
}

func (c *colleagues) UpdateTwoFactor(ctx context.Context, user *colleague, update auth.TwoFactorUpdate) (*colleague, error) {
	if err := c.change(user, func(row *colleague) { row.TwoFactor = update.Credentials() }); err != nil {
		return nil, err
	}

	return c.Find(ctx, user.AuthIdentifier())
}

type signUp struct {
	Username string `json:"username"`
}

// twoPanels boots the admin panel beside the site's, which lets every colleague in.
func twoPanels(t *testing.T, change ...func(admin *halogen.Panel[colleague])) *laraveltest.Client {
	t.Helper()
	renderer := halogentest.NewFixtureRenderer()
	team := func() auth.Ability[colleague] {
		return func(_ context.Context, user *colleague) error {
			if user.OutsideTeam {
				return auth.Deny("the panel is the team's alone")
			}
			return nil
		}
	}
	anyone := func() auth.Ability[colleague] {
		return func(context.Context, *colleague) error { return nil }
	}
	registration := accounts.NewRegistration(
		func(p *signUp) *form.Form { return form.New(form.NewTextInput(&p.Username).Required()) },
		func(_ context.Context, data signUp, _ string) (*colleague, error) {
			if data.Username == "mia" {
				return mia(), nil
			}
			return newColleague(9, data.Username), nil
		},
	)
	admin := halogen.NewPanel("admin", team).Renderer(renderer).LoginField("username").Timebox(time.Millisecond).
		PasswordReset().PasswordConfirmation(15 * time.Minute).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(logOutOtherDevices{}))).
		Registration(registration).SocialLogin(accounts.NewProvider(social.GitHub))
	for _, change := range change {
		change(admin)
	}
	site := halogen.NewPanel("site", anyone).Renderer(renderer).LoginField("username").Timebox(time.Millisecond).
		SocialLogin(accounts.NewProvider(social.GitHub))

	return laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{admin, site},
		Routes: laravel.Routes{Web: func(route *routing.Router, _ *config.Config) {
			route.Get("/sso/callback", singleSignOn)
			route.Post("/login", applicationLogin)
			route.Get("/two-factor-challenge", showTwoFactorChallenge).Name("two-factor.challenge")
			route.Post("/two-factor-challenge", twoFactorChallenge)
		}},
		Users: []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(1, "ada"), eve(), sam(), mia()}})},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Web = append(m.Web, auth.Session[colleague]{Username: "username", RememberFor: 30 * 24 * time.Hour})
		},
	}, laraveltest.Env(map[string]string{
		"GITHUB_CLIENT_ID": "the-client", "GITHUB_CLIENT_SECRET": "a-secret", "GITHUB_REDIRECT_URI": "/login/github/callback",
	}))
}

// aGenerousAddress leaves the login's own limit and the user's, without the address's in the way.
func aGenerousAddress(admin *halogen.Panel[colleague]) {
	admin.LoginRateLimit(rate.PerMinute(100))
}

func logIn(browser *webtest.Client, panel, username, password string, remember bool) *webtest.Response {
	return browser.WithoutRedirects().PostJSON("/"+panel+"/login", map[string]any{"username": username, "password": password, "remember": remember})
}

func isThrottled(response *webtest.Response) bool {
	return response.Status == 422 && strings.Contains(response.Body, "Too many attempts.")
}

func TestALoginsOtherSpellingsShareItsLimit(t *testing.T) {
	guest := twoPanels(t, aGenerousAddress).Client.NewBrowser()

	for _, spelling := range []string{"ada", "ADA", " ada ", "áda", "adà"} {
		if failed := logIn(guest, "admin", spelling, "wrong", false).AssertInvalid("username"); isThrottled(failed) {
			t.Errorf("%q is throttled", spelling)
		}
	}
	if sixth := logIn(guest, "admin", "ada", "password", false); !isThrottled(sixth) {
		t.Errorf("the sixth attempt answers %d: %s", sixth.Status, sixth.Body)
	}
	logIn(guest, "admin", "eve", "wrong", false).AssertInvalidMessage("username", "Your login details are wrong. Check them and try again.")
}

func TestAResetsAndASignUpsOtherSpellingsShareTheirLimit(t *testing.T) {
	client := twoPanels(t)
	for _, page := range []struct {
		path, field string
		spellings   []string
	}{
		{"/admin/reset-password", "email", []string{"ada@example.com", "ADA@example.com", "áda@example.com"}},
		{"/admin/register", "username", []string{"grace", "Grace", "gràce"}},
	} {
		var throttled []bool
		for i, spelling := range page.spellings {
			response := client.Client.NewBrowser().WithIP(fmt.Sprintf("10.0.6.%d", i+1)).PostJSON(page.path, map[string]any{page.field: spelling})
			throttled = append(throttled, isThrottled(response))
		}
		if !slices.Equal(throttled, []bool{false, false, true}) {
			t.Errorf("%s throttles %v", page.path, throttled)
		}
	}
}

func TestSignUpsInAnotherScriptHaveLimitsOfTheirOwn(t *testing.T) {
	client := twoPanels(t)
	for i, username := range []string{"李伟", "王芳", "ひろ", "さくら"} {
		signedUp := client.Client.NewBrowser().WithIP(fmt.Sprintf("10.0.9.%d", i+1)).PostJSON("/admin/register", map[string]any{"username": username})
		if signedUp.AssertStatus(422); isThrottled(signedUp) {
			t.Errorf("%s is throttled", username)
		}
	}
}

// verifiedAtOnce returns how many of twelve answers sent at once were verified, each from a session of its own, so
// that no session lock orders them.
func verifiedAtOnce(t *testing.T, client *laraveltest.Client, user func(answer int64) *colleague) int {
	t.Helper()
	events := eventtest.New(client)
	answers := make([]*webtest.Response, 12)
	var sent sync.WaitGroup
	for i := range answers {
		browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, user(int64(i))) })
		sent.Go(func() { answers[i] = halogentest.ConfirmPassword(browser, "/admin", "wrong") })
	}
	sent.Wait()
	refused := 0
	for _, answer := range answers {
		answer.AssertInvalid("password")
		if isThrottled(answer) {
			refused++
		}
	}
	verified := len(events.Dispatched[accounts.PasswordConfirmationFailed]())
	if refused+verified != len(answers) {
		t.Errorf("%d answers are refused and %d verified", refused, verified)
	}

	return verified
}

func TestConfirmationsSentAtOnceDontOutrunTheirUsersLimit(t *testing.T) {
	verified := verifiedAtOnce(t, twoPanels(t, aGenerousAddress), func(int64) *colleague { return newColleague(1, "ada") })
	if verified != 5 {
		t.Errorf("%d answers are verified", verified)
	}
}

func TestConfirmationsSentAtOnceDontOutrunTheirAddresssLimit(t *testing.T) {
	verified := verifiedAtOnce(t, twoPanels(t), func(answer int64) *colleague { return newColleague(100+answer, "staff") })
	if verified != 5 {
		t.Errorf("%d answers are verified", verified)
	}
}

func TestARightConfirmationCountsAgainstNeitherLimit(t *testing.T) {
	client := twoPanels(t)
	for i := range int64(12) {
		user := newColleague(1, "ada")
		if i < 6 {
			user = newColleague(100+i, "staff")
		}
		browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, user) })
		halogentest.ConfirmPassword(browser, "/admin", "password").AssertCreated()
	}
}

func TestARecentLoginConfirmsItsAColleagueWithoutAPasswordAlone(t *testing.T) {
	client := twoPanels(t).Freeze()
	const protected = "/admin/user-menu/actions/log-out-other-devices"
	byPassword := client.Client.NewBrowser().WithoutRedirects()
	logIn(byPassword, "admin", "ada", "password", false).AssertRedirect("/admin")
	byPassword.From("/admin").PostJSON(protected, nil).AssertStatus(http.StatusLocked)

	for _, path := range []string{"/admin/auth/github/callback", "/sso/callback"} {
		browser := client.Client.NewBrowser().WithoutRedirects()
		browser.WithContext(func(ctx context.Context) context.Context {
			return social.Fake(ctx, social.GitHub, &social.Profile{ID: "3", Provider: social.GitHub})
		}).Get(path).AssertRedirect("/admin")
		browser.From("/admin").PostJSON(protected, nil).AssertRedirect("/admin")

		// The confirm page then has nothing to ask, so it offers to log in again.
		client.Travel(15 * time.Minute)
		browser.From("/admin").PostJSON(protected, nil).AssertStatus(http.StatusLocked)
		browser.Get("/admin/confirm-password").AssertOK().AssertProp("providers", []any{}).AssertProp("hasPassword", false)
		halogentest.ConfirmPassword(browser, "/admin", "").AssertInvalid("password")
	}
}

// leaveTeam asks for the colleague's password in its modal.
type leaveTeam struct{}

type leaving struct {
	Password string `json:"password"`
}

func (leaveTeam) Definition(d *action.Definition[struct{}, leaving]) *action.Definition[struct{}, leaving] {
	return d.Schema(func(p *leaving) []form.Component {
		return []form.Component{form.NewTextInput(&p.Password).Password().CurrentPassword().Required()}
	})
}

func (leaveTeam) Authorize(context.Context, *colleague) error { return nil }

func (leaveTeam) Handle(context.Context, *colleague, leaving) (*action.Result, error) {
	return action.Success("Left."), nil
}

func TestAnActionTakesTheCurrentPasswordAlone(t *testing.T) {
	client := twoPanels(t, func(admin *halogen.Panel[colleague]) {
		admin.UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(leaveTeam{})))
	}).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()
	logIn(browser, "admin", "ada", "password", false).AssertRedirect("/admin")
	leave := func(password string) *webtest.Response {
		return browser.From("/admin").PostJSON("/admin/user-menu/actions/leave-team", map[string]string{"password": password})
	}

	leave("password").AssertRedirect("/admin")
	for range 4 {
		leave("wrong").AssertInvalid("password")
	}
	leave("password").AssertStatus(http.StatusTooManyRequests)
	client.Travel(time.Minute)
	leave("password").AssertRedirect("/admin")
}

type payslip struct {
	Month string `json:"month"`
}

type payslips struct{}

func (payslips) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"month"}}
}

func (payslips) Records(context.Context, halogen.SourceQuery, *colleague) (halogen.SourcePage[payslip], error) {
	return halogen.SourcePage[payslip]{Rows: []payslip{{Month: "june"}}, Total: new(1)}, nil
}

func (payslips) Find(_ context.Context, key string, _ *colleague) (*payslip, error) {
	return &payslip{Month: key}, nil
}

// downloadPayslip asks for the colleague's password before it links to the file.
type downloadPayslip struct{}

func (downloadPayslip) Definition(d *action.Definition[payslip, leaving]) *action.Definition[payslip, leaving] {
	return d.Downloads().Schema(func(p *leaving) []form.Component {
		return []form.Component{form.NewTextInput(&p.Password).Password().CurrentPassword().Required()}
	})
}

func (downloadPayslip) Authorize(context.Context, *colleague, *payslip) error { return nil }

func (downloadPayslip) Handle(_ context.Context, p *payslip, _ *colleague, _ leaving) (*action.Result, error) {
	return action.Download(p.Month+".txt", func(w io.Writer) error {
		_, err := io.WriteString(w, "The payslip of "+p.Month)
		return err
	}), nil
}

func TestADownloadsLinkSpendsNoTryOfTheCurrentPassword(t *testing.T) {
	client := twoPanels(t, func(admin *halogen.Panel[colleague]) {
		admin.Resources(halogen.NewStoreResource(payslips{}, func(p *payslip) *string { return &p.Month }).
			Policy(halogen.Policy[payslip, colleague]{ViewAny: func() auth.Ability[colleague] {
				return func(context.Context, *colleague) error { return nil }
			}}).
			WithoutCreatePage().WithoutEditPage().WithoutViewPage().
			RecordActions(action.NewRecordAction(downloadPayslip{})).
			Table(func(p *payslip) *table.Table { return table.New(table.NewTextColumn(&p.Month).Sortable()) }))
	}).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()
	logIn(browser, "admin", "ada", "password", false).AssertRedirect("/admin")
	download := func(password string) *webtest.Response {
		return browser.From("/admin").PostJSON("/admin/payslips/june/actions/download-payslip", map[string]string{"password": password})
	}

	for range 4 {
		download("wrong").AssertInvalid("password")
	}
	link := download("password").AssertStatus(http.StatusFound).Header.Get("Location")
	browser.Get(link).AssertOK().AssertDownload("june.txt")
}

func TestAColleagueWhoLogsInByUsernameResetsTheirPasswordByEmail(t *testing.T) {
	client := twoPanels(t)
	emails := mailtest.New(client)
	guest := client.Client.NewBrowser().WithoutRedirects()
	guest.Get("/admin/forgot-password").AssertOK().
		AssertProp("form.components.0.name", "email").
		AssertProp("form.components.0.label", "Email address")
	// The username is no address, so it asks for no link.
	guest.PostJSON("/admin/forgot-password", map[string]any{"email": "ada"}).AssertInvalid("email")
	guest.WithHeader("Referer", "/admin/forgot-password").PostJSON("/admin/forgot-password", map[string]any{"email": "ada@example.com"}).
		AssertRedirect("/admin/forgot-password")

	sent := emails.Queued[auth.ResetPasswordEmail]()
	if len(sent) != 1 || !sent[0].HasTo("ada@example.com") {
		t.Fatalf("the links queued are %+v", sent)
	}
	link, err := url.Parse(sent[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	guest.Get(link.RequestURI()).AssertOK().
		AssertProp("email", "ada@example.com").
		AssertProp("isExpired", false).
		AssertProp("form.components.0.name", "email").
		AssertProp("form.components.0.readOnly", true)
	guest.PostJSON("/admin/reset-password", map[string]any{
		"email": "ada@example.com", "token": link.Path[strings.LastIndex(link.Path, "/")+1:],
		"password": "a-new-password", "password_confirmation": "a-new-password",
	}).AssertRedirect("/admin/login")

	logIn(guest, "admin", "ada", "password", false).AssertInvalid("username")
	logIn(guest, "admin", "ada", "a-new-password", false).AssertRedirect("/admin")
}

func TestAResetThatThePanelRefusesLeavesNoTraceOfALink(t *testing.T) {
	client := twoPanels(t)
	emails := mailtest.New(client)
	events := eventtest.New(client)
	const page = "/admin/forgot-password"
	client.Client.NewBrowser().WithoutRedirects().WithHeader("Referer", page).
		PostJSON(page, map[string]any{"email": "eve@example.com"}).AssertRedirect(page)

	if asked := events.Dispatched[halogen.PasswordResetRequested](); len(asked) != 1 || asked[0].Email != "eve@example.com" {
		t.Errorf("the requests are %+v", asked)
	}
	emails.AssertQueuedTimes[auth.ResetPasswordEmail](0)
	events.AssertNotDispatched[auth.PasswordResetLinkSent[colleague]]()
	client.AssertNothingReported()
}

var errQueueDown = errors.New("the queue is down")

type queueDown struct{ queue.Driver }

func (queueDown) Push(context.Context, string, []byte, time.Duration) error { return errQueueDown }

func TestALinkThatCantBeQueuedAnswersAsOneThatWas(t *testing.T) {
	everyone := func() auth.Ability[colleague] {
		return func(context.Context, *colleague) error { return nil }
	}
	panel := halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Timebox(time.Millisecond).PasswordReset()
	client := laraveltest.New(t, laravel.Options{
		Packages:         []laravel.Package{panel},
		Users:            []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(1, "ada")}})},
		QueueConnections: map[string]queue.Connection{"down": {Driver: queueDown{}}},
	}, laraveltest.Env(map[string]string{"QUEUE_CONNECTION": "down"}))
	events := eventtest.New(client)
	const page = "/admin/forgot-password"

	guest := client.Client.NewBrowser()
	for _, email := range []string{"nobody@example.com", "ada@example.com"} {
		answer := guest.From(page).PostJSON(page, map[string]any{"email": email}).AssertOK()
		halogentest.AssertNotNotified(t, answer)
	}
	client.AssertReported(errQueueDown)
	events.AssertNotDispatched[auth.PasswordResetLinkSent[colleague]]()
}

func refusedFor(t *testing.T, events *eventtest.Fake, login string, reason halogen.LoginFailure) {
	t.Helper()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool { return e.Login == login && e.Reason == reason })
}

func TestALoginDispatchesLaravelsEventsOnceEach(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	guest := client.Client.NewBrowser()

	logIn(guest, "admin", "ada", "wrong", false).AssertUnprocessable()
	attempts := events.Dispatched[auth.AttemptingLogin]()
	if want := []auth.AttemptingLogin{{Login: "ada"}}; !slices.Equal(attempts, want) {
		t.Errorf("the attempts are %+v", attempts)
	}
	failed := events.Dispatched[auth.LoginFailed[colleague]]()
	if len(failed) != 1 || failed[0].Login != "ada" || failed[0].User != nil {
		t.Errorf("the failures are %+v", failed)
	}
	refusedFor(t, events, "ada", halogen.LoginFailureCredentials)

	// A right password that the panel's access ability refuses.
	logIn(guest, "admin", "eve", "password", false).AssertUnprocessable()
	failed = events.Dispatched[auth.LoginFailed[colleague]]()
	if len(failed) != 2 || failed[1].User == nil || failed[1].User.ID != 2 {
		t.Errorf("the failures are %+v", failed)
	}
	refusedFor(t, events, "eve", halogen.LoginFailurePanelAccess)
	events.AssertNotDispatched[auth.LoggedIn[colleague]]()

	logIn(guest, "admin", "ada", "password", true).AssertRedirect("/admin")
	events.AssertDispatchedTimes[auth.AttemptingLogin](3)
	loggedIn := events.Dispatched[auth.LoggedIn[colleague]]()
	if len(loggedIn) != 1 || loggedIn[0].User.ID != 1 || !loggedIn[0].Remember {
		t.Errorf("the logins are %+v", loggedIn)
	}
	events.AssertNotDispatched[auth.LoginThrottled]()
}

func TestAThrottledLoginDispatchesLaravelsEventAlone(t *testing.T) {
	client := twoPanels(t)
	guest := client.Client.NewBrowser().WithIP("10.0.7.1")
	for range 5 {
		logIn(guest, "admin", "ada", "wrong", false)
	}
	events := eventtest.New(client)

	if throttled := logIn(guest, "admin", "ada", "password", false); !isThrottled(throttled) {
		t.Fatalf("the sixth attempt answers %d: %s", throttled.Status, throttled.Body)
	}
	blocked := events.Dispatched[auth.LoginThrottled]()
	if len(blocked) != 1 || blocked[0].Login != "ada" || blocked[0].IP != "10.0.7.1" || blocked[0].RetryAfter <= 0 || blocked[0].RetryAfter > 12*time.Second {
		t.Errorf("the throttled logins are %+v", blocked)
	}
	events.AssertNotDispatched[auth.AttemptingLogin]()
	events.AssertNotDispatched[auth.LoginFailed[colleague]]()
}

func TestASignUpDispatchesLaravelsRegisteredOnce(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	client.Client.NewBrowser().WithoutRedirects().PostJSON("/admin/register", map[string]any{
		"username": "grace", "password": "a-new-password", "password_confirmation": "a-new-password",
	}).AssertRedirect("/admin")

	registered := events.Dispatched[auth.Registered[colleague]]()
	if len(registered) != 1 || registered[0].User.Username != "grace" {
		t.Errorf("the sign-ups are %+v", registered)
	}
	events.AssertDispatchedTimes[auth.LoggedIn[colleague]](1)
	events.AssertDispatchedTimes[accounts.Registered](1)
}

func TestASocialLoginDispatchesLaravelsEventsOnceEach(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	callback := func(id string) *webtest.Response {
		guest := client.NewBrowser().WithoutRedirects()
		return guest.FakeSocial(social.GitHub, &social.Profile{ID: id, Provider: social.GitHub}).Get("/admin/auth/github/callback")
	}

	for id, user := range map[string]int64{"99": 0, "2": 2} {
		callback(id).AssertRedirect("/admin/login")
		events.AssertDispatched(func(failed auth.LoginFailed[colleague]) bool {
			return failed.Login == "github:"+id && (failed.User == nil) == (user == 0) && cmp.Or(failed.User, &colleague{}).ID == user
		})
	}
	refusedFor(t, events, "github:99", halogen.LoginFailureCredentials)
	refusedFor(t, events, "github:2", halogen.LoginFailurePanelAccess)
	callback("1").AssertRedirect("/admin")
	events.AssertDispatchedTimes[auth.LoginFailed[colleague]](2)
	events.AssertDispatchedTimes[auth.AttemptingLogin](3)
	events.AssertDispatchedTimes[auth.LoggedIn[colleague]](1)

	for range 3 {
		callback("99")
	}
	callback("1").AssertRedirect("/admin/login")
	blocked := events.Dispatched[auth.LoginThrottled]()
	if len(blocked) != 1 || blocked[0].Login != "github:1" {
		t.Errorf("the throttled logins are %+v", blocked)
	}
}

func TestTheLoginsOfOneNetworkShareItsLimitAndTheTrailKeepsEachAddress(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	callback := func(id, ip string) *webtest.Response {
		guest := client.NewBrowser().WithoutRedirects().WithIP(ip)
		return guest.FakeSocial(social.GitHub, &social.Profile{ID: id, Provider: social.GitHub}).Get("/admin/auth/github/callback")
	}
	for host := range 5 {
		callback(fmt.Sprintf("9%d", host), fmt.Sprintf("2001:db8:0:1::%d", host+1)).AssertRedirect("/admin/login")
	}
	events.AssertNotDispatched[auth.LoginThrottled]()

	callback("1", "2001:db8:0:1::6").AssertRedirect("/admin/login")
	guest := client.Client.NewBrowser()
	if refused := logIn(guest.WithIP("2001:db8:0:1::7"), "admin", "ada", "password", false); !isThrottled(refused) {
		t.Errorf("the seventh login from the network answers %d: %s", refused.Status, refused.Body)
	}
	events.AssertDispatchedTimes[auth.LoginThrottled](2)

	callback("1", "2001:db8:0:2::1").AssertRedirect("/admin")
	logIn(guest.WithIP("2001:db8:0:2::2"), "admin", "ada", "password", false).AssertRedirect("/admin")
	var addresses []string
	for _, login := range events.Dispatched[halogen.LoggedIn]() {
		addresses = append(addresses, login.IP)
	}
	if want := []string{"2001:db8:0:2::1", "2001:db8:0:2::2"}; !slices.Equal(addresses, want) {
		t.Errorf("the logins come from %v, want %v", addresses, want)
	}
}

// comesBack returns a browser that the site remembers username on, and whose session ended.
func comesBack(t *testing.T, client *laraveltest.Client, username string) *webtest.Client {
	t.Helper()
	cookie := logIn(client.Client.NewBrowser(), "site", username, "password", true).AssertRedirect("/site").Cookie("remember_web")
	if cookie == nil {
		t.Fatal("the login sets no remember cookie")
	}

	return client.Client.NewBrowser().WithoutRedirects().WithCookie("remember_web", cookie.Value)
}

func TestARememberCookiesLoginIsOnTheTrailOnce(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	browser := comesBack(t, client, "ada")
	events.AssertDispatchedTimes[halogen.LoggedIn](1)

	browser.Get("/admin").AssertOK()
	loggedIn := events.Dispatched[halogen.LoggedIn]()
	if len(loggedIn) != 2 || loggedIn[0].Remembered || loggedIn[1].Panel != "/admin" || loggedIn[1].Actor != "1" || !loggedIn[1].Remembered {
		t.Errorf("the logins are %+v", loggedIn)
	}
	browser.Get("/admin").AssertOK()
	events.AssertDispatchedTimes[halogen.LoggedIn](2)
}

func TestARememberCookiesLoginIsOnTheTrailWhenInertiaAnswersTheRequest(t *testing.T) {
	client := twoPanels(t)
	browser := comesBack(t, client, "ada")
	events := eventtest.New(client)

	browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", "an-older-build").Get("/admin").AssertStatus(409)
	events.AssertDispatchedTimes[halogen.LoggedIn](1)
}

func TestARememberCookieOfAColleagueWhomThePanelDeniesIsNoLoginToIt(t *testing.T) {
	client := twoPanels(t)
	browser := comesBack(t, client, "eve")
	events := eventtest.New(client)

	browser.Get("/admin").AssertForbidden()
	events.AssertNotDispatched[halogen.LoggedIn]()
	events.AssertDispatchedTimes[halogen.AuthorizationDenied](1)
}

func TestALoginOnTheApplicationsPageIsOnTheTrailOfThePanelItOpensOnce(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Get("/sso/callback").AssertRedirect("/admin")
	events.AssertNotDispatched[halogen.LoggedIn]()
	for _, path := range []string{"/admin", "/admin", "/site"} {
		browser.Get(path).AssertOK()
	}
	loggedIn := events.Dispatched[halogen.LoggedIn]()
	if len(loggedIn) != 1 || loggedIn[0].Panel != "/admin" || loggedIn[0].Actor != "3" || loggedIn[0].Remembered {
		t.Errorf("the logins are %+v", loggedIn)
	}

	// The application notes another login over the same session.
	browser.Get("/sso/callback")
	browser.Get("/admin").AssertOK()
	events.AssertDispatchedTimes[halogen.LoggedIn](2)
}

func TestALoginOnTheApplicationsPageIsNoLoginToAPanelThatDeniesTheColleague(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/login", map[string]any{"username": "eve", "password": "password"}).AssertRedirect("/")
	browser.Get("/admin").AssertForbidden()
	events.AssertNotDispatched[halogen.LoggedIn]()

	browser.Get("/site").AssertOK()
	if loggedIn := events.Dispatched[halogen.LoggedIn](); len(loggedIn) != 1 || loggedIn[0].Panel != "/site" {
		t.Errorf("the logins are %+v", loggedIn)
	}
}

func TestAColleagueWhomATestActsAsLogsInNowhere(t *testing.T) {
	client := twoPanels(t)
	events := eventtest.New(client)
	client.ActingAs(newColleague(1, "ada")).Get("/admin").AssertOK()
	events.AssertNotDispatched[halogen.LoggedIn]()
}

func TestThePanelsRememberCookieLastsAsLongAsTheApplicationSays(t *testing.T) {
	cookie := logIn(twoPanels(t).Client.NewBrowser(), "admin", "ada", "password", true).Cookie("remember_web")
	if cookie == nil || cookie.MaxAge != 30*24*60*60 {
		t.Errorf("the remember cookie is %+v", cookie)
	}
}

func TestEachPanelNamesItsOwnCallbackForAProviderTheyShare(t *testing.T) {
	guest := twoPanels(t).Client.NewBrowser().WithoutRedirects()
	for _, panel := range []string{"admin", "site"} {
		redirect := guest.Get("/" + panel + "/auth/github/redirect").AssertRedirectContains("https://github.com/login/oauth/authorize")
		location, err := url.Parse(redirect.Header.Get("Location"))
		if err != nil {
			t.Fatal(err)
		}
		query := location.Query()
		if callback := query.Get("redirect_uri"); callback != "http://example.com/"+panel+"/auth/github/callback" {
			t.Errorf("the %s panel's callback is %s", panel, callback)
		}
		if query.Get("client_id") != "the-client" {
			t.Errorf("the client is %s", query.Get("client_id"))
		}
	}
}

func TestAColleagueWithLaravelsSecondFactorLogsInOnceTheApplicationHasTheirCode(t *testing.T) {
	client := twoPanels(t, aGenerousAddress)
	events := eventtest.New(client)
	signUp := url.Values{"username": {"mia"}, "password": {"a-new-password"}, "password_confirmation": {"a-new-password"}}
	for way, enter := range map[string]func(guest *laraveltest.Client) *webtest.Response{
		"password": func(guest *laraveltest.Client) *webtest.Response {
			return guest.Post("/admin/login", url.Values{"username": {"mia"}, "password": {"password"}})
		},
		"social account": func(guest *laraveltest.Client) *webtest.Response {
			return guest.FakeSocial(social.GitHub, &social.Profile{ID: "4", Provider: social.GitHub}).Get("/admin/auth/github/callback")
		},
		"sign-up": func(guest *laraveltest.Client) *webtest.Response {
			return guest.Post("/admin/register", signUp)
		},
	} {
		t.Run(way, func(t *testing.T) {
			guest := client.NewBrowser().WithoutRedirects()
			enter(guest).AssertRedirect("/two-factor-challenge")
			events.AssertNotDispatched[auth.LoggedIn[colleague]]()
			events.AssertNotDispatched[halogen.LoggedIn]()
			guest.Get("/admin").AssertRedirect("/admin/login")
		})
	}

	guest := client.NewBrowser().WithoutRedirects()
	guest.Get("/admin").AssertRedirect("/admin/login")
	guest.Post("/admin/login", url.Values{"username": {"mia"}, "password": {"password"}}).AssertRedirect("/two-factor-challenge")
	guest.PostJSON("/two-factor-challenge", map[string]any{"code": miasCredentials().CurrentCode(client.Context())}).AssertRedirect("/admin")
	guest.Get("/admin").AssertOK()
	events.AssertDispatchedTimes[auth.LoggedIn[colleague]](1)
}

func TestAnInertiaLoginLoadsTheApplicationsChallengePageWhole(t *testing.T) {
	guest := twoPanels(t).Client.NewBrowser().WithoutRedirects().WithHeader("X-Inertia", "true")

	asked := guest.Post("/admin/login", url.Values{"username": {"mia"}, "password": {"password"}})
	if location := asked.Header.Get("X-Inertia-Location"); asked.Status != http.StatusConflict || !strings.HasSuffix(location, "/two-factor-challenge") {
		t.Errorf("the login answers %d to %q", asked.Status, location)
	}
}

func TestAScriptsLoginIsToldOfTheApplicationsChallenge(t *testing.T) {
	guest := twoPanels(t).Client.NewBrowser()

	if asked := logIn(guest, "admin", "mia", "password", false).AssertOK(); !strings.Contains(asked.Body, `"two_factor":true`) {
		t.Errorf("the login answers %s", asked.Body)
	}
	guest.WithoutRedirects().Get("/admin").AssertRedirect("/admin/login")
}

func TestALoginThatLaravelRefusesOnItsFieldFailsAsAWrongPasswordDoes(t *testing.T) {
	client := twoPanels(t)
	guest := client.Client.NewBrowser()
	events := eventtest.New(client)

	for range 5 {
		logIn(guest, "admin", "gus", "wrong", false).AssertInvalid("username")
	}
	events.AssertDispatchedTimes[halogen.LoginFailed](5)
	events.AssertNotDispatched[halogen.Lockout]()

	throttled := logIn(guest, "admin", "gus", "wrong", false).AssertInvalid("username")
	if !strings.Contains(throttled.Body, "Too many") {
		t.Errorf("the sixth login answers %s", throttled.Body)
	}
	events.AssertDispatchedTimes[halogen.LoginFailed](5)
	events.AssertDispatchedTimes[halogen.Lockout](1)
}

func TestFailuresOnTheApplicationsLoginPageLockThePanels(t *testing.T) {
	client := twoPanels(t)
	guest := client.Client.NewBrowser()
	for range 5 {
		guest.PostJSON("/login", map[string]any{"username": "ada", "password": "wrong"})
	}
	events := eventtest.New(client)

	throttled := logIn(guest, "admin", "ada", "password", false).AssertInvalid("username")
	if throttled.Status != http.StatusUnprocessableEntity || !strings.Contains(throttled.Body, "Too many") {
		t.Errorf("the login answers %d: %s", throttled.Status, throttled.Body)
	}
	events.AssertDispatchedTimes[halogen.Lockout](1)
	events.AssertDispatchedTimes[auth.LoginThrottled](1)
	events.AssertNotDispatched[halogen.LoginFailed]()
}
