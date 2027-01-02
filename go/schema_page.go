package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/itempasswords"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// Page is a schema page of the panel, such as its settings or the user's
// profile: a form over the data D, which MountFunc fills and SubmitFunc
// takes, under an ability of the users of type U.
//
//	halogen.NewPage[forms.Settings]("Settings", policies.ViewSettings).
//		Form(func(s *forms.Settings) *form.Form {
//			return form.New(form.NewTextInput(&s.SiteName).Required())
//		}).
//		MountFunc(loadSettings).
//		SubmitFunc(saveSettings).
//		SubmitFor(policies.UpdateSettings)
type Page[D any, U auth.Authenticatable] struct {
	pageMember
	engine *schemaPage
}

// A page's data crosses it as an any that holds a *D, nil for none.
type schemaPage struct {
	site            callsite.Site
	user            reflect.Type
	title           string
	titleLabel      *i18n.Label
	slug            string
	in              *Cluster
	subheading      string
	submitLabel     string
	submitLabelKey  *i18n.Label
	subheadingKey   *i18n.Label
	maxContentWidth schema.Width
	opens           *users.Named
	access          users.Check
	submitAccess    *users.Named
	navigation      pageNavigation
	form            func(submits bool) (bind.Form, error)
	// input returns a copy of data for a submit to fill, or empty data for nil.
	input   func(data any) any
	mount   func(ctx context.Context) (any, error)
	version func(ctx context.Context) (string, error)
	submit  func(ctx context.Context, data any) (*Notification, error)
	// stored is whether a Store gave mount, version and submit, and hooked
	// names the setters that the page called for them itself.
	stored       bool
	hooked       []string
	unlogged     bool
	redirect     func(ctx context.Context, data any) (string, error)
	subscription *bool
	// The record page that shows the page for a record, whose version its form keeps to.
	record          *recordPage
	heading         func(ctx context.Context, data any) string
	subheadingFunc  func(ctx context.Context, data any) string
	submitLabelFunc func(ctx context.Context, data any) string
	headerActions   []action.Item
	widgets         [2][]WidgetItem
	discussions     bool
	moderators      *users.Named
	badge           func(ctx context.Context) (*schema.NavigationBadge, error)

	booted       bool
	bootErr      error
	declared     schema.Form
	inputs       []bind.Input
	stepHooks    []bind.StepHook
	entries      []bind.Entry
	adjustments  []bind.Adjustment
	boundHeader  []bind.ActionItem
	formActions  []bind.FormAction
	boundWidgets [2][]bind.Widget
	table        *sourceTable
}

type pageNavigation struct {
	icon    schema.Icon
	active  schema.Icon
	parent  any
	group   i18n.Label
	sort    *int64
	without bool
	label   func(ctx context.Context) string
}

// NewPage returns a schema page titled title, at the slug that the naming
// rule gives its words, which the users whom access allows open.
func NewPage[D any, U auth.Authenticatable, T i18n.Words, A ~func() auth.Ability[U]](title T, access A) *Page[D, U] {
	words, label := messages.WordsOf(title)

	engine := &schemaPage{
		site: callsite.Here(),
		user: reflect.TypeFor[U](), title: words, titleLabel: label, slug: names.Kebab(words),
		input: func(data any) any {
			input := new(D)
			if data != nil {
				*input = *rows.As[D](data)
			}

			return input
		},
	}
	page := &Page[D, U]{pageMemberOf(engine), engine}
	if access != nil {
		page.opensFor(users.NamedOf(access))
	}

	return page
}

func (pg *Page[D, U]) opensFor(opens *users.Named) {
	engine := pg.engine
	engine.opens = opens
	engine.access = func(ctx context.Context) error {
		user := users.Held(auth.User[U](ctx))
		if user == nil {
			return auth.Allow(false)
		}

		return decidedOnce(ctx, engine, user, "authorize", func() error { return engine.opens.Check(ctx) })
	}
}

// AccessAbility names the page's access in the panel's abilities and its
// AuthorizeFunc hooks, in place of the name that its ability declares, such
// as HealthPolicy::view for a plain function.
func (pg *Page[D, U]) AccessAbility(name string) *Page[D, U] {
	if pg.engine.opens != nil {
		pg.engine.opens.Name = name
	}

	return pg
}

// Slug serves the page at slug under the panel, in place of its title's.
func (pg *Page[D, U]) Slug(slug string) *Page[D, U] {
	pg.engine.slug = slug

	return pg
}

