package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/savedviews"
	"halogenhq.dev/halogen/schema"
)

// SavedViewStore keeps each user's views of the resources' lists, which
// package savedviews implements over a table of the application's database:
// the views of one list, by the panel's scope and the resource's slug, and
// the default view of each user. A user is their key as text.
type SavedViewStore interface {
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// List returns the views of the list that user sees: their own, and
	// those that the team shares.
	List(ctx context.Context, user, scope, resource string) ([]schema.SavedView, error)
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
	p.checks.sets("SavedViews")
	p.savedViews = storeOrNone(store)

	return p
}

// viewedList is a resource whose list's views its users save.
type viewedList interface {
	// canShareViews reports whether the user on ctx may share their views
	// of the list.
	canShareViews(ctx context.Context) (bool, error)
	// viewState returns what a view keeps of state for the user on ctx:
	// the query and the layout that the list offers them.
	viewState(ctx context.Context, state schema.TableState) (schema.TableState, error)
}

// canShareViews reports whether the user on ctx may list the records and
// share their views of the list, which a policy without ShareViews denies.
func (r *Resource[M, U]) canShareViews(ctx context.Context) (bool, error) {
	if r.policy.ShareViews == nil {
		return false, nil
	}
	if listed, err := isAllowed(r.authorizeViewAny(ctx)); !listed || err != nil {
		return false, err
	}

	return isAllowed(auth.Authorize(ctx, r.policy.ShareViews()))
}

// viewState returns what a view keeps of state: the query that the list
// offers the user on ctx, and the layout of the columns they see.
func (r *Resource[M, U]) viewState(ctx context.Context, state schema.TableState) (schema.TableState, error) {
	list, _, err := r.list.For(ctx)
	if err != nil {
		return schema.TableState{}, err
	}
	declared, err := r.declaredFor(ctx)
	if err != nil {
		return schema.TableState{}, err
	}
	kept := schema.TableState{Query: bind.ViewQuery(state.Query, list)}
	if state.Layout != nil {
		kept.Layout = new(bind.ViewLayout(*state.Layout, declared.Table.Columns))
	}

	return kept, nil
}

// storedView is the body of a view's save, as the contract's
// SavedViewWrite describes it.
type storedView struct {
	Name      string `json:"name"`
	Query     string `json:"query"`
	Layout    any    `json:"layout"`
	Shared    bool   `json:"shared"`
	IsDefault bool   `json:"isDefault"`
}

// changedView is the body of a view's change, as the contract's
// SavedViewWrite describes it, with the members it changes.
type changedView struct {
	Name      validation.Sometimes[string]  `json:"name"`
	Query     validation.Sometimes[*string] `json:"query"`
	Layout    validation.Sometimes[any]     `json:"layout"`
	Shared    validation.Sometimes[bool]    `json:"shared"`
	IsDefault validation.Sometimes[bool]    `json:"isDefault"`
}

