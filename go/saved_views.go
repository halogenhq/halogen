package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/savedviews"
	"halogenhq.dev/halogen/schema"
)

// SavedViewStore keeps each user's views of the resources' lists, which
// package savedviews implements over a table of the application's database:
// the views of one list, by the panel's scope and the resource's slug, and
// the default view of each user. A user is their key as text.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type SavedViewStore interface {
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// List returns the views of the list that user sees: their own, and
	// those that the team shares.
	List(ctx context.Context, user, scope, resource string) ([]schema.SavedView, error)
	// ListAll returns the views that user sees of every list of scope, in the
	// order of List.
	ListAll(ctx context.Context, user, scope string) ([]savedviews.Listed, error)
	// Default returns user's default view of the list, or false without one.
	Default(ctx context.Context, user, scope, resource string) (schema.SavedView, bool, error)
	// Create stores view as one of user's views of the list and returns its
	// ID.
	Create(ctx context.Context, user, scope, resource string, view savedviews.View) (string, error)
	// Update applies changes to user's view id of the list, and reports
	// whether they own it.
	Update(ctx context.Context, user, scope, resource, id string, changes savedviews.Changes) (bool, error)
	// Delete deletes user's view id of the list, and reports whether they
	// owned it.
	Delete(ctx context.Context, user, scope, resource, id string) (bool, error)
}

// SavedViews keeps each user's views of the resources' lists in store, and
// gives every list a Views menu in its toolbar, unless its table is
// WithoutSavedViews:
//
//	admin.SavedViews(savedviews.New("saved_views"))
//
// A user saves the list's query and the layout of its columns under a name,
// then renames the view, saves the list's state into it again, deletes it,
// or marks it as their default, which a visit to the list without a query
// applies. A view is the user's own unless they share it with the team,
// which the resource's policy allows with ShareViews, and denies without
// it. Others apply a shared view or save a copy of their own, and only its
// owner changes it. Each tenant keeps its own views.
func (p *Panel[U]) SavedViews(store SavedViewStore) *Panel[U] {
	p.engine.checks.sets("SavedViews")
	p.engine.savedViews = storeOrNone(store)

	return p
}

func (r *resource) canShareViews(ctx context.Context) (bool, error) {
	if r.policy.shareViews == nil {
		return false, nil
	}
	if listed, err := isAllowed(r.authorizeViewAny(ctx)); !listed || err != nil {
		return false, err
	}

	return isAllowed(r.asks(ctx, "share_views", r.policy.shareViews, nil))
}

func (r *resource) viewState(ctx context.Context, state schema.TableState) (schema.TableState, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return schema.TableState{}, err
	}
	kept := schema.TableState{Query: bind.ViewQuery(state.Query, table.list, bind.ContentLocaleCodes(ctx))}
	if state.Layout != nil {
		added, err := additionsOf(ctx, r).shownColumns(ctx)
		if err != nil {
			return schema.TableState{}, err
		}
		kept.Layout = new(bind.ViewLayout(*state.Layout, slices.Concat(table.settings.Columns, added)))
	}

	return kept, nil
}

type storedView struct {
	Name      string `json:"name"`
	Query     string `json:"query"`
	Layout    any    `json:"layout"`
	Shared    bool   `json:"shared"`
	IsDefault bool   `json:"isDefault"`
}

type changedView struct {
	Name      validation.Sometimes[string]  `json:"name"`
	Query     validation.Sometimes[*string] `json:"query"`
	Layout    validation.Sometimes[any]     `json:"layout"`
	Shared    validation.Sometimes[bool]    `json:"shared"`
	IsDefault validation.Sometimes[bool]    `json:"isDefault"`
}

