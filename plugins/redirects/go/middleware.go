package redirects

import (
	"context"
	"errors"
	"net/http"
	"strings"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/web"
)

// How many missing pages the table holds.
const mostPages = 10_000

// AnswerOldLinks answers an address that the website has no page at with its
// redirect, and keeps the others for the Missing pages. A page of the website
// always wins, since it looks only after a 404. The plugin adds it to the
// application's global middleware.
type AnswerOldLinks struct {
	settings *settings
	panels   []ownPanel
}

// A panel whose own 404s are no missing pages of the website.
type ownPanel struct{ domain, path string }

func (p ownPanel) has(host, path string) bool {
	rest, under := strings.CutPrefix(path, p.path)

	return under && (rest == "" || rest[0] == '/') && (p.domain == "" || p.domain == host)
}

// Handle runs the request, then looks after a 404 alone.
func (a *AnswerOldLinks) Handle(r *web.Request, next web.Next) *web.Response {
	res := next(r)
	if res.Status != http.StatusNotFound || r.Method != http.MethodGet && r.Method != http.MethodHead {
		return res
	}
	path := PathOf(r.URL.EscapedPath())
	for _, panel := range a.panels {
		if panel.has(r.Hostname(), path) {
			return res
		}
	}
	// A failed query leaves the visitor the website's own 404.
	redirect, err := a.answer(r, path)
	if err != nil {
		r.Report(err)
	}
	if redirect == nil {
		return res
	}

	return redirect
}

func (a *AnswerOldLinks) answer(r *web.Request, path string) (*web.Response, error) {
	leads, err := a.settings.lead(r, path)
	if err != nil {
		return nil, err
	}
	if leads.address != "" {
		// A browser that kept a 301 would never see the address take its page back.
		redirect := web.Redirect(location(leads.address, r.URL.RawQuery)).WithStatus(leads.status.Code()).WithHeader("Cache-Control", "no-cache")

		return redirect, countVisit(r, leads.redirect)
	}
	if !a.settings.missingPages || isIgnored(path, a.settings.ignoredPaths) {
		return nil, nil
	}

	return nil, keepMissing(r, path, linkOf(r))
}

// Leaves updated_at alone, which is the version of a form that an editor has
// open.
func countVisit(ctx context.Context, id int64) error {
	_, err := db.Table("halogen_redirects").WhereEq("id", id).Update(ctx, db.Values{"hits": db.Raw("hits + 1"), "last_hit_at": date.Now(ctx)})

	return err
}

// The page that a visitor came from, without its query string.
type link struct {
	address string
	// A page of the website itself.
	isOwn bool
}

func linkOf(r *web.Request) link {
	address := r.Referer()
	if end := strings.IndexAny(address, "?#"); end >= 0 {
		address = address[:end]
	}
	if !strings.HasPrefix(address, "http://") && !strings.HasPrefix(address, "https://") || !fits(address) {
		return link{}
	}
	if path, ok := strings.CutPrefix(address, r.Root()); ok && (path == "" || path[0] == '/') {
		return link{address: PathOf(path), isOwn: true}
	}

	return link{address: address}
}

// Counts path among the missing pages, for as much as a minute allows.
func keepMissing(ctx context.Context, path string, from link) error {
	// A * in an address that a visitor typed would become a whole section's redirect.
	if !fits(path) || strings.Contains(path, "*") {
		return nil
	}
	if allowed, err := allows(ctx, "halogen-redirects:visits", 300); err != nil || !allowed {
		return err
	}
	now := date.Now(ctx)
	counted, err := missing(path).Update(ctx, db.Values{"hits": db.Raw("hits + 1"), "last_seen_at": now})
	if err != nil {
		return err
	}
	if counted > 0 {
		switch {
		case from.isOwn:
			_, err = missing(path).Update(ctx, db.Values{"linked_from": from.address, "has_own_link": true})
		case from.address != "":
			_, err = missing(path).WhereNull("linked_from").Update(ctx, db.Values{"linked_from": from.address})
		}

		return err
	}
	if allowed, err := allows(ctx, "halogen-redirects:pages", 10); err != nil || !allowed {
		return err
	}
	if room, err := hasRoom(ctx); err != nil || !room {
		return err
	}
	var linkedFrom any
	if from.address != "" {
		linkedFrom = from.address
	}
	_, err = db.Table("halogen_missing_pages").InsertOrIgnore(ctx, db.Values{
		"path": path, "hits": 1, "linked_from": linkedFrom, "has_own_link": from.isOwn, "first_seen_at": now, "last_seen_at": now,
	})

	return err
}

func missing(path string) *db.Query {
	return db.Table("halogen_missing_pages").WhereEq("path", path)
}

func allows(ctx context.Context, key string, perMinute int) (bool, error) {
	_, err := rate.Attempt(ctx, key, rate.PerMinute(perMinute))
	if _, refused := errors.AsType[*rate.TooManyAttemptsError](err); refused {
		return false, nil
	}

	return err == nil, err
}

// Whether the table takes another page. A full one loses the page that was
// asked for least: one that the website doesn't link to first, and never an
// ignored one.
func hasRoom(ctx context.Context) (bool, error) {
	count, err := model.Query[MissingPage]().Count(ctx)
	if err != nil || count < mostPages {
		return err == nil, err
	}
	least, err := model.Query[MissingPage]().WhereNull("ignored_at").
		OrderBy("has_own_link").OrderBy("hits").OrderBy("last_seen_at").First(ctx)
	if db.IsNotFound(err) {
		return false, nil
	}
	if err != nil {
		return false, err
	}
	_, err = model.Query[MissingPage]().WhereEq("id", least.ID).Delete(ctx)

	return err == nil, err
}
