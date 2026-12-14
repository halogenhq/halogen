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

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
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
// record, and whom its VisibleFor lets open it, and its form submits for
// those whom the policy lets update it, unless SubmitFor names another
// ability. Each save carries the record's version, so that it can't
// silently overwrite a save that came since, as an edit page's can't.
type RecordPage[D, M any, U auth.Authenticatable] struct {
	page         *Page[D, U]
	label        string
	labelKey     *i18n.Label
	mount        func(ctx context.Context, user *U, record *M) (*D, error)
	submit       func(ctx context.Context, user *U, record *M, data D) (*Notification, error)
	submitAccess func(record *M) auth.Ability[U]
	access       func(record *M) auth.Ability[U]
}

// NewRecordPage returns the record page titled title, words or a catalog's
// label, at the slug that the naming rule gives the title's words.
func NewRecordPage[D, M any, U auth.Authenticatable, T i18n.Words](title T) *RecordPage[D, M, U] {
	rp := &RecordPage[D, M, U]{}
	rp.page = NewPage[D, U](title, func() auth.Ability[U] {
		return func(context.Context, *U) error { return nil }
	})
	rp.page.versions = &pageVersions{version: recordVersionOf[M], lock: rp.lock, inDatabase: recordInDatabase}
	return rp
}

// Slug serves the page at slug under the record, in place of its title's.
func (rp *RecordPage[D, M, U]) Slug(slug string) *RecordPage[D, M, U] {
	rp.page.Slug(slug)

	return rp
}

