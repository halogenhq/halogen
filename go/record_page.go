package halogen

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// RecordPage is a page of a resource's record beside its View and edit
// pages, such as a staff member's contact details: a form over the data D,
// which MountFunc fills from the record of the model M and SubmitFunc
// takes, at {resource}/{record}/{slug}. The record's sub-navigation lists
// it, which registers it:
//
//	contact := halogen.NewRecordPage[ContactDetails, models.User, models.User]("Contact details").
//		Form(func(c *ContactDetails) *form.Form { return form.New(form.NewTextInput(&c.Phone)) }).
//		MountFunc(loadContactDetails).
//		SubmitFunc(saveContactDetails)
//	staff.RecordSubNavigation(halogen.NewSubNavigation[models.User, models.User]().View().Edit().Page(contact))
//
// The page opens to the users whom the resource's policy lets view the
// record, and its form submits for those whom it lets update it, unless
// SubmitFor names another ability.
type RecordPage[D, M any, U auth.Authenticatable] struct {
	page         *Page[D, U]
	label        string
	mount        func(ctx context.Context, user *U, record *M) (*D, error)
	submit       func(ctx context.Context, user *U, record *M, data D) (*Notification, error)
	submitAccess func(record *M) auth.Ability[U]
}

// recordOnPage is the record whose page a request shows, on its context.
type recordOnPage struct{}

// NewRecordPage returns the record page titled title, at the slug that the
// naming rule gives the title.
func NewRecordPage[D, M any, U auth.Authenticatable](title string) *RecordPage[D, M, U] {
	rp := &RecordPage[D, M, U]{}
	rp.page = NewPage[D, U](title, func() auth.Ability[U] {
		return func(context.Context, *U) error { return nil }
	})
	return rp
}

// Slug serves the page at slug under the record, in place of its title's.
func (rp *RecordPage[D, M, U]) Slug(slug string) *RecordPage[D, M, U] {
	rp.page.Slug(slug)

	return rp
}

// NavigationLabel sets the text of the page's item in the record's
// sub-navigation, in place of its title.
func (rp *RecordPage[D, M, U]) NavigationLabel(label string) *RecordPage[D, M, U] {
	rp.label = label

	return rp
}

// NavigationIcon sets the icon of the page's item in the record's
// sub-navigation.
func (rp *RecordPage[D, M, U]) NavigationIcon(icon schema.Icon) *RecordPage[D, M, U] {
	rp.page.NavigationIcon(icon)

	return rp
}

// MaxContentWidth sets the width that the page's content takes at most.
func (rp *RecordPage[D, M, U]) MaxContentWidth(width schema.Width) *RecordPage[D, M, U] {
	rp.page.MaxContentWidth(width)

	return rp
}

// SubmitLabel sets the text of the form's submit button.
func (rp *RecordPage[D, M, U]) SubmitLabel(label string) *RecordPage[D, M, U] {
	rp.page.SubmitLabel(label)

	return rp
}

// Form sets the page's form, over a probe of D.
func (rp *RecordPage[D, M, U]) Form[F FormSchema](build func(p *D) F) *RecordPage[D, M, U] {
	rp.page.Form(build)

	return rp
}

// MountFunc fills the form with the data that mount reads of the record for
// the user, or starts it from its fields' defaults when mount returns nil.
func (rp *RecordPage[D, M, U]) MountFunc(mount func(ctx context.Context, user *U, record *M) (*D, error)) *RecordPage[D, M, U] {
	rp.mount = mount
	rp.page.MountFunc(func(ctx context.Context, user *U) (*D, error) {
		return rp.mount(ctx, user, recordOf[M](ctx))
	})

	return rp
}

// SubmitFunc takes the form's validated data for the record, and returns
// the toast to show, or nil for the panel's "Saved.". A page without one
// shows its form read-only.
func (rp *RecordPage[D, M, U]) SubmitFunc(submit func(ctx context.Context, user *U, record *M, data D) (*Notification, error)) *RecordPage[D, M, U] {
	rp.submit = submit
	rp.page.SubmitFunc(func(ctx context.Context, user *U, data D) (*Notification, error) {
		return rp.submit(ctx, user, recordOf[M](ctx), data)
	})
	rp.page.SubmitFor(func() auth.Ability[U] {
		return func(ctx context.Context, user *U) error {
			record := recordOf[M](ctx)
			if rp.submitAccess != nil {
				return rp.submitAccess(record)(ctx, user)
			}
			return ctx.Value(recordFrameKey{}).(recordFrame).resource.Authorize(ctx, schema.RecordAbilityUpdate, record)
		}
	})

	return rp
}

