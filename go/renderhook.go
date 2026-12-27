package halogen

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"net/url"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// RenderHook is a host's component that the panel's layout renders in one of
// its places, such as the end of the sidebar, from the asset module that
// registers it under its name:
//
//	panel.RenderHooks(panels.NewRenderHook(schema.RenderHookSidebarNavEnd, "forge-deadlines").
//		PropsFunc(deadlines).
//		VisibleFor(policies.ViewAnyPosts))
type RenderHook[U auth.Authenticatable] struct {
	engine *renderHook
}

type renderHook struct {
	site      callsite.Site
	item      schema.RenderHookComponent
	props     func(ctx context.Context, page HookPage) (any, error)
	visible   *users.Named
	resources []*resource
	has       bool
	problems  []error
}

// HookPage is the page that a render hook's PropsFunc computes its props
// for.
type HookPage struct {
	// Resource is the slug of the resource whose page it is, such as "posts", or
	// "". A nested resource's is its own, such as "agenda-items".
	Resource string
	// RecordKey is the key of the record that a view, edit or related page
	// shows, such as int64(42), as the write events carry it, once the resource's
	// policy let the user see the record; nil on another page.
	RecordKey any
}

// NewRenderHook returns the render hook that renders component, the name
// that the asset module registers it under, in hook.
func (Typed[U]) NewRenderHook(hook schema.RenderHook, component string) *RenderHook[U] {
	return &RenderHook[U]{&renderHook{site: callsite.Here(), item: schema.RenderHookComponent{Hook: hook, Component: component, Props: jsontext.Value("null")}}}
}

// Props sets the props that the component receives on every page, for
// every user who sees it, encoded once: an i18n.Label in them encodes as its
// message in en. PropsFunc's props read in the request's locale.
func (h *RenderHook[U]) Props(props any) *RenderHook[U] {
	encoded, err := messages.PropsIn(context.Background(), props)
	if err != nil {
		h.engine.problems = append(h.engine.problems, fmt.Errorf("its props don't encode as JSON: %w", err))
	}
	h.engine.item.Props, h.engine.props, h.engine.has = encoded, nil, true

	return h
}

// PropsFunc computes the props that the component receives for the user on
// the page it renders on, such as a count of the user's records. In a place
// above the page's content ([schema.RenderHook.IsAboveContent]), they come
// with the page, which waits for them. In any other, the page asks for them
// once the component shows. An i18n.Label in them encodes as its message
// in the request's locale, with its :name placeholders for the component to
// fill. Guests never see it.
func (h *RenderHook[U]) PropsFunc(props func(ctx context.Context, user *U, page HookPage) (any, error)) *RenderHook[U] {
	h.engine.item.Props, h.engine.props, h.engine.has = jsontext.Value("null"), nil, true
	if props != nil {
		h.engine.props = func(ctx context.Context, page HookPage) (any, error) { return props(ctx, auth.User[U](ctx), page) }
	}

	return h
}

// VisibleFor shows the component only to the users whom the ability
// allows. Guests never see it.
func (h *RenderHook[U]) VisibleFor[A ~func() auth.Ability[U]](ability A) *RenderHook[U] {
	h.engine.visible = users.NamedOf(ability)

	return h
}

// Resources renders the component only on the pages of resources. On a
// panel that registers none of them, it renders nowhere.
func (h *RenderHook[U]) Resources(resources ...PanelResource[U]) *RenderHook[U] {
	for _, resource := range resources {
		h.engine.resources = append(h.engine.resources, resource.panelResource(nil))
	}

	return h
}

// Pages renders the component only on pages, such as
// schema.PageComponentResourcesEdit.
func (h *RenderHook[U]) Pages(pages ...schema.PageComponent) *RenderHook[U] {
	h.engine.item.Pages = append(h.engine.item.Pages, pages...)

	return h
}

