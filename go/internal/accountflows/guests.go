package accountflows

import (
	"context"
	"net/http"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
)

// RegisterGuestReads opens the list and the View page of the resource whose
// routes' names start with prefix to guests, when the panel has
// GuestAccess, with what they read apart from the page: a row's expansion
// and a record's View in a modal.
func (a *Accounts[U]) RegisterGuestReads(prefix string) {
	if !a.GuestAccess {
		return
	}
	if a.reads == nil {
		a.reads = map[string]bool{}
	}
	for _, name := range []string{"index", "show", "expansion", "record-view"} {
		a.reads[prefix+"."+name] = true
	}
}

// IsGuestRead reports whether r is a guest's read of a resource's list or
// View page, or of what they read apart from the page.
func (a *Accounts[U]) IsGuestRead(r *web.Request) bool {
	return a.GuestAccess && (r.Method == http.MethodGet || r.Method == http.MethodHead) && a.reads[r.Route().Name] && !auth.Check(r)
}

// MembersOnly runs guard on every request but a guest's read, which the
// resource's guest policies decide, and which goes to the login page when
// they refuse it.
func (a *Accounts[U]) MembersOnly(guard web.MiddlewareFunc) web.MiddlewareFunc {
	if !a.GuestAccess {
		return guard
	}

	return func(r *web.Request, next web.Next) *web.Response {
		if a.IsGuestRead(r) {
			response := next(r)
			if response.Status == http.StatusForbidden && r.Method == http.MethodGet && !r.IsPrefetch() && !r.ExpectsJSON() {
				if panelsession.IsReadOnly(r) {
					return panelsession.Unauthenticated(r)
				}
				return panelsession.Detour(r, a.services.Intended, web.Redirect(urls.To(r, a.services.Login)))
			}
			return response
		}
		return guard(r, next)
	}
}

// AuthorizeList runs guest, the policy that takes an optional user, or
// else member, the ordinary members' policy, and refuses a list that has
// neither as missing.
func AuthorizeList[U any](ctx context.Context, guest func() auth.GuestAbility[U], member func() auth.Ability[U]) error {
	if guest != nil {
		return auth.Authorize(ctx, guest())
	}
	if member == nil {
		return auth.DenyAsNotFound()
	}

	return auth.Authorize(ctx, member())
}

// IsGuest reports whether ctx is a guest's read of a resource.
func IsGuest(ctx context.Context) bool {
	scope := accountsession.From(ctx)

	return scope != nil && scope.Guest
}

// GuestSchema leaves a guest the table and the infolist, without the
// member's form, actions, saved views or relationship filters.
func GuestSchema(resource schema.Resource) schema.Resource {
	resource.Form = schema.Form{Columns: grid.Columns(1)}
	table := &resource.Table
	table.RecordActions, table.HeaderActions, table.ToolbarActions, table.EmptyStateActions = nil, nil, nil, nil
	table.Reorderable = nil
	table.WithoutSavedViews = new(true)
	filters := make([]schema.Filter, 0, len(table.Filters))
	for _, filter := range table.Filters {
		if _, related := filter.Props["relationship"]; !related {
			filters = append(filters, filter)
		}
	}
	table.Filters = filters

	return resource
}

// GuestQuery removes from a guest's query the filters that the guest's
// table leaves out.
func (a *Accounts[U]) GuestQuery(r *web.Request, query schema.TableQuery, table schema.Table) schema.TableQuery {
	if a.IsGuestRead(r) {
		return guestQuery(query, table)
	}

	return query
}

func guestQuery(query schema.TableQuery, table schema.Table) schema.TableQuery {
	for name := range query.Filters {
		if !slices.ContainsFunc(table.Filters, func(f schema.Filter) bool { return f.Name == name }) {
			delete(query.Filters, name)
		}
	}

	return query
}

// GuestList renders a guest's list, which keeps the table's deferred reads
// and leaves out the member's actions, versions and saved views.
func (a *Accounts[U]) GuestList(page pages.ResourcesIndex, simple bool) *web.Response {
	page.RecordActions, page.BulkActions, page.RecordVersions, page.SavedViews = pages.Null(), pages.Null(), pages.Null(), pages.Null()
	page.CanCreate = pages.Value(false)
	page.ActionStates = map[string]schema.RecordActionState{}
	page.HeaderActions, page.HeaderWidgets, page.FooterWidgets = nil, nil, nil
	if simple {
		page.Simple = new(true)
	}

	return inertia.RenderPage(page)
}

// GuestView renders a guest's View page of record with its infolist and
// lazy sections alone, which entries fills, or, for a resource without an
// infolist, with the form that form fills, read-only, with no action.
func (a *Accounts[U]) GuestView(r *web.Request, record any, attributes schema.ResourceRecord, entries, form func(*web.Request, any, *pages.ResourcesView) error) *web.Response {
	page := pages.ResourcesView{
		Record:        attributes,
		CanView:       true,
		ActionStates:  pages.Value(map[string]schema.RecordActionState{}),
		HeaderActions: pages.Value([]schema.ActionItem{}),
	}
	if err := entries(r, record, &page); err != nil {
		return web.Fail(err)
	}
	if page.Resource == nil {
		if err := form(r, record, &page); err != nil {
			return web.Fail(err)
		}
	}

	return inertia.RenderPage(page)
}