// Cluster puts the page in c, under its path, as website/settings, with
// c's sub-navigation and breadcrumbs, in place of its own item in the
// sidebar.
func (pg *Page[D, U]) Cluster(c *Cluster) *Page[D, U] {
	pg.engine.in = c

	return pg
}

// Subheading sets the line under the page's heading.
func (pg *Page[D, U]) Subheading[T i18n.Words](subheading T) *Page[D, U] {
	pg.engine.subheading, pg.engine.subheadingKey = messages.WordsOf(subheading)

	return pg
}

// SubmitLabel sets the label of the form's submit button, which says what
// submitting does: "Save changes" unless set.
func (pg *Page[D, U]) SubmitLabel[T i18n.Words](label T) *Page[D, U] {
	pg.engine.submitLabel, pg.engine.submitLabelKey = messages.WordsOf(label)

	return pg
}

// MaxContentWidth sets how wide the page's content is at most, in place of
// the panel's.
func (pg *Page[D, U]) MaxContentWidth(width schema.Width) *Page[D, U] {
	pg.engine.maxContentWidth = width

	return pg
}

// NavigationIcon sets the icon of the page's item in the sidebar.
func (pg *Page[D, U]) NavigationIcon(icon schema.Icon) *Page[D, U] {
	pg.engine.navigation.icon = icon

	return pg
}

// NavigationActiveIcon sets the icon of the page's item in place of its
// NavigationIcon while the page is open, such as a filled shape of the same
// picture.
func (pg *Page[D, U]) NavigationActiveIcon(icon schema.Icon) *Page[D, U] {
	pg.engine.navigation.active = icon

	return pg
}

// NavigationParentItem shows the page's item under the item of parent, a
// resource or another page of the panel in the same group.
func (pg *Page[D, U]) NavigationParentItem(parent navigation.Parent) *Page[D, U] {
	pg.engine.navigation.parent = parentOf(parent)

	return pg
}

// NavigationGroup puts the page's item in the sidebar's group labeled
// label, matched by its English.
func (pg *Page[D, U]) NavigationGroup[T i18n.Words](label T) *Page[D, U] {
	pg.engine.navigation.group = i18n.LabelOf(label)

	return pg
}

// NavigationSort places the page's item among its group's: the items with
// a sort come first, lowest first.
func (pg *Page[D, U]) NavigationSort(sort int) *Page[D, U] {
	pg.engine.navigation.sort = new(int64(sort))

	return pg
}

// NavigationLabel sets the label of the page's item in the sidebar, its
// title unless set.
func (pg *Page[D, U]) NavigationLabel[T i18n.Words](label T) *Page[D, U] {
	pg.engine.navigation.label = i18n.LabelOf(label).Message

	return pg
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the page's item, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (pg *Page[D, U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Page[D, U] {
	pg.engine.badge = users.ReadOf(badge)

	return pg
}

func (pg *schemaPage) navigationBadge() func(ctx context.Context) (*schema.NavigationBadge, error) {
	if pg.badge == nil || pg.navigation.without {
		return nil
	}

	return func(ctx context.Context) (*schema.NavigationBadge, error) {
		if allowed, err := isAllowed(pg.allows(ctx)); err != nil || !allowed {
			return nil, err
		}
		return pg.badge(ctx)
	}
}

// WithoutNavigation leaves the page's item out of the sidebar.
func (pg *Page[D, U]) WithoutNavigation() *Page[D, U] {
	pg.engine.navigation.without = true

	return pg
}

// Form sets the page's form, which build returns over p, a probe of the
// data whose fields its components point to.
func (pg *Page[D, U]) Form[F FormSchema](build func(p *D) F) *Page[D, U] {
	pg.engine.form = func(submits bool) (bind.Form, error) {
		probe, p := bind.NewProbe[D]()
		if submits {
			probe.AllowStepHooks()
		}

		return bind.Declared(func() (bind.Form, error) { return build(p).BindForm(probe) })
	}

	return pg
}

// MountFunc fills the form with the data that mount returns for the user,
// which the page then edits; nil leaves the form to its fields' defaults.
func (pg *Page[D, U]) MountFunc(mount func(ctx context.Context, user *U) (*D, error)) *Page[D, U] {
	pg.engine.hooked = append(pg.engine.hooked, "MountFunc")
	pg.engine.mount = nil
	if mount != nil {
		pg.engine.mount = func(ctx context.Context) (any, error) {
			data, err := mount(ctx, auth.User[U](ctx))

			return rows.Held(data), err
		}
	}

	return pg
}

