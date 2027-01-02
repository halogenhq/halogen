package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"regexp"
	"slices"
	"strings"

	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// pageValuesKey holds the values in the address of the custom page that a request is for, by their names.
type pageValuesKey struct{}

var pageValueName = regexp.MustCompile(`^[a-z][a-z0-9_]*$`)

// The path parameters that the panel's own routes and handlers read.
var panelParameters = []string{"action", "field", "handler", "key", "parent", "record", "related", "relation", "tenant", "token"}

// PathValue returns the value that name has in the address of the custom page
// whose slug holds it, as id in providers/{id}, read as a T:
//
//	func (ProviderPage) Slug() string { return "providers/{id}" }
//
//	func (ProviderPage) Authorize(ctx context.Context, user *models.User) error {
//		id, err := halogen.PathValue[int64](ctx, "id")
//		if err != nil {
//			return err
//		}
//		provider, err := model.Find[models.Provider](ctx, id)
//		if err != nil {
//			return err
//		}
//		return policies.ViewProvider(&provider)(ctx, user)
//	}
//
// It reads in the page's Authorize, Title and Props, in its handlers and in
// its actions. A text that T can't hold is a 404.
func PathValue[T any](ctx context.Context, name string) (T, error) {
	var none T
	text, ok := pageValues(ctx)[name]
	if !ok {
		return none, fmt.Errorf("halogen: no value %q is in the address of the request: a custom page whose Slug holds {%s} has it", name, name)
	}
	value, err := bind.ParseKey(text, reflect.TypeFor[T]())
	if err != nil {
		return none, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return value.(T), nil
}

func pageValues(ctx context.Context) map[string]string {
	values, _ := ctx.Value(pageValuesKey{}).(map[string]string)

	return values
}

// withPageValues returns ctx with values: a prop loads once the handler is done, with a context that has none of them.
func withPageValues(ctx context.Context, values map[string]string) context.Context {
	return context.WithValue(ctx, pageValuesKey{}, values)
}

func valueName(segment string) (string, bool) {
	name, opens := strings.CutPrefix(segment, "{")
	name, closes := strings.CutSuffix(name, "}")

	return name, opens && closes
}

// addressValues returns the names of the values that slug holds, in their order.
func addressValues(slug string) ([]string, []error) {
	var held []string
	var problems []error
	for segment := range strings.SplitSeq(slug, "/") {
		name, ok := valueName(segment)
		if !ok {
			continue
		}
		switch {
		case strings.Contains(name, ":"):
			problems = append(problems, fmt.Errorf("its slug %s reads a model's field in %s: name the value alone, and find the record by it", slug, segment))
		case !pageValueName.MatchString(name):
			problems = append(problems, fmt.Errorf("its slug %s names a value %s, which isn't one snake-case name, such as {id}", slug, segment))
		case slices.Contains(panelParameters, name):
			problems = append(problems, fmt.Errorf("its slug %s names a value %s, which the panel's own paths take: give it another name", slug, segment))
		case slices.Contains(held, name):
			problems = append(problems, fmt.Errorf("its slug %s names the value %s twice: give each its own name", slug, segment))
		}
		held = append(held, name)
	}

	return held, problems
}

// A route for each action, and for each handler under a fixed segment: a pattern such as providers/{id}/actions/{action}
// and one of the page providers, as providers/actions/{action}/form-state, match a common path, and neither is the more
// specific, which the framework refuses.
func (c *customPage) valuedRoutes(p *panel, route *routing.Router) {
	route.Prefix("/" + c.slug).Name(dotted(c.slug) + ".").Group(func(route *routing.Router) {
		route.Get("/", c.atAddress(func(r *web.Request) *web.Response { return c.show(p, r) })).Name("show")
		for _, action := range bind.Actions(c.bound) {
			if action.Kind != bind.ActionPage {
				continue
			}
			path := "/actions/" + action.Schema.Name
			run := c.atAddress(func(r *web.Request) *web.Response {
				r.SetPathValue("action", action.Schema.Name)
				return c.runAction(p, r)
			})
			precognitive(route).Post(path, run)
			reading(route).Post(path+"/form-state", modalState(run))
			reading(route).Get(path+"/fields/{field}/options", modalOptions(run))
		}
		if len(c.bound) > 0 {
			route.Get("/actions/downloads/{token}", c.atAddress(func(r *web.Request) *web.Response { return c.download(p, r) }))
		}
		handle := func(r *web.Request) *web.Response { return c.handle(p, r) }
		if _, ok := valueName(c.slug[strings.LastIndex(c.slug, "/")+1:]); ok && len(c.handlers) > 0 {
			route.Post("/{handler}", c.atAddress(handle))
			return
		}
		for _, handler := range c.handlers {
			route.Post("/"+handler.name, c.atAddress(func(r *web.Request) *web.Response {
				r.SetPathValue("handler", handler.name)
				return handle(r)
			}))
		}
	})
}

// atAddress gives handler the values in the address of the page.
func (c *customPage) atAddress(handler web.Handler) web.Handler {
	return func(r *web.Request) *web.Response {
		values := make(map[string]string, len(c.values))
		for _, name := range c.values {
			values[name] = r.PathValue(name)
		}

		return handler(r.WithContext(withPageValues(r, values)))
	}
}

// pathAt returns the path of slug under the panel, with the values of the request's address in place of their names.
func pathAt(ctx context.Context, slug string) string {
	values := pageValues(ctx)
	if len(values) == 0 {
		return slug
	}
	segments := strings.Split(slug, "/")
	for i, segment := range segments {
		if name, ok := valueName(segment); ok {
			segments[i] = url.PathEscape(values[name])
		}
	}

	return strings.Join(segments, "/")
}

// crumbs are the pages of the panel at the addresses before each value of the page's, which the user may open.
func (c *customPage) crumbs(r *web.Request, p *panel) ([]schema.Breadcrumb, error) {
	var crumbs []schema.Breadcrumb
	segments := strings.Split(c.slug, "/")
	for i, segment := range segments {
		if _, ok := valueName(segment); !ok {
			continue
		}
		before := strings.Join(segments[:i], "/")
		title, allows, ok := p.pageAt(before)
		if !ok {
			continue
		}
		allowed, err := isAllowed(allows(r))
		if err != nil {
			return nil, err
		}
		if allowed {
			crumbs = append(crumbs, schema.Breadcrumb{Title: title(r), URL: new(p.base(r) + "/" + pathAt(r, before))})
		}
	}

	return crumbs, nil
}

// fixedPath returns the path before the page's first value, whose item in the menu the page marks.
func (c *customPage) fixedPath() string {
	fixed, _, _ := strings.Cut(c.slug, "/{")

	return fixed
}

// switchablePath returns path, which the tenant menu cut at a value, or the panel's home where no page answers it.
func (p *panel) switchablePath(path string) string {
	at := strings.Trim(path, "/")
	if _, _, ok := p.pageAt(at); ok {
		return path
	}
	if slices.ContainsFunc(p.customPages, func(page *customPage) bool { return len(page.values) > 0 && page.fixedPath() == at }) {
		return ""
	}

	return path
}

func (p *panel) pageAt(path string) (title func(context.Context) string, allows func(context.Context) error, ok bool) {
	for _, page := range p.customPages {
		if page.slug == path {
			return page.title, page.authorize, true
		}
	}
	for _, page := range p.pages {
		if page.path() == path {
			return page.pageTitle, page.allows, true
		}
	}
	for _, page := range p.dashboards {
		if strings.TrimPrefix(page.path(), "/") == path {
			return page.pageTitle, page.authorize, true
		}
	}

	return nil, nil, false
}

// valueProblems are what a page with a value in its address can't have: an item that leads to no value, and a run
// whose job or upload names the page alone.
func (c *customPage) valueProblems() []error {
	if len(c.values) == 0 {
		return nil
	}
	var problems []error
	own := c.slug
	if c.in != nil {
		own = strings.TrimPrefix(own, c.in.path(""))
	}
	if _, ok := valueName(firstSegment(own)); ok {
		problems = append(problems, fmt.Errorf("its slug %s starts with a value, which would take the place of the other paths beside it: start it with a fixed segment, such as providers/{id}", own))
	}
	at := c.navigation
	for _, setter := range []struct {
		set  bool
		name string
	}{
		{at.icon != "", "NavigationIcon"},
		{at.active != "", "NavigationActiveIcon"},
		{at.parent != nil, "NavigationParentItem"},
		{at.group.English() != "", "NavigationGroup"},
		{at.sort != nil, "NavigationSort"},
		{at.label != nil, "NavigationLabel"},
		{c.badge != nil, "NavigationBadgeFunc"},
	} {
		if setter.set {
			problems = append(problems, fmt.Errorf("its slug %s holds a value, which an item in the sidebar has none of: drop %s", c.slug, setter.name))
		}
	}
	for _, action := range bind.Actions(c.bound) {
		switch {
		case isQueued(action):
			problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action, which runs on the queue, whose jobs have no address to read the page's values from: drop its Queued", action.Schema.Name)))
		case slices.ContainsFunc(action.Inputs, upload.TakesUploads):
			problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action, whose modal uploads files, which name a page and none of its values: drop its file fields", action.Schema.Name)))
		}
	}

	return problems
}

// addressProblems refuses a page with a value under a resource's path, and two pages that one address matches, neither
// of which has a fixed segment wherever the other has a value.
func (p *panel) addressProblems() []error {
	var problems []error
	for i, page := range p.customPages {
		if len(page.values) == 0 {
			continue
		}
		for _, resource := range p.resources {
			if slug := resource.Labels().Slug; !resource.isNested() && strings.HasPrefix(page.slug, slug+"/") {
				problems = append(problems, page.site.At(fmt.Errorf("halogen: the %s panel's %s page is under the %s resource, whose records take that path: make it a page of the record with NewRecordPage, and list it in the resource's RecordSubNavigation", p.id, page.slug, slug)))
			}
		}
		for j, other := range p.customPages {
			if j == i || len(other.values) > 0 && j > i {
				continue
			}
			if isAmbiguous(page.slug, other.slug) {
				problems = append(problems, page.site.At(fmt.Errorf("halogen: the %s panel's %s page and its %s page answer one address: give one of them a fixed segment of its own", p.id, page.slug, other.slug)))
			}
		}
	}

	return problems
}

func isAmbiguous(a, b string) bool {
	as, bs := strings.Split(a, "/"), strings.Split(b, "/")
	if len(as) != len(bs) {
		return false
	}
	var aFixed, bFixed bool
	for i := range as {
		_, aValue := valueName(as[i])
		_, bValue := valueName(bs[i])
		switch {
		case !aValue && !bValue && as[i] != bs[i]:
			return false
		case !aValue && bValue:
			aFixed = true
		case aValue && !bValue:
			bFixed = true
		}
	}

	return aFixed == bFixed
}

// customPagePath returns the path of the custom page that declares slug, which a cluster puts under its own.
func (p *panel) customPagePath(slug string) string {
	if slices.ContainsFunc(p.customPages, func(page *customPage) bool { return page.slug == slug }) {
		return slug
	}
	for _, page := range p.customPages {
		if page.in != nil && page.slug == page.in.path(slug) {
			return page.slug
		}
	}

	return slug
}

func customPageURL(ctx context.Context, slug, verb string, params ...any) (string, error) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return "", errors.New("halogen: a URL of the panel is in the panel of the request it serves, and the context carries none")
	}

	return panelURL(ctx, panel.customPagePath(slug), verb, params...)
}

func isAddressSegment(segment string) bool {
	_, isValue := valueName(segment)

	return isValue || names.IsKebab(segment)
}
