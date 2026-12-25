package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"slices"
	"strconv"
	"strings"
	"sync"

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
	// Resource is the slug of the resource whose page it is, or "".
	Resource string
	// RecordKey is the key of the record that a view or edit page shows,
	// such as int64(42), as the write events carry it, once the resource's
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
// the page it renders on, once a page that shows it asks for them, such as a
// count of the user's records. An i18n.Label in them encodes as its message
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
	places, err := renderHookPlaces()
	if err != nil {
		return []error{err}
	}
	var problems []error
	for i, hook := range p.renderHooks {
		owner := "halogen: " + p.owner("render hook "+string(hook.item.Hook), p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.hooks }, i))
		if strings.TrimSpace(hook.item.Component) == "" {
			problems = append(problems, hook.site.At(fmt.Errorf("%s has no component: name the one that the asset module registers", owner)))
		}
		if !hook.has {
			problems = append(problems, hook.site.At(fmt.Errorf("%s's %s has no props: give them with Props or PropsFunc", owner, hook.item.Component)))
		}
		if !slices.Contains(places, hook.item.Hook) {
			problems = append(problems, hook.site.At(fmt.Errorf("%s isn't a place in the layout: name one of schema.RenderHook's constants, such as schema.RenderHookBodyEnd", owner)))
		}
		for _, problem := range hook.problems {
			problems = append(problems, hook.site.At(callsite.Within(owner, problem)))
		}
	}

	return problems
}

func (p *panel) visibleHooks(ctx context.Context, member bool) ([]schema.RenderHookComponent, error) {
	var shown []schema.RenderHookComponent
	for _, hook := range p.renderHooks {
		visible, err := hook.isShown(ctx, member)
		if err != nil {
			return nil, err
		}
		slugs, renders := p.hookSlugs(hook)
		if !visible || !renders {
			continue
		}
		item := hook.item
		item.Resources = slugs
		shown = append(shown, item)
	}

	return shown, nil
}

// The slug of a schema page or a custom page names no resource.
func (p *panel) hookPage(path, base string) HookPage {
	slug, _, _ := strings.Cut(strings.TrimPrefix(strings.TrimPrefix(path, base), "/"), "/")
	if p.resourceBySlug(slug) == nil {
		return HookPage{}
	}

	return HookPage{Resource: slug}
}

func (p *panel) renderHookProps(ctx context.Context, page HookPage) (map[string]jsontext.Value, error) {
	props := map[string]jsontext.Value{}
	for _, hook := range p.renderHooks {
		if hook.props == nil {
			continue
		}
		visible, err := hook.isShown(ctx, true)
		if err != nil {
			return nil, err
		}
		slugs, renders := p.hookSlugs(hook)
		if !visible || !renders || len(slugs) > 0 && !slices.Contains(slugs, page.Resource) {
			continue
		}
		value, err := hook.props(ctx, page)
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

// The panel shares the page of no record, before the record is read and authorized.
func (p *panel) enterRecord(r *web.Request, resource *resource, record any) error {
	if !p.hasLazyHookProps() {
		return nil
	}
	key, err := resource.recordKeyOf(record)
	if err != nil {
		return err
	}
	page := HookPage{Resource: resource.Labels().Slug, RecordKey: key}
	inertia.Share(r, "renderHookProps", inertia.Optional(func(ctx context.Context) (map[string]jsontext.Value, error) {
		return p.renderHookProps(ctx, page)
	}))

	return nil
}

// An untyped string passes as a schema.RenderHook, so the boot checks it against these.
var renderHookPlaces = sync.OnceValues(func() ([]schema.RenderHook, error) {
	shared, err := fs.ReadFile(schema.Contract(), "shared.schema.json")
	if err != nil {
		return nil, err
	}
	var contract struct {
		Defs struct {
			RenderHook struct {
				OneOf []struct {
					Const schema.RenderHook `json:"const"`
				} `json:"oneOf"`
			} `json:"RenderHook"`
		} `json:"$defs"`
	}
	if err := json.Unmarshal(shared, &contract); err != nil {
		return nil, fmt.Errorf("halogen: the contract's render hooks don't read: %w", err)
	}
	places := make([]schema.RenderHook, len(contract.Defs.RenderHook.OneOf))
	for i, place := range contract.Defs.RenderHook.OneOf {
		places[i] = place.Const
	}

	return places, nil
})

func (p *panel) hasLazyHookProps() bool {
	return slices.ContainsFunc(p.renderHooks, func(hook *renderHook) bool { return hook.props != nil })
}

func (p *panel) hookSlugs(hook *renderHook) ([]string, bool) {
	if len(hook.resources) == 0 {
		return nil, true
	}
	var slugs []string
	for _, resource := range hook.resources {
		if slices.Contains(p.resources, resource) {
			slugs = append(slugs, resource.Labels().Slug)
		}
	}

	return slugs, len(slugs) > 0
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
