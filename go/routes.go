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
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
)

// routes registers the panel's routes, each named halogen.<panel>.<name>, a resource's halogen.<panel>.<slug>.<verb>.
// In a panel with tenants they sit under {tenant}, or on the tenant's host, but the panel's own path, the account's
// pages and the page that registers a tenant.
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
	// The messages are the same for everyone, so the route has no session
	// and none of its cookies. A tenant's page asks for them on the host that
	// it answers on.
	// Each is a route without a wildcard, which a ServeMux refuses beside one
	// that starts with {tenant}.
	for _, locale := range p.languages.translator.Locales() {
		catalog := p.languages.modules[locale]
		route.Get(p.catalogPath(locale), catalog.Serve).Name("halogen." + p.id + ".lang." + locale)
		if p.tenancy != nil && p.tenantOptions.domain != "" {
			route.Domain(p.tenantOptions.domain).Get(p.catalogPath(locale), catalog.Serve)
		}
	}
	// The browser fetches the manifest without the user's cookies.
	route.Get(p.path+"/manifest.webmanifest", p.showManifest).Name("halogen." + p.id + ".manifest")
	route.Prefix(p.path).Name("halogen." + p.id + ".").Middleware(p.stack()...).Group(func(route *routing.Router) {
		// What a guest uses, the login page's form among them.
		open := route.Without(panelsession.Ended{})
		// A guest switches the language of the login page too.
		if locale := p.localeRoute(open); locale != nil {
			locale.Name("locale")
		}
		guest := open.Middleware(web.MiddlewareFunc(p.guest))
		guest.Group(func(route *routing.Router) {
			if !p.account.withoutLogin {
				route.Get("/"+p.loginSlug(), p.showLogin).Name("login")
				route.Post("/"+p.loginSlug(), p.login)
			}
			p.passwordResetRoutes(route)
		})
		signedIn := route.Middleware(append([]web.Middleware{p.accounts.MembersOnly(p.authenticate), p.accounts.MembersOnly(p.admit)}, p.serving.authMiddleware...)...)
		// Who logs out leaves the page, whether or not the session has ended.
		signedIn.Without(panelsession.Ended{}).Post("/logout", p.logout).Name("logout")
		member := p.factorRoutes(open, p.emailVerificationRoutes(signedIn))
		p.accounts.Mount(open, guest, signedIn, member, accountflows.Services[U]{
			Path: p.path, Login: p.loginPath(), RegistrationSlug: p.registrationSlug(), LoginField: p.loginField, Intended: p.intendedKey(),
			Access: p.access, Factors: p.factors, LoginLimit: *cmp.Or(p.loginRateLimit, &loginLimit),
			Trans: p.trans, Throttled: p.throttled, PasswordField: p.newPasswordSchema,
			AfterPassword: p.afterPassword, Verification: p.account.emailVerification, Verify: p.askVerificationLink, RedirectIntended: p.redirectIntended,
			LoginFailed: func(r *web.Request, login string) { dispatch(r, LoginFailed{Panel: p.path, Login: login, IP: r.IP()}) },
			Lockout:     func(r *web.Request, login string) { dispatch(r, Lockout{Panel: p.path, Login: login, IP: r.IP()}) },
			Notify:      func(ctx context.Context, toast schema.Notification) { (&Notification{toast: toast}).send(ctx) },
		})
		p.extensionRoutes(open, member)
		p.accountRoutes(route, member)
		if p.tenancy == nil {
			member.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(reading(member).Post("/uploads", p.upload).Name("uploads"))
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
			p.uploadRoute(reading(member).Post("/uploads", p.upload))
		}
		p.tenantGroup(member, func(route *routing.Router) {
			// The renderer switches the language under the page's path, which is
			// the tenant's.
			p.localeRoute(route)
			gated := route.Middleware(p.panelGate())
			gated.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(reading(gated).Post("/uploads", p.upload).Name("uploads"))
			p.tenantMenuRoute(route)
			if p.tenantOptions.billing != nil {
				route.Get("/"+p.billingSlug(), p.showBilling).Name("billing")
			}
			p.resourceRoutes(route)
			p.tenantPageRoutes(route)
		})
	})
}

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
	// What the page's parts ask for, and what they write beside the session.
	part := reading(route)
	route.Get("/", handle((*resourcePages[U]).index)).Name("index")
	route.Get("/create", handle((*resourcePages[U]).create)).Name("create")
	// A record's reads are under its key: beside /{record}, each would take
	// the place of the record whose key is its name.
	part.Get("/{record}/action-modal", handle((*resourcePages[U]).modal)).Name("action-modal")
	part.Get("/{record}/expansion", handle((*resourcePages[U]).expansion)).Name("expansion")
	part.Get("/{record}/record-view", handle((*resourcePages[U]).recordView)).Name("record-view")
	part.Post("/form-state", handle((*resourcePages[U]).formState)).Name("form-state").Middleware(precognitionThrottle)
	route.Post("/form-actions/{action}", handle((*resourcePages[U]).formAction)).Name("form-actions")
	route.Post("/undo/{token}", handle((*resourcePages[U]).undo)).Name("undo")
	part.Delete("/undo/{token}", handle((*resourcePages[U]).undo)).Name("undo.destroy")
	route.Post("/bulk-actions/{action}", handle((*resourcePages[U]).bulkAction)).Name("bulk-actions").Middleware(precognitive)
	route.Post("/actions/{action}", handle((*resourcePages[U]).resourceAction)).Name("resource-actions").Middleware(precognitive)
	if p.savedViews != nil {
		route.Post("/saved-views", handle((*resourcePages[U]).storeView)).Name("saved-views.store")
		route.Patch("/saved-views/{view}", handle((*resourcePages[U]).updateView)).Name("saved-views.update")
		route.Delete("/saved-views/{view}", handle((*resourcePages[U]).destroyView)).Name("saved-views.destroy")
	}
	route.Post("/reorderings", handle((*resourcePages[U]).reorderings)).Name("reorderings")
	route.Patch("/{record}/columns/{column}", handle((*resourcePages[U]).updateColumn)).Name("columns.update")
	part.Get("/fields/{field}/options", handle((*resourcePages[U]).fieldOptions)).Name("fields.options")
	part.Get("/fields/{field}/option-form", handle((*resourcePages[U]).optionFormCreate)).Name("fields.option-form.create")
	// The router finds /fields/{field}/option-form as specific as
	// /{record}/actions/{action}, and a block's routes as specific as a
	// relation manager's, so these name their fixed segments as parameters
	// that In keeps to them. An option form's edit and a custom block's form
	// take one shape, so they share a route.
	optionForm := route.Where("fields", routing.In("fields")).Where("form", routing.In("option-form"))
	optionForm.Post("/{fields}/{field}/{form}", handle((*resourcePages[U]).optionFormStore)).Name("fields.option-form.store")
	reading(optionForm).Get("/{fields}/{field}/{form}/{key}", handle((*resourcePages[U]).fieldForm)).Name("fields.option-form.edit").Where("form", routing.In("option-form", "blocks"))
	optionForm.Patch("/{fields}/{field}/{form}/{key}", handle((*resourcePages[U]).optionFormUpdate)).Name("fields.option-form.update")
	blocks := part.Where("fields", routing.In("fields")).Where("blocks", routing.In("blocks"))
	blocks.Post("/{fields}/{field}/{blocks}/{block}", handle((*resourcePages[U]).blockPreview)).Name("fields.blocks.preview")
	blocks.Where("preview", routing.In("preview")).
		Post("/{fields}/{field}/{blocks}/{block}/{preview}", handle((*resourcePages[U]).storedBlockPreview)).Name("fields.blocks.stored-preview")
	part.Get("/fields/{field}/mentions", handle((*resourcePages[U]).editorMentions)).Name("fields.mentions")
	part.Get("/columns/{column}/options", handle((*resourcePages[U]).columnOptions)).Name("columns.options")
	part.Get("/filters/{filter}/options", handle((*resourcePages[U]).filterOptions)).Name("filters.options")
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
		part := reading(route)
		route.Post("/", handle((*resourcePages[U]).relationStore)).Name("store").Middleware(precognitive)
		part.Get("/{related}", handle((*resourcePages[U]).relationEdit)).Name("edit")
		part.Get("/{related}/action-modal", handle((*resourcePages[U]).relationModal)).Name("action-modal")
		route.Patch("/{related}", handle((*resourcePages[U]).relationUpdate)).Name("update").Middleware(precognitive)
		route.Post("/{related}/actions/{action}", handle((*resourcePages[U]).relationAction)).Name("actions").Middleware(precognitive)
		route.Post("/bulk-actions/{action}", handle((*resourcePages[U]).relationBulkAction)).Name("bulk-actions").Middleware(precognitive)
		route.Post("/actions/{action}", handle((*resourcePages[U]).relationLink)).Name("links")
		part.Get("/actions/{action}/fields/{field}/options", handle((*resourcePages[U]).relationLinkOptions)).Name("links.options")
		part.Get("/fields/{field}/options", handle((*resourcePages[U]).relationFieldOptions)).Name("fields.options")
		p.relationTransferRoutes(route, pages)
	})
}

// These share the shape of {record}/{page} routes of nested resources, and In keeps each to its fixed segment.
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

func (p *Panel[U]) customPageRoutes(route *routing.Router) {
	for _, page := range p.customPages {
		page.routes(p, route)
	}
}

func (p *Panel[U]) routeName(slug, verb string) string {
	return "halogen." + p.id + "." + dotted(slug) + "." + verb
}

// A slug's segments are dotted, such as a cluster's, as website.settings.
func dotted(slug string) string {
	return strings.ReplaceAll(slug, "/", ".")
}

func routeParams(ctx context.Context, params ...any) []any {
	if tenant, ok := tenantOf(ctx); ok {
		return append([]any{"tenant", tenant.Segment}, params...)
	}

	return params
}
