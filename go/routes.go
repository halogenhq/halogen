package halogen

import (
	"context"

	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"
)

// routes registers the panel's routes under its path, each named
// halogen.<panel>.<name>: the login page for guests, login, and for the
// users whom the panel's access ability allows, logout, dashboard and each
// resource's, halogen.<panel>.<slug>.<verb> with Laravel's resource verbs
// (index, create, store, show, edit and update), actions for the endpoint
// that runs a record's action, action-downloads for the one-time link where
// a record's download action runs, bulk-actions for the one that runs a toolbar
// action on the selected records, resource-actions for the one that runs an
// action on no record, form-actions for the one that runs a
// form's action on the server, form-state for the one that runs a live
// field's AfterStateUpdated, fields.options and filters.options for the
// endpoints of the options that a form's select or a table's filter loads,
// relations.<verb> for a record's relation managers' endpoints, their
// exports' and imports' among them, the
// panel's uploads, for the endpoint that keeps a file field's upload, and
// each custom page's halogen.<panel>.<slug>.show, actions and handlers.
// In a panel with tenants, the dashboard and the resources' routes move
// under {tenant}, and the panel's own path, home, leads to the user's
// default tenant. Every route runs the panel's own stack.
func (p *Panel[U]) routes(route *routing.Router) {
	p.passwordResetLinkRoute(route)
	if p.csp.reports == reportsPanel {
		// Browsers send the reports without the page's cookies or CSRF
		// token, so the route runs outside the panel's session.
		route.Post(p.path+cspReportsPath, storeCSPReport).Name("halogen." + p.id + ".csp-reports").
			Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.csp-reports")).
			Limits(web.Limits{Body: 64 << 10})
	}
	p.readinessRoute(route)
	// The browser fetches the manifest without the user's cookies.
	route.Get(p.path+"/manifest.webmanifest", p.showManifest).Name("halogen." + p.id + ".manifest")
	route.Prefix(p.path).Name("halogen." + p.id + ".").Middleware(p.stack()...).Group(func(route *routing.Router) {
		route.Middleware(web.MiddlewareFunc(p.guest)).Group(func(route *routing.Router) {
			route.Get("/"+p.loginSlug(), p.showLogin).Name("login")
			route.Post("/"+p.loginSlug(), p.login)
			p.passwordResetRoutes(route)
		})
		signedIn := route.Middleware(web.MiddlewareFunc(p.authenticate), web.MiddlewareFunc(p.admit))
		signedIn.Post("/logout", p.logout).Name("logout")
		member := p.emailVerificationRoutes(signedIn)
		p.accountRoutes(route, member)
		if p.tenancy == nil {
			member.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(member.Post("/uploads", p.upload).Name("uploads"))
			p.resourceRoutes(member)
			p.pageRoutes(member)
			p.customPageRoutes(member)
			return
		}
		member.Get("/", p.defaultTenant).Name("home")
		member.Prefix("/{tenant}").Middleware(web.MiddlewareFunc(p.identifyTenant)).Group(func(route *routing.Router) {
			route.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(route.Post("/uploads", p.upload).Name("uploads"))
			p.resourceRoutes(route)
			p.pageRoutes(route)
			p.customPageRoutes(route)
		})
	})
}

