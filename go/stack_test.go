package halogen_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"net/http"
	"regexp"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"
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

func heldPanel(page heldPage) *halogen.Panel[staffer] {
	renderer := halogentest.NewFixtureRenderer()

	return halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(renderer).CustomPages(halogen.NewCustomPage(page)).AssetModules(testModule(renderer).Pages("Held"))
}

func openHeld(t *testing.T, page heldPage, configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer]) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{configure(heldPanel(page))}})
}

func overlap(t *testing.T, configure func(*halogen.Panel[staffer]) *halogen.Panel[staffer]) *webtest.Response {
	t.Helper()
	page := heldPage{make(chan struct{}), make(chan struct{})}
	client := openHeld(t, page, configure)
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

// As a database can, it takes the lock of a request that is canceled before the answer.
type remoteLocks struct {
	cache.Store
	cancel context.CancelFunc
}

func (s *remoteLocks) AcquireLock(ctx context.Context, name, owner string, ttl time.Duration) (bool, error) {
	acquired, err := s.Store.AcquireLock(context.WithoutCancel(ctx), name, owner, ttl)
	if s.cancel != nil {
		s.cancel()
	}

	return acquired, cmp.Or(err, ctx.Err())
}

func TestARequestCanceledWhileTheStoreTakesItsLockLeavesNone(t *testing.T) {
	locks := &remoteLocks{Store: cache.NewMemoryStore()}
	panel := heldPanel(heldPage{}).SessionLockWait(0)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}, Cache: locks})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return auth.WithUser(ctx, &staffer{ID: 1})
	})
	browser.Get("/admin/held").AssertOK()

	browser.WithContext(func(ctx context.Context) context.Context {
		ctx, locks.cancel = context.WithCancel(auth.WithUser(ctx, &staffer{ID: 1}))
		return ctx
	}).Get("/admin/held")
	if locks.cancel == nil {
		t.Fatal("the request took no lock")
	}
	locks.cancel = nil

	browser.Get("/admin/held").AssertOK()
}

// The notes are a fixture of requests that overlap: each write adds its note to the session, and with ?hold=1 a
// request waits for release between its read of the session and its end.
type noteRoutes struct{ entered, release chan struct{} }

func (n noteRoutes) hold(r *web.Request) {
	if r.URL.Query().Has("hold") {
		n.entered <- struct{}{}
		<-n.release
	}
}

func (n noteRoutes) register(route *routing.Router) {
	route.Get("/notes", n.index)
	route.Get("/notes/seen", func(r *web.Request) *web.Response {
		r.Session().Put("seen", true)
		return n.index(r)
	})
	route.Post("/notes/{note}", func(r *web.Request) *web.Response {
		notes, _ := r.Session().Value[[]string]("notes")
		n.hold(r)
		notes = append(notes, r.PathValue("note"))
		r.Session().Put("notes", notes)
		return web.JSON(notes)
	})
}

func (n noteRoutes) index(r *web.Request) *web.Response {
	notes, _ := r.Session().Value[[]string]("notes")
	n.hold(r)

	return web.JSON(notes)
}

type notebook struct {
	noteRoutes
	client  *laraveltest.Client
	browser *webtest.Client
	version string
}

var pageScript = regexp.MustCompile(`(?s)<script\s[^>]*data-page[^>]*>(.*?)</script>`)

// The browser wrote its first note.
func openNotebook(t *testing.T, wait time.Duration) notebook {
	t.Helper()
	n := notebook{noteRoutes: noteRoutes{make(chan struct{}), make(chan struct{})}}
	n.client = openHeld(t, heldPage{}, func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.SessionLockWait(wait).AuthenticatedRoutes(n.register)
	})
	n.browser = n.newBrowser()
	page := pageScript.FindStringSubmatch(n.browser.Get("/admin/held").AssertOK().Body)
	if page == nil {
		t.Fatal("the visit answered no page")
	}
	var read struct {
		Version string `json:"version"`
	}
	if err := json.Unmarshal([]byte(page[1]), &read); err != nil {
		t.Fatal(err)
	}
	n.version = read.Version
	n.browser.Post("/admin/notes/one", nil).AssertOK()

	return n
}

