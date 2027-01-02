// Package panelsession runs a panel's requests that only read the session
// beside each other, and leaves what they did to it out of the store.
package panelsession

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/middleware"
	"go.laravel.com/session"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/maintenance"
)

// The renderer sends it with a write and with a visit that the user starts on
// the page, such as a filter's. The browser copies a write's headers to the
// page that its redirect leads to, which shows the write's toast and so takes
// it out of the session.
const saveSessionHeader = "X-Halogen-Save-Session"

// Where the framework's PreventStaleDatabaseReads keeps the time of a write.
const databaseWrittenAt = "_laravel_database_written_at"

type writeKey struct{}

// Write marks a request that writes the session and runs it through Lock,
// unless that is nil. A route that only reads the session leaves Write out,
// with Without. On any other route, what Reads names, a reload that the page
// sends by itself, as a poll and a deferred prop's request are, and a
// Precognition request, which stops before the handler writes, read too.
type Write struct {
	Lock  web.MiddlewareFunc
	Reads func(r *web.Request) bool
}

// Handle calls next, one request of a session at a time for those that write.
func (m Write) Handle(r *web.Request, next web.Next) *web.Response {
	if isReload(r) || r.IsAttemptingPrecognition() || m.Reads != nil && m.Reads(r) {
		return next(r)
	}
	r = r.WithContext(context.WithValue(r.Context(), writeKey{}, true))
	if m.Lock == nil {
		return next(r)
	}

	return m.Lock(r, next)
}

func isReload(r *web.Request) bool {
	return r.Method == http.MethodGet && isVisit(r) &&
		r.Header.Get("X-Inertia-Partial-Component") != "" && r.Header.Get(saveSessionHeader) == ""
}

func isVisit(r *web.Request) bool {
	return r.Header.Get("X-Inertia") != ""
}

// Both are set before the handler runs.
type read struct {
	id string
	// saves keeps the session after all: a new one, which no other request
	// holds yet, or one that the guard changed.
	saves bool
	// writes is whether the guard changed it.
	writes bool
	// guarded is the session before a guard of the host's, nil without one.
	guarded map[string]any
}

type readKey struct{}

func readOf(ctx context.Context) *read {
	current, _ := ctx.Value(readKey{}).(*read)

	return current
}

// IsReadOnly reports whether what the request of ctx writes to the session
// is lost.
func IsReadOnly(ctx context.Context) bool {
	current := readOf(ctx)

	return current != nil && !current.writes
}

// Start is the application's StartSession. It writes the whole session back
// after each request, which would undo what a write saved meanwhile and keep
// an idle tab's session alive. So for a request that only reads, it writes
// to no store, and answers a response of its own, whose cookie goes with it.
type Start struct {
	Session middleware.StartSession
}

// Handle loads the session and calls next.
func (m Start) Handle(r *web.Request, next web.Next) *web.Response {
	if r.Value(writeKey{}) != nil {
		return m.Session.Handle(r, next)
	}
	current := &read{}
	if _, err := r.Cookie(config.From(r).Session.Cookie); err != nil {
		current.saves = true
	}
	start := m.Session
	if start.Store != nil {
		start.Store = readStore{start.Store, current}
	}
	var response *web.Response
	saved := start.Handle(r, func(r *web.Request) *web.Response {
		current.id = r.Session().ID()
		response = next(r.WithContext(context.WithValue(r.Context(), readKey{}, current)))

		return web.NoContent()
	})
	if response == nil || saved.Cause() != nil {
		return saved
	}
	if current.saves {
		for _, cookie := range saved.Cookies() {
			response.WithCookie(cookie)
		}
	}

	return response
}

type readStore struct {
	session.Store
	read *read
}

func (s readStore) Write(ctx context.Context, id string, payload []byte, write session.Write) error {
	if !s.read.saves {
		return nil
	}

	return s.Store.Write(ctx, id, payload, write)
}

func (s readStore) Destroy(ctx context.Context, id string) error {
	if !s.read.saves {
		return nil
	}

	return s.Store.Destroy(ctx, id)
}

// Guard runs the host's own guard in place of auth.Session. Loaded saves
// what it writes to the session, as one that ends a login of its own does.
type Guard struct {
	Guard web.Middleware
}

// Handle calls next with the guard's user, or as a guest.
func (m Guard) Handle(r *web.Request, next web.Next) *web.Response {
	if current := readOf(r); current != nil {
		current.guarded = contents(r.Session())
	}

	return m.Guard.Handle(r, next)
}

