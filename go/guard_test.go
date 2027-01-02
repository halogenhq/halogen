package halogen_test

import (
	"cmp"
	"context"
	"errors"
	"net/http"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"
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
	"go.laravel.com/routing"
	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/navigation"
)

// A shopper's credential is in the session or in a header. The session guard opens the staff's panel in the same browser.
type shopper struct {
	ID         int64  `json:"id"`
	Password   string `json:"-"`
	Unverified bool   `json:"-"`
}

func (c shopper) AuthIdentifier() string    { return strconv.FormatInt(c.ID, 10) }
func (c shopper) AuthPassword() string      { return c.Password }
func (c shopper) AuthRememberToken() string { return "" }

func (c shopper) HasVerifiedEmail() bool     { return !c.Unverified }
func (shopper) EmailForVerification() string { return "ada@example.com" }
func (*shopper) MailAddress() mail.Address   { return mail.Address{Email: "ada@example.com"} }

func (shopper) CanImpersonate() bool { return false }

func (*shopper) FindForSocialLogin(context.Context, *social.Profile) (*shopper, error) {
	return nil, nil
}

const (
	blockedShopper         = 9
	shopperWithoutPassword = 8
)

func findShopper(id string) *shopper {
	key, err := strconv.ParseInt(id, 10, 64)
	if err != nil {
		return nil
	}
	found := &shopper{ID: key}
	if key != shopperWithoutPassword {
		found.Password = newColleague(1, "ada").Password
	}

	return found
}

var errUnreachable = errors.New("the identity provider doesn't answer")

// shoppers counts the requests that ask the guard.
type shoppers struct {
	asked      atomic.Int64
	unverified atomic.Bool
}

func (c *shoppers) User(r *web.Request) (*shopper, error) {
	c.asked.Add(1)
	if r.Header.Get("X-Revoked") != "" {
		r.Session().Forget("shopper")
	}
	if r.Header.Get("X-Unreachable") != "" {
		return nil, &web.Error{Status: http.StatusBadGateway, Err: errUnreachable}
	}
	id, _ := r.Session().Value[string]("shopper")
	if found := findShopper(cmp.Or(r.Header.Get("X-Shopper"), id)); found != nil {
		found.Unverified = c.unverified.Load()

		return found, nil
	}

	return nil, auth.ErrUserNotFound
}

func admitShoppers() auth.Ability[shopper] {
	return func(_ context.Context, c *shopper) error {
		if c.ID == blockedShopper {
			return auth.Deny("The account is blocked.")
		}
		return nil
	}
}

type closeOrders struct{}

func (closeOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (closeOrders) Authorize(context.Context, *shopper) error { return nil }

func (closeOrders) Handle(context.Context, *shopper, struct{}) (*action.Result, error) {
	return action.Success("Closed."), nil
}

func shopperPortal(guard *shoppers) *halogen.Panel[shopper] {
	return halogen.NewPanel("portal", admitShoppers).
		Renderer(halogentest.NewFixtureRenderer()).
		Guard(guard.User).
		WithoutLogin().
		Profile(halogen.NewPage[struct{}]("Profile", letIn[shopper]).Form(func(*struct{}) *form.Form { return form.New() })).
		AccountDeletion().
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(closeOrders{}))).
		AuthenticatedRoutes(func(route *routing.Router) {
			orders := func(r *web.Request) *web.Response { return web.Text("Orders of " + auth.ID(r)) }
			route.Get("/orders", orders)
			route.Post("/orders", orders)
		})
}

// The shop's own login, and the staff's at the session guard.
func shopLogin(route *routing.Router, _ *config.Config) {
	route.Get("/login", func(*web.Request) *web.Response { return web.Text("The shop's login") }).Name("login")
	route.Post("/login/{id}", func(r *web.Request) *web.Response {
		r.Session().Put("shopper", r.PathValue("id"))
		accounts.RecordLogin(r, findShopper(r.PathValue("id")))
		return auth.RedirectIntended("/")
	})
	route.Get("/two-factor-challenge", func(*web.Request) *web.Response { return web.NoContent() }).Name("two-factor.challenge")
	route.Get("/token", func(r *web.Request) *web.Response { return web.Text(r.Session().Token()) })
	route.Post("/staff-login", func(r *web.Request) *web.Response {
		user := newColleague(shopperWithoutPassword, "ada")
		if err := auth.Login(r, user, false); err != nil {
			return web.Fail(err)
		}
		accounts.RecordLogin(r, user)
		return web.Redirect("/")
	})
}