// VersionFunc checks each save against the version of what MountFunc gives,
// such as its row's updated_at, which the form names in If-Match. When another
// save changed it since the page opened, the save writes nothing, and the form
// merges the other save's values with the user's, asking where both changed a
// field, as an edit page's does. A save that names none is a 428. A page
// without a version, or whose version is empty, takes every save.
//
//	VersionFunc(func(ctx context.Context, _ *models.User) (string, error) {
//		settings, err := model.Query[models.Setting]().LockForUpdate().First(ctx)
//		if err != nil {
//			return "", err
//		}
//		return settings.UpdatedAt.Format(time.RFC3339Nano), nil
//	})
//
// The page reads it before MountFunc, so a save between the two is a conflict
// rather than lost. A save that names a version reads it again in a database
// transaction, whatever the panel's DatabaseTransactions, so that
// LockForUpdate keeps another save waiting until this one ends.
func (pg *Page[D, U]) VersionFunc(version func(ctx context.Context, user *U) (string, error)) *Page[D, U] {
	pg.engine.hooked = append(pg.engine.hooked, "VersionFunc")
	pg.engine.version = func(ctx context.Context) (string, error) { return version(ctx, auth.User[U](ctx)) }

	return pg
}

// WithoutActivityLog leaves the page out of the panel's activity log, which
// otherwise records each save with the fields that it changed, and each run
// of a header action.
func (pg *Page[D, U]) WithoutActivityLog() *Page[D, U] {
	pg.engine.unlogged = true

	return pg
}

// SubmitFunc makes the page submit its form to submit, with the data that
// the fields' rules validated, which returns the toast that the page then
// shows, or nil for the panel's "Saved". A page without one shows its
// form read-only.
func (pg *Page[D, U]) SubmitFunc(submit func(ctx context.Context, user *U, data D) (*Notification, error)) *Page[D, U] {
	pg.engine.hooked = append(pg.engine.hooked, "SubmitFunc")
	pg.engine.submit = submittedOver(submit)

	return pg
}

// PageStore is where a schema page reads its data and writes it, such as the
// settings that the Settings plugin keeps. [Page.Store] gives the page its
// mount, version and submit, and the page keeps its own form, policy and
// actions.
type PageStore[D any, U auth.Authenticatable] interface {
	// Mount returns the data that the form starts from for user, or nil for
	// its fields' defaults.
	Mount(ctx context.Context, user *U) (*D, error)
	// Version returns the version of what Mount returns, read with its row
	// locked, or "" for a store that takes every save.
	Version(ctx context.Context, user *U) (string, error)
	// Save writes the form's validated data.
	Save(ctx context.Context, user *U, data D) error
}

// Store makes the page read its data from store and write it there, as
// [Page.MountFunc], [Page.VersionFunc] and [Page.SubmitFunc] do with the
// store's Mount, Version and Save. A save shows the panel's "Saved".
func (pg *Page[D, U]) Store(store PageStore[D, U]) *Page[D, U] {
	hooked := pg.engine.hooked
	pg.MountFunc(store.Mount).
		VersionFunc(store.Version).
		SubmitFunc(func(ctx context.Context, user *U, data D) (*Notification, error) {
			return nil, store.Save(ctx, user, data)
		})
	pg.engine.hooked, pg.engine.stored = hooked, true

	return pg
}

// SubmitFor lets only the users whom ability allows submit the form; the
// others see it read-only, under the denial's message.
func (pg *Page[D, U]) SubmitFor[A ~func() auth.Ability[U]](ability A) *Page[D, U] {
	pg.engine.submitAccess = users.NamedOf(ability)

	return pg
}

// PanelPage is a page that a panel registers beside its resources, such as
// a *Page.
type PanelPage[U auth.Authenticatable] interface {
	declared() any
	panelPage(*Panel[U]) *schemaPage
	pageItemBinder
	parentItemBinder
}

func (pg *Page[D, U]) panelPage(*Panel[U]) *schemaPage { return pg.engine }

func (pg *Page[D, U]) declared() any { return pg.engine }

func (pg *schemaPage) path() string {
	if pg.in != nil {
		return pg.in.path(pg.slug)
	}

	return pg.slug
}

func (pg *schemaPage) cluster() *Cluster { return pg.in }

func (pg *schemaPage) uploadInputs() []bind.Input {
	return append(slices.Clone(pg.inputs), modalInputs(pg.boundHeader)...)
}

func (pg *schemaPage) pageTitle(ctx context.Context) string {
	if pg.titleLabel != nil {
		return pg.titleLabel.Message(ctx)
	}

	return pg.title
}

