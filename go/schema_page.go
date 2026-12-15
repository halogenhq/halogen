package halogen

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Page is a schema page of the panel, such as its settings or the user's
// profile: a form over the data D, which MountFunc fills and SubmitFunc
// takes, under an ability of the users of type U.
//
//	halogen.NewPage[forms.Settings, models.User]("Settings", policies.ViewSettings).
//		Form(func(s *forms.Settings) *form.Form {
//			return form.New(form.NewTextInput(&s.SiteName).Required())
//		}).
//		MountFunc(loadSettings).
//		SubmitFunc(saveSettings).
//		SubmitFor(policies.UpdateSettings)
type Page[D any, U auth.Authenticatable] struct {
	title           string
	titleLabel      *i18n.Label
	slug            string
	in              *Cluster
	subheading      string
	submitLabel     string
	submitLabelKey  *i18n.Label
	subheadingKey   *i18n.Label
	maxContentWidth schema.Width
	abilityName     string
	access          func() auth.Ability[U]
	submitAccess    func() auth.Ability[U]
	navigation      pageNavigation
	form            func(probe *bind.Probe, p *D) (bind.Form, error)
	mount           func(ctx context.Context, user *U) (*D, error)
	submit          func(ctx context.Context, user *U, data D) (*Notification, error)
	redirect        func(ctx context.Context, user *U, data D) (string, error)
	subscription    *bool
	heading         func(ctx context.Context, user *U, data *D) string
	// versions keeps a record page's form to its record's version.
	versions        *pageVersions
	subheadingFunc  func(user *U, data *D) string
	submitLabelFunc func(user *U, data *D) string
	headerActions   []action.Item
	widgets         [2][]WidgetItem
	discussions     bool
	moderators      func() auth.Ability[U]
	badge           func(ctx context.Context, user *U) (*schema.NavigationBadge, error)

	booted       bool
	bootErr      error
	declared     schema.Form
	inputs       []bind.Input
	entries      []bind.Entry
	adjustments  []bind.Adjustment
	boundHeader  []bind.ActionItem
	formActions  []bind.FormAction
	boundWidgets [2][]bind.Widget
	tableProblem error
	table        func(*web.Request) (schema.TableWidgetData, error)
}

// pageNavigation is where the sidebar shows a page's item, and its label
// when it isn't the page's title.
type pageNavigation struct {
	icon    schema.Icon
	group   i18n.Label
	sort    *int64
	without bool
	label   func(ctx context.Context) string
}

// NewPage returns a schema page titled title, words or a catalog's label,
// which reads in the request's locale, at the slug that the naming rule
// gives the title's words, which the users whom access allows open.
func NewPage[D any, U auth.Authenticatable, T i18n.Words](title T, access func() auth.Ability[U]) *Page[D, U] {
	words, label := i18n.WordsOf(title)

	return &Page[D, U]{title: words, titleLabel: label, slug: names.Kebab(words), access: access}
}

// Slug serves the page at slug under the panel, in place of its title's.
func (pg *Page[D, U]) Slug(slug string) *Page[D, U] {
	pg.slug = slug

	return pg
}

// Cluster puts the page in c, under its path, as website/settings, with
// c's sub-navigation and breadcrumbs, in place of its own item in the
// sidebar.
func (pg *Page[D, U]) Cluster(c *Cluster) *Page[D, U] {
	pg.in = c

	return pg
}

// Subheading sets the line under the page's heading: words, or a catalog's
// label, which reads in the request's locale.
func (pg *Page[D, U]) Subheading[T i18n.Words](subheading T) *Page[D, U] {
	pg.subheading, pg.subheadingKey = i18n.WordsOf(subheading)

	return pg
}

// SubmitLabel sets the label of the form's submit button, which says what
// submitting does: "Save changes" unless set. It takes words, or a
// catalog's label, which reads in the request's locale.
func (pg *Page[D, U]) SubmitLabel[T i18n.Words](label T) *Page[D, U] {
	pg.submitLabel, pg.submitLabelKey = i18n.WordsOf(label)

	return pg
}

