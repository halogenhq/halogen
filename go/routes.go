package halogen

import (
	"cmp"
	"context"
	"net/http"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/csp"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/schema"
)

// routes registers the panel's routes, each named halogen.<panel>.<name>, a resource's halogen.<panel>.<slug>.<verb>.
// In a panel with tenants they sit under {tenant}, or on the tenant's host, but the panel's own path, the account's
// pages and the page that registers a tenant.
func (p *panel) routes(route *routing.Router) {
	route = p.mounted(route)
	p.passwordResetLinkRoute(route)
	if p.csp.reports == reportsPanel {
		// Browsers send the reports without the page's cookies or CSRF
		// token, so the route runs outside the panel's session.
		route.Post(p.basePath()+cspReportsPath, csp.StoreReport).Name("halogen." + p.id + ".csp-reports").
			Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.csp-reports")).
			Limits(web.Limits{Body: 64 << 10})
	}
	p.readinessRoute(route)
	p.passkeyEndpointsRoute(route)
	p.aiRoutes(route)
	p.apiRoutes(route)
	// The messages are the same for everyone, so the route has no session
	// and none of its cookies. A tenant's page asks for them on the host that
	// it answers on.
	// Each is a route without a wildcard, which a ServeMux refuses beside one
	// that starts with {tenant}.
	for _, locale := range p.languages.translator.Locales() {
		serve := func(r *web.Request) *web.Response { return p.languages.module(r, locale).Serve(r) }
		route.Get(p.catalogPath(locale), serve).Name("halogen." + p.id + ".lang." + locale)
		if p.tenancy != nil && p.tenantOptions.domain != "" {
			route.Domain(p.tenantOptions.domain).Get(p.catalogPath(locale), serve)
		}
	}
	// A PDF's URL holds its own authorization, as a disk's signed URL does.
	route.Get(p.basePath()+files.PDFPath, files.ShowPDF).Name("halogen." + p.id + ".uploads.pdf")
	if p.tenancy != nil && p.tenantOptions.domain != "" {
		route.Domain(p.tenantOptions.domain).Get(p.basePath()+files.PDFPath, files.ShowPDF)
	}
	// The browser fetches the manifest without the user's cookies.
	route.Get(p.basePath()+"/manifest.webmanifest", p.showManifest).Name("halogen." + p.id + ".manifest")
	route.Prefix(p.path).Name("halogen." + p.id + ".").Middleware(p.stack()...).Group(func(route *routing.Router) {
		unknown := func(*web.Request) *web.Response { return web.Abort(http.StatusNotFound) }
		route.Fallback(unknown)
		if p.tenancy != nil {
			p.tenantGroup(route, func(route *routing.Router) { route.Fallback(unknown) })
		}
		// What a guest uses, the login page's form among them.
		open := route.Without(panelsession.Ended{})
		// A guest switches the language of the login page too.
		if locale := p.localeRoute(open); locale != nil {
			locale.Name("locale")
		}
		guest := open.Middleware(web.MiddlewareFunc(p.guest))
		guest.Group(func(route *routing.Router) {
			if !p.account.withoutLogin {
				route.Get("/login", p.showLogin).Name("login")
				if !p.accounts.WithoutPasswordLogin {
					route.Post("/login", p.login)
				}
				p.passkeyLoginRoutes(route)
			}
			p.passwordResetRoutes(route)
		})
		signedIn := route.Middleware(append([]web.Middleware{p.accounts.MembersOnly(p.authenticate), p.accounts.MembersOnly(p.admit)}, p.serving.authMiddleware...)...)
		// Who logs out leaves the page, whether or not the session has ended.
		signedIn.Without(panelsession.Ended{}).Post("/logout", p.logout).Name("logout")
		p.idleRoutes(signedIn)
		if p.tenancy != nil {
			p.tenantGroup(signedIn, p.idleRoutes)
		}
		challenged, member := p.factorRoutes(open, p.emailVerificationRoutes(signedIn))
		p.accounts.Mount(open, guest, signedIn, challenged, member, accountflows.Services{
			Path: p.path, Login: p.loginPath(), LoginField: p.loginField, Intended: p.intendedKey(),
			Access: p.access.Check, Impersonates: p.impersonatesFrom, Factors: p.factors, LoginLimit: *cmp.Or(p.loginRateLimit, &loginLimit),
			Trans: p.trans, Throttled: p.throttled, NotifyThrottled: p.throttledToast, PasswordField: p.newPasswordSchema,
			AfterPassword: p.afterPassword, Verification: p.account.emailVerification, Verify: p.askVerificationLink,
			LoginFailed: func(r *web.Request, login string, user auth.Authenticatable) {
				p.loginFailed(r, login, user, refusalOf(user))
			}, LockedOut: p.lockedOut, ReaderLocale: readerLocale,
			Notify: func(ctx context.Context, toast schema.Notification) { (&Notification{toast: toast}).send(ctx) },
		})
		p.extensionRoutes(open, member)
		// Laravel counts each member of each item of a list as a field. A list has a cap of its own, and the
		// body's size still bounds the request.
		member = member.Limits(web.Limits{Fields: web.NoLimit})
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
			// The renderer posts these under the page's path, which is the
			// tenant's.
			p.localeRoute(route)
			route.Without(panelsession.Ended{}).Post("/logout", p.logout)
			gated := route.Middleware(p.panelGate())
			gated.Get("/", p.dashboard).Name("dashboard")
			p.uploadRoute(reading(gated).Post("/uploads", p.upload).Name("uploads"))
			p.tenantMenuRoutes(route)
			if p.tenantOptions.billing != nil {
				route.Get("/"+p.billingSlug(), p.showBilling).Name("billing")
			}
			p.resourceRoutes(route)
			p.tenantPageRoutes(route)
		})
	})
}

