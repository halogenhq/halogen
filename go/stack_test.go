package halogen_test

import (
	"context"
	"net/http"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

type heldQuery struct {
	Hold bool `json:"hold"`
}

// A visit with ?hold=1 waits for release, as a slow save does.
type heldPage struct{ entered, release chan struct{} }

func (heldPage) Component() string                         { return "Held" }
func (heldPage) Slug() string                              { return "held" }
func (heldPage) Title(context.Context) string              { return "Held" }
func (heldPage) Authorize(context.Context, *staffer) error { return nil }
func (p heldPage) Props(_ context.Context, _ *staffer, query heldQuery) (struct{}, error) {
	if query.Hold {
		p.entered <- struct{}{}
		<-p.release
	}

	return struct{}{}, nil
}

func overlap(t *testing.T, configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer]) *webtest.Response {
	t.Helper()
	page := heldPage{make(chan struct{}), make(chan struct{})}
	renderer := halogentest.NewFixtureRenderer()
	panel := configure(halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(renderer).CustomPages(halogen.NewCustomPage(page)).AssetModules(testModule(renderer).Pages("Held")))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}})
	user := func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }
	browser := client.Client.NewBrowser().WithContext(user)
	name := config.From(client.Context()).Session.Cookie
	cookie := browser.Get("/admin/held").AssertOK().Cookie(name)
	if cookie == nil {
		t.Fatal("the visit started no session")
	}
	done := make(chan struct{})
	go func() {
		defer close(done)
		browser.Get("/admin/held?hold=1")
	}()
	select {
	case <-page.entered:
	case <-done:
		t.Fatal("the held visit ended before its page ran")
	case <-time.After(10 * time.Second):
		t.Fatal("the held visit never reached its page")
	}
	// The same session, from another tab.
	second := browser.Get("/admin/held")
	close(page.release)
	<-done

	return second
}

func TestAVisitThatOverlapsAnotherOfItsSessionWaitsForItsLock(t *testing.T) {
	refused := overlap(t, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel.SessionLockWait(0) })
	refused.AssertStatus(http.StatusLocked).AssertHeader("Retry-After", "1")

	overlap(t, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel.WithoutSessionLock() }).AssertOK()
}

func TestASessionLockLastsASecondAtLeast(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).SessionLock(0).SessionLockWait(-1))
	for _, want := range []string{"SessionLock(0s) is shorter than a second", "SessionLockWait(-1ns) is negative"} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

// A user who counts how often a request writes them as JSON.
type countedUser struct{ encoded *atomic.Int32 }

func (countedUser) AuthIdentifier() string    { return "1" }
func (countedUser) AuthPassword() string      { return "" }
func (countedUser) AuthRememberToken() string { return "" }
func (u countedUser) MarshalJSON() ([]byte, error) {
	u.encoded.Add(1)
	return []byte(`{"id":1,"name":"An Pham"}`), nil
}

type countedPage struct{}

func (countedPage) Component() string                             { return "Held" }
func (countedPage) Slug() string                                  { return "held" }
func (countedPage) Title(context.Context) string                  { return "Held" }
func (countedPage) Authorize(context.Context, *countedUser) error { return nil }
func (countedPage) Props(context.Context, *countedUser, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

func TestARequestDecidesThePanelsAccessAndReadsTheUserOnce(t *testing.T) {
	var asked, encoded atomic.Int32
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[countedUser] {
		return func(_ context.Context, user *countedUser) error {
			asked.Add(1)
			return auth.Allow(user.encoded != nil)
		}
	}).Renderer(renderer).CustomPages(halogen.NewCustomPage(countedPage{})).AssetModules(testModule(renderer).Pages("Held"))
	browser := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel, renderer}}).Client.NewBrowser()
	as := func(user *countedUser) *webtest.Client {
		return browser.WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, user) })
	}

	as(&countedUser{&encoded}).Get("/admin/held").AssertOK().AssertProp("auth.user.name", "An Pham")
	if asked.Load() != 1 || encoded.Load() != 1 {
		t.Errorf("the page asked for the access %d times and encoded the user %d times, want once each", asked.Load(), encoded.Load())
	}

	// The answer is the request's own: the next one asks again.
	asked.Store(0)
	as(&countedUser{}).Get("/admin/held").AssertForbidden()
	if asked.Load() != 1 {
		t.Errorf("the denial asked for the access %d times, want once", asked.Load())
	}
}
