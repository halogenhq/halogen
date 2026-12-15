package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io/fs"
	"slices"
	"strconv"
	"strings"
	"sync"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// RenderHook is a host's component that the panel's layout renders in one of
// its places, such as the end of the sidebar, from the asset module that
// registers it under its name:
//
//	panel.RenderHooks(halogen.NewRenderHook[models.User](schema.RenderHookSidebarNavEnd, "forge-deadlines").
//		PropsFunc(deadlines).
//		VisibleFor(policies.ViewAnyPosts))
type RenderHook[U auth.Authenticatable] struct {
	item      schema.RenderHookComponent
	props     func(ctx context.Context, user *U, page HookPage) (any, error)
	visible   func() auth.Ability[U]
	resources []resourceFor[U]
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
func NewRenderHook[U auth.Authenticatable](hook schema.RenderHook, component string) *RenderHook[U] {
	return &RenderHook[U]{item: schema.RenderHookComponent{Hook: hook, Component: component, Props: jsontext.Value("null")}}
}

// Props sets the props that the component receives on every page, for
// every user who sees it.
func (h *RenderHook[U]) Props(props any) *RenderHook[U] {
	encoded, err := json.Marshal(props)
	if err != nil {
		h.problems = append(h.problems, fmt.Errorf("its props don't encode as JSON: %w", err))
	}
	h.item.Props, h.props, h.has = encoded, nil, true

	return h
}

// PropsFunc computes the props that the component receives for the user on
// the page it renders on, once a page that shows it asks for them, such as a
// count of the user's records. Guests never see it.
func (h *RenderHook[U]) PropsFunc(props func(ctx context.Context, user *U, page HookPage) (any, error)) *RenderHook[U] {
	h.item.Props, h.props, h.has = jsontext.Value("null"), props, true

	return h
}

// VisibleFor shows the component only to the users whom the ability
// allows. Guests never see it.
func (h *RenderHook[U]) VisibleFor(ability func() auth.Ability[U]) *RenderHook[U] {
	h.visible = ability

	return h
}

// Resources renders the component only on the pages of resources. On a
// panel that registers none of them, it renders nowhere.
func (h *RenderHook[U]) Resources(resources ...PanelResource[U]) *RenderHook[U] {
	for _, resource := range resources {
		h.resources = append(h.resources, resource.panelResource())
	}

	return h
}

// Pages renders the component only on pages, such as
// schema.PageComponentResourcesEdit.
func (h *RenderHook[U]) Pages(pages ...schema.PageComponent) *RenderHook[U] {
	h.item.Pages = append(h.item.Pages, pages...)

	return h
}

// RenderHooks renders the hooks' components in their places, each after the
// components that its place already renders. The hooks of the document and
// of the guest pages' forms render for guests too, so their props are
// public.
func (p *Panel[U]) RenderHooks(hooks ...*RenderHook[U]) *Panel[U] {
	for _, hook := range hooks {
		if hook.props != nil {
			hook.item.PropsKey = new(strconv.Itoa(len(p.renderHooks)))
		}
		p.renderHooks = append(p.renderHooks, hook)
	}

	return p
}

// renderHookProblems returns what keeps the panel's render hooks from
// rendering.
func (p *Panel[U]) renderHookProblems() []error {
	places, err := renderHookPlaces()
	if err != nil {
		return []error{err}
	}
	var problems []error
	for i, hook := range p.renderHooks {
		owner := "halogen: " + p.owner("render hook "+string(hook.item.Hook), p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.hooks }, i))
		if strings.TrimSpace(hook.item.Component) == "" {
			problems = append(problems, fmt.Errorf("%s has no component: name the one that the asset module registers", owner))
		}
		if !hook.has {
			problems = append(problems, fmt.Errorf("%s's %s has no props: give them with Props or PropsFunc", owner, hook.item.Component))
		}
		if !slices.Contains(places, hook.item.Hook) {
			problems = append(problems, fmt.Errorf("%s isn't a place in the layout: name one of schema.RenderHook's constants, such as schema.RenderHookBodyEnd", owner))
		}
		for _, problem := range hook.problems {
			problems = append(problems, fmt.Errorf("%s: %w", owner, problem))
		}
	}

	return problems
}

// visibleHooks returns the components of the panel's render hooks that
// render for the user on ctx, or for a guest when member is false, with the
// slugs of the resources each renders on.
func (p *Panel[U]) visibleHooks(ctx context.Context, member bool) ([]schema.RenderHookComponent, error) {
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

// hookPage returns the page at path under the panel's base for the hooks'
// PropsFunc: a resource's by the path's first segment, and none for a schema
// or custom page, whose slug is no resource's.
func (p *Panel[U]) hookPage(path, base string) HookPage {
	slug, _, _ := strings.Cut(strings.TrimPrefix(strings.TrimPrefix(path, base), "/"), "/")
	if p.resourceBySlug(slug) == nil {
		return HookPage{}
	}

	return HookPage{Resource: slug}
}

// renderHookProps returns the props of the hooks with a PropsFunc that the
// user on ctx sees on page, by their keys.
func (p *Panel[U]) renderHookProps(ctx context.Context, page HookPage) (map[string]jsontext.Value, error) {
	props := map[string]jsontext.Value{}
	user := auth.User[U](ctx)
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
		value, err := hook.props(ctx, user, page)
		if err != nil {
			return nil, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return nil, err
		}
		props[*hook.item.PropsKey] = encoded
	}

	return props, nil
}

// enterRecord makes the page of record, a record of resource that the
// policy let the user see, the page that the hooks' props are computed for,
// in place of the page of no record that the panel shares.
func (p *Panel[U]) enterRecord(r *web.Request, resource anyResource, record any) error {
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

// renderHookPlaces returns the places of the layout that the contract's
// RenderHook names, which an untyped string passed as a schema.RenderHook
// may miss.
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

// hasLazyHookProps reports whether any of the panel's render hooks computes
// its props on each visit.
func (p *Panel[U]) hasLazyHookProps() bool {
	return slices.ContainsFunc(p.renderHooks, func(hook *RenderHook[U]) bool { return hook.props != nil })
}

// hookSlugs returns the slugs of the panel's resources that hook renders
// on, and false when it names resources none of which the panel registers.
func (p *Panel[U]) hookSlugs(hook *RenderHook[U]) ([]string, bool) {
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

// isShown reports whether the hook renders for the user on ctx, a member of
// the panel, or a guest.
func (h *RenderHook[U]) isShown(ctx context.Context, member bool) (bool, error) {
	if !member {
		return h.visible == nil && h.props == nil && showsToGuests(h.item.Hook), nil
	}
	if h.visible == nil {
		return true, nil
	}
	err := auth.Authorize(ctx, h.visible())
	var denial *auth.Denial
	if errors.As(err, &denial) {
		return false, nil
	}

	return err == nil, err
}

// showsToGuests reports whether the pages that guests see render hook: the
// document's, and the guest pages' forms'.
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