func (p *panel) resourceRoutes(route *routing.Router) {
	gated := route.Middleware(p.panelGate())
	p.assistantRoutes(gated)
	p.searchRoute(gated)
	if p.savedViews != nil {
		reading(gated).Get("/saved-views", p.savedViewLinks).Name("saved-views")
	}
	p.activityRoute(gated)
	p.dashboardRoutes(gated)
	p.clusterRoutes(gated)
	for _, resource := range p.resources {
		if resource.isNested() || !resource.hasPages() {
			continue
		}
		pages := &resourcePages{panel: p, resource: resource}
		slug := resource.Labels().Slug
		p.accounts.RegisterGuestReads("halogen." + p.id + "." + dotted(slug))
		route.Prefix("/" + slug).Name(dotted(slug) + ".").Middleware(p.resourceGate(resource)).Group(func(route *routing.Router) {
			p.recordRoutes(route, pages)
			p.lensRoutes(route, resource)
			p.nestedRoutes(route, resource)
		})
	}
}

func (pg *resourcePages) resolving(handler func(*resourcePages, *web.Request) *web.Response) web.Handler {
	return func(r *web.Request) *web.Response {
		pages, err := pg.resolve(r)
		if err != nil {
			return web.Fail(err)
		}
		return handler(pages, r)
	}
}

// What a list asks for at its own path, which a lens has too.
func (p *panel) listRoutes(route *routing.Router, pages *resourcePages) {
	handle, part := pages.resolving, reading(route)
	route.Get("/", handle((*resourcePages).index)).Name("index")
	part.Get("/{record}/expansion", handle((*resourcePages).expansion)).Name("expansion")
	precognitive(route).Post("/bulk-actions/{action}", handle((*resourcePages).bulkAction)).Name("bulk-actions")
	route.Get("/bulk-actions/downloads/{token}", handle((*resourcePages).bulkDownload)).Name("bulk-actions.downloads")
	if p.savedViews != nil {
		route.Post("/saved-views", handle((*resourcePages).storeView)).Name("saved-views.store")
		route.Patch("/saved-views/{view}", handle((*resourcePages).updateView)).Name("saved-views.update")
		route.Delete("/saved-views/{view}", handle((*resourcePages).destroyView)).Name("saved-views.destroy")
	}
	route.Patch("/{record}/columns/{column}", handle((*resourcePages).updateColumn)).Name("columns.update")
	part.Get("/columns/{column}/options", handle((*resourcePages).columnOptions)).Name("columns.options")
	part.Get("/filters/{filter}/options", handle((*resourcePages).filterOptions)).Name("filters.options")
	exports := pages.transferHandler(false, bind.BuiltinExport)
	route.Name(exportsRoute + ".").Group(func(route *routing.Router) {
		route.Post("/exports", pages.refusingReadOnly(string(bind.BuiltinExport), exports((*resource).storeExport))).Name("store")
		route.Get("/exports/streams/{token}", exports((*resource).streamExport)).Name("stream")
		optionRoutes(route, exportsRoute, exports((*resource).storeExport))
	})
}