func (pg *schemaPage) sidebarPlace() (name string, place pagePlacement) {
	return "the " + pg.path() + " page", pagePlacement{pg.site, pg.navigation.group, pg.navigation.parent, pg.navigation.active}
}

// The panel puts its resource's name before a record page's problems.
func (pg *schemaPage) place(name string) string {
	if pg.record != nil {
		return "its " + name + " record page"
	}

	return "halogen: the " + name + " page"
}

func (pg *schemaPage) boot() error {
	if pg.booted {
		return pg.bootErr
	}
	pg.booted = true
	var problems []error
	if pg.title == "" {
		problem := "halogen: a schema page has no title: give NewPage one"
		if pg.record != nil {
			problem = "a record page has no title: give NewRecordPage one"
		}
		problems = append(problems, errors.New(problem))
	}
	if !names.IsKebab(pg.slug) {
		problems = append(problems, fmt.Errorf("%s's slug %q isn't in kebab case: set one with Slug, such as %q", pg.place(strconv.Quote(pg.title)), pg.slug, names.Kebab(pg.slug)))
	}
	if pg.access == nil {
		problems = append(problems, fmt.Errorf("%s has no access ability: give NewPage the ability that lets a user open it", pg.place(pg.slug)))
	}
	problems = append(problems,
		pg.submitAccess.Problem(pg.place(pg.slug)+"'s SubmitFor"), pg.moderators.Problem(pg.place(pg.slug)+"'s ModerateDiscussionFor"))
	var bound bind.Form
	if pg.form != nil {
		var err error
		// A record page has no route for what its form sends.
		if bound, err = pg.form(pg.submit != nil && pg.record == nil); err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("%s's form", pg.place(pg.slug)), err))
		}
		pg.declared, pg.inputs, pg.adjustments, pg.entries, pg.stepHooks = bound.Schema, bound.Inputs, bound.Adjustments, bound.Entries, bound.StepHooks
	}
	if pg.table != nil && pg.table.problem != nil {
		problems = append(problems, callsite.Within("the "+pg.slug+" page table", pg.table.problem))
	}
	if pg.stored && len(pg.hooked) > 0 {
		problems = append(problems, fmt.Errorf("%s takes its mount, version and save from its Store, which its %s would replace: remove it, or the Store", pg.place(pg.slug), strings.Join(pg.hooked, " and ")))
	}
	if pg.submit == nil && pg.version != nil {
		problems = append(problems, fmt.Errorf("%s has no SubmitFunc, so it has no save to check: remove its VersionFunc", pg.place(pg.slug)))
	}
	problems = append(problems, pg.bootParts(bound)...)
	pg.bootErr = pg.site.At(errors.Join(problems...))

	return pg.bootErr
}

func (pg *schemaPage) allows(ctx context.Context) error {
	return pg.access(ctx)
}

func (pg *schemaPage) maySubmit(ctx context.Context) error {
	if pg.submitAccess == nil {
		return nil
	}

	return pg.submitAccess.Check(ctx)
}

// Nil when they may submit.
func (pg *schemaPage) submitDenial(ctx context.Context) (*string, error) {
	err := pg.maySubmit(ctx)
	if denial, ok := errors.AsType[*auth.Denial](err); ok {
		return new(denial.Error()), nil
	}

	return nil, err
}

func (pg *schemaPage) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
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
		ActiveIcon:    pg.navigation.active,
		Sort:          pg.navigation.sort,
	}}, true, nil
}

func (pg *schemaPage) routes(p *panel, route *routing.Router) {
	path, name := "/"+pg.path(), dotted(pg.path())
	route.Get(path, func(r *web.Request) *web.Response { return pg.show(p, r) }).Name(name + ".show")
	if pg.submit != nil {
		precognitive(route).Patch(path, func(r *web.Request) *web.Response { return pg.update(p, r) }).Name(name + ".update")
	}
	if pg == p.profile && p.isDeletingAccounts() {
		route.Delete(path, p.deleteAccount).Name(name + ".destroy")
	}
	if pg == p.profile && p.discussions.switchesMail() {
		route.Put(path+"/discussion-mail", p.updateDiscussionMail).Name(name + ".discussion-mail")
	}
	pg.partRoutes(p, route)
	p.pageDiscussionRoutes(route, pg)
}

func (pg *schemaPage) operation(mounted, submits bool) schema.Operation {
	switch {
	case pg.submit == nil || !submits:
		return schema.OperationView
	case mounted:
		return schema.OperationEdit
	}

	return schema.OperationCreate
}