// SubmitFor lets the users whom ability allows on the record submit the
// form, in place of the resource's policy's Update.
func (rp *RecordPage[D, M, U]) SubmitFor(ability func(record *M) auth.Ability[U]) *RecordPage[D, M, U] {
	rp.submitAccess = ability

	return rp
}

// recordOf returns the record of the page that ctx's request shows.
func recordOf[M any](ctx context.Context) *M {
	record, _ := ctx.Value(recordOnPage{}).(*M)

	return record
}

// anyRecordPage is a record page of the model M's resource for the users
// of type U.
type anyRecordPage[U auth.Authenticatable] interface {
	pageSlug() string
	recordForm() recordForm
	pageTitle() string
	pageIcon() schema.Icon
	navigationLabel() string
	bootFor() error
	showOn(p *Panel[U], r *web.Request, record any) *web.Response
	updateOn(p *Panel[U], r *web.Request, record any) *web.Response
}

func (rp *RecordPage[D, M, U]) pageSlug() string      { return rp.page.slug }
func (rp *RecordPage[D, M, U]) pageTitle() string     { return rp.page.title }
func (rp *RecordPage[D, M, U]) pageIcon() schema.Icon { return rp.page.navigation.icon }
func (rp *RecordPage[D, M, U]) navigationLabel() string {
	return cmp.Or(rp.label, rp.page.title)
}

func (rp *RecordPage[D, M, U]) bootFor() error {
	var problems []error
	if slices.Contains(nestedSlugs, rp.page.slug) {
		problems = append(problems, fmt.Errorf("its record page %q has the slug %s, which a record's own path takes: give it another with Slug", rp.page.title, rp.page.slug))
	}
	if err := rp.page.boot(); err != nil {
		problems = append(problems, err)
	}

	return errors.Join(problems...)
}

// showOn renders the page of record.
func (rp *RecordPage[D, M, U]) showOn(p *Panel[U], r *web.Request, record any) *web.Response {
	return rp.page.show(p, onRecord(r, record))
}

// updateOn submits the page's form for record.
func (rp *RecordPage[D, M, U]) updateOn(p *Panel[U], r *web.Request, record any) *web.Response {
	if rp.submit == nil {
		return web.Abort(404)
	}
	return rp.page.update(p, onRecord(r, record))
}

// onRecord returns r with record as the record of the page it shows.
func onRecord(r *web.Request, record any) *web.Request {
	return r.WithContext(context.WithValue(r.Context(), recordOnPage{}, record))
}

// recordFrame is what a record page's request knows of its record: the
// pages that the record's path leads to and where the page sits.
type recordFrame struct {
	resource    AnyResource
	path        string
	title       string
	breadcrumbs []schema.Breadcrumb
	items       []schema.SubNavigationItem
	badges      inertia.Props
}

// recordFrameKey keeps a record page's frame on its request's context.
type recordFrameKey struct{}