// MaxContentWidth sets how wide the page's content is at most, in place of
// the panel's.
func (pg *Page[D, U]) MaxContentWidth(width schema.Width) *Page[D, U] {
	pg.maxContentWidth = width

	return pg
}

// NavigationIcon sets the icon of the page's item in the sidebar.
func (pg *Page[D, U]) NavigationIcon(icon schema.Icon) *Page[D, U] {
	pg.navigation.icon = icon

	return pg
}

// NavigationGroup puts the page's item in the sidebar's group labeled
// label: words, or a catalog's label, matched by its key.
func (pg *Page[D, U]) NavigationGroup[T i18n.Words](label T) *Page[D, U] {
	pg.navigation.group = i18n.LabelOf(label)

	return pg
}

// NavigationSort places the page's item among its group's: the items with
// a sort come first, lowest first.
func (pg *Page[D, U]) NavigationSort(sort int) *Page[D, U] {
	pg.navigation.sort = new(int64(sort))

	return pg
}

// NavigationLabel sets the label of the page's item in the sidebar, its
// title unless set: words, or a catalog's label, which reads in the
// request's locale.
func (pg *Page[D, U]) NavigationLabel[T i18n.Words](label T) *Page[D, U] {
	pg.navigation.label = i18n.LabelOf(label).Message

	return pg
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the page's item, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (pg *Page[D, U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Page[D, U] {
	pg.badge = badge

	return pg
}

// navigationBadge returns the function that reads the badge of the page's
// item for the user on ctx, nil when it has none.
func (pg *Page[D, U]) navigationBadge() func(ctx context.Context) (*schema.NavigationBadge, error) {
	if pg.badge == nil || pg.navigation.without {
		return nil
	}

	return func(ctx context.Context) (*schema.NavigationBadge, error) {
		if allowed, err := isAllowed(pg.allows(ctx)); err != nil || !allowed {
			return nil, err
		}
		return pg.badge(ctx, auth.User[U](ctx))
	}
}

// WithoutNavigation leaves the page's item out of the sidebar.
func (pg *Page[D, U]) WithoutNavigation() *Page[D, U] {
	pg.navigation.without = true

	return pg
}

// Form sets the page's form, which build returns over p, a probe of the
// data whose fields its components point to.
func (pg *Page[D, U]) Form[F FormSchema](build func(p *D) F) *Page[D, U] {
	pg.form = func(probe *bind.Probe, p *D) (bind.Form, error) { return build(p).BindForm(probe) }

	return pg
}

// MountFunc fills the form with the data that mount returns for the user,
// which the page then edits; nil leaves the form to its fields' defaults.
func (pg *Page[D, U]) MountFunc(mount func(ctx context.Context, user *U) (*D, error)) *Page[D, U] {
	pg.mount = mount

	return pg
}

// SubmitFunc makes the page submit its form to submit, with the data that
// the fields' rules validated, which returns the toast that the page then
// shows, or nil for the panel's "Saved.". A page without one shows its
// form read-only.
func (pg *Page[D, U]) SubmitFunc(submit func(ctx context.Context, user *U, data D) (*Notification, error)) *Page[D, U] {
	pg.submit = submit

	return pg
}

// SubmitFor lets only the users whom ability allows submit the form; the
// others see it read-only, under the denial's message.
func (pg *Page[D, U]) SubmitFor(ability func() auth.Ability[U]) *Page[D, U] {
	pg.submitAccess = ability

	return pg
}

// badgedPage is a schema page whose item may show a badge.
type badgedPage interface {
	navigationBadge() func(ctx context.Context) (*schema.NavigationBadge, error)
}