func (n notebook) newBrowser() *webtest.Client {
	return n.client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return auth.WithUser(ctx, &staffer{ID: 1})
	})
}

// reload sends a partial reload, as a poll does.
func (n notebook) reload(path string) *webtest.Response {
	return n.partial(n.browser, path)
}

// filter sends a visit that the user starts on the page, as a list's filter does.
func (n notebook) filter(path string) *webtest.Response {
	return n.partial(n.browser.WithHeader("X-Halogen-Save-Session", "true"), path)
}

func (n notebook) partial(browser *webtest.Client, path string) *webtest.Response {
	return browser.WithHeader("X-Inertia", "true").WithHeader("X-Inertia-Version", n.version).
		WithHeader("X-Inertia-Partial-Component", "Notes").WithHeader("X-Inertia-Partial-Data", "notes").Get(path)
}

// held sends a request that waits, runs during once it does, and returns its response.
func (n notebook) held(t *testing.T, send, during func() *webtest.Response) (held, overlapping *webtest.Response) {
	t.Helper()
	done := make(chan *webtest.Response, 1)
	go func() { done <- send() }()
	select {
	case <-n.entered:
	case response := <-done:
		t.Fatalf("the held request ended with %d before it waited", response.Status)
	case <-time.After(10 * time.Second):
		t.Fatal("the held request never reached its handler")
	}
	overlapping = during()
	close(n.release)

	return <-done, overlapping
}

func setsNoCookie(t *testing.T, response *webtest.Response) {
	t.Helper()
	if cookies := response.Header.Values("Set-Cookie"); len(cookies) > 0 {
		t.Errorf("a request that only reads the session sets %v", cookies)
	}
}

func TestTwoOverlappingWritesKeepBothTheirChanges(t *testing.T) {
	n := openNotebook(t, 10*time.Second)
	second := make(chan *webtest.Response, 1)
	n.held(t, func() *webtest.Response { return n.browser.Post("/admin/notes/two?hold=1", nil) }, func() *webtest.Response {
		go func() { second <- n.browser.Post("/admin/notes/three", nil) }()
		return nil
	})
	(<-second).AssertOK()

	n.browser.GetJSON("/admin/notes").AssertExactJSON([]string{"one", "two", "three"})
}

func TestAReloadWaitsForNoWrite(t *testing.T) {
	n := openNotebook(t, 0)
	written, reloaded := n.held(t, func() *webtest.Response { return n.browser.Post("/admin/notes/two?hold=1", nil) },
		func() *webtest.Response { return n.reload("/admin/notes") })
	reloaded.AssertOK().AssertExactJSON([]string{"one"})
	setsNoCookie(t, reloaded)

	written.AssertOK().AssertExactJSON([]string{"one", "two"})
}

func TestAFilterWaitsForAWriteAndForNoReload(t *testing.T) {
	n := openNotebook(t, 0)
	written, filtered := n.held(t, func() *webtest.Response { return n.browser.Post("/admin/notes/two?hold=1", nil) },
		func() *webtest.Response { return n.filter("/admin/notes") })
	filtered.AssertStatus(http.StatusLocked)
	written.AssertOK()

	n = openNotebook(t, 0)
	reloaded, filtered := n.held(t, func() *webtest.Response { return n.reload("/admin/notes?hold=1") },
		func() *webtest.Response { return n.filter("/admin/notes") })
	filtered.AssertOK().AssertExactJSON([]string{"one"})
	reloaded.AssertOK()
}

func TestAReloadThatEndsAfterAWriteUndoesNothing(t *testing.T) {
	n := openNotebook(t, 0)
	reloaded, written := n.held(t, func() *webtest.Response { return n.reload("/admin/notes?hold=1") },
		func() *webtest.Response { return n.browser.Post("/admin/notes/two", nil) })
	written.AssertOK()
	reloaded.AssertOK().AssertExactJSON([]string{"one"})
	setsNoCookie(t, reloaded)

	n.browser.GetJSON("/admin/notes").AssertExactJSON([]string{"one", "two"})
}

func TestReloadsKeepNoIdleSessionAlive(t *testing.T) {
	n := openNotebook(t, 0)
	n.client.Travel(90 * time.Minute)
	n.reload("/admin/notes").AssertOK().AssertExactJSON([]string{"one"})
	n.client.Travel(90 * time.Minute)

	n.browser.GetJSON("/admin/notes").AssertOK().AssertSessionMissing("notes")
}