// A nested resource shares store and show with its parent's routes.
func (p *panel) recordRoutes(route *routing.Router, pages *resourcePages) {
	handle := pages.resolving
	live := precognitive(route)
	// What the page's parts ask for, and what they write beside the session.
	part := reading(route)
	p.listRoutes(route, pages)
	route.Get("/create", handle((*resourcePages).create)).Name("create")
	// A record's reads are under its key: beside /{record}, each would take
	// the place of the record whose key is its name.
	part.Get("/{record}/action-modal", handle((*resourcePages).modal)).Name("action-modal")
	part.Get("/{record}/record-view", handle((*resourcePages).recordView)).Name("record-view")
	part.Get("/{record}/peek", handle((*resourcePages).peek)).Name("peek")
	part.Post("/form-state", handle((*resourcePages).formState)).Name("form-state").Middleware(precognitionThrottle)
	route.Post("/form-actions/{action}", handle((*resourcePages).formAction)).Name("form-actions")
	route.Post("/undo/{token}", handle((*resourcePages).undo)).Name("undo")
	part.Delete("/undo/{token}", handle((*resourcePages).undo)).Name("undo.destroy")
	live.Post("/actions/{action}", handle((*resourcePages).resourceAction)).Name("resource-actions")
	route.Get("/actions/downloads/{token}", handle((*resourcePages).resourceDownload)).Name("resource-actions.downloads")
	route.Post("/reorderings", handle((*resourcePages).reorderings)).Name("reorderings")
	part.Get("/fields/{field}/options", handle((*resourcePages).fieldOptions)).Name("fields.options")
	part.Get("/fields/{field}/table", handle((*resourcePages).fieldTable)).Name("fields.table")
	part.Get("/fields/{field}/option-form", handle((*resourcePages).formOptionForm)).Name("fields.option-form.create")
	// The router finds /fields/{field}/option-form as specific as
	// /{record}/actions/{action}, and a block's routes as specific as a
	// relation manager's, so these name their fixed segments as parameters
	// that In keeps to them. An option form's edit and a custom block's form
	// take one shape, so they share a route, as its post and the state of a
	// modal that opens on no record do.
	route.Where("fields", routing.In("fields", "actions", "bulk-actions")).Where("form", routing.In(optionFormSegment, formStateSegment)).
		Post("/{fields}/{field}/{form}", handle((*resourcePages).optionFormOrModalState)).Name("fields.option-form.store")
	optionForm := route.Where("fields", routing.In("fields")).Where("form", routing.In(optionFormSegment))
	reading(optionForm).Get("/{fields}/{field}/{form}/{key}", handle((*resourcePages).fieldForm)).Name("fields.option-form.edit").Where("form", routing.In(optionFormSegment, "blocks"))
	optionForm.Patch("/{fields}/{field}/{form}/{key}", handle((*resourcePages).formOptionForm)).Name("fields.option-form.update")
	blocks := part.Where("fields", routing.In("fields")).Where("blocks", routing.In("blocks"))
	blocks.Post("/{fields}/{field}/{blocks}/{block}", handle((*resourcePages).blockPreview)).Name("fields.blocks.preview")
	// The option form of a modal that opens on no record posts in this shape too.
	route.Where("fields", routing.In("fields", "actions", "bulk-actions")).Where("blocks", routing.In("blocks", "fields")).Where("preview", routing.In(previewSegment, optionFormSegment)).
		Post("/{fields}/{field}/{blocks}/{block}/{preview}", handle((*resourcePages).storedPreviewOrOptionForm)).Name("fields.blocks.stored-preview")
	part.Get("/fields/{field}/mentions", handle((*resourcePages).editorMentions)).Name("fields.mentions")
	if p.activity.log != nil && pages.resource.restorable && pages.resource.hasActivityLog() {
		part.Get("/{record}/activity/{entry}/restore", handle((*resourcePages).previewRestore)).Name("activity.restore.show")
		route.Post("/{record}/activity/{entry}/restore", handle((*resourcePages).restoreValues)).Name("activity.restore.store")
	}
	route.Get("/{record}/edit", handle((*resourcePages).edit)).Name("edit")
	live.Patch("/{record}", handle((*resourcePages).update)).Name("update")
	live.Post("/{record}/actions/{action}", handle((*resourcePages).action)).Name("actions")
	part.Post("/{record}/actions/{action}/form-state", modalState(handle((*resourcePages).action))).Name("actions.form-state")
	part.Get("/{record}/actions/{action}/fields/{field}/options", modalOptions(handle((*resourcePages).action))).Name("actions.fields.options")
	optionFormRoutes(route, "/{record}/actions/{action}/fields/{field}", modalOptionForm(handle((*resourcePages).action)), "actions.")
	// A record page's options have the shape of those of a modal that opens on no record, so they share a route. With a
	// fixed segment it would be as specific as a nested resource's /{parent}/{child}/fields/{field}/options.
	// Those of a filter's form and a modal's option form take that shape too.
	modal, filterForm := handle((*resourcePages).recordLessModal), handle((*resourcePages).filterFieldOptions)
	part.Where("fields", routing.In("fields")).Where("options", routing.In("options", optionFormSegment)).
		Get("/{record}/{page}/{fields}/{field}/{options}", func(r *web.Request) *web.Response {
			record, optionForm := r.PathValue("record"), r.PathValue("options") == optionFormSegment
			switch {
			case record == "actions" || record == "bulk-actions":
				return modal(r)
			case optionForm:
				return web.Abort(http.StatusNotFound)
			case record == "filters":
				r.SetPathValue("filter", r.PathValue("page"))
				return filterForm(r)
			}
			return pages.recordOptions(r)
		}).Name("fields.page-options")
	recordLess := route.Where("record", routing.In("actions", "bulk-actions")).Where("fields", routing.In("fields")).Where("options", routing.In(optionFormSegment))
	reading(recordLess).Get("/{record}/{page}/{fields}/{field}/{options}/{key}", modal).Name("actions.fields.record-less-option-form.edit")
	recordLess.Patch("/{record}/{page}/{fields}/{field}/{options}/{key}", modal).Name("actions.fields.record-less-option-form.update")
	if pages.resource.isNested() {
		// A fixed segment would make the link's route as specific as
		// /fields/{field}/options, so In keeps a parameter to it.
		route.Get("/{record}/{downloads}/{token}", handle((*resourcePages).actionDownload)).Name("action-downloads").Where("downloads", routing.In("action-downloads"))
	} else {
		live.Post("/", pages.store).Name("store")
		route.Get("/{record}", pages.show).Name("show")
		p.childRoutes(route, pages)
	}
	p.transferRoutes(route, pages)
	p.aiRecordRoutes(route, pages)
	p.discussionRoutes(route, pages)
	p.collaborationRoutes(route, pages)
	route.Prefix("/{record}/relations/{relation}").Name("relations.").Group(func(route *routing.Router) {
		part, live := reading(route), precognitive(route)
		live.Post("/", handle((*resourcePages).relationStore)).Name("store")
		part.Get("/{related}", handle((*resourcePages).relationEdit)).Name("edit")
		part.Get("/{related}/action-modal", handle((*resourcePages).relationModal)).Name("action-modal")
		live.Patch("/{related}", handle((*resourcePages).relationUpdate)).Name("update")
		part.Post("/form-state", handle((*resourcePages).relationFormState)).Name("form-state").Middleware(precognitionThrottle)
		live.Post("/{related}/actions/{action}", handle((*resourcePages).relationAction)).Name("actions")
		part.Post("/{related}/actions/{action}/form-state", modalState(handle((*resourcePages).relationAction))).Name("actions.form-state")
		live.Post("/bulk-actions/{action}", handle((*resourcePages).relationBulkAction)).Name("bulk-actions")
		// As specific as a row's action otherwise, so the option form of the manager's own form posts here too.
		route.Where("bulk", routing.In("bulk-actions", "fields")).Where("form", routing.In(formStateSegment, optionFormSegment)).
			Post("/{bulk}/{action}/{form}", handle((*resourcePages).relationBulkStateOrOptionForm)).Name("bulk-actions.form-state")
		part.Get("/{related}/actions/{action}/fields/{field}/options", modalOptions(handle((*resourcePages).relationAction))).Name("actions.fields.options")
		part.Get("/bulk-actions/{action}/fields/{field}/options", modalOptions(handle((*resourcePages).relationBulkAction))).Name("bulk-actions.fields.options")
		route.Post("/actions/{action}", handle((*resourcePages).relationLink)).Name("links")
		part.Get("/actions/{action}/fields/{field}/options", handle((*resourcePages).relationLinkOptions)).Name("links.options")
		part.Get("/actions/{action}/fields/{field}/table", handle((*resourcePages).relationLinkTable)).Name("links.table")
		part.Get("/fields/{field}/options", handle((*resourcePages).relationFieldOptions)).Name("fields.options")
		part.Get("/filters/{filter}/options", handle((*resourcePages).relationFilterOptions)).Name("filters.options")
		part.Get("/filters/{filter}/fields/{field}/options", handle((*resourcePages).relationFilterFieldOptions)).Name("filters.fields.options")
		part.Get("/fields/{field}/table", handle((*resourcePages).relationFieldTable)).Name("fields.table")
		part.Get("/fields/{field}/option-form", handle((*resourcePages).relationOptionForm)).Name("fields.option-form.create")
		part.Get("/fields/{field}/option-form/{key}", handle((*resourcePages).relationOptionForm)).Name("fields.option-form.edit")
		route.Patch("/fields/{field}/option-form/{key}", handle((*resourcePages).relationOptionForm)).Name("fields.option-form.update")
		rowModal, bulkModal := modalOptionForm(handle((*resourcePages).relationAction)), modalOptionForm(handle((*resourcePages).relationBulkAction))
		optionFormRoutes(route, "/{related}/actions/{action}/fields/{field}", rowModal, "actions.")
		bulkForm := "/bulk-actions/{action}/fields/{field}/option-form"
		part.Get(bulkForm, bulkModal).Name("bulk-actions.fields.option-form.create")
		route.Post(bulkForm, bulkModal).Name("bulk-actions.fields.option-form.store")
		route.Patch(bulkForm+"/{key}", bulkModal).Name("bulk-actions.fields.option-form.update")
		// As specific as a row's create form otherwise.
		part.Where("bulk", routing.In("bulk-actions")).Where("fields", routing.In("fields")).Where("form", routing.In(optionFormSegment)).
			Get("/{bulk}/{action}/{fields}/{field}/{form}/{key}", bulkModal).Name("bulk-actions.fields.option-form.edit")
		p.relationTransferRoutes(route, pages)
	})
}