func (pg *resourcePages) storeView(r *web.Request) *web.Response {
	var input storedView
	if err := r.ValidateInto(&input, validate.Worded(
		rule.Field(&input.Name, rule.Required, rule.Max(255)),
		rule.Field(&input.Query, rule.Max(8000)),
	)...); err != nil {
		return web.Fail(err)
	}
	list, err := pg.viewedList(r)
	if err != nil {
		return web.Fail(err)
	}
	if input.Shared {
		if err := pg.mayShareViews(r, list); err != nil {
			return web.Fail(err)
		}
	}
	layout, ok := viewLayout(input.Layout)
	if !ok {
		return web.Invalid("layout", pg.panel.trans(r, "saved_views.invalid_layout", nil))
	}
	state, err := pg.resource.viewState(r, schema.TableState{Query: input.Query, Layout: layout})
	if err != nil {
		return web.Fail(err)
	}
	view := savedviews.View{Name: strings.TrimSpace(input.Name), State: state, Shared: input.Shared, IsDefault: input.IsDefault}
	if _, err := pg.panel.savedViews.Create(r, auth.ID(r), viewScope(r, pg.panel.rowsPath()), pg.viewSlug(), view); err != nil {
		return web.Fail(err)
	}

	return pg.viewDone(r, "saved_views.saved")
}