func (pg *schemaPage) mounted(ctx context.Context) (any, error) {
	if pg.mount == nil {
		return nil, nil
	}

	return pg.mount(ctx)
}

// A password's value never reaches the page.
func (pg *schemaPage) show(p *panel, r *web.Request) *web.Response {
	if err := pg.allows(r); err != nil {
		return web.Fail(err)
	}
	var denial *string
	if pg.submit != nil {
		var err error
		if denial, err = pg.submitDenial(r); err != nil {
			return web.Fail(err)
		}
	}
	// Before the mount, so that a save between the two is a conflict rather than lost.
	var version jsontext.Value
	if pg.submit != nil && denial == nil {
		var err error
		if version, err = pg.pageVersion(r); err != nil {
			return web.Fail(err)
		}
	}
	data, err := pg.mounted(r)
	if err != nil {
		return web.Fail(err)
	}
	access, err := bind.ResolveAccess(r, pg.inputs)
	if err != nil {
		return web.Fail(err)
	}
	form, err := bind.Adjust(r, pg.adjustments, pg.declared)
	if err != nil {
		return web.Fail(err)
	}
	defaults, err := bind.ResolveDefaults(r, pg.inputs)
	if err != nil {
		return web.Fail(err)
	}
	page := schema.Page{
		Slug:         pg.path(),
		Title:        pg.pageTitle(r),
		Form:         bind.Fill(access.Form(form), defaults),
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
		Page:         page,
		EntryURLs:    map[string]string{},
		FileURLs:     schema.FileURLs{},
		DownloadURLs: schema.FileURLs{},
		IsProfile:    p.profile == pg,

		WithoutPasswordLogin: p.profile == pg && !p.changesPassword(),
	}
	if err := p.profileFactors(r, &props); err != nil {
		return web.Fail(err)
	}
	if err := p.profileDevices(r, &props); err != nil {
		return web.Fail(err)
	}
	if err := p.profileDiscussionMail(r, pg, &props); err != nil {
		return web.Fail(err)
	}
	if err := p.profileAccountDeletion(r, pg, &props); err != nil {
		return web.Fail(err)
	}
	if props.AIAccess, err = p.pageAIAccess(r, page.Form); err != nil {
		return web.Fail(err)
	}
	operation := pg.operation(data != nil, denial == nil)
	var record schema.ResourceRecord
	if data != nil {
		if record, err = pg.recordOf(r, data, access); err != nil {
			return web.Fail(err)
		}
	} else {
		record = startingValues(pg.inputs, operation, access, defaults)
	}
	labels, err := formLabels(r, pg.inputs, operation, access, record)
	if err != nil {
		return web.Fail(err)
	}
	if len(labels) > 0 {
		props.OptionLabels = schema.NewNullable(labels)
	}
	if data != nil {
		if err := pg.showEntries(r, data, access, record, props.EntryURLs, operation); err != nil {
			return web.Fail(err)
		}
		if props.FileURLs, err = upload.FileURLs(r, pg.inputs, record, upload.Viewer{}); err != nil {
			return web.Fail(err)
		}
		if props.DownloadURLs, err = upload.DownloadURLs(r, pg.inputs, record, upload.Viewer{}); err != nil {
			return web.Fail(err)
		}
		if props.FileDetails, err = upload.FileDetails(r, pg.inputs, record, upload.Viewer{}); err != nil {
			return web.Fail(err)
		}
		if version != nil {
			record[schema.RecordVersionKey] = version
		}
		props.Record = schema.NewNullable(record)
	}
	widgets, err := pg.showParts(p, r, data, operation, &props)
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
		props.Table = inertia.Lazy(func(context.Context) (schema.TableWidgetData, error) { return pg.tableData(r) })
	}
	if props.Discussion, err = p.pageDiscussionProp(r, pg); err != nil {
		return web.Fail(err)
	}
	props.IconNodes = icons.Prop(props.Page, props.ActionStates, props.FormActions, props.MultiFactorAuthentication, props.SubNavigation)
	if frame, ok := r.Context().Value(recordFrameKey{}).(recordFrame); ok {
		if err := p.enterRecord(r, schema.PageComponentPagesShow, frame.resource, r.Context().Value(bind.RecordOnPage{})); err != nil {
			return web.Fail(err)
		}
	} else {
		p.enterPage(r, schema.PageComponentPagesShow)
	}
	return pages.Render(props, widgets)
}

