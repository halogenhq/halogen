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
func (a *Accounts[U, P]) GuestList(page schema.ResourcesIndexProps, lazy inertia.Props, simple bool) *web.Response {
	for _, key := range []string{"recordActions", "bulkActions", "recordVersions", "savedViews"} {
		lazy[key] = nil
	}
	lazy["canCreate"] = false
	page.ActionStates = map[string]schema.RecordActionState{}
	page.HeaderActions, page.HeaderWidgets, page.FooterWidgets = nil, nil, nil
	if simple {
		page.Simple = new(true)
	}
	return a.Render(string(schema.PageComponentResourcesIndex), page, lazy)
}

// GuestView gives a guest the record's View page with its infolist and lazy
// sections alone, or, for a resource without an infolist, with the form
// that form fills, read-only, with no action.
func (a *Accounts[U, P]) GuestView(r *web.Request, record any, attributes schema.ResourceRecord, entries func(*web.Request, any, *schema.ResourcesViewProps, inertia.Props) error, form func(*web.Request, any, inertia.Props) error) *web.Response {
	page := schema.ResourcesViewProps{Record: attributes, CanView: true, ActionStates: map[string]schema.RecordActionState{}}
	lazy := inertia.Props{}
	if err := entries(r, record, &page, lazy); err != nil {
		return web.Fail(err)
	}
	if lazy["resource"] == nil {
		if err := form(r, record, lazy); err != nil {
			return web.Fail(err)
		}
	}
	return a.Render(string(schema.PageComponentResourcesView), page, lazy)
}
