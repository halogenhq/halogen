package halogen_test

import (
	"cmp"
	"context"
	"errors"
	"net/http"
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
	"halogenhq.dev/halogen/navigation"
)

// A customer's credential is in the session or in a header. The session guard opens the staff's panel in the same browser.
type customer struct {
	ID         int64  `json:"id"`
	Password   string `json:"-"`
	Unverified bool   `json:"-"`
}

func (c customer) AuthIdentifier() string    { return strconv.FormatInt(c.ID, 10) }
func (c customer) AuthPassword() string      { return c.Password }
func (c customer) AuthRememberToken() string { return "" }

func (c customer) HasVerifiedEmail() bool     { return !c.Unverified }
func (customer) EmailForVerification() string { return "ada@example.com" }
func (*customer) MailAddress() mail.Address   { return mail.Address{Email: "ada@example.com"} }

func (customer) CanImpersonate() bool { return false }

func (*customer) FindForSocialLogin(context.Context, *social.Profile) (*customer, error) {
	return nil, nil
}

const (
	blockedCustomer         = 9
	customerWithoutPassword = 8
)

func findCustomer(id string) *customer {
	key, err := strconv.ParseInt(id, 10, 64)
	if err != nil {
		return nil
	}
	found := &customer{ID: key}
	if key != customerWithoutPassword {
		found.Password = newColleague(1, "ada").Password
	}

	return found
}

var errUnreachable = errors.New("the identity provider doesn't answer")

// customers counts the requests that ask the guard.
type customers struct {
	asked      atomic.Int64
	unverified atomic.Bool
}

func (c *customers) User(r *web.Request) (*customer, error) {
	c.asked.Add(1)
	if r.Header.Get("X-Revoked") != "" {
		r.Session().Forget("customer")
	}
	if r.Header.Get("X-Unreachable") != "" {
		return nil, &web.Error{Status: http.StatusBadGateway, Err: errUnreachable}
	}
	id, _ := r.Session().Value[string]("customer")
	if found := findCustomer(cmp.Or(r.Header.Get("X-Customer"), id)); found != nil {
		found.Unverified = c.unverified.Load()

		return found, nil
	}

	return nil, auth.ErrUserNotFound
}

func admitCustomers() auth.Ability[customer] {
	return func(_ context.Context, c *customer) error {
		if c.ID == blockedCustomer {
			return auth.Deny("The account is blocked.")
		}
		return nil
	}
}

type closeOrders struct{}

func (closeOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.RequiresPasswordConfirmation()
}

func (closeOrders) Authorize(context.Context, *customer) error { return nil }

func (closeOrders) Handle(context.Context, *customer, struct{}) (*action.Result, error) {
	return action.Success("Closed."), nil
}

func customerPortal(guard *customers) *halogen.Panel[customer] {
	return halogen.NewPanel("portal", admitCustomers).
		Renderer(halogentest.NewFixtureRenderer()).
		Guard(guard.User).
		WithoutLogin().
		Profile(halogen.NewPage[struct{}]("Profile", letIn[customer]).Form(func(*struct{}) *form.Form { return form.New() })).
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
		r.Session().Put("customer", r.PathValue("id"))
		accounts.RecordLogin(r, findCustomer(r.PathValue("id")))
		return auth.RedirectIntended("/")
	})
	route.Post("/staff-login", func(r *web.Request) *web.Response {
		if err := auth.Login(r, newColleague(7, "ada"), false); err != nil {
			return web.Fail(err)
		}
		return web.Redirect("/")
	})
}

func portalClient(t *testing.T, configure func(*halogen.Panel[customer]) *halogen.Panel[customer]) (*laraveltest.Client, *customers) {
	t.Helper()
	guard := &customers{}
	client := laraveltest.New(t, laravel.Options{
		Routes:   laravel.Routes{Web: shopLogin},
		Packages: []laravel.Package{configure(customerPortal(guard))},
		Users:    []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(7, "ada")}})},
	})

	return client, guard
}

func asItIs(panel *halogen.Panel[customer]) *halogen.Panel[customer] { return panel }

func reloadOrders(browser *webtest.Client) *webtest.Response {
	version := browser.WithHeader("X-Customer", "7").Get("/portal/profile").Page().Version

	return browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", version).
		WithHeader("X-Inertia-Partial-Component", "Orders").WithHeader("X-Inertia-Partial-Data", "orders").Get("/portal/orders")
}

func TestAGuardsGuestLogsInOnTheApplicationsPageAndComesBack(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Get("/portal/orders").AssertRedirect("/login")
	browser.WithHeader("X-Inertia", "true").Get("/portal/orders").AssertConflict().AssertHeaderContains("X-Inertia-Location", "/portal/orders")
	browser.Post("/login/7", nil).AssertRedirectContains("/portal/orders")
	browser.Get("/portal/orders").AssertOK().AssertSee("Orders of 7")
	browser.WithHeader("X-Customer", strconv.Itoa(blockedCustomer)).Get("/portal/orders").AssertForbidden()
}

func TestAUserOfTheSessionGuardIsAGuestToAGuard(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/staff-login", nil).AssertRedirect("/")
	browser.Get("/portal/orders").AssertRedirect("/login")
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
	forged.WithHeader("X-Customer", "7").Post("/portal/orders", nil).AssertForbidden()
	browser.WithHeader("X-Customer", "7").Post("/portal/orders", nil).AssertOK()
}

