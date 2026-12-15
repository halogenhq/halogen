package halogen

import (
	"cmp"
	"context"
	"net/http"
	"strings"

	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/csp"
	"halogenhq.dev/halogen/schema"
)

// routes registers the panel's routes under its path, each named
// halogen.<panel>.<name>: the language switcher, locale, in a panel whose
// user menu offers locales, the login page for guests, login, and for the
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
// In a panel with tenants, the dashboard, the resources' and the pages'
// routes, the tenant menu's actions, tenant-menu.actions, and the billing
// page, billing, move under {tenant}, or onto the tenant's host with a
// tenant domain, behind the tenant's subscription when the panel requires
// one; the panel's own path, home, leads to the user's default tenant, and
// the page that registers a tenant stays outside any. Every route runs the
// panel's own stack, on the panel's domain when it has one.
func (p *Panel[U]) routes(route *routing.Router) {
	route = p.mounted(route)
	p.passwordResetLinkRoute(route)
	if p.csp.reports == reportsPanel {
		// Browsers send the reports without the page's cookies or CSRF
		// token, so the route runs outside the panel's session.
		route.Post(p.path+cspReportsPath, csp.StoreReport).Name("halogen." + p.id + ".csp-reports").
			Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.csp-reports")).
			Limits(web.Limits{Body: 64 << 10})
	}
	p.readinessRoute(route)
	// The browser fetches the manifest without the user's cookies.
	route.Get(p.path+"/manifest.webmanifest", p.showManifest).Name("halogen." + p.id + ".manifest")
	route.Prefix(p.path).Name("halogen." + p.id + ".").Middleware(p.stack()...).Group(func(route *routing.Router) {
		// A guest switches the language of the login page too.
		if locale := p.localeRoute(route); locale != nil {
			locale.Name("locale")
		}
		route.Middleware(web.MiddlewareFunc(p.guest)).Group(func(route *routing.Router) {
			if !p.account.withoutLogin {
				route.Get("/"+p.loginSlug(), p.showLogin).Name("login")
				route.Post("/"+p.loginSlug(), p.login)
			}
			p.passwordResetRoutes(route)
		})
		signedIn := route.Middleware(append([]web.Middleware{p.accounts.MembersOnly(p.authenticate), p.accounts.MembersOnly(p.admit)}, p.serving.authMiddleware...)...)
		signedIn.Post("/logout", p.logout).Name("logout")
		member := p.factorRoutes(route, p.emailVerificationRoutes(signedIn))
		p.accounts.Mount(route, route.Middleware(web.MiddlewareFunc(p.guest)), signedIn, member, accountflows.Services[U]{
			Path: p.path, Login: p.loginPath(), RegistrationSlug: p.registrationSlug(), LoginField: p.loginField, Intended: p.intendedKey(),
			Access: p.access, Factors: p.factors, LoginLimit: *cmp.Or(p.loginRateLimit, &loginLimit),
			Trans: p.trans, Throttled: p.throttled, PasswordField: p.newPasswordSchema,
			AfterPassword: p.afterPassword, Verification: p.account.emailVerification, Verify: p.askVerificationLink, RedirectIntended: p.redirectIntended,
			LoginFailed: func(r *web.Request, login string) { dispatch(r, LoginFailed{Panel: p.path, Login: login, IP: r.IP()}) },
			Lockout:     func(r *web.Request, login string) { dispatch(r, Lockout{Panel: p.path, Login: login, IP: r.IP()}) },
			Notify:      func(ctx context.Context, toast schema.Notification) { (&Notification{toast: toast}).send(ctx) },
		})
		p.extensionRoutes(route, member)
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
		if registration := p.tenantOptions.registration; registration != nil {
			registration.routes(p, member)
			// The page that registers a tenant uploads under the panel's own
			// path, outside any tenant.
			p.uploadRoute(member.Post("/uploads", p.upload))
		}
		p.tenantGroup(member, func(route *routing.Router) {
			// The renderer switches the language under the page's path, which is
			// the tenant's.
			p.localeRoute(route)
			gated := route.Middleware(p.panelGate())
			gated.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(gated.Post("/uploads", p.upload).Name("uploads"))
			p.tenantMenuRoute(route)
			if p.tenantOptions.billing != nil {
				route.Get("/"+p.billingSlug(), p.showBilling).Name("billing")
			}
			p.resourceRoutes(route)
			p.tenantPageRoutes(route)
		})
	})
}

// resourceRoutes registers each resource's routes under its slug, a nested
// resource's under its parent's records, and each cluster's own path.
// Under a tenant, each runs behind the tenant's subscription when it, or a
// resource that it reaches, requires one.
func (p *Panel[U]) resourceRoutes(route *routing.Router) {
	gated := route.Middleware(p.panelGate())
	p.searchRoute(gated)
	p.activityRoute(gated)
	p.dashboardRoutes(gated)
	p.clusterRoutes(gated)
	for _, resource := range p.resources {
		if resource.isNested() {
			continue
		}
		pages := &resourcePages[U]{panel: p, resource: resource}
		slug := resource.Labels().Slug
		p.accounts.RegisterGuestReads("halogen." + p.id + "." + dotted(slug))
		route.Prefix("/" + slug).Name(dotted(slug) + ".").Middleware(p.resourceGate(resource)).Group(func(route *routing.Router) {
			p.recordRoutes(route, pages)
			p.nestedRoutes(route, resource)
		})
	}
}