func portalClient(t *testing.T, configure func(*halogen.Panel[shopper]) *halogen.Panel[shopper]) (*laraveltest.Client, *shoppers) {
	t.Helper()
	guard := &shoppers{}
	client := laraveltest.New(t, laravel.Options{
		Routes:     laravel.Routes{Web: shopLogin},
		Middleware: func(m *laravel.Middleware, _ *config.Config) { m.Web.Append(auth.Session[colleague]{}) },
		Packages:   []laravel.Package{configure(shopperPortal(guard))},
		Users:      []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(shopperWithoutPassword, "ada")}})},
	})

	return client, guard
}

func closesOrders(browser *webtest.Client) *webtest.Response {
	return browser.From("/portal/profile").PostJSON("/portal/user-menu/actions/close-orders", nil)
}

func asItIs(panel *halogen.Panel[shopper]) *halogen.Panel[shopper] { return panel }

var pageVersion = regexp.MustCompile(`"version":"([0-9a-f]{16})"`)

func reloadOrders(browser *webtest.Client) *webtest.Response {
	version := pageVersion.FindStringSubmatch(browser.NewBrowser().WithHeader("X-Shopper", "7").Get("/portal/profile").AssertOK().Body)

	return browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version[1]).
		WithHeader("X-Inertia-Partial-Component", "Orders").WithHeader("X-Inertia-Partial-Data", "orders").Get("/portal/orders")
}

func TestAGuardsGuestLogsInOnTheApplicationsPageAndComesBack(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Get("/portal/orders").AssertRedirect("/login")
	browser.WithHeader("X-Inertia", "true").Get("/portal/orders").AssertConflict().AssertHeaderContains("X-Inertia-Location", "/portal/orders")
	browser.Post("/login/7", nil).AssertRedirectContains("/portal/orders")
	browser.Get("/portal/orders").AssertOK().AssertSee("Orders of 7")
	browser.WithHeader("X-Shopper", strconv.Itoa(blockedShopper)).Get("/portal/orders").AssertForbidden()
}

func TestAUserWhomTheGuardLetsInIsOnTheTrailOnceASession(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	for _, id := range []string{"7", "7", strconv.Itoa(blockedShopper), "6", "6"} {
		browser.WithHeader("X-Shopper", id).Get("/portal/orders")
	}
	var actors []string
	for _, login := range events.Dispatched[halogen.LoggedIn]() {
		actors = append(actors, login.Panel+" "+login.Actor)
	}
	if want := []string{"/portal 7", "/portal 6"}; !slices.Equal(actors, want) {
		t.Errorf("the logins are %v, want %v", actors, want)
	}
}

func TestAUserOfTheSessionGuardIsAGuestToAGuard(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/staff-login", nil).AssertRedirect("/")
	browser.Get("/portal/orders").AssertRedirect("/login")

	// Their login confirms nothing for the shopper with their ID.
	closesOrders(browser.WithHeader("X-Shopper", strconv.Itoa(shopperWithoutPassword))).AssertStatus(http.StatusLocked)
}

func TestAReloadAsksTheGuardAndKeepsWhatItWrites(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	reloadOrders(browser).AssertOK().AssertSee("Orders of 7")

	reloadOrders(browser.WithHeader("X-Revoked", "1")).AssertUnauthorized().AssertJSONPath("message", "Unauthenticated.")
	browser.Get("/portal/orders").AssertRedirect("/login")
}

func TestAnExpiredWriteKeepsItsPageAndAForgedOneIsRefusedByAGuardsPanel(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	forged := browser.WithHeader("Sec-Fetch-Site", "cross-site")
	forged.WithHeader("X-Inertia", "true").Post("/portal/orders", nil).AssertUnauthorized().AssertJSONPath("message", "Unauthenticated.")
	forged.WithHeader("X-Shopper", "7").Post("/portal/orders", nil).AssertForbidden()
	browser.WithHeader("X-Shopper", "7").Post("/portal/orders", nil).AssertOK()
}