// NavigationLabel sets the text of the page's item in the record's
// sub-navigation, in place of its title: words, or a catalog's label.
func (rp *RecordPage[D, M, U]) NavigationLabel[T i18n.Words](label T) *RecordPage[D, M, U] {
	rp.label, rp.labelKey = wordsOf(label)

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

// VisibleFor opens the page, and its item in the record's sub-navigation,
// only to the users whom ability allows on the record, beside the
// resource's policy's View, such as a staff member's contact details that
// their colleagues may view but not open.
func (rp *RecordPage[D, M, U]) VisibleFor(ability func(record *M) auth.Ability[U]) *RecordPage[D, M, U] {
	rp.access = ability
	rp.page.access = func() auth.Ability[U] {
		return func(ctx context.Context, user *U) error { return ability(recordOf[M](ctx))(ctx, user) }
	}

	return rp
}

// HeadingFunc sets the page's heading for the user, the record and the data
// that the form shows, its title unless set, such as the record's name.
func (rp *RecordPage[D, M, U]) HeadingFunc(heading func(user *U, record *M, data *D) string) *RecordPage[D, M, U] {
	rp.page.heading = func(ctx context.Context, user *U, data *D) string {
		return heading(user, recordOf[M](ctx), data)
	}

	return rp
}

// allowsOn reports whether the user on ctx may open the page on record, as
// its VisibleFor says.
func (rp *RecordPage[D, M, U]) allowsOn(ctx context.Context, record any) (bool, error) {
	if rp.access == nil {
		return true, nil
	}

	return isAllowed(rp.access(record.(*M))(ctx, auth.User[U](ctx)))
}

// recordOf returns the record of the page that ctx's request shows.
func recordOf[M any](ctx context.Context) *M {
	record, _ := ctx.Value(bind.RecordOnPage{}).(*M)

	return record
}

// anyRecordPage is a record page of the model M's resource for the users
// of type U.
type anyRecordPage[U auth.Authenticatable] interface {
	pageSlug() string
	recordForm() recordForm
	pageTitle(ctx context.Context) string
	pageIcon() schema.Icon
	navigationLabel(ctx context.Context) string
	bootFor() error
	allowsOn(ctx context.Context, record any) (bool, error)
	showOn(p *Panel[U], r *web.Request, record any) *web.Response
	updateOn(p *Panel[U], r *web.Request, record any) *web.Response
}

func (rp *RecordPage[D, M, U]) pageSlug() string                     { return rp.page.slug }
func (rp *RecordPage[D, M, U]) pageTitle(ctx context.Context) string { return rp.page.pageTitle(ctx) }
func (rp *RecordPage[D, M, U]) pageIcon() schema.Icon                { return rp.page.navigation.icon }
func (rp *RecordPage[D, M, U]) navigationLabel(ctx context.Context) string {
	if rp.labelKey != nil {
		return rp.labelKey.Message(ctx)
	}

	return cmp.Or(rp.label, rp.page.pageTitle(ctx))
}

func (rp *RecordPage[D, M, U]) bootFor() error {
	var problems []error
	if names.IsRecordSegment(rp.page.slug) {
		problems = append(problems, fmt.Errorf("its record page %q has the slug %s, which a record's own path takes: give it another with Slug", rp.page.title, rp.page.slug))
	}
	if err := rp.page.boot(); err != nil {
		problems = append(problems, err)
	}

	return errors.Join(problems...)
}

// showOn renders the page of record, whose version its form carries when
// the user may submit it.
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

// pageVersions is how a record page's form keeps to its record's version:
// version returns the version of the record on ctx, which the form carries,
// and lock reads it again for a save that sends the version sent, as
// RecordPage's lock does.
type pageVersions struct {
	version func(ctx context.Context) (schema.RecordVersion, error)
	lock    func(r *web.Request, sent string) (*web.Request, error)
	// inDatabase reports whether the record lives in the database, whose
	// transaction holds its row's lock until the save ends, rather than in
	// a store.
	inDatabase func(ctx context.Context) bool
}

// recordInDatabase reports whether the record of the record page that
// ctx's request shows lives in the database.
func recordInDatabase(ctx context.Context) bool {
	return !isStored(ctx.Value(recordFrameKey{}).(recordFrame).resource)
}

// isStored reports whether a store keeps resource's records.
func isStored(resource AnyResource) bool {
	stored, ok := resource.(interface{ isStored() bool })

	return ok && stored.isStored()
}

// isStored reports whether a store keeps the resource's records, in place
// of a model's table.
func (r *Resource[M, U]) isStored() bool {
	return r.records != nil
}

// recordVersionOf returns the version of the record of the record page that
// ctx's request shows.
func recordVersionOf[M any](ctx context.Context) (schema.RecordVersion, error) {
	frame := ctx.Value(recordFrameKey{}).(recordFrame)
	versioned, ok := frame.resource.(recordLocks)
	if !ok {
		return schema.RecordVersion{}, fmt.Errorf("halogen: the %s resource's records have no versions", frame.resource.Labels().Slug)
	}

	return versioned.recordVersion(ctx, recordOf[M](ctx))
}

// lock reads the page's record again with its row locked, as a save that
// came first left it, authorizes it again and compares its version with
// sent, the version that the page showed: a record that changed since is a
// *ConflictError with the form's current values, and r carries the record
// as it is otherwise.
func (rp *RecordPage[D, M, U]) lock(r *web.Request, sent string) (*web.Request, error) {
	frame := r.Context().Value(recordFrameKey{}).(recordFrame)
	versioned, ok := frame.resource.(recordLocks)
	if !ok {
		return r, nil
	}
	locked, err := versioned.lockRecord(r, recordOf[M](r))
	if err != nil {
		return nil, err
	}
	r = onRecord(r, locked)
	if err := frame.resource.Authorize(r, schema.RecordAbilityView, locked); err != nil {
		return nil, err
	}
	if err := rp.page.allows(r); err != nil {
		return nil, err
	}
	if err := authorizeWith(r, rp.page.submitAccess); err != nil {
		return nil, err
	}
	version, err := versioned.recordVersion(r, locked)
	if err != nil || version.String() == sent {
		return r, err
	}
	data, err := rp.page.mounted(r)
	if err != nil {
		return nil, err
	}
	theirs := schema.ResourceRecord{}
	if data != nil {
		access, err := bind.ResolveAccess(r, rp.page.inputs)
		if err != nil {
			return nil, err
		}
		if theirs, err = rp.page.record(data, access); err != nil {
			return nil, err
		}
	}

	return nil, &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
}

// onRecord returns r with record as the record of the page it shows.
func onRecord(r *web.Request, record any) *web.Request {
	return r.WithContext(context.WithValue(r.Context(), bind.RecordOnPage{}, record))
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
	frame, err := pg.recordFrame(r, found, record, slug, page.pageTitle(r))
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
	labels := pg.resource.Labels().In(r)
	path := labels.Slug + "/" + url.PathEscape(key)
	crumbs := slices.Clone(declared.Breadcrumbs)
	if c := clusterOf(pg.resource); c != nil {
		crumbs = append([]schema.Breadcrumb{c.crumb(r, base)}, crumbs...)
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