// A nested resource shares store and show with its parent's routes.
func (p *Panel[U]) recordRoutes(route *routing.Router, pages *resourcePages[U]) {
	handle := func(handler func(*resourcePages[U], *web.Request) *web.Response) web.Handler {
		return func(r *web.Request) *web.Response {
			pages, err := pages.resolve(r)
			if err != nil {
				return web.Fail(err)
			}
			return handler(pages, r)
		}
	}
	precognitive := web.MiddlewareFunc(handlePrecognitiveRequests)
	route.Get("/", handle((*resourcePages[U]).index)).Name("index")
	route.Get("/create", handle((*resourcePages[U]).create)).Name("create")
	// A record's reads are under its key: beside /{record}, each would take
	// the place of the record whose key is its name.
	route.Get("/{record}/action-modal", handle((*resourcePages[U]).modal)).Name("action-modal")
	route.Get("/{record}/expansion", handle((*resourcePages[U]).expansion)).Name("expansion")
	route.Get("/{record}/record-view", handle((*resourcePages[U]).recordView)).Name("record-view")
	route.Post("/form-state", handle((*resourcePages[U]).formState)).Name("form-state").Middleware(precognitionThrottle)
	route.Post("/form-actions/{action}", handle((*resourcePages[U]).formAction)).Name("form-actions")
	route.Post("/undo/{token}", handle((*resourcePages[U]).undo)).Name("undo")
	route.Delete("/undo/{token}", handle((*resourcePages[U]).undo)).Name("undo.destroy")
	route.Post("/bulk-actions/{action}", handle((*resourcePages[U]).bulkAction)).Name("bulk-actions").Middleware(precognitive)
	route.Post("/actions/{action}", handle((*resourcePages[U]).resourceAction)).Name("resource-actions").Middleware(precognitive)
	if p.savedViews != nil {
		route.Post("/saved-views", handle((*resourcePages[U]).storeView)).Name("saved-views.store")
		route.Patch("/saved-views/{view}", handle((*resourcePages[U]).updateView)).Name("saved-views.update")
		route.Delete("/saved-views/{view}", handle((*resourcePages[U]).destroyView)).Name("saved-views.destroy")
	}
	route.Post("/reorderings", handle((*resourcePages[U]).reorderings)).Name("reorderings")
	route.Patch("/{record}/columns/{column}", handle((*resourcePages[U]).updateColumn)).Name("columns.update")
	route.Get("/fields/{field}/options", handle((*resourcePages[U]).fieldOptions)).Name("fields.options")
	route.Get("/fields/{field}/option-form", handle((*resourcePages[U]).optionFormCreate)).Name("fields.option-form.create")
	// The router finds /fields/{field}/option-form as specific as
	// /{record}/actions/{action}, and a block's routes as specific as a
	// relation manager's, so these name their fixed segments as parameters
	// that In keeps to them. An option form's edit and a custom block's form
	// take one shape, so they share a route.
	optionForm := route.Where("fields", routing.In("fields")).Where("form", routing.In("option-form"))
	optionForm.Post("/{fields}/{field}/{form}", handle((*resourcePages[U]).optionFormStore)).Name("fields.option-form.store")
	optionForm.Get("/{fields}/{field}/{form}/{key}", handle((*resourcePages[U]).fieldForm)).Name("fields.option-form.edit").Where("form", routing.In("option-form", "blocks"))
	optionForm.Patch("/{fields}/{field}/{form}/{key}", handle((*resourcePages[U]).optionFormUpdate)).Name("fields.option-form.update")
	blocks := route.Where("fields", routing.In("fields")).Where("blocks", routing.In("blocks"))
	blocks.Post("/{fields}/{field}/{blocks}/{block}", handle((*resourcePages[U]).blockPreview)).Name("fields.blocks.preview")
	blocks.Where("preview", routing.In("preview")).
		Post("/{fields}/{field}/{blocks}/{block}/{preview}", handle((*resourcePages[U]).storedBlockPreview)).Name("fields.blocks.stored-preview")
	route.Get("/fields/{field}/mentions", handle((*resourcePages[U]).editorMentions)).Name("fields.mentions")
	route.Get("/columns/{column}/options", handle((*resourcePages[U]).columnOptions)).Name("columns.options")
	route.Get("/filters/{filter}/options", handle((*resourcePages[U]).filterOptions)).Name("filters.options")
	route.Get("/{record}/edit", handle((*resourcePages[U]).edit)).Name("edit")
	route.Patch("/{record}", handle((*resourcePages[U]).update)).Name("update").Middleware(precognitive)
	route.Post("/{record}/actions/{action}", handle((*resourcePages[U]).action)).Name("actions").Middleware(precognitive)
	if pages.resource.isNested() {
		// A fixed segment would make the link's route as specific as
		// /fields/{field}/options, so In keeps a parameter to it.
		route.Get("/{record}/{downloads}/{token}", handle((*resourcePages[U]).actionDownload)).Name("action-downloads").Where("downloads", routing.In("action-downloads"))
	} else {
		route.Post("/", pages.store).Name("store").Middleware(precognitive)
		route.Get("/{record}", pages.show).Name("show")
		p.childRoutes(route, pages)
	}
	p.transferRoutes(route, pages)
	p.discussionRoutes(route, pages)
	p.collaborationRoutes(route, pages)
	route.Prefix("/{record}/relations/{relation}").Name("relations.").Group(func(route *routing.Router) {
		route.Post("/", handle((*resourcePages[U]).relationStore)).Name("store").Middleware(precognitive)
		route.Get("/{related}", handle((*resourcePages[U]).relationEdit)).Name("edit")
		route.Get("/{related}/action-modal", handle((*resourcePages[U]).relationModal)).Name("action-modal")
		route.Patch("/{related}", handle((*resourcePages[U]).relationUpdate)).Name("update").Middleware(precognitive)
		route.Post("/{related}/actions/{action}", handle((*resourcePages[U]).relationAction)).Name("actions").Middleware(precognitive)
		route.Post("/bulk-actions/{action}", handle((*resourcePages[U]).relationBulkAction)).Name("bulk-actions").Middleware(precognitive)
		route.Post("/actions/{action}", handle((*resourcePages[U]).relationLink)).Name("links")
		route.Get("/actions/{action}/fields/{field}/options", handle((*resourcePages[U]).relationLinkOptions)).Name("links.options")
		route.Get("/fields/{field}/options", handle((*resourcePages[U]).relationFieldOptions)).Name("fields.options")
		p.relationTransferRoutes(route, pages)
	})
}

