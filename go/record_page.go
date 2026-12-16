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
	"halogenhq.dev/halogen/internal/rows"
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
	page   *Page[D, U]
	engine *recordPage
}

// A record crosses it as an any that holds a *M.
type recordPage struct {
	*schemaPage
	label    string
	labelKey *i18n.Label
	// The abilities on the record: without one, its policy's View opens the page, and its Update submits the form.
	recordAccess, recordSubmitAccess func(ctx context.Context, record any) error
}

// NewRecordPage returns the record page titled title, words or a catalog's
// label, at the slug that the naming rule gives the title's words.
func NewRecordPage[D, M any, U auth.Authenticatable, T i18n.Words](title T) *RecordPage[D, M, U] {
	page := NewPage[D, U](title, func() auth.Ability[U] {
		return func(context.Context, *U) error { return nil }
	})
	engine := &recordPage{schemaPage: page.engine}
	page.engine.record = engine

	return &RecordPage[D, M, U]{page, engine}
}

// Slug serves the page at slug under the record, in place of its title's.
func (rp *RecordPage[D, M, U]) Slug(slug string) *RecordPage[D, M, U] {
	rp.page.Slug(slug)

	return rp
}

// NavigationLabel sets the text of the page's item in the record's
// sub-navigation, in place of its title: words, or a catalog's label.
func (rp *RecordPage[D, M, U]) NavigationLabel[T i18n.Words](label T) *RecordPage[D, M, U] {
	rp.engine.label, rp.engine.labelKey = i18n.WordsOf(label)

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

// SubmitLabel sets the text of the form's submit button: words, or a
// catalog's label.
func (rp *RecordPage[D, M, U]) SubmitLabel[T i18n.Words](label T) *RecordPage[D, M, U] {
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
	rp.page.MountFunc(func(ctx context.Context, user *U) (*D, error) {
		return mount(ctx, user, rows.As[M](recordOnPage(ctx)))
	})

	return rp
}

// SubmitFunc takes the form's validated data for the record, and returns
// the toast to show, or nil for the panel's "Saved.". A page without one
// shows its form read-only.
func (rp *RecordPage[D, M, U]) SubmitFunc(submit func(ctx context.Context, user *U, record *M, data D) (*Notification, error)) *RecordPage[D, M, U] {
	rp.page.SubmitFunc(func(ctx context.Context, user *U, data D) (*Notification, error) {
		return submit(ctx, user, rows.As[M](recordOnPage(ctx)), data)
	})
	rp.page.SubmitFor(func() auth.Ability[U] {
		return func(ctx context.Context, _ *U) error { return rp.engine.maySubmitOn(ctx, recordOnPage(ctx)) }
	})

	return rp
}

// SubmitFor lets the users whom ability allows on the record submit the
// form, in place of the resource's policy's Update.
func (rp *RecordPage[D, M, U]) SubmitFor(ability func(record *M) auth.Ability[U]) *RecordPage[D, M, U] {
	rp.engine.recordSubmitAccess = onHeldRecord(ability)

	return rp
}

// VisibleFor opens the page, and its item in the record's sub-navigation,
// only to the users whom ability allows on the record, beside the
// resource's policy's View, such as a staff member's contact details that
// their colleagues may view but not open.
func (rp *RecordPage[D, M, U]) VisibleFor(ability func(record *M) auth.Ability[U]) *RecordPage[D, M, U] {
	rp.engine.recordAccess = onHeldRecord(ability)
	rp.page.opensFor(func() auth.Ability[U] {
		return func(ctx context.Context, user *U) error { return ability(rows.As[M](recordOnPage(ctx)))(ctx, user) }
	})

	return rp
}

// HeadingFunc sets the page's heading for the user, the record and the data
// that the form shows, its title unless set, such as the record's name.
func (rp *RecordPage[D, M, U]) HeadingFunc(heading func(user *U, record *M, data *D) string) *RecordPage[D, M, U] {
	rp.engine.heading = func(ctx context.Context, data any) string {
		return heading(auth.User[U](ctx), rows.As[M](recordOnPage(ctx)), rows.As[D](data))
	}

	return rp
}

// The ability over the request's user and a record that the engine holds.
func onHeldRecord[M any, U auth.Authenticatable](ability func(record *M) auth.Ability[U]) func(ctx context.Context, record any) error {
	return func(ctx context.Context, record any) error {
		return ability(rows.As[M](record))(ctx, auth.User[U](ctx))
	}
}

func recordOnPage(ctx context.Context) any {
	return ctx.Value(bind.RecordOnPage{})
}

func (rp *recordPage) allowsOn(ctx context.Context, record any) (bool, error) {
	if rp.recordAccess == nil {
		return true, nil
	}

	return isAllowed(rp.recordAccess(ctx, record))
}

func (rp *recordPage) maySubmitOn(ctx context.Context, record any) error {
	if rp.recordSubmitAccess != nil {
		return rp.recordSubmitAccess(ctx, record)
	}

	return ctx.Value(recordFrameKey{}).(recordFrame).resource.authorize(ctx, schema.RecordAbilityUpdate, record)
}

func (rp *recordPage) navigationLabel(ctx context.Context) string {
	if rp.labelKey != nil {
		return rp.labelKey.Message(ctx)
	}

	return cmp.Or(rp.label, rp.pageTitle(ctx))
}

func (rp *recordPage) bootFor() error {
	var problems []error
	if names.IsRecordSegment(rp.slug) {
		problems = append(problems, fmt.Errorf("its record page %q has the slug %s, which a record's own path takes: give it another with Slug", rp.title, rp.slug))
	}
	if err := rp.boot(); err != nil {
		problems = append(problems, err)
	}

	return errors.Join(problems...)
}

func (rp *recordPage) showOn(p *panel, r *web.Request, record any) *web.Response {
	return rp.show(p, onRecord(r, record))
}

func (rp *recordPage) updateOn(p *panel, r *web.Request, record any) *web.Response {
	if rp.submit == nil {
		return web.Abort(404)
	}

	return rp.update(p, onRecord(r, record))
}

// A transaction holds the row's lock until the save ends, which a store has none of.
func isRecordInDatabase(ctx context.Context) bool {
	return !ctx.Value(recordFrameKey{}).(recordFrame).resource.isStored()
}

func (r *Resource[M, U]) isStored() bool {
	return r.records != nil
}

func recordVersionOn(ctx context.Context) (schema.RecordVersion, error) {
	frame := ctx.Value(recordFrameKey{}).(recordFrame)
	versioned, ok := frame.resource.(recordLocks)
	if !ok {
		return schema.RecordVersion{}, fmt.Errorf("halogen: the %s resource's records have no versions", frame.resource.Labels().Slug)
	}

	return versioned.recordVersion(ctx, recordOnPage(ctx))
}

func (rp *recordPage) lock(r *web.Request, sent string) (*web.Request, error) {
	frame := r.Context().Value(recordFrameKey{}).(recordFrame)
	versioned, ok := frame.resource.(recordLocks)
	if !ok {
		return r, nil
	}
	locked, err := versioned.lockRecord(r, recordOnPage(r))
	if err != nil {
		return nil, err
	}
	r = onRecord(r, locked)
	if err := frame.resource.authorize(r, schema.RecordAbilityView, locked); err != nil {
		return nil, err
	}
	if err := rp.allows(r); err != nil {
		return nil, err
	}
	if err := rp.maySubmit(r); err != nil {
		return nil, err
	}
	version, err := versioned.recordVersion(r, locked)
	if err != nil || version.String() == sent {
		return r, err
	}
	data, err := rp.mounted(r)
	if err != nil {
		return nil, err
	}
	theirs := schema.ResourceRecord{}
	if data != nil {
		access, err := bind.ResolveAccess(r, rp.inputs)
		if err != nil {
			return nil, err
		}
		if theirs, err = rp.recordOf(data, access); err != nil {
			return nil, err
		}
	}

	return nil, &ConflictError{Conflict: schema.Conflict{Theirs: theirs, Version: version}}
}

func onRecord(r *web.Request, record any) *web.Request {
	return r.WithContext(context.WithValue(r.Context(), bind.RecordOnPage{}, record))
}

type recordFrame struct {
	resource    anyResource
	path        string
	title       string
	breadcrumbs []schema.Breadcrumb
	items       []schema.SubNavigationItem
	badges      *inertia.Prop
}

type recordFrameKey struct{}

func (pg *resourcePages) recordPage(r *web.Request, record, slug string, update bool) *web.Response {
	if !update {
		pg = pg.reading()
	}
	if manager := pg.relationPage(slug); manager != nil && !update {
		return pg.relatedPage(r, manager, record)
	}
	page := pg.recordPageAt(slug)
	if page == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	found, err := pg.resource.find(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.authorize(r, schema.RecordAbilityView, found); err != nil {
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

func (pg *resourcePages) recordPageAt(slug string) *recordPage {
	for _, page := range pg.recordPages() {
		if page.slug == slug {
			return page
		}
	}

	return nil
}

func (pg *resourcePages) recordFrame(r *web.Request, record any, key, active, title string) (recordFrame, error) {
	base := pg.panel.base(r)
	labels := pg.resource.Labels().In(r)
	path := labels.Slug + "/" + url.PathEscape(key)
	crumbs := slices.Clone(pg.resource.declaration().schema.Breadcrumbs)
	if crumb := pg.clusterCrumb(r); crumb != nil {
		crumbs = append([]schema.Breadcrumb{*crumb}, crumbs...)
	}
	crumbs = append(crumbs, schema.Breadcrumb{Title: labels.NavigationLabel, URL: new(base + "/" + labels.Slug)})
	recordTitle, err := pg.resource.recordTitle(record)
	if err != nil {
		return recordFrame{}, err
	}
	if recordTitle != "" {
		crumbs = append(crumbs, schema.Breadcrumb{Title: recordTitle, URL: new(base + "/" + path)})
	}
	crumbs = append(crumbs, schema.Breadcrumb{Title: title})
	items, badges, err := pg.recordNavigation(r, record, key, active)
	if err != nil {
		return recordFrame{}, err
	}

	return recordFrame{resource: pg.resource, path: path + "/" + active, title: title, breadcrumbs: crumbs, items: items, badges: badges}, nil
}

// The download of an export's file, {exports}/{file}, shares the shape of {record}/{page}.
func (p *panel) recordPageRoutes(route *routing.Router, pages *resourcePages, download web.Handler) {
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
	reading(route).Get("/{record}/{page}/{fields}/{field}/{options}", pages.recordOptions).Where("fields", routing.In("fields")).Where("options", routing.In("options"))
	precognitive(route).Patch("/{record}/{page}", func(r *web.Request) *web.Response {
		bound, err := pages.resolve(r)
		if err != nil {
			return web.Fail(err)
		}
		return bound.recordPage(r, r.PathValue("record"), r.PathValue("page"), true)
	})
}

func (pg *resourcePages) recordPages() []*recordPage {
	return pg.resource.recordPages()
}