// The option form of the select at path, a field of an action's modal, under name's routes.
func optionFormRoutes(route *routing.Router, path string, handler web.Handler, name string) {
	path, name = path+"/"+optionFormSegment, name+"fields.option-form."
	reading(route).Get(path, handler).Name(name + "create")
	route.Post(path, handler).Name(name + "store")
	reading(route).Get(path+"/{key}", handler).Name(name + "edit")
	route.Patch(path+"/{key}", handler).Name(name + "update")
}

// These share the shape of {record}/{page} routes of nested resources.
func (p *panel) childRoutes(route *routing.Router, pages *resourcePages) {
	children := p.nestedUnder(pages.resource)
	slugs := make([]string, len(children))
	for i, child := range children {
		slugs[i] = child.Labels().Slug
	}
	segments := slugs
	if p.discusses(pages.resource) {
		segments = append([]string{discussionSegment}, slugs...)
	}
	route.Get("/{record}/{downloads}/{token}", func(r *web.Request) *web.Response {
		switch r.PathValue("downloads") {
		case "action-downloads":
			return pages.actionDownload(r)
		case discussionSegment:
			return p.discussionChild(r, pages, r.PathValue("token"))
		}
		return p.asChild(r, pages, r.PathValue("downloads"), r.PathValue("token"), (*resourcePages).show)
	}).Name("action-downloads")
	if len(segments) > 0 {
		precognitive(route).Post("/{record}/{child}", func(r *web.Request) *web.Response {
			if r.PathValue("child") == discussionSegment {
				return p.discussionChild(r, pages, "")
			}
			return p.asChild(r, pages, r.PathValue("child"), "", (*resourcePages).store)
		}).Where("child", routing.In(segments...))
	}
}

func (p *panel) asChild(r *web.Request, pages *resourcePages, slug, key string, handler func(*resourcePages, *web.Request) *web.Response) *web.Response {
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

func (p *panel) customPageRoutes(route *routing.Router) {
	for _, page := range p.customPages {
		page.routes(p, route)
	}
}

func (p *panel) routeName(slug, verb string) string {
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