// PanelPage is a page that a panel registers beside its resources, such as
// a *Page.
type PanelPage[U auth.Authenticatable] interface {
	pageSlug() string
	pageTitle(ctx context.Context) string
	pageIcon() schema.Icon
	boot() error
	allows(ctx context.Context) error
	navigationPage
	routes(p *Panel[U], route *routing.Router)
	uploadField(ctx context.Context, path string) (bind.Input, error)
}

func (pg *Page[D, U]) pageSlug() string { return pg.path() }

// path returns the page's path under the panel: its slug, under its
// cluster's.
func (pg *Page[D, U]) path() string {
	if pg.in != nil {
		return pg.in.path(pg.slug)
	}

	return pg.slug
}

func (pg *Page[D, U]) cluster() *Cluster { return pg.in }

func (pg *Page[D, U]) uploadInputs() []bind.Input {
	return append(slices.Clone(pg.inputs), modalInputs(pg.boundHeader)...)
}

// pageTitle returns the page's title in the locale of ctx.
func (pg *Page[D, U]) pageTitle(ctx context.Context) string {
	if pg.titleLabel != nil {
		return pg.titleLabel.Message(ctx)
	}

	return pg.title
}

func (pg *Page[D, U]) pageIcon() schema.Icon { return pg.navigation.icon }

func (pg *Page[D, U]) sidebarPlace() (name string, group i18n.Label) {
	return "the " + pg.path() + " page", pg.navigation.group
}

// boot resolves the page's form over its data, once.
func (pg *Page[D, U]) boot() error {
	if pg.booted {
		return pg.bootErr
	}
	pg.booted = true
	var problems []error
	if pg.title == "" {
		problems = append(problems, errors.New("halogen: a schema page has no title: give NewPage one"))
	}
	if !names.IsKebab(pg.slug) {
		problems = append(problems, fmt.Errorf("halogen: the %q page's slug %q isn't in kebab case: set one with Slug, such as %q", pg.title, pg.slug, names.Kebab(pg.slug)))
	}
	if pg.access == nil {
		problems = append(problems, fmt.Errorf("halogen: the %s page has no access ability: give NewPage the ability that lets a user open it", pg.slug))
	}
	var bound bind.Form
	if pg.form != nil {
		probe, p := bind.NewProbe[D]()
		var err error
		if bound, err = pg.form(probe, p); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s page's form: %w", pg.slug, err))
		}
		pg.declared, pg.inputs, pg.adjustments, pg.entries = bound.Schema, bound.Inputs, bound.Adjustments, bound.Entries
	}
	if pg.tableProblem != nil {
		problems = append(problems, fmt.Errorf("the %s page table: %w", pg.slug, pg.tableProblem))
	}
	problems = append(problems, pg.bootParts(bound)...)
	pg.bootErr = errors.Join(problems...)

	return pg.bootErr
}

// allows returns nil when the user on ctx may open the page.
func (pg *Page[D, U]) allows(ctx context.Context) error {
	return authorizeWith(ctx, grantedWith(ctx, pg.ability(), pg.access))
}

// submitDenial returns the message of the denial that keeps the user on ctx
// from submitting the form, or nil when they may.
func (pg *Page[D, U]) submitDenial(ctx context.Context) (*string, error) {
	err := authorizeWith(ctx, pg.submitAccess)
	if denial, ok := errors.AsType[*auth.Denial](err); ok {
		return new(denial.Error()), nil
	}

	return nil, err
}

// navigationEntry returns the page's item in the sidebar under base, unless
// the page leaves the sidebar or the user on ctx may not open it.
func (pg *Page[D, U]) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
	if pg.navigation.without {
		return navigationEntry{}, false, nil
	}
	allowed, err := isAllowed(pg.allows(ctx))
	if err != nil || !allowed {
		return navigationEntry{}, false, err
	}
	url := base + "/" + pg.path()
	label := pg.pageTitle(ctx)
	if pg.navigation.label != nil {
		label = pg.navigation.label(ctx)
	}

	return navigationEntry{group: pg.navigation.group, item: schema.NavigationItem{
		Label:         label,
		URL:           url,
		ActivePattern: url + "*",
		Icon:          pg.navigation.icon,
		Sort:          pg.navigation.sort,
	}}, true, nil
}