// recordPage answers the record page at slug of the record whose route key
// is record, GET or PATCH with update: a 404 for no such page or a record
// outside the resource's scope, and a 403 for a user whom the resource's
// policy doesn't let view it.
func (pg *resourcePages[U]) recordPage(r *web.Request, record, slug string, update bool) *web.Response {
	if manager := pg.relationPage(slug); manager != nil && !update {
		return pg.relatedPage(r, manager, record)
	}
	page := pg.recordPageAt(slug)
	if page == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	found, err := pg.resource.Find(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.resource.Authorize(r, schema.RecordAbilityView, found); err != nil {
		return web.Fail(err)
	}
	frame, err := pg.recordFrame(r, found, record, slug, page.pageTitle())
	if err != nil {
		return web.Fail(err)
	}
	r = r.WithContext(context.WithValue(r.Context(), recordFrameKey{}, frame))
	if update {
		return page.updateOn(pg.panel, r, found)
	}

	return page.showOn(pg.panel, r, found)
}

// recordPageAt returns the resource's record page at slug, or nil.
func (pg *resourcePages[U]) recordPageAt(slug string) anyRecordPage[U] {
	for _, page := range pg.recordPages() {
		if page.pageSlug() == slug {
			return page
		}
	}

	return nil
}

// recordFrame returns the frame of record's page at active, titled title,
// whose route key is key: its path, its breadcrumbs, the resource's list,
// the record and the page's own, and the record's sub-navigation.
func (pg *resourcePages[U]) recordFrame(r *web.Request, record any, key, active, title string) (recordFrame, error) {
	base := pg.panel.base(r)
	declared, err := pg.resource.Declared(r)
	if err != nil {
		return recordFrame{}, err
	}
	labels := pg.resource.Labels()
	path := labels.Slug + "/" + url.PathEscape(key)
	crumbs := slices.Clone(declared.Breadcrumbs)
	if c := clusterOf(pg.resource); c != nil {
		crumbs = append([]schema.Breadcrumb{c.crumb(base)}, crumbs...)
	}
	crumbs = append(crumbs, schema.Breadcrumb{Title: labels.NavigationLabel, URL: new(base + "/" + labels.Slug)})
	recordTitle, err := titleOf(pg.resource, record)
	if err != nil {
		return recordFrame{}, err
	}
	if recordTitle != "" {
		crumbs = append(crumbs, schema.Breadcrumb{Title: recordTitle, URL: new(base + "/" + path)})
	}
	crumbs = append(crumbs, schema.Breadcrumb{Title: title})
	badges := inertia.Props{}
	items, err := pg.recordNavigation(r, record, key, active, badges)
	if err != nil {
		return recordFrame{}, err
	}

	return recordFrame{resource: pg.resource, path: path + "/" + active, title: title, breadcrumbs: crumbs, items: items, badges: badges}, nil
}

// titleOf returns record's title, as its resource's record title attribute
// gives it, or "".
func titleOf(resource AnyResource, record any) (string, error) {
	if titled, ok := resource.(interface {
		recordTitle(record any) (string, error)
	}); ok {
		return titled.recordTitle(record)
	}

	return "", nil
}

// recordPageRoutes registers GET and PATCH {record}/{page}, the record pages
// of pages' resource, and the download of an export's file, at
// {exports}/{file}, which shares their shape: exports.show, when download
// serves one.
func (p *Panel[U]) recordPageRoutes(route *routing.Router, pages *resourcePages[U], download web.Handler) {
	if len(pages.recordPages()) == 0 && pages.relationPage("") == nil {
		if download != nil {
			route.Get("/{exports}/{file}", download).Name(exportsRoute+".show").Where("exports", routing.In("exports"))
		}
		return
	}
	route.Get("/{exports}/{file}", func(r *web.Request) *web.Response {
		if download != nil && r.PathValue("exports") == "exports" {
			return download(r)
		}
		bound, err := pages.resolve(r)
		if err != nil {
			return web.Fail(err)
		}
		return bound.recordPage(r, r.PathValue("exports"), r.PathValue("file"), false)
	}).Name(exportsRoute + ".show")
	// Keep relation export downloads more specific than a page's field options.
	route.Get("/{record}/{page}/{fields}/{field}/{options}", pages.recordOptions).Where("fields", routing.In("fields")).Where("options", routing.In("options"))
	route.Patch("/{record}/{page}", func(r *web.Request) *web.Response {
		bound, err := pages.resolve(r)
		if err != nil {
			return web.Fail(err)
		}
		return bound.recordPage(r, r.PathValue("record"), r.PathValue("page"), true)
	}).Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

// recordPages returns the record pages of the resource's sub-navigation.
func (pg *resourcePages[U]) recordPages() []anyRecordPage[U] {
	if navigated, ok := pg.resource.(interface{ recordPages() []anyRecordPage[U] }); ok {
		return navigated.recordPages()
	}

	return nil
}