// RenderHooks renders the hooks' components in their places, each after the
// components that its place already renders. The hooks of the document and
// of the guest pages' forms render for guests too, so their props are
// public.
func (p *Panel[U]) RenderHooks(hooks ...*RenderHook[U]) *Panel[U] {
	for _, hook := range hooks {
		if hook.engine.props != nil {
			hook.engine.item.PropsKey = new(strconv.Itoa(len(p.engine.renderHooks)))
		}
		p.engine.renderHooks = append(p.engine.renderHooks, hook.engine)
	}

	return p
}

func (p *panel) renderHookProblems() []error {
	var problems []error
	for i, hook := range p.renderHooks {
		owner := "halogen: " + p.owner("render hook "+string(hook.item.Hook), p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.hooks }, i))
		if strings.TrimSpace(hook.item.Component) == "" {
			problems = append(problems, hook.site.At(fmt.Errorf("%s has no component: name the one that the asset module registers", owner)))
		}
		if hook.item.Hook == "" {
			problems = append(problems, hook.site.At(fmt.Errorf("%s has no place in the layout: name one of schema.RenderHook's constants, such as schema.RenderHookBodyEnd", owner)))
		}
		if !hook.has {
			problems = append(problems, hook.site.At(fmt.Errorf("%s's %s has no props: give them with Props or PropsFunc", owner, hook.item.Component)))
		}
		if err := hook.visible.Problem(owner + "'s VisibleFor"); err != nil {
			problems = append(problems, err)
		}
		for _, problem := range hook.problems {
			problems = append(problems, hook.site.At(callsite.Within(owner, problem)))
		}
	}

	return problems
}

func (p *panel) visibleHooks(ctx context.Context, path string, member bool) ([]schema.RenderHookComponent, error) {
	var shown []schema.RenderHookComponent
	for _, hook := range p.renderHooks {
		visible, err := hook.isShown(ctx, member)
		if err != nil {
			return nil, err
		}
		paths, renders := p.hookPaths(hook, path)
		if !visible || !renders {
			continue
		}
		item := hook.item
		item.Resources = paths
		shown = append(shown, item)
	}

	return shown, nil
}

// A hookPlace is where the hooks of a request render: the page, and the path of its resource under the panel's, as its
// schema names it.
type hookPlace struct {
	component schema.PageComponent
	path      string
	page      HookPage
}

// The path under the panel's, or under the tenant's.
func hookPath(r *web.Request, base string) string {
	return strings.TrimPrefix(strings.TrimPrefix(r.URL.EscapedPath(), base), "/")
}

// The path of a schema page or a custom page names no resource.
func (p *panel) hookPlace(path string) hookPlace {
	var place hookPlace
	for _, resource := range p.resources {
		at := resource.pathAt(path)
		if len(at) > len(place.path) && (path == at || strings.HasPrefix(path, at+"/")) {
			place = hookPlace{path: at, page: HookPage{Resource: resource.labels.Slug}}
		}
	}

	return place
}

// The path of the resource's list for the page at path: a nested resource's own pages have it under their parent record.
func (r *resource) pathAt(path string) string {
	parent := r.parent()
	if parent == nil {
		return r.labels.Slug
	}
	if below, ok := strings.CutPrefix(path, parent.labels.Slug+"/"); ok {
		key, rest, _ := strings.Cut(below, "/")
		child, _, _ := strings.Cut(rest, "/")
		if key, err := url.PathUnescape(key); err == nil && child == r.labels.Slug {
			return parent.labels.Slug + "/" + url.PathEscape(key) + "/" + child
		}
	}

	return parent.labels.Slug + "/" + r.labels.Slug
}