// routes registers the page at its slug, halogen.<panel>.<slug>.show, its
// header actions' runs, halogen.<panel>.<slug>.actions, and with a submit,
// halogen.<panel>.<slug>.update, with its form's actions' runs and its live
// fields' changes, form-actions and form-state.
func (pg *Page[D, U]) routes(p *Panel[U], route *routing.Router) {
	path, name := "/"+pg.path(), dotted(pg.path())
	route.Get(path, func(r *web.Request) *web.Response { return pg.show(p, r) }).Name(name + ".show")
	if pg.submit != nil {
		route.Patch(path, func(r *web.Request) *web.Response { return pg.update(p, r) }).Name(name + ".update").
			Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
	}
	pg.partRoutes(p, route)
	p.pageDiscussionRoutes(route, pg)
}

// operation returns the operation of the page's form: a page that submits
// for the user edits the data that its mount gave, or creates it from its
// fields' defaults, and one that doesn't shows it read-only.
func (pg *Page[D, U]) operation(mounted, submits bool) schema.Operation {
	switch {
	case pg.submit == nil || !submits:
		return schema.OperationView
	case mounted:
		return schema.OperationEdit
	}

	return schema.OperationCreate
}

// mounted returns the data that the page's mount gives the user on ctx, or
// nil.
func (pg *Page[D, U]) mounted(ctx context.Context) (*D, error) {
	if pg.mount == nil {
		return nil, nil
	}

	return pg.mount(ctx, auth.User[U](ctx))
}

// show renders the page, GET {panel}/{slug}, under its access ability: its
// form as the user may see it, read-only under the submit's denial, and the
// data that its mount gives as the record, with only the form's fields other
// than passwords and without those hidden from the user.
func (pg *Page[D, U]) show(p *Panel[U], r *web.Request) *web.Response {
	if err := pg.allows(r); err != nil {
		return web.Fail(err)
	}
	data, err := pg.mounted(r)
	if err != nil {
		return web.Fail(err)
	}
	var denial *string
	if pg.submit != nil {
		if denial, err = pg.submitDenial(r); err != nil {
			return web.Fail(err)
		}
	}
	access, err := bind.ResolveAccess(r, pg.inputs)
	if err != nil {
		return web.Fail(err)
	}
	form, err := bind.Adjust(r, pg.adjustments, pg.declared)
	if err != nil {
		return web.Fail(err)
	}
	if form, err = bind.Defaults(r, pg.inputs, access.Form(form)); err != nil {
		return web.Fail(err)
	}
	page := schema.Page{
		Slug:         pg.path(),
		Title:        pg.pageTitle(r),
		Form:         form,
		SubmitDenial: denial,
	}
	if pg.submit != nil && denial == nil {
		page.Submit = new(true)
	}
	if pg.subheading != "" {
		page.Subheading = &pg.subheading
	}
	if pg.subheadingKey != nil {
		page.Subheading = new(pg.subheadingKey.Message(r.Context()))
	}
	if pg.submitLabel != "" {
		page.SubmitLabel = &pg.submitLabel
	}
	if pg.submitLabelKey != nil {
		page.SubmitLabel = new(pg.submitLabelKey.Message(r.Context()))
	}
	page.MaxContentWidth = pg.maxContentWidth
	props := pages.PagesShow{
		Page:      page,
		EntryURLs: map[string]string{},
		FileURLs:  schema.FileURLs{},
		IsProfile: p.profile == PanelPage[U](pg),
	}
	if err := p.profileFactors(r, &props); err != nil {
		return web.Fail(err)
	}
	if data != nil {
		record, err := pg.record(data, access)
		if err != nil {
			return web.Fail(err)
		}
		if err := pg.showEntries(r, data, record, props.EntryURLs, pg.operation(true, denial == nil)); err != nil {
			return web.Fail(err)
		}
		if props.FileURLs, err = upload.FileURLs(r, pg.inputs, record, true); err != nil {
			return web.Fail(err)
		}
		if pg.versions != nil && page.Submit != nil {
			version, err := pg.versions.version(r)
			if err != nil {
				return web.Fail(err)
			}
			if record["version"], err = json.Marshal(version); err != nil {
				return web.Fail(err)
			}
		}
		props.Record = schema.NewNullable(record)
	}
	widgets, err := pg.showParts(p, r, data, pg.operation(data != nil, denial == nil), &props)
	if err != nil {
		return web.Fail(err)
	}
	if frame, ok := r.Context().Value(recordFrameKey{}).(recordFrame); ok {
		props.Page.Slug, props.Breadcrumbs, props.SubNavigation, props.SubNavigationBadges = frame.path, frame.breadcrumbs, frame.items, frame.badges
	}
	if pg.in != nil {
		items, badges, err := p.clusterProps(r, pg.in, pg.path())
		if err != nil {
			return web.Fail(err)
		}
		props.SubNavigation, props.SubNavigationBadges = items, cmp.Or(badges, props.SubNavigationBadges)
		props.Breadcrumbs = []schema.Breadcrumb{pg.in.crumb(r, p.base(r)), {Title: props.Page.Title}}
	}
	if pg.table != nil {
		props.Table = inertia.Lazy(func(context.Context) (schema.TableWidgetData, error) { return pg.table(r) })
	}
	if props.Discussion, err = p.pageDiscussionProp(r, pg); err != nil {
		return web.Fail(err)
	}
	return pages.Render(props, widgets)
}

