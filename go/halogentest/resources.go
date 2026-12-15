package halogentest

import (
	"context"
	"net/url"
	"path"
	"slices"
	"testing"

	"go.laravel.com/urls"
	"go.laravel.com/webtest"
)

type resourceURLs struct {
	t      testing.TB
	ctx    context.Context
	prefix string
	tenant []any
	parent []any
	simple bool
}

func newResourceURLs(t testing.TB, ctx context.Context, browser *webtest.Client, panel, slug string, simple bool) resourceURLs {
	t.Helper()
	u := resourceURLs{t: t, ctx: ctx, prefix: "halogen." + panel + "." + slug + ".", simple: simple}
	home := "halogen." + panel + ".home"
	if !urls.Has(ctx, home) {
		return u
	}
	link, err := urls.Route(ctx, home)
	if err != nil {
		t.Fatal(err)
	}
	response := browser.WithoutRedirects().Get(pathOf(link))
	location := response.Header.Get("Location")
	if location == "" {
		t.Fatalf("the %s panel's home leads its user to no tenant: it answers %d", panel, response.Status)
	}
	u.tenant = []any{"tenant", path.Base(pathOf(location))}

	return u
}

func (u resourceURLs) under(key string) resourceURLs {
	u.parent = []any{"parent", key}

	return u
}

// A nested resource's create and View page answer at the list's path, through its parent record's routes.
func (u resourceURLs) route(verb string, params ...any) string {
	u.t.Helper()
	if u.parent != nil && verb == "store" {
		return u.route("index")
	}
	link, err := urls.Route(u.ctx, u.prefix+verb, slices.Concat(u.tenant, u.parent, params)...)
	if err != nil {
		u.t.Fatalf("the route %s%s: %v", u.prefix, verb, err)
	}

	return pathOf(link)
}

func (u resourceURLs) index(query ...string) string {
	if len(query) == 0 {
		return u.route("index")
	}
	values := url.Values{}
	for i := 0; i+1 < len(query); i += 2 {
		values.Add(query[i], query[i+1])
	}

	return u.route("index") + "?" + values.Encode()
}

func (u resourceURLs) create() string {
	if u.simple {
		return u.index("create", "1")
	}

	return u.route("create")
}

func (u resourceURLs) edit(key string) string {
	if u.simple {
		return u.index("edit", key)
	}

	return u.route("edit", "record", key)
}

func (u resourceURLs) show(key string) string {
	if u.parent != nil {
		return u.route("index") + "/" + url.PathEscape(key)
	}

	return u.route("show", "record", key)
}

func pathOf(link string) string {
	parsed, err := url.Parse(link)
	if err != nil || !parsed.IsAbs() {
		return link
	}

	return parsed.RequestURI()
}
