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

// resourceURLs are the paths of a resource's pages and endpoints in a panel, by their route names,
// halogen.<panel>.<slug>.<verb>, under a tenant in a panel with tenants.
type resourceURLs struct {
	t   testing.TB
	ctx context.Context
	// prefix is the start of the resource's route names, such as "halogen.admin.posts.".
	prefix string
	// tenant is the tenant's route parameter, in a panel with tenants.
	tenant []any
	// parent is a nested resource's parent record's route parameter.
	parent []any
	simple bool
}

// newResourceURLs returns the paths of the resource slug in the panel whose ID is panel, as browser
// reaches them: under the default tenant of browser's user in a panel with tenants, where the
// panel's own path leads them.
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

// under returns the paths of a nested resource, whose routes newResourceURLs
// names under its parent's slug, as halogen.admin.meetups.agenda-items.index,
// under the parent record whose route key is key.
func (u resourceURLs) under(key string) resourceURLs {
	u.parent = []any{"parent", key}

	return u
}

// route returns the path of the resource's route verb with params. A nested
// resource has no route of its own for a create or a View page: its parent
// record's routes answer them at the list's path.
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

// index returns the path of the list, with query, if any.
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

// create returns the path of the create page, or of a simple resource's list with its create modal
// open.
func (u resourceURLs) create() string {
	if u.simple {
		return u.index("create", "1")
	}

	return u.route("create")
}

// edit returns the path of the record's edit page, or of a simple resource's list with its edit
// modal open.
func (u resourceURLs) edit(key string) string {
	if u.simple {
		return u.index("edit", key)
	}

	return u.route("edit", "record", key)
}

// show returns the path of the record's View page.
func (u resourceURLs) show(key string) string {
	if u.parent != nil {
		return u.route("index") + "/" + url.PathEscape(key)
	}

	return u.route("show", "record", key)
}

// pathOf returns the path and query string of link, a URL or a path.
func pathOf(link string) string {
	parsed, err := url.Parse(link)
	if err != nil || !parsed.IsAbs() {
		return link
	}

	return parsed.RequestURI()
}