// storeView saves the list's state as a view of the user's:
// POST {resource}/saved-views with { name, query, layout, shared, isDefault }.
func (pg *resourcePages[U]) storeView(r *web.Request) *web.Response {
	var input storedView
	if err := r.ValidateInto(&input,
		rule.Field(&input.Name, rule.Required, rule.Max(255)),
		rule.Field(&input.Query, rule.Max(8000)),
	); err != nil {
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
	state, err := list.viewState(r, schema.TableState{Query: input.Query, Layout: layout})
	if err != nil {
		return web.Fail(err)
	}
	view := savedviews.View{Name: strings.TrimSpace(input.Name), State: state, Shared: input.Shared, IsDefault: input.IsDefault}
	if _, err := pg.panel.savedViews.Create(r, auth.ID(r), viewScope(r, pg.panel.path), pg.viewSlug(), view); err != nil {
		return web.Fail(err)
	}

	return pg.viewDone(r, "saved_views.saved")
}

// updateView changes one of the user's views: PATCH
// {resource}/saved-views/{view} with the members it changes.
func (pg *resourcePages[U]) updateView(r *web.Request) *web.Response {
	var input changedView
	if err := r.ValidateInto(&input,
		rule.Field(&input.Name, rule.Required, rule.Max(255)),
		rule.Field(&input.Query, rule.Max(8000)),
	); err != nil {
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
		state, err := list.viewState(r, schema.TableState{Query: optional.Value(query), Layout: layout})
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
	found, err := pg.panel.savedViews.Update(r, auth.ID(r), viewScope(r, pg.panel.path), pg.viewSlug(), r.PathValue("view"), changes)
	if err != nil {
		return web.Fail(err)
	}
	if !found {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return pg.viewDone(r, "saved_views.updated")
}

// destroyView deletes one of the user's views: DELETE
// {resource}/saved-views/{view}.
func (pg *resourcePages[U]) destroyView(r *web.Request) *web.Response {
	if _, err := pg.viewedList(r); err != nil {
		return web.Fail(err)
	}
	found, err := pg.panel.savedViews.Delete(r, auth.ID(r), viewScope(r, pg.panel.path), pg.viewSlug(), r.PathValue("view"))
	if err != nil {
		return web.Fail(err)
	}
	if !found {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return pg.viewDone(r, "saved_views.deleted")
}

// viewedList returns the resource as a list whose views the user saves: a
// 403 for a user who may not list its records, and a 404 for a list that
// offers no Views menu.
func (pg *resourcePages[U]) viewedList(r *web.Request) (viewedList, error) {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return nil, err
	}
	list, ok := pg.resource.(viewedList)
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return nil, err
	}
	if !ok || optional.Value(declared.Table.WithoutSavedViews) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return list, nil
}

// mayShareViews returns a 403 for a user whom the resource's policy doesn't
// let share their views.
func (pg *resourcePages[U]) mayShareViews(r *web.Request, list viewedList) error {
	allowed, err := list.canShareViews(r)
	if err != nil {
		return err
	}
	if !allowed {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return nil
}

// viewDone goes back with the toast of key once a view is written.
func (pg *resourcePages[U]) viewDone(r *web.Request, key string) *web.Response {
	if err := NewNotification(pg.panel.trans(r, key, nil)).Status(schema.StatusSuccess).Send(r); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

// savedViewsProp returns the list's savedViews prop: the user's views of it
// and those that others share, with whether the user may share theirs, or
// nil for a list without a Views menu.
func (pg *resourcePages[U]) savedViewsProp(r *web.Request, table schema.Table) *inertia.Prop {
	list, ok := pg.resource.(viewedList)
	if pg.panel.savedViews == nil || !ok || optional.Value(table.WithoutSavedViews) {
		return nil
	}

	return inertia.Lazy(func(ctx context.Context) (schema.SavedViews, error) {
		views, err := pg.panel.savedViews.List(ctx, auth.ID(r), viewScope(ctx, pg.panel.path), pg.viewSlug())
		if err != nil {
			return schema.SavedViews{}, err
		}
		for i, view := range views {
			if views[i].State, err = list.viewState(ctx, view.State); err != nil {
				return schema.SavedViews{}, err
			}
		}
		canShare, err := list.canShareViews(ctx)

		return schema.SavedViews{CanShare: canShare, Views: views}, err
	})
}

// defaultView returns the redirect to the user's default view of the list
// when they open it without a query, or nil. A partial reload keeps its URL.
func (pg *resourcePages[U]) defaultView(r *web.Request, table schema.Table) (*web.Response, error) {
	list, ok := pg.resource.(viewedList)
	if pg.panel.savedViews == nil || !ok || optional.Value(table.WithoutSavedViews) || r.URL.RawQuery != "" || r.Header.Get("X-Inertia-Partial-Component") != "" {
		return nil, nil
	}
	slug := pg.viewSlug()
	view, found, err := pg.panel.savedViews.Default(r, auth.ID(r), viewScope(r, pg.panel.path), slug)
	if err != nil || !found {
		return nil, err
	}
	state, err := list.viewState(r, view.State)
	if err != nil || state.Query == "" {
		return nil, err
	}
	index, err := pageURL(r, pg.resource, "index", "")
	if err != nil {
		return nil, err
	}

	return web.Redirect(index + "?" + state.Query), nil
}

func (pg *resourcePages[U]) viewSlug() string {
	if parent, _, _, slug := pg.resource.parentRecord(); parent != nil {
		return parent.Labels().Slug + "/" + slug
	}
	return pg.resource.Labels().Slug
}

// viewScope is where the views of the panel at path are kept: its path, and
// under a tenant the tenant's key after it, so that each tenant keeps its
// own.
func viewScope(ctx context.Context, path string) string {
	if tenant, ok := tenantOf(ctx); ok {
		return fmt.Sprintf("%s/%v", path, tenant.Key)
	}

	return path
}

// viewLayout returns the layout that a request sends, nil for none, and
// false for one that isn't a table's layout.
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