// childRoutes registers the routes of a record that a resource's nested
// resources share the shape of: the one-time link of a record action's
// download, which a nested resource's records' View pages share, the
// create of a nested resource's record, which answers under its parent
// record, and a discussion's post and mention picker. In keeps each to its
// fixed segment and the nested resources' slugs.
func (p *Panel[U]) childRoutes(route *routing.Router, pages *resourcePages[U]) {
	children := p.nestedUnder(pages.resource)
	slugs := make([]string, len(children))
	for i, child := range children {
		slugs[i] = child.Labels().Slug
	}
	segments := slugs
	if p.hasRecordDiscussions(pages.resource) {
		segments = append([]string{discussionSegment}, slugs...)
	}
	route.Get("/{record}/{downloads}/{token}", func(r *web.Request) *web.Response {
		switch r.PathValue("downloads") {
		case "action-downloads":
			return pages.actionDownload(r)
		case discussionSegment:
			return p.discussionChild(r, pages, r.PathValue("token"))
		}
		return p.asChild(r, pages, r.PathValue("downloads"), r.PathValue("token"), (*resourcePages[U]).show)
	}).Name("action-downloads").Where("downloads", routing.In(append([]string{"action-downloads"}, segments...)...))
	if len(segments) > 0 {
		route.Post("/{record}/{child}", func(r *web.Request) *web.Response {
			if r.PathValue("child") == discussionSegment {
				return p.discussionChild(r, pages, "")
			}
			return p.asChild(r, pages, r.PathValue("child"), "", (*resourcePages[U]).store)
		}).Middleware(web.MiddlewareFunc(handlePrecognitiveRequests)).Where("child", routing.In(segments...))
	}
}

// asChild answers r through the pages of the resource nested under pages'
// at slug, bound to the record that r's record names, for its record whose
// route key is key, if any.
func (p *Panel[U]) asChild(r *web.Request, pages *resourcePages[U], slug, key string, handler func(*resourcePages[U], *web.Request) *web.Response) *web.Response {
	child := p.nestedChild(pages.resource, slug)
	if child == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	r.SetPathValue("parent", r.PathValue("record"))
	r.SetPathValue("record", key)
	nested, err := p.nestedPages(child)(r)
	if err != nil {
		return web.Fail(err)
	}

	return handler(nested, r)
}

// customPageRoutes registers each custom page's routes under its slug.
func (p *Panel[U]) customPageRoutes(route *routing.Router) {
	for _, page := range p.customPages {
		page.routes(p, route)
	}
}

// routeName returns the name of the route verb of the resource or the page
// at slug.
func (p *Panel[U]) routeName(slug, verb string) string {
	return "halogen." + p.id + "." + dotted(slug) + "." + verb
}

// dotted returns the name of the routes of the resource or the page at
// slug, whose segments, such as a cluster's, are dotted as website.settings.
func dotted(slug string) string {
	return strings.ReplaceAll(slug, "/", ".")
}

// routeParams returns params, a route's parameters, with the request's
// tenant's first in a panel with tenants.
func routeParams(ctx context.Context, params ...any) []any {
	if tenant, ok := tenantOf(ctx); ok {
		return append([]any{"tenant", tenant.Segment}, params...)
	}

	return params
}