// Loaded runs right after auth.Session, which changes a session's ID when it
// logs a remembered user in again, or out since their password changed. That
// is saved. Anything that a request which only reads writes after it fails
// the request under APP_DEBUG and in tests, and is reported elsewhere.
func Loaded(r *web.Request, next web.Next) *web.Response {
	current := readOf(r)
	if current == nil {
		if r.IsPrefetch() {
			return keepFlash(r, next)
		}
		return answerTab(r, next)
	}
	s := r.Session()
	// The framework saves no session for a Precognition request, whatever the guard changed in it.
	isChanged := s.ID() != current.id || current.guarded != nil && len(changes(current.guarded, contents(s))) > 0
	if isChanged && !r.IsPrecognitive() {
		current.saves, current.writes = true, true
		return next(r)
	}
	// The flash data waits for the next page.
	s.AgeFlash()
	before := contents(s)
	response := next(r)
	after := contents(s)
	// The mark of a panel's own PreventStaleDatabaseReads, which a request that only reads doesn't leave.
	delete(before, databaseWrittenAt)
	delete(after, databaseWrittenAt)
	written := changes(before, after)
	if len(written) == 0 {
		return response
	}
	err := fmt.Errorf("halogen: %s %s only reads the session, so what it wrote there is lost: %s. Write it in a visit or a write, or ask halogen.IsSessionReadOnly first", r.Method, r.URL.Path, strings.Join(written, ", "))
	if app := config.From(r).App; app.Debug || app.Env == config.Testing {
		return web.Fail(err)
	}
	r.Report(err)

	return response
}

// Ended answers a write, or a reload that a page sends by itself, whose
// session has ended with a 401 rather than the login page, so that the
// renderer can keep a page whose form holds what the user typed. It runs
// before the CSRF check, which the page's old token fails, and outside
// Inertia's middleware, whose error page would take the page's place. The
// routes that guests use leave it out, with Without, and Opens names the
// requests that the others answer for a guest.
type Ended struct {
	Opens func(r *web.Request) bool
}

// Handle calls next for a user, a guest's visit and what Opens names.
func (m Ended) Handle(r *web.Request, next web.Next) *web.Response {
	isWrite := r.Method != http.MethodGet && r.Method != http.MethodHead
	keepsPage := r.ExpectsJSON() || isVisit(r) && (isWrite || readOf(r) != nil)
	_, held := maintenance.Held(r)
	if !keepsPage || held || auth.Check(r) || m.Opens != nil && m.Opens(r) {
		return next(r)
	}

	return Unauthenticated(r)
}

type idleLogoutKey struct{}

// WithIdleLogout marks ctx as that of a request which came too late for its
// login.
func WithIdleLogout(ctx context.Context) context.Context {
	return context.WithValue(ctx, idleLogoutKey{}, true)
}

// Unauthenticated is the 401 of a request whose page stays, with the reason
// where a limit of the panel ended the login.
func Unauthenticated(ctx context.Context) *web.Response {
	message := map[string]string{"message": "Unauthenticated."}
	if ctx.Value(idleLogoutKey{}) != nil {
		message["reason"] = "idle"
	}

	return web.JSON(message).WithStatus(http.StatusUnauthorized)
}

// A prefetched page may never show, so what it would flash waits for the
// next visit.
func keepFlash(r *web.Request, next web.Next) *web.Response {
	s := r.Session()
	kept := s.All()
	aged := session.New(s.ID(), s.Encode())
	aged.AgeFlash()
	flashed := changes(kept, aged.All())
	s.Forget(flashed...)
	response := next(r)
	for _, key := range flashed {
		s.Put(key, kept[key])
	}
	s.Reflash()

	return response
}

func contents(s *session.Session) map[string]any {
	all := s.All()
	all["_id"], all["_token"] = s.ID(), s.Token()

	return all
}

func changes(before, after map[string]any) []string {
	var keys []string
	for key, value := range before {
		if other, ok := after[key]; !ok || !reflect.DeepEqual(value, other) {
			keys = append(keys, key)
		}
	}
	for key := range after {
		if _, ok := before[key]; !ok {
			keys = append(keys, key)
		}
	}
	slices.Sort(keys)

	return keys
}

// ValidateCSRFToken runs csrf, the application's, whose cookie a request that
// only reads leaves out: one that lands after a login would put back the
// token of the session before it.
func ValidateCSRFToken(csrf web.Middleware, r *web.Request, next web.Next) *web.Response {
	if current := readOf(r); current == nil || current.saves {
		return csrf.Handle(r, next)
	}
	var response *web.Response
	checked := csrf.Handle(r, func(r *web.Request) *web.Response {
		response = next(r)

		return web.NoContent()
	})
	if response == nil {
		return checked
	}

	return response
}

// Detour is a gate's answer elsewhere, such as the login page, which leads
// back to the URL that the visitor asked for, kept under the key intended,
// once they pass. A prefetch, such as of a hovered row, isn't a page that
// they asked for.
func Detour(r *web.Request, intended string, elsewhere *web.Response) *web.Response {
	if page := WholePage(r); page != nil {
		return page
	}
	if r.Method == http.MethodGet && !r.IsPrefetch() && !IsReadOnly(r) && r.HasSession() {
		r.Session().Put(intended, r.FullURL())
	}

	return elsewhere
}

// WholePage answers a reload of a page's props that meets a gate, or nil for
// any other request. What the gate writes, the URL to come back to or a
// toast, would be lost in it, so it loads its page whole, and the gate
// answers that visit.
func WholePage(r *web.Request) *web.Response {
	if !IsReadOnly(r) || !isVisit(r) {
		return nil
	}

	return inertia.Location(r.FullURL())
}
