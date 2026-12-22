// Package maintenance is the mode in which halogen:down holds the
// application's panels until halogen:up: a marker in the default cache store,
// which the web servers share with the commands.
package maintenance

import (
	"context"
	"crypto/sha256"
	"crypto/subtle"
	"encoding/hex"
	"net/http"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/web"
)

const (
	key = "halogen.maintenance"
	// Cookie lets the browser that opened the secret's URL through.
	Cookie = "halogen_maintenance"
	// BypassFor is how long it does.
	BypassFor = 12 * time.Hour
)

// Mode is what halogen:down asked for.
type Mode struct {
	// Secret is the hash of the secret whose URL lets a browser through.
	Secret string `json:"secret,omitempty"`
	// Retry and Refresh are the seconds of the headers Retry-After and
	// Refresh, and zero sends none.
	Retry   int `json:"retry,omitempty"`
	Refresh int `json:"refresh,omitempty"`
}

// New returns the mode of a secret, which it keeps hashed.
func New(secret string, retry, refresh int) Mode {
	mode := Mode{Retry: retry, Refresh: refresh}
	if secret != "" {
		mode.Secret = hash(secret)
	}

	return mode
}

// Start puts the panels in mode.
func Start(ctx context.Context, mode Mode) error {
	return cache.Put(ctx, key, mode, 365*24*time.Hour)
}

// Stop brings the panels back, and reports whether they were in the mode.
func Stop(ctx context.Context) (bool, error) {
	_, held, err := Current(ctx)
	if err != nil || !held {
		return false, err
	}

	return true, cache.Forget(ctx, key)
}

// Current returns the mode that the panels are in, if any.
func Current(ctx context.Context) (Mode, bool, error) {
	return cache.Get[Mode](ctx, key)
}

// IsSecret reports whether secret is the mode's.
func (m Mode) IsSecret(secret string) bool {
	return m.Secret != "" && equal(m.Secret, hash(secret))
}

// Bypass returns the cookie's value. It holds the secret's hash, so that a
// later halogen:down with another secret stops it.
func (m Mode) Bypass(ctx context.Context) string {
	return strconv.FormatInt(date.Now(ctx).Add(BypassFor).Unix(), 10) + "." + m.Secret
}

// IsBypassed reports whether value is a cookie of the mode's secret that
// hasn't expired.
func (m Mode) IsBypassed(ctx context.Context, value string) bool {
	expires, secret, _ := strings.Cut(value, ".")
	at, err := strconv.ParseInt(expires, 10, 64)

	return err == nil && m.Secret != "" && at > date.Now(ctx).Unix() && equal(m.Secret, secret)
}

// Answer adds the mode's headers to res, a 503.
func (m Mode) Answer(res *web.Response) *web.Response {
	for name, seconds := range map[string]int{"Retry-After": m.Retry, "Refresh": m.Refresh} {
		if seconds > 0 {
			res.WithHeader(name, strconv.Itoa(seconds))
		}
	}

	return res.WithStatus(http.StatusServiceUnavailable)
}

// Report answers the routes without a session, which no cookie lets through:
// the readiness probe, the HTTP API, MCP calls and their OAuth requests.
func Report(r *web.Request, next web.Next) *web.Response {
	mode, held, err := Current(r)
	switch {
	case err != nil:
		return web.Fail(err)
	case held:
		return mode.Answer(web.NoContent())
	}

	return next(r)
}

type heldKey struct{}

// Hold returns ctx of a request that gets the maintenance page.
func Hold(ctx context.Context, mode Mode) context.Context {
	return context.WithValue(ctx, heldKey{}, mode)
}

// Held returns the mode that holds ctx's request, if any.
func Held(ctx context.Context) (Mode, bool) {
	mode, held := ctx.Value(heldKey{}).(Mode)

	return mode, held
}

func hash(secret string) string {
	sum := sha256.Sum256([]byte(secret))

	return hex.EncodeToString(sum[:])
}

func equal(a, b string) bool {
	return subtle.ConstantTimeCompare([]byte(a), []byte(b)) == 1
}