// record returns what the form shows of data: its fields other than
// passwords, as each formats its value, without those that access hides.
func (pg *Page[D, U]) record(data *D, access bind.Access) (schema.ResourceRecord, error) {
	all, err := wireRecord(data)
	if err != nil {
		return nil, err
	}
	var columns []string
	for _, input := range pg.inputs {
		if !input.Password {
			columns = append(columns, input.Field.Column)
		}
	}
	record := project(all, columns)
	for _, input := range pg.inputs {
		value, ok := record[input.Field.Column]
		if input.Format == nil || !ok {
			continue
		}
		formatted, err := input.Format(value)
		if err != nil {
			return nil, err
		}
		if formatted == nil {
			delete(record, input.Field.Column)
		} else {
			record[input.Field.Column] = formatted
		}
	}
	access.Hide(record)

	return record, nil
}

// showEntries adds the states of the form's entries that the user sees on
// the page of operation to record, and their URLs to urls, as a resource's
// form shows its entries beside its fields.
func (pg *Page[D, U]) showEntries(ctx context.Context, data *D, record schema.ResourceRecord, urls map[string]string, operation schema.Operation) error {
	hidden, err := hiddenEntries(ctx, pg.entries, data)
	if err != nil {
		return err
	}
	var shown []bind.Entry
	for _, entry := range pg.entries {
		if entry.Lazy == "" && !hidden[entry.Name] && !entry.IsHiddenOn(operation) {
			shown = append(shown, entry)
		}
	}
	if len(shown) == 0 {
		return nil
	}
	states, err := entryStates(ctx, data, shown)
	if err != nil {
		return err
	}
	maps.Copy(record, states.Values)
	maps.Copy(urls, states.URLs)

	return nil
}

