package halogen_test

import (
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/eventtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func afterFifteenMinutes(admin *halogen.Panel[colleague]) { admin.IdleTimeout(15 * time.Minute) }

func TestAnIdleLoginEndsOnceAndTheLoginPageSaysWhy(t *testing.T) {
	client := bootDevices(t, afterFifteenMinutes, false)
	events := eventtest.New(client)
	browser := loggedInBrowser(t, client, "admin", "ada")
	client.Travel(15 * time.Minute)

	// What the page sends by itself, and a link that the pointer passes, leave the end to a visit.
	reason := map[string]any{"message": "Unauthenticated.", "reason": "idle"}
	browser.GetJSON("/admin/idle").AssertUnauthorized().AssertExactJSON(reason)
	browser.WithHeader("Purpose", "prefetch").Get("/admin").AssertUnauthorized().AssertExactJSON(reason)
	events.AssertNotDispatched[halogen.LoggedOutForInactivity]()

	browser.Get("/admin").AssertRedirect("/admin/login")
	browser.Get("/admin").AssertRedirect("/admin/login")
	events.AssertDispatchedTimes[halogen.LoggedOutForInactivity](1)
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoggedOutForInactivity) bool {
		return e.Panel == "/admin" && e.Actor == "1"
	})

	page := browser.Get("/admin/login").AssertOK().AssertProp("idleTimeout", 900)
	if html := page.Body; !strings.Contains(html, "for 15 minutes.</p>") || strings.Contains(html, `name="remember"`) {
		t.Errorf("the plain form is %s", html)
	}
	logIn(browser, "admin", "ada", "password", false).AssertRedirect("/admin")
	browser.Post("/admin/logout", nil).AssertRedirect("/admin/login")
	browser.Get("/admin/login").AssertOK().AssertPropMissing("idleTimeout")
}

func TestAPanelWithAnIdleTimeoutRemembersNoLoginAndRefusesARememberedOne(t *testing.T) {
	client := twoPanels(t, afterFifteenMinutes)
	if cookie := logIn(client.Client.NewBrowser(), "admin", "ada", "password", true).AssertRedirect("/admin").Cookie("remember_web"); cookie != nil {
		t.Errorf("the login is remembered: %+v", cookie)
	}

	remembered := comesBack(t, client, "ada")
	refused := remembered.Get("/admin").AssertRedirect("/admin/login")
	if cookie := refused.Cookie("remember_web"); cookie == nil || cookie.MaxAge >= 0 {
		t.Errorf("the remember cookie stays: %+v", cookie)
	}
	remembered.Get("/admin/login").AssertOK().AssertPropMissing("idleTimeout")
	comesBack(t, client, "ada").Get("/site").AssertOK()
}

func TestAnIdleTimeoutCountsFromALoginThatTheApplicationRecords(t *testing.T) {
	client := twoPanels(t, afterFifteenMinutes)
	unrecorded := client.Client.NewBrowser().WithoutRedirects()
	unrecorded.PostJSON("/login", map[string]any{"username": "ada", "password": "password"})
	unrecorded.Get("/admin").AssertRedirect("/admin/login")

	recorded := client.Client.NewBrowser().WithoutRedirects()
	recorded.Get("/sso/callback")
	for range 2 {
		client.Travel(14 * time.Minute)
		recorded.Get("/admin").AssertOK()
	}
	client.Travel(15 * time.Minute)
	recorded.Get("/admin").AssertRedirect("/admin/login")
}

func TestAColleagueWhomATestActsAsIsNeverIdle(t *testing.T) {
	client := twoPanels(t, afterFifteenMinutes)
	ada := client.ActingAs(newColleague(1, "ada"))
	ada.Get("/admin").AssertOK()
	client.Travel(20 * time.Minute)
	ada.Get("/admin").AssertOK()

	// Nor over the session of another, whose time stays their own.
	client.Get("/sso/callback")
	client.Travel(10 * time.Minute)
	ada.Get("/admin").AssertOK().AssertProp("auth.user.name", "ada")
	client.Get("/admin").AssertOK().AssertProp("auth.user.name", "sam")
}

func forAnHour(admin *halogen.Panel[colleague]) { admin.LoginLifetime(time.Hour) }

func TestALoginEndsAfterItsLifetimeHoweverActiveTheUserIs(t *testing.T) {
	client := bootDevices(t, forAnHour, false)
	client.Freeze()
	events := eventtest.New(client)
	browser := loggedInBrowser(t, client, "admin", "ada")
	for range 2 {
		client.Travel(29 * time.Minute)
		browser.Get("/admin").AssertOK()
	}
	client.Travel(time.Minute)
	browser.GetJSON("/admin/idle").AssertOK().AssertExactJSON(map[string]any{"loginSecondsLeft": 60})
	browser.Get("/admin").AssertOK().AssertProp("panel.loginSecondsLeft", 60).AssertPropMissing("panel.reportsActivity")

	client.Travel(time.Minute)
	browser.GetJSON("/admin/idle").AssertUnauthorized().AssertExactJSON(map[string]any{"message": "Unauthenticated.", "reason": "idle"})
	events.AssertNotDispatched[halogen.LoginExpired]()

	browser.Get("/admin").AssertRedirect("/admin/login")
	events.AssertDispatchedTimes[halogen.LoginExpired](1)
	events.AssertNotDispatched[halogen.LoggedOutForInactivity]()
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginExpired) bool {
		return e.Panel == "/admin" && e.Actor == "1"
	})

	page := browser.Get("/admin/login").AssertOK().AssertProp("hasExpired", true).AssertPropMissing("idleTimeout")
	if html := page.Body; !strings.Contains(html, "your login reached its time limit.</p>") || strings.Contains(html, `name="remember"`) {
		t.Errorf("the plain form is %s", html)
	}
	logIn(browser, "admin", "ada", "password", false).AssertRedirect("/admin")
	browser.Post("/admin/logout", nil).AssertRedirect("/admin/login")
	browser.Get("/admin/login").AssertOK().AssertPropMissing("hasExpired")
}

func TestALoginLifetimeRefusesARememberedLoginAndLeavesATestAlone(t *testing.T) {
	client := twoPanels(t, forAnHour)
	comesBack(t, client, "ada").Get("/admin").AssertRedirect("/admin/login")

	ada := client.ActingAs(newColleague(1, "ada"))
	ada.Get("/admin").AssertOK()
	client.Travel(90 * time.Minute)
	ada.Get("/admin").AssertOK()
}

func TestAnIdleTimeoutThatCannotHoldFailsTheBoot(t *testing.T) {
	short := halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).IdleTimeout(time.Minute)
	if err := short.Check(); err == nil || !strings.Contains(err.Error(), "IdleTimeout(1m0s) is under two minutes") {
		t.Errorf("a limit of a minute boots: %v", err)
	}

	brief := halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).LoginLifetime(time.Minute)
	if err := brief.Check(); err == nil || !strings.Contains(err.Error(), "LoginLifetime(1m0s) is under two minutes") {
		t.Errorf("a login of a minute boots: %v", err)
	}

	long := halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).LoginField("username").IdleTimeout(3 * time.Hour)
	_, err := laravel.New(laravel.Options{
		Packages: []laravel.Package{long},
		Users:    []laravel.UserProvider{laravel.Users[colleague](&colleagues{})},
	})
	if err == nil || !strings.Contains(err.Error(), "the admin panel's session ends after 120 minutes, before its IdleTimeout(3h0m0s)") {
		t.Errorf("a limit past the session's end boots: %v", err)
	}
}