func (pg *schemaPage) recordOf(ctx context.Context, data any, access bind.Access) (schema.ResourceRecord, error) {
	all, err := wire.Record(data)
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
	passwords, err := itempasswords.Of(ctx, pg.inputs)
	if err != nil {
		return nil, err
	}
	if passwords != nil {
		if err := passwords.Hide(record, all); err != nil {
			return nil, err
		}
	}
	access.Hide(record)

	return record, nil
}

func (pg *schemaPage) showEntries(ctx context.Context, data any, access bind.Access, record schema.ResourceRecord, urls map[string]string, operation schema.Operation) error {
	hidden, err := hiddenEntries(ctx, pg.entries, data)
	if err != nil {
		return err
	}
	var shown []bind.Entry
	for _, entry := range bind.Sharing(pg.entries, operation) {
		if entry.Lazy == "" && !hidden[entry.Name] && !entry.IsHiddenOn(operation) {
			shown = append(shown, entry)
		}
	}
	if len(shown) == 0 {
		return nil
	}
	isWithheld := func(column string) bool { return hidden[column] || access.IsHidden(column) }
	states, err := entryStates(ctx, data, bind.WithoutMaximums(shown, isWithheld))
	if err != nil {
		return err
	}
	// An entry shows no Secret, with a field or without one.
	for _, name := range secretNames(reflect.TypeOf(data)) {
		delete(states.Values, name)
	}
	if err := itempasswords.HideForEntries(pg.inputs, shown, states.Values); err != nil {
		return err
	}
	access.HideEntries(states)
	if err := bind.KeepFields(states.Values, shown, pg.inputs, access, operation); err != nil {
		return err
	}
	maps.Copy(record, states.Values)
	maps.Copy(urls, states.URLs)

	return nil
}

// secretNames returns the JSON names of data's fields that hold a
// form.Secret.
func secretNames(data reflect.Type) []string {
	for data != nil && data.Kind() == reflect.Pointer {
		data = data.Elem()
	}
	if data == nil || data.Kind() != reflect.Struct {
		return nil
	}
	var names []string
	for field := range data.Fields() {
		held := field.Type
		if held.Kind() == reflect.Pointer {
			held = held.Elem()
		}
		if !field.IsExported() || held != reflect.TypeFor[form.Secret]() {
			continue
		}
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		names = append(names, cmp.Or(name, field.Name))
	}

	return names
}