func (pg *resourcePages) updateView(r *web.Request) *web.Response {
	var input changedView
	if err := r.ValidateInto(&input, validate.Worded(
		rule.Field(&input.Name, rule.Required, rule.Max(255)),
		rule.Field(&input.Query, rule.Max(8000)),
	)...); err != nil {
		return web.Fail(err)
	}
	list, err := pg.viewedList(r)
	if err != nil {
		return web.Fail(err)
	}
	var changes savedviews.Changes
	if shared, ok := input.Shared.Get(); ok {
		if shared {
			if err := pg.mayShareViews(r, list); err != nil {
				return web.Fail(err)
			}
		}
		changes.Shared = &shared
	}
	if query, ok := input.Query.Get(); ok {
		layout, ok := viewLayout(input.Layout.Value)
		if !ok {
			return web.Invalid("layout", pg.panel.trans(r, "saved_views.invalid_layout", nil))
		}
		state, err := pg.resource.viewState(r, schema.TableState{Query: optional.Value(query), Layout: layout})
		if err != nil {
			return web.Fail(err)
		}
		changes.State = &state
	}
	if name, ok := input.Name.Get(); ok {
		changes.Name = new(strings.TrimSpace(name))
	}
	if isDefault, ok := input.IsDefault.Get(); ok {
		changes.IsDefault = &isDefault
	}
	found, err := pg.panel.savedViews.Update(r, auth.ID(r), viewScope(r, pg.panel.rowsPath()), pg.viewSlug(), r.PathValue("view"), changes)
	if err != nil {
		return web.Fail(err)
	}
	if !found {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return pg.viewDone(r, "saved_views.updated")
}

func (pg *resourcePages) destroyView(r *web.Request) *web.Response {
	if _, err := pg.viewedList(r); err != nil {
		return web.Fail(err)
	}
	found, err := pg.panel.savedViews.Delete(r, auth.ID(r), viewScope(r, pg.panel.rowsPath()), pg.viewSlug(), r.PathValue("view"))
	if err != nil {
		return web.Fail(err)
	}
	if !found {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return pg.viewDone(r, "saved_views.deleted")
}

func (pg *resourcePages) viewedList(r *web.Request) (*resource, error) {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return nil, err
	}
	table, err := pg.resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	if optional.Value(table.settings.WithoutSavedViews) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return pg.resource, nil
}

func (pg *resourcePages) mayShareViews(r *web.Request, list *resource) error {
	allowed, err := list.canShareViews(r)
	if err != nil {
		return err
	}
	if !allowed {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return nil
}

func (pg *resourcePages) viewDone(r *web.Request, key string) *web.Response {
	if err := NewNotification(pg.panel.trans(r, key, nil)).Status(schema.StatusSuccess).Send(r); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

func (pg *resourcePages) savedViewsProp(r *web.Request, table schema.Table) *inertia.Prop {
	if pg.panel.savedViews == nil || optional.Value(table.WithoutSavedViews) {
		return nil
	}

	return inertia.Lazy(func(ctx context.Context) (schema.SavedViews, error) {
		views, err := pg.panel.savedViews.List(ctx, auth.ID(r), viewScope(ctx, pg.panel.rowsPath()), pg.viewSlug())
		if err != nil {
			return schema.SavedViews{}, err
		}
		for i, view := range views {
			if views[i].State, err = pg.resource.viewState(ctx, view.State); err != nil {
				return schema.SavedViews{}, err
			}
		}
		canShare, err := pg.resource.canShareViews(ctx)

		return schema.SavedViews{CanShare: canShare, Views: views}, err
	})
}

// savedViewLinks answers the command palette. The route passes the panel's own subscription gate alone.
func (p *panel) savedViewLinks(r *web.Request) *web.Response {
	kept, err := p.savedViews.ListAll(r, auth.ID(r), viewScope(r, p.rowsPath()))
	if err != nil {
		return web.Fail(err)
	}
	links := []schema.SavedViewLink{}
	if len(kept) > 0 {
		lists, err := p.viewedLists(r, kept)
		if err != nil {
			return web.Fail(err)
		}
		for _, view := range kept {
			list, ok := lists[view.Resource]
			if !ok {
				continue
			}
			state, err := list.resource.viewState(r, view.View.State)
			if err != nil {
				return web.Fail(err)
			}
			links = append(links, schema.SavedViewLink{
				ID: view.View.ID, IsOwn: view.View.IsOwn, ListLabel: list.label, ListURL: list.url, Name: view.View.Name, State: state,
			})
		}
	}

	return web.JSON(links).WithHeader("Cache-Control", "no-store")
}

type viewedList struct {
	resource   *resource
	label, url string
}

// The lists of views that the user may open, by the path that a view keeps.
func (p *panel) viewedLists(r *web.Request, views []savedviews.Listed) (map[string]viewedList, error) {
	resources, err := p.subscribedTo(r, slices.DeleteFunc(slices.Clone(p.resources), func(resource *resource) bool { return resource.isNested() || !resource.hasPages() }))
	if err != nil {
		return nil, err
	}
	lists := make(map[string]viewedList)
	for _, resource := range resources {
		for _, list := range resource.everyList() {
			path := list.listPath()
			if !slices.ContainsFunc(views, func(view savedviews.Listed) bool { return view.Resource == path }) {
				continue
			}
			opens, err := isAllowed(list.authorizeViewAny(r))
			if err != nil {
				return nil, err
			}
			if !opens {
				continue
			}
			table, err := list.tableFor(r)
			if err != nil {
				return nil, err
			}
			if optional.Value(table.settings.WithoutSavedViews) {
				continue
			}
			label := list.Labels().In(r).NavigationLabel
			if list.lens != nil {
				label = message(r, list.lens.label, list.lens.labelKey)
			}
			lists[path] = viewedList{resource: list, label: label, url: p.base(r) + "/" + path}
		}
	}

	return lists, nil
}

// A partial reload keeps its URL.
func (pg *resourcePages) defaultView(r *web.Request, table schema.Table) (*web.Response, error) {
	if pg.panel.savedViews == nil || optional.Value(table.WithoutSavedViews) || r.URL.RawQuery != "" || r.Header.Get("X-Inertia-Partial-Component") != "" {
		return nil, nil
	}
	slug := pg.viewSlug()
	view, found, err := pg.panel.savedViews.Default(r, auth.ID(r), viewScope(r, pg.panel.rowsPath()), slug)
	if err != nil || !found {
		return nil, err
	}
	state, err := pg.resource.viewState(r, view.State)
	if err != nil || state.Query == "" {
		return nil, err
	}
	index, err := pageURL(r, pg.resource, "index", "")
	if err != nil {
		return nil, err
	}

	return web.Redirect(index + "?" + state.Query), nil
}

func (pg *resourcePages) viewSlug() string {
	if parent, _, _, slug := pg.resource.parentRecord(); parent != nil {
		return parent.Labels().Slug + "/" + slug
	}

	return pg.resource.listPath()
}

// Each tenant keeps its own views, under the panel's path and the tenant's key.
func viewScope(ctx context.Context, path string) string {
	if tenant, ok := tenantOf(ctx); ok {
		return fmt.Sprintf("%s/%v", path, tenant.Key)
	}

	return path
}

func viewLayout(value any) (*schema.TableLayout, bool) {
	if value == nil {
		return nil, true
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, false
	}
	var members map[string]any
	var layout schema.TableLayout
	if json.Unmarshal(encoded, &members) != nil || len(members) != 5 ||
		json.Unmarshal(encoded, &layout, json.RejectUnknownMembers(true)) != nil {
		return nil, false
	}
	switch layout.Density {
	case schema.TableDensityCompact, schema.TableDensityComfortable:
		return &layout, true
	default:
		return nil, false
	}
}