func TestAHeldRequestNeverReachesTheGuard(t *testing.T) {
	client, guard := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Shopper", "7")
	if err := maintenance.Start(client.Context(), maintenance.Mode{}); err != nil {
		t.Fatal(err)
	}
	browser.Get("/portal/orders").AssertStatus(http.StatusServiceUnavailable)
	if asked := guard.asked.Load(); asked != 0 {
		t.Errorf("the guard ran %d times", asked)
	}
	if _, err := maintenance.Stop(client.Context()); err != nil {
		t.Fatal(err)
	}
	browser.Get("/portal/orders").AssertOK()
	if asked := guard.asked.Load(); asked != 1 {
		t.Errorf("the guard ran %d times", asked)
	}
}

func TestTheGuardsOwnErrorAnswersTheRequest(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Unreachable", "1").WithHeader("X-Shopper", "7")
	browser.Get("/portal/orders").AssertStatus(http.StatusBadGateway)
	browser.Post("/portal/orders", nil).AssertStatus(http.StatusBadGateway)
}

func TestALogoutEndsTheSessionOfAGuardsPanel(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	browser.Post("/portal/logout", nil).AssertRedirect("/portal").AssertSessionMissing("shopper")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoggedOut) bool { return e.Panel == "/portal" && e.Actor == "7" })
	browser.Get("/portal/orders").AssertRedirect("/login")

	outside := browser.WithHeader("X-Shopper", "7")
	outside.Post("/portal/logout", nil).AssertRedirect("/portal")
	outside.Get("/portal/orders").AssertOK()
}

func TestAGuardsUserConfirmsWithTheirPasswordOrTheirRecentLogin(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	closesOrders(browser).AssertStatus(http.StatusLocked)
	halogentest.ConfirmPassword(browser, "/portal", "wrong").AssertInvalid("password")
	halogentest.ConfirmPassword(browser, "/portal", "password")
	closesOrders(browser).AssertRedirect("/portal/profile")

	recent := client.Client.NewBrowser().WithoutRedirects()
	recent.Post("/login/"+strconv.Itoa(shopperWithoutPassword), nil)
	closesOrders(recent).AssertRedirect("/portal/profile")
	closesOrders(client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Shopper", strconv.Itoa(shopperWithoutPassword))).AssertStatus(http.StatusLocked)
}

func TestTheProfileOfAGuardsPanelLeavesOutThePasswordAndTheDevices(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Shopper", "7")
	browser.Get("/portal/profile").AssertOK().AssertProp("withoutPasswordLogin", true).AssertPropMissing("devices")
	for _, refused := range []*webtest.Response{
		browser.PutJSON("/portal/password", map[string]any{"current_password": "password", "password": "another-password", "password_confirmation": "another-password"}),
		browser.DeleteJSON("/portal/devices", map[string]any{"password": "password"}),
	} {
		if refused.Status != http.StatusNotFound && refused.Status != http.StatusMethodNotAllowed {
			t.Errorf("the session guard's own route gets the status %d", refused.Status)
		}
	}
}

func TestActingAsLogsAUserInWithoutTheGuard(t *testing.T) {
	client, guard := portalClient(t, asItIs)
	client.ActingAs(&shopper{ID: 7}).Get("/portal/orders").AssertOK().AssertSee("Orders of 7")
	if asked := guard.asked.Load(); asked != 0 {
		t.Errorf("the guard ran %d times", asked)
	}
}

func TestASecondFactorFollowsTheGuard(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[shopper]("sms")
	sms.Enable(&shopper{ID: 7})
	client, _ := portalClient(t, func(panel *halogen.Panel[shopper]) *halogen.Panel[shopper] {
		return panel.MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Provider(sms))
	})
	const challenge = "/portal/multi-factor-authentication/challenge"
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	browser.Get("/portal/orders").AssertRedirect(challenge)
	browser.Get(challenge).AssertOK()
	browser.PostJSON(challenge, map[string]any{"provider": "sms", "code": "123456"}).AssertRedirectContains("/portal/orders")
	browser.Get("/portal/orders").AssertOK()
	client.Client.NewBrowser().WithoutRedirects().Get(challenge).AssertRedirect("/portal")
}