func TestVisitsKeepTheSessionAlive(t *testing.T) {
	n := openNotebook(t, 0)
	n.client.Travel(90 * time.Minute)
	n.browser.Get("/admin/notes").AssertOK()
	n.client.Travel(90 * time.Minute)
	n.filter("/admin/notes").AssertOK()
	n.client.Travel(90 * time.Minute)

	n.browser.GetJSON("/admin/notes").AssertExactJSON([]string{"one"})
}

func TestAReloadWhoseHandlerWritesTheSessionFails(t *testing.T) {
	n := openNotebook(t, 0)
	n.reload("/admin/notes/seen").AssertInternalServerError().AssertErrorWhere(func(err error) bool {
		return strings.HasPrefix(err.Error(), "halogen: GET /admin/notes/seen only reads the session, so what it wrote there is lost: seen.")
	})

	n.browser.Get("/admin/notes/seen").AssertOK().AssertSessionHas("seen", true)
}

func TestAReloadOfABrowserWithoutASessionStartsOne(t *testing.T) {
	n := openNotebook(t, 0)
	name := config.From(n.client.Context()).Session.Cookie
	n.browser = n.newBrowser()
	if n.reload("/admin/notes").AssertOK().Cookie(name) == nil {
		t.Error("the reload started no session")
	}
}

func TestAnEndedSessionRefusesWhatAPageSendsAndLeadsAVisitToTheLogin(t *testing.T) {
	n := openNotebook(t, 0)
	n.browser = n.client.Client.NewBrowser().WithoutRedirects()
	n.browser.Get("/admin/login").AssertOK()
	unauthenticated := map[string]string{"message": "Unauthenticated."}
	reloaded := n.reload("/admin/notes")
	reloaded.AssertUnauthorized().AssertHeaderMissing("X-Inertia-Location").AssertExactJSON(unauthenticated)
	setsNoCookie(t, reloaded)

	page := n.browser.WithHeader("Sec-Fetch-Site", "cross-site")
	page.WithHeader("X-Inertia", "true").Post("/admin/notes/two", nil).AssertUnauthorized().AssertExactJSON(unauthenticated)

	n.browser.Get("/admin/notes").AssertRedirect("/admin/login")
	n.filter("/admin/notes").AssertRedirect("/admin/login")
}

func TestThePanelChecksCSRFWhereTheApplicationsWebStackDoesnt(t *testing.T) {
	routes := noteRoutes{make(chan struct{}), make(chan struct{})}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(renderer).CustomPages(halogen.NewCustomPage(heldPage{})).AssetModules(testModule(renderer).Pages("Held")).
		AuthenticatedRoutes(routes.register)
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{panel},
		Middleware: func(m *laravel.Middleware, _ *config.Config) {
			m.Remove(middleware.ValidateCSRFToken{})
		},
	})
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return auth.WithUser(ctx, &staffer{ID: 1})
	})
	browser.Get("/admin/held").AssertOK()

	browser.WithHeader("Sec-Fetch-Site", "cross-site").Post("/admin/notes/forged", nil).AssertForbidden()
	browser.GetJSON("/admin/notes").AssertOK().AssertExactJSON([]string{})
	browser.Post("/admin/notes/own", nil).AssertOK().AssertExactJSON([]string{"own"})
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
type countedUser struct {
	ID      int64
	encoded *atomic.Int32
}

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
	browser := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).Client.NewBrowser()
	as := func(user *countedUser) *webtest.Client {
		return browser.WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, user) })
	}

	as(&countedUser{ID: 1, encoded: &encoded}).Get("/admin/held").AssertOK().AssertProp("auth.user.name", "An Pham")
	if asked.Load() != 1 || encoded.Load() != 1 {
		t.Errorf("the page asked for the access %d times and encoded the user %d times, want once each", asked.Load(), encoded.Load())
	}

	// The answer is the request's own: the next one asks again.
	asked.Store(0)
	as(&countedUser{ID: 1}).Get("/admin/held").AssertForbidden()
	if asked.Load() != 1 {
		t.Errorf("the denial asked for the access %d times, want once", asked.Load())
	}
}