// update submits the page's form, PATCH {panel}/{slug}, under its access
// ability and the submit's, whose denial is a 403 with its message, to its
// submit with the data that the fields' rules validated, in the panel's
// database transaction when it has one, then shows its toast, or the
// panel's "Saved.", and leads back to the page. A current password that ran
// out of guesses is a 429 with a toast that tells when to try again. A
// precognitive request validates the input and submits nothing.
func (pg *Page[D, U]) update(p *Panel[U], r *web.Request) *web.Response {
	if err := pg.allows(r); err != nil {
		return web.Fail(err)
	}
	if err := authorizeWith(r, pg.submitAccess); err != nil {
		return web.Fail(err)
	}
	data, err := pg.mounted(r)
	if err != nil {
		return web.Fail(err)
	}
	operation := pg.operation(data != nil, true)
	var input D
	var stored schema.ResourceRecord
	if data != nil {
		input = *data
		if stored, err = wireRecord(data); err != nil {
			return web.Fail(err)
		}
	}
	err = validate.Fill(r, "", pg.inputs, operation, &input)
	if _, ok := precognitionOf(r); ok {
		return prepared(r, err)
	}
	if err != nil {
		return web.Fail(err)
	}
	// A record page's save that carries the version that the page showed
	// compares it with its record's, locked until the save ends.
	sent, versioned := "", false
	if pg.versions != nil {
		if sent, versioned, err = sentVersion(r); err != nil {
			return web.Fail(err)
		}
	}
	body, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	if err := checkCurrentPasswords(r, pg.inputs, body); err != nil {
		return pg.failed(p, r, err)
	}
	var notification *Notification
	submit := func(r *web.Request) error {
		if versioned {
			var err error
			if r, err = pg.versions.lock(r, sent); err != nil {
				return err
			}
		}
		names := func(column string) (bind.Input, bool) { return upload.InputAt(pg.inputs, column, operation) }
		settled, _, err := upload.StoreForm(r, files.PageTarget(pagePath(r, pg.path())), pg.inputs, names, reflect.ValueOf(&input), stored)
		if err != nil {
			return err
		}
		// The submit may write the stored files before it fails.
		settled.Hold(r)
		notification, err = pg.submit(r, auth.User[U](r), input)
		return settled.Settle(r, err)
	}
	if p.databaseTransactions || versioned && pg.versions.inDatabase(r) {
		err = upload.InWriteTransaction(r, func(ctx context.Context) error { return submit(r.WithContext(ctx)) })
	} else {
		err = submit(r)
	}
	if conflict, ok := errors.AsType[*ConflictError](err); ok {
		inertia.Flash(r, "conflict", conflict.Conflict)
		return web.Back()
	}
	if err != nil {
		return pg.failed(p, r, err)
	}
	if PanelPage[U](pg) == p.profile {
		p.askVerificationLink(r)
	}
	if notification == nil {
		notification = NewNotification(p.trans(r, "resources.saved", nil)).Status(schema.StatusSuccess)
	}
	if err := notification.Send(r); err != nil {
		return web.Fail(err)
	}
	if pg.redirect != nil {
		url, err := pg.redirect(r, auth.User[U](r), input)
		if err != nil {
			return web.Fail(err)
		}
		return p.redirectAcross(url)
	}

	if frame, ok := r.Context().Value(recordFrameKey{}).(recordFrame); ok {
		return web.Redirect(p.base(r) + "/" + frame.path)
	}

	return web.RedirectRoute(p.routeName(pg.path(), "show"), routeParams(r)...)
}

// failed answers a submit that failed: invalid input as the framework's
// 422, a current password out of guesses as a 429 with a toast, and any
// other failure as the panel's, a danger toast back on the page.
func (pg *Page[D, U]) failed(p *Panel[U], r *web.Request, err error) *web.Response {
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		p.throttledToast(r, tooMany)
		return web.Fail(err)
	}
	if web.StatusOf(err) == http.StatusUnprocessableEntity {
		return web.Fail(err)
	}

	return p.failure(r, err)
}