func TestTheNextUserOfAGuardInheritsNothingFromTheSession(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[shopper]("sms")
	sms.Enable(&shopper{ID: 6})
	sms.Enable(&shopper{ID: 7})
	client, _ := portalClient(t, func(panel *halogen.Panel[shopper]) *halogen.Panel[shopper] {
		return panel.MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().Provider(sms))
	})
	const challenge = "/portal/multi-factor-authentication/challenge"
	browser := client.Client.NewBrowser().WithoutRedirects()
	first, next := browser.WithHeader("X-Shopper", "7"), browser.WithHeader("X-Shopper", "6")
	code := map[string]any{"provider": "sms", "code": "123456"}

	first.Get("/portal/orders").AssertRedirect(challenge)
	first.PostJSON(challenge, code).AssertRedirectContains("/portal/orders")
	first.PostJSON("/portal/confirm-password", code).AssertStatus(http.StatusCreated)
	closesOrders(first).AssertRedirect("/portal/profile")
	token := browser.Get("/token").Body

	next.Get("/portal/orders").AssertRedirect(challenge)
	if browser.Get("/token").Body == token {
		t.Error("the next user has the CSRF token of the one before")
	}
	next.PostJSON(challenge, code).AssertRedirectContains("/portal/orders")
	closesOrders(next).AssertStatus(http.StatusLocked)
	first.Get("/portal/orders").AssertRedirect(challenge)
}

func TestAGuardsUserVerifiesTheirEmailAddress(t *testing.T) {
	client, guard := portalClient(t, func(panel *halogen.Panel[shopper]) *halogen.Panel[shopper] { return panel.EmailVerification() })
	emails := mailtest.New(client)
	guard.unverified.Store(true)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	browser.Get("/portal/orders").AssertRedirect("/portal/verify-email")
	browser.Get("/portal/verify-email").AssertOK().AssertProp("email", "ada@example.com")
	browser.PostJSON("/portal/verify-email", nil)
	links := emails.Queued[auth.VerificationEmail]()
	if len(links) != 1 {
		t.Fatalf("%d links are queued", len(links))
	}

	guard.unverified.Store(false)
	browser.Get(links[0].Mailable.URL).AssertRedirectContains("/portal/orders")
	browser.Get("/portal/orders").AssertOK()
}

func TestTheStaffsImpersonationSaysNothingOfAGuardsUser(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := halogentest.ImpersonatedBy(client, "/admin", newColleague(1, "ada"), &shopper{ID: 7}).WithHeader("X-Shopper", "7")
	browser.Get("/portal/orders").AssertOK()
	browser.Get("/portal/profile").AssertOK().AssertPropMissing("auth.impersonation").AssertPropMissing("accountDeletion.denial")
}

func TestTheBootRefusesWhatNeedsTheSessionGuardBesideAGuard(t *testing.T) {
	guard := &shoppers{}
	message := func(panel *halogen.Panel[shopper]) string {
		t.Helper()
		_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
		if err == nil {
			t.Fatal("the application started")
		}
		return err.Error()
	}
	for setter, panel := range map[string]*halogen.Panel[shopper]{
		"PasswordReset":        shopperPortal(guard).PasswordReset(),
		"SocialLogin":          shopperPortal(guard).SocialLogin(accounts.NewProvider(social.GitHub)),
		"PasskeyLogin":         shopperPortal(guard).PasskeyLogin(),
		"WithoutPasswordLogin": shopperPortal(guard).WithoutPasswordLogin(),
		"Impersonation":        shopperPortal(guard).Impersonation(),
		"IdleTimeout":          shopperPortal(guard).IdleTimeout(15 * time.Minute),
		"LoginLifetime":        shopperPortal(guard).LoginLifetime(8 * time.Hour),
	} {
		want := "halogen: the portal panel has Guard and " + setter + ", which needs Laravel's session guard: drop one of the two"
		if got := message(panel); !strings.Contains(got, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, got)
		}
	}
	for want, panel := range map[string]*halogen.Panel[shopper]{
		"add WithoutLogin, which sends guests to the application's own":     halogen.NewPanel("portal", admitShoppers).Renderer(halogentest.NewFixtureRenderer()).Guard(guard.User),
		"Guard got nil: give it a function that returns the request's user": halogen.NewPanel("portal", admitShoppers).Renderer(halogentest.NewFixtureRenderer()).Guard(nil),
	} {
		if got := message(panel); !strings.Contains(got, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, got)
		}
	}
}