func TestAHeldRequestNeverReachesTheGuard(t *testing.T) {
	client, guard := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Customer", "7")
	client.Command("halogen:down").AssertSuccessful()
	browser.Get("/portal/orders").AssertStatus(http.StatusServiceUnavailable)
	if asked := guard.asked.Load(); asked != 0 {
		t.Errorf("the guard ran %d times", asked)
	}
	client.Command("halogen:up").AssertSuccessful()
	browser.Get("/portal/orders").AssertOK()
	if asked := guard.asked.Load(); asked != 1 {
		t.Errorf("the guard ran %d times", asked)
	}
}

func TestTheGuardsOwnErrorAnswersTheRequest(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Unreachable", "1").WithHeader("X-Customer", "7")
	browser.Get("/portal/orders").AssertStatus(http.StatusBadGateway)
	browser.Post("/portal/orders", nil).AssertStatus(http.StatusBadGateway)
}

func TestALogoutEndsTheSessionOfAGuardsPanel(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	browser.Post("/portal/logout", nil).AssertRedirect("/portal").AssertSessionMissing("customer")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoggedOut) bool { return e.Panel == "/portal" && e.Actor == "7" })
	browser.Get("/portal/orders").AssertRedirect("/login")

	outside := browser.WithHeader("X-Customer", "7")
	outside.Post("/portal/logout", nil).AssertRedirect("/portal")
	outside.Get("/portal/orders").AssertOK()
}

func TestAGuardsUserConfirmsWithTheirPasswordOrTheirRecentLogin(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	closes := func(browser *webtest.Client) *webtest.Response {
		return browser.From("/portal/profile").PostJSON("/portal/user-menu/actions/close-orders", nil)
	}
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Post("/login/7", nil)
	closes(browser).AssertStatus(http.StatusLocked)
	halogentest.ConfirmPassword(browser, "/portal", "wrong").AssertInvalid("password")
	halogentest.ConfirmPassword(browser, "/portal", "password")
	closes(browser).AssertRedirect("/portal/profile")

	recent := client.Client.NewBrowser().WithoutRedirects()
	recent.Post("/login/"+strconv.Itoa(customerWithoutPassword), nil)
	closes(recent).AssertRedirect("/portal/profile")
	closes(client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Customer", strconv.Itoa(customerWithoutPassword))).AssertStatus(http.StatusLocked)
}

func TestTheProfileOfAGuardsPanelLeavesOutThePasswordAndTheDevices(t *testing.T) {
	client, _ := portalClient(t, asItIs)
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("X-Customer", "7")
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
	client.ActingAs(&customer{ID: 7}).Get("/portal/orders").AssertOK().AssertSee("Orders of 7")
	if asked := guard.asked.Load(); asked != 0 {
		t.Errorf("the guard ran %d times", asked)
	}
}

func TestASecondFactorFollowsTheGuard(t *testing.T) {
	sms := halogentest.NewFakeMultiFactorAuthenticationProvider[customer]("sms")
	sms.Enable(&customer{ID: 7})
	client, _ := portalClient(t, func(panel *halogen.Panel[customer]) *halogen.Panel[customer] {
		return panel.MultiFactorAuthentication(accounts.NewMultiFactorAuthentication[customer]().Provider(sms))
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

func TestAGuardsUserVerifiesTheirEmailAddress(t *testing.T) {
	client, guard := portalClient(t, func(panel *halogen.Panel[customer]) *halogen.Panel[customer] { return panel.EmailVerification() })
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
	browser := halogentest.ImpersonatedBy(client, "/admin", newColleague(1, "ada"), &customer{ID: 7}).WithHeader("X-Customer", "7")
	browser.Get("/portal/orders").AssertOK()
	browser.Get("/portal/profile").AssertOK().AssertPropMissing("auth.impersonation").AssertProp("accountDeletion.denial", nil)
}

func TestTheBootRefusesWhatNeedsTheSessionGuardBesideAGuard(t *testing.T) {
	guard := &customers{}
	message := func(panel *halogen.Panel[customer]) string {
		t.Helper()
		_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}})
		if err == nil {
			t.Fatal("the application started")
		}
		return err.Error()
	}
	for setter, panel := range map[string]*halogen.Panel[customer]{
		"PasswordReset":        customerPortal(guard).PasswordReset(),
		"SocialLogin":          customerPortal(guard).SocialLogin(accounts.NewProvider(social.GitHub)),
		"PasskeyLogin":         customerPortal(guard).PasskeyLogin(),
		"WithoutPasswordLogin": customerPortal(guard).WithoutPasswordLogin(),
		"Impersonation":        customerPortal(guard).Impersonation(),
		"IdleTimeout":          customerPortal(guard).IdleTimeout(15 * time.Minute),
		"LoginLifetime":        customerPortal(guard).LoginLifetime(8 * time.Hour),
	} {
		want := "halogen: the portal panel has Guard and " + setter + ", which needs Laravel's session guard: drop one of the two"
		if got := message(panel); !strings.Contains(got, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, got)
		}
	}
	for want, panel := range map[string]*halogen.Panel[customer]{
		"add WithoutLogin, which sends guests to the application's own": halogen.NewPanel("portal", admitCustomers).Renderer(halogentest.NewFixtureRenderer()).Guard(guard.User),
		"Guard needs a function that returns the request's user":        halogen.NewPanel("portal", admitCustomers).Renderer(halogentest.NewFixtureRenderer()).Guard(nil),
	} {
		if got := message(panel); !strings.Contains(got, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, got)
		}
	}
}