// uploadField returns the file field at path of the page's form, which the
// user on ctx may open and submit: a 404 when path names none.
func (pg *Page[D, U]) uploadField(ctx context.Context, path string) (bind.Input, error) {
	if pg.submit == nil {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := pg.allows(ctx); err != nil {
		return bind.Input{}, err
	}
	if err := authorizeWith(ctx, pg.submitAccess); err != nil {
		return bind.Input{}, err
	}
	data, err := pg.mounted(ctx)
	if err != nil {
		return bind.Input{}, err
	}

	return upload.FieldAt(ctx, pg.inputs, path, pg.operation(data != nil, true))
}

// throttledToast sends the toast of a request over its limit, which tells
// when to try again.
func (p *Panel[U]) throttledToast(ctx context.Context, tooMany *rate.TooManyAttemptsError) {
	seconds := strconv.FormatInt(int64(max((tooMany.RetryAfter+time.Second-1)/time.Second, 1)), 10)
	NewNotification(p.trans(ctx, "actions.throttled.title", nil)).
		Body(p.trans(ctx, "actions.throttled.body", map[string]string{"seconds": seconds})).
		Status(schema.StatusDanger).
		send(ctx)
}

// Pages adds the schema pages, each at its slug under the panel, with an
// item in the sidebar unless it opts out.
func (p *Panel[U]) Pages(pages ...PanelPage[U]) *Panel[U] {
	p.pages = append(p.pages, pages...)

	return p
}

// Profile adds page as the user's profile, at its slug as Pages adds it,
// but first in the user menu, with its title and icon, or circle-user,
// in place of the sidebar. Below its form, the profile offers to change the
// user's password, which asks for the current one and logs the user out of
// their other sessions.
func (p *Panel[U]) Profile(page PanelPage[U]) *Panel[U] {
	p.checks.sets("Profile")
	p.profile = page

	return p.Pages(page)
}

// pageProblems returns what keeps the panel's pages from registering: their
// own problems, and a slug that another page, a resource or one of the
// panel's own paths takes.
func (p *Panel[U]) pageProblems() []error {
	var problems []error
	taken := p.accountSlugs()
	for _, resource := range p.resources {
		taken = append(taken, resource.Labels().Slug)
	}
	for _, page := range p.pages {
		if err := page.boot(); err != nil {
			problems = append(problems, err)
		}
		// The page that registers a tenant answers the panel's own path new.
		own := page == p.tenantOptions.registration && page.pageSlug() == "new"
		if !own && names.IsReserved(page.pageSlug()) || slices.Contains(taken, page.pageSlug()) {
			problems = append(problems, fmt.Errorf("halogen: the %s page's slug is taken by a resource, another page or the panel's own path: give it another with Slug", page.pageSlug()))
		}
		taken = append(taken, page.pageSlug())
	}

	return problems
}

// pageRoutes registers each page's routes under its slug.
func (p *Panel[U]) pageRoutes(route *routing.Router) {
	for _, page := range p.pages {
		page.routes(p, route)
	}
}

// pageBySlug returns the panel's page whose slug is slug, or nil.
func (p *Panel[U]) pageBySlug(slug string) PanelPage[U] {
	for _, page := range p.pages {
		if page.pageSlug() == slug {
			return page
		}
	}

	return nil
}

// profileItem returns the user menu's link to the profile under base, when
// the user on ctx may open it.
func (p *Panel[U]) profileItem(ctx context.Context, base string) (schema.MenuItem, bool, error) {
	if p.profile == nil {
		return schema.MenuItem{}, false, nil
	}
	allowed, err := isAllowed(p.profile.allows(ctx))
	if err != nil || !allowed {
		return schema.MenuItem{}, false, err
	}

	return schema.MenuItem{Label: p.profile.pageTitle(ctx), URL: new(base + "/" + p.profile.pageSlug()), Icon: cmp.Or(p.profile.pageIcon(), schema.IconCircleUser)}, true, nil
}

// sidebarPages returns the panel's pages but its profile, which leads the
// user menu instead, and the tenant's pages, which the tenant menu links.
func (p *Panel[U]) sidebarPages() []PanelPage[U] {
	return slices.DeleteFunc(slices.Clone(p.pages), func(page PanelPage[U]) bool { return page == p.profile || p.isTenantPage(page) })
}