func (pg *schemaPage) update(p *panel, r *web.Request) *web.Response {
	if err := pg.allows(r); err != nil {
		return web.Fail(err)
	}
	if err := pg.maySubmit(r); err != nil {
		return web.Fail(err)
	}
	asked := precognitionOf(r)
	data, err := pg.mounted(r)
	if err != nil {
		if asked != nil {
			return web.Fail(err)
		}
		return pg.failed(p, r, err)
	}
	operation := pg.operation(data != nil, true)
	input := pg.input(data)
	var stored schema.ResourceRecord
	if data != nil {
		if stored, err = wire.Record(data); err != nil {
			return web.Fail(err)
		}
	}
	values, err := validate.Values(r)
	if err != nil {
		return web.Fail(err)
	}
	passwords, err := itempasswords.Of(r, pg.inputs)
	if err != nil {
		return web.Fail(err)
	}
	var lost map[string]validation.Rule
	if passwords != nil && data != nil {
		if values, lost, err = passwords.Keep(values, stored); err != nil {
			return web.Fail(err)
		}
	}
	sentForm := validate.Form{Inputs: pg.inputs, Operation: operation, Values: values, Stored: stored, Lost: lost, Asked: asked}
	checked, err := validate.Check(r, sentForm)
	if err == nil {
		err = checked.Into(input)
	}
	if asked != nil {
		return prepared(r, values, pg.inputs, pg.stepHooks, operation, *asked, err)
	}
	// A record page's save holds its record locked until it ends, and asks
	// about it again there. A save at the version that the page showed
	// compares it with the current one.
	sent, refused := pg.expected(r, data)
	if refused != nil {
		return pg.failed(p, r, refused)
	}
	versioned := sent != ""
	if err == nil {
		err = checkCurrentPasswords(r, sentForm.Fields(checked.Validated), values)
	}
	invalid := err
	if invalid != nil && !versioned {
		return pg.failed(p, r, invalid)
	}
	var notification *Notification
	locks := pg.record != nil
	submit := func(r *web.Request) error {
		if versioned || locks {
			var err error
			if r, err = pg.keepsVersion(r, sent); err != nil {
				return err
			}
		}
		// The errors of a save that another overtook wait for its merge.
		if invalid != nil {
			return invalid
		}
		names := func(column string) (bind.Input, bool) { return upload.InputAt(pg.inputs, column, operation) }
		settled, _, err := upload.StoreForm(r, upload.SessionOf(r), files.PageTarget(pagePath(r, pg.path())), pg.inputs, names, reflect.ValueOf(input), stored, nil)
		if err != nil {
			return err
		}
		p.keepHeld(settled)
		// The submit may write the stored files before it fails.
		settled.Hold(r)
		var changes []FieldChange
		var before actionSnapshot
		if pg.record != nil {
			before = snapshotOf(pg.record.resourceOn(r), recordOnPage(r))
		}
		if changes, err = pg.changes(stored, input); err == nil {
			notification, err = pg.submit(r, input)
		}
		switch {
		case err != nil:
		case pg.record != nil:
			err = pg.record.saved(r, before, changes)
		case len(changes) > 0:
			err = dispatchWrite(r, PageSaved{Panel: panelOf(r), Page: pg.path(), Actor: auth.ID(r), Changes: changes})
		}
		settled.Settle(r, err)
		return err
	}
	if p.databaseTransactions || versioned && pg.record == nil || locks && isRecordInDatabase(r) {
		err = db.Transaction(r, func(ctx context.Context) error { return submit(r.WithContext(ctx)) })
	} else {
		err = submit(r)
	}
	if conflict, ok := errors.AsType[*conflictError](err); ok {
		conflict.flash(r)
		return web.Back()
	}
	if err != nil {
		return pg.failed(p, r, err)
	}
	if pg == p.profile {
		p.askVerificationLink(r)
	}
	if notification == nil {
		notification = NewNotification(p.trans(r, "resources.saved", nil)).Status(schema.StatusSuccess)
	}
	if err := notification.Send(r); err != nil {
		return web.Fail(err)
	}
	if pg.redirect != nil {
		url, err := pg.redirect(r, input)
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

// pageVersion returns the version that the page's form shows, as JSON, or nil for one that takes every save.
func (pg *schemaPage) pageVersion(ctx context.Context) (jsontext.Value, error) {
	if pg.record != nil {
		resource := pg.record.resourceOn(ctx)
		return resource.shownAt(ctx, recordOnPage(ctx), resource.recordVersion)
	}
	if pg.version == nil {
		return nil, nil
	}
	version, err := pg.version(ctx)
	if err != nil || version == "" {
		return nil, err
	}
	tag, err := tagOf(pg.path(), schema.StringVersion(version))
	if err != nil {
		return nil, err
	}

	return json.Marshal(tag)
}

// expected returns the version at which the page's save runs, as its If-Match names it: "" for any, and on a page that
// takes every save. A page that shows the defaults of its fields, without data, has no version to name.
func (pg *schemaPage) expected(r *web.Request, data any) (string, error) {
	named := r.Header.Get("If-Match")
	if data == nil && named == "" {
		return "", nil
	}
	if pg.record != nil {
		return pg.record.resourceOn(r).expected(named, recordOnPage(r))
	}
	if pg.version == nil {
		return "", nil
	}
	sent, err := expectedVersion(named, pg.path())
	if !errors.Is(err, errVersionMissing) {
		return sent, err
	}
	// The page showed none for an empty version.
	if version, failed := pg.version(r); failed != nil || version == "" {
		return "", failed
	}

	return "", err
}

func (pg *schemaPage) keepsVersion(r *web.Request, sent string) (*web.Request, error) {
	if pg.record != nil {
		return pg.record.lock(r, sent)
	}
	version, err := pg.version(r)
	if err != nil || version == "" || version == sent {
		return r, err
	}
	data, err := pg.mounted(r)
	if err != nil || data == nil {
		return r, err
	}
	access, err := bind.ResolveAccess(r, pg.inputs)
	if err != nil {
		return nil, err
	}
	theirs, err := pg.recordOf(r, data, access)
	if err != nil {
		return nil, err
	}

	tag, err := tagOf(pg.path(), schema.StringVersion(version))
	if err != nil {
		return nil, err
	}

	return nil, &conflictError{schema.Conflict{Theirs: theirs, Version: tag}, schema.StringVersion(version)}
}

// What a save changes of stored, which is nil on a page without a mount.
func (pg *schemaPage) changes(stored schema.ResourceRecord, input any) ([]FieldChange, error) {
	submitted, err := wire.Record(input)
	if err != nil {
		return nil, err
	}
	var changes []FieldChange
	for _, field := range pg.inputs {
		if field.CurrentPassword {
			continue
		}
		name := field.Field.Column
		old, next := filledValue(stored[name], field.Password), filledValue(submitted[name], field.Password)
		if bind.SameJSON(old, next) {
			continue
		}
		changes = append(changes, FieldChange{Field: name, Old: old, New: next})
	}

	return recordedChanges(pg.inputs, changes), nil
}

// A password left blank is none.
func filledValue(value jsontext.Value, isPassword bool) jsontext.Value {
	if value == nil || isPassword && string(value) == `""` {
		return jsontext.Value("null")
	}

	return value
}

func (pg *schemaPage) failed(p *panel, r *web.Request, err error) *web.Response {
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		p.throttledToast(r, tooMany)
		return web.Fail(err)
	}
	if web.StatusOf(err) == http.StatusUnprocessableEntity {
		return web.Fail(err)
	}

	return p.failure(r, err)
}

func (pg *schemaPage) uploadField(ctx context.Context, path string) (bind.Input, error) {
	if pg.submit == nil {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := pg.allows(ctx); err != nil {
		return bind.Input{}, err
	}
	if err := pg.maySubmit(ctx); err != nil {
		return bind.Input{}, err
	}
	data, err := pg.mounted(ctx)
	if err != nil {
		return bind.Input{}, err
	}

	return upload.FieldAt(ctx, pg.inputs, path, pg.operation(data != nil, true))
}

func (p *panel) throttledToast(ctx context.Context, tooMany *rate.TooManyAttemptsError) {
	seconds := strconv.FormatInt(wholeSeconds(tooMany.RetryAfter), 10)
	NewNotification(p.trans(ctx, "actions.throttled.title", nil)).
		Body(p.trans(ctx, "actions.throttled.body", map[string]string{"seconds": seconds})).
		Status(schema.StatusDanger).
		send(ctx)
}

// Pages adds the schema pages, each at its slug under the panel, with an
// item in the sidebar unless it opts out.
func (p *Panel[U]) Pages(pages ...PanelPage[U]) *Panel[U] {
	for _, page := range pages {
		engine := page.panelPage(p)
		p.engine.pages = append(p.engine.pages, engine)
		p.engine.shell.registered = append(p.engine.shell.registered, engine)
	}

	return p
}

// Profile adds page as the user's profile, at its slug as Pages adds it,
// but first in the user menu, with its title and icon, or circle-user,
// in place of the sidebar. Below its form, the profile offers to change the
// user's password, which asks for the current one and logs the user out of
// their other sessions.
func (p *Panel[U]) Profile(page PanelPage[U]) *Panel[U] {
	p.engine.checks.sets("Profile")
	p.engine.profile = page.panelPage(p)

	return p.Pages(page)
}

func (p *panel) pageProblems() []error {
	var problems []error
	taken := p.ownSlugs()
	for _, resource := range p.resources {
		taken = append(taken, resource.Labels().Slug)
	}
	for _, page := range p.pages {
		if err := page.boot(); err != nil {
			problems = append(problems, err)
		}
		if names.IsReserved(page.path()) || slices.Contains(taken, page.path()) {
			problems = append(problems, page.site.At(fmt.Errorf("halogen: the %s page's slug is taken by a resource, another page or the panel's own path: give it another with Slug", page.path())))
		}
		taken = append(taken, page.path())
	}

	return problems
}

func (p *panel) pageRoutes(route *routing.Router) {
	for _, page := range p.pages {
		page.routes(p, route)
	}
}

func (p *panel) pageBySlug(slug string) *schemaPage {
	for _, page := range p.pages {
		if page.path() == slug {
			return page
		}
	}

	return nil
}

func (p *panel) profileItem(ctx context.Context, base string) (schema.MenuItem, bool, error) {
	if p.profile == nil {
		return schema.MenuItem{}, false, nil
	}
	allowed, err := isAllowed(p.profile.allows(ctx))
	if err != nil || !allowed {
		return schema.MenuItem{}, false, err
	}

	return schema.MenuItem{Label: p.profile.pageTitle(ctx), URL: new(base + "/" + p.profile.path()), Icon: cmp.Or(p.profile.navigation.icon, schema.IconCircleUser)}, true, nil
}

// Whether page shows in the sidebar: the profile shows in the user menu, and a tenant's pages in the tenant menu.
func (p *panel) inSidebar(page *schemaPage) bool {
	return page != p.profile && !p.isTenantPage(page)
}
