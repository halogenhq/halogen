package auth

import (
	"context"
	"net/http"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// GuestAccess opens resource lists and View pages under their guest policies.
func (a *Accounts[U, P]) GuestAccess() P { a.guests = true; return a.panel }

// RegisterGuestReads identifies resource routes by registered name, excluding other GET endpoints.
func (a *Accounts[U, P]) RegisterGuestReads(prefix string) {
	if !a.guests {
		return
	}
	if a.reads == nil {
		a.reads = map[string]bool{}
	}
	a.reads[prefix+".index"] = true
	a.reads[prefix+".show"] = true
}

// IsGuestRead reports a public resource visit without an authenticated user.
func (a *Accounts[U, P]) IsGuestRead(r *web.Request) bool {
	return a.guests && (r.Method == http.MethodGet || r.Method == http.MethodHead) && a.reads[r.Route().Name] && !auth.Check(r)
}

// MembersOnly leaves guest reads to the resource's explicit read policies.
func (a *Accounts[U, P]) MembersOnly(guard web.MiddlewareFunc) web.MiddlewareFunc {
	if !a.guests {
		return guard
	}
	return func(r *web.Request, next web.Next) *web.Response {
		if a.IsGuestRead(r) {
			response := next(r)
			if response.Status == http.StatusForbidden && r.Method == http.MethodGet && !r.IsPrefetch() && !r.ExpectsJSON() {
				r.Session().Put(a.Intended, r.FullURL())
				return web.Redirect(urls.To(r, a.Login))
			}
			return response
		}
		return guard(r, next)
	}
}

// AuthorizeList runs a policy accepting an optional user or the ordinary members' policy.
func AuthorizeList[U any](ctx context.Context, guest func() auth.GuestAbility[U], member func() auth.Ability[U]) error {
	if guest != nil {
		return auth.Authorize(ctx, guest())
	}
	if member == nil {
		return auth.DenyAsNotFound()
	}
	return auth.Authorize(ctx, member())
}

// IsGuest reports a public resource visit in a panel request.
func IsGuest(ctx context.Context) bool {
	current, _ := ctx.Value(requestKey{}).(*accountRequest)
	return current != nil && current.guest
}

// GuestSchema leaves a guest the table and infolist without the member's form or commands.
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

// GuestQuery removes relationship filters whose options are records.
func (a *Accounts[U, P]) GuestQuery(r *web.Request, query schema.TableQuery, table schema.Table) schema.TableQuery {
	if a.IsGuestRead(r) {
		for name := range query.Filters {
			if name == "tab" {
				continue
			}
			if !slices.ContainsFunc(table.Filters, func(f schema.Filter) bool { return f.Name == name }) {
				delete(query.Filters, name)
			}
		}
	}
	return query
}

// GuestList keeps the table's deferred reads and discards the member's action and saved view props.
func (a *Accounts[U, P]) GuestList(page pages.ResourcesIndex, simple bool) *web.Response {
	page.RecordActions, page.BulkActions, page.RecordVersions, page.SavedViews = pages.Null(), pages.Null(), pages.Null(), pages.Null()
	page.CanCreate = pages.Value(false)
	page.ActionStates = map[string]schema.RecordActionState{}
	page.HeaderActions, page.HeaderWidgets, page.FooterWidgets = nil, nil, nil
	if simple {
		page.Simple = new(true)
	}
	return inertia.RenderPage(page)
}

// GuestView gives a guest the record's View page with its infolist and lazy
// sections alone, or, for a resource without an infolist, with the form
// that form fills, read-only, with no action.
func (a *Accounts[U, P]) GuestView(r *web.Request, record any, attributes schema.ResourceRecord, entries, form func(*web.Request, any, *pages.ResourcesView) error) *web.Response {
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