// The props of the hooks at place, in the shared prop of each kind of place.
func (p *panel) hookProps(r *web.Request, user auth.Authenticatable, place hookPlace) inertia.Props {
	props := inertia.Props{}
	compute := func(aboveContent bool) func(context.Context) (map[string]jsontext.Value, error) {
		return func(ctx context.Context) (map[string]jsontext.Value, error) {
			ctx, open, err := p.openPage(ctx, r, user)
			if err != nil || !open {
				return map[string]jsontext.Value{}, err
			}

			return p.computeHookProps(ctx, aboveContent, place)
		}
	}
	if p.computesHookProps(true) {
		props["pageHookProps"] = inertia.Lazy(compute(true))
	}
	if p.computesHookProps(false) {
		props["renderHookProps"] = inertia.Optional(compute(false))
	}

	return props
}

func (p *panel) computeHookProps(ctx context.Context, aboveContent bool, place hookPlace) (map[string]jsontext.Value, error) {
	props := map[string]jsontext.Value{}
	for _, hook := range p.renderHooks {
		if hook.props == nil || hook.item.Hook.IsAboveContent() != aboveContent || !hook.isOn(place.component) {
			continue
		}
		paths, renders := p.hookPaths(hook, place.path)
		if !renders || len(paths) > 0 && !slices.Contains(paths, place.path) {
			continue
		}
		visible, err := hook.isShown(ctx, true)
		if err != nil {
			return nil, err
		}
		if !visible {
			continue
		}
		value, err := hook.props(ctx, place.page)
		if err != nil {
			return nil, err
		}
		encoded, err := messages.PropsIn(ctx, value)
		if err != nil {
			return nil, err
		}
		props[*hook.item.PropsKey] = encoded
	}

	return props, nil
}

// Every hook is on a page whose component isn't known.
func (h *renderHook) isOn(component schema.PageComponent) bool {
	return component == "" || len(h.item.Pages) == 0 || slices.Contains(h.item.Pages, component)
}

// The panel shares its hooks' props before the page's handler names its
// component, and reads and authorizes its record.
func (p *panel) enter(r *web.Request, place hookPlace) {
	user := p.users.Current(r)
	if user == nil {
		return
	}
	for key, prop := range p.hookProps(r, user, place) {
		inertia.Share(r, key, prop)
	}
}

func (p *panel) enterPage(r *web.Request, component schema.PageComponent) {
	place := p.hookPlace(hookPath(r, p.base(r)))
	place.component = component
	p.enter(r, place)
}

func (p *panel) enterRecord(r *web.Request, component schema.PageComponent, resource *resource, record any) error {
	key, err := resource.recordKeyOf(record)
	if err != nil {
		return err
	}
	slug := resource.labels.Slug
	if resource.nested != nil {
		slug = resource.nested.slug
	}
	p.enter(r, hookPlace{component: component, path: resource.labels.Slug, page: HookPage{Resource: slug, RecordKey: key}})

	return nil
}

func (p *panel) computesHookProps(aboveContent bool) bool {
	return slices.ContainsFunc(p.renderHooks, func(hook *renderHook) bool {
		return hook.props != nil && hook.item.Hook.IsAboveContent() == aboveContent
	})
}

func (p *panel) hookPaths(hook *renderHook, path string) ([]string, bool) {
	if len(hook.resources) == 0 {
		return nil, true
	}
	var paths []string
	for _, resource := range hook.resources {
		if slices.Contains(p.resources, resource) {
			paths = append(paths, resource.pathAt(path))
		}
	}

	return paths, len(paths) > 0
}

func (h *renderHook) isShown(ctx context.Context, member bool) (bool, error) {
	if !member {
		return h.visible == nil && h.props == nil && showsToGuests(h.item.Hook), nil
	}

	return h.visible.Allows(ctx)
}

func showsToGuests(hook schema.RenderHook) bool {
	switch hook {
	case schema.RenderHookHeadEnd, schema.RenderHookBodyEnd,
		schema.RenderHookLoginFormBefore, schema.RenderHookLoginFormAfter,
		schema.RenderHookRequestPasswordResetFormBefore, schema.RenderHookRequestPasswordResetFormAfter,
		schema.RenderHookResetPasswordFormBefore, schema.RenderHookResetPasswordFormAfter:
		return true
	}

	return false
}