// resourceRoutes registers each resource's routes under its slug.
func (p *Panel[U]) resourceRoutes(route *routing.Router) {
	p.dashboardRoutes(route)
	for _, resource := range p.resources {
		pages := &resourcePages[U]{panel: p, resource: resource}
		slug := resource.Labels().Slug
		route.Prefix("/" + slug).Name(slug + ".").Group(func(route *routing.Router) {
			route.Get("/", pages.index).Name("index")
			p.savedViewRoutes(route, pages)
			p.transferRoutes(route, resource)
			route.Get("/create", pages.create).Name("create")
			route.Post("/", pages.store).Name("store").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
			route.Post("/form-state", pages.formState).Name("form-state").Middleware(precognitionThrottle)
			route.Post("/form-actions/{action}", pages.formAction).Name("form-actions")
			route.Post("/bulk-actions/{action}", pages.bulkAction).Name("bulk-actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
			route.Post("/actions/{action}", pages.resourceAction).Name("resource-actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
			route.Post("/reorderings", pages.reorderings).Name("reorderings")
			route.Get("/fields/{field}/options", pages.fieldOptions).Name("fields.options")
			route.Get("/fields/{field}/option-form", pages.optionFormCreate).Name("fields.option-form.create")
			// The router finds /fields/{field}/option-form as specific as
			// /{record}/actions/{action}, and a block's routes as specific as
			// a relation manager's, so these name their fixed segments as
			// parameters that In keeps to them. An option form's edit and a
			// custom block's form take one shape, so they share a route.
			optionForm := route.Where("fields", routing.In("fields")).Where("form", routing.In("option-form"))
			optionForm.Post("/{fields}/{field}/{form}", pages.optionFormStore).Name("fields.option-form.store")
			optionForm.Get("/{fields}/{field}/{form}/{key}", pages.fieldForm).Name("fields.option-form.edit").Where("form", routing.In("option-form", "blocks"))
			optionForm.Patch("/{fields}/{field}/{form}/{key}", pages.optionFormUpdate).Name("fields.option-form.update")
			blocks := route.Where("fields", routing.In("fields")).Where("blocks", routing.In("blocks"))
			blocks.Post("/{fields}/{field}/{blocks}/{block}", pages.blockPreview).Name("fields.blocks.preview")
			blocks.Where("preview", routing.In("preview")).
				Post("/{fields}/{field}/{blocks}/{block}/{preview}", pages.storedBlockPreview).Name("fields.blocks.stored-preview")
			route.Get("/fields/{field}/mentions", pages.editorMentions).Name("fields.mentions")
			route.Get("/filters/{filter}/options", pages.filterOptions).Name("filters.options")
			route.Get("/{record}", pages.show).Name("show")
			route.Get("/{record}/edit", pages.edit).Name("edit")
			route.Patch("/{record}", pages.update).Name("update").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
			route.Post("/{record}/actions/{action}", pages.action).Name("actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
			route.Patch("/{record}/columns/{column}", pages.updateColumn).Name("columns.update")
			// A fixed segment would make the link's route as specific as
			// /fields/{field}/options, so In keeps a parameter to it.
			route.Get("/{record}/{downloads}/{token}", pages.actionDownload).Name("action-downloads").Where("downloads", routing.In("action-downloads"))
			route.Prefix("/{record}/relations/{relation}").Name("relations.").Group(func(route *routing.Router) {
				route.Post("/", pages.relationStore).Name("store").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
				route.Get("/{related}", pages.relationEdit).Name("edit")
				route.Patch("/{related}", pages.relationUpdate).Name("update").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
				route.Post("/{related}/actions/{action}", pages.relationAction).Name("actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
				route.Post("/bulk-actions/{action}", pages.relationBulkAction).Name("bulk-actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
				route.Post("/actions/{action}", pages.relationLink).Name("links")
				route.Get("/actions/{action}/fields/{field}/options", pages.relationLinkOptions).Name("links.options")
				route.Get("/fields/{field}/options", pages.relationFieldOptions).Name("fields.options")
				p.relationTransferRoutes(route, pages)
			})
		})
	}
}

// customPageRoutes registers each custom page's routes under its slug.
func (p *Panel[U]) customPageRoutes(route *routing.Router) {
	for _, page := range p.customPages {
		page.routes(p, route)
	}
}

// routeName returns the name of a resource's route.
func (p *Panel[U]) routeName(slug, verb string) string {
	return "halogen." + p.id + "." + slug + "." + verb
}

// routeParams returns params, a route's parameters, with the request's
// tenant's first in a panel with tenants.
func routeParams(ctx context.Context, params ...any) []any {
	if tenant, ok := tenantOf(ctx); ok {
		return append([]any{"tenant", tenant.segment}, params...)
	}

	return params
}
