package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// Dashboard is a page of widgets for the users of type U, over the filters
// of type F that its form sets above them, which each widget reads, or
// struct{} for none. The dashboard at the empty slug is the panel's home,
// at the panel's own path; any other is at its slug, with an item in the
// sidebar:
//
//	panels.NewDashboard[AudienceFilters]("audience").Title("Audience")
type Dashboard[U auth.Authenticatable, F any] struct {
	pageMember
	engine *dashboard
}

type dashboard struct {
	site            callsite.Site
	user            reflect.Type
	in              *Cluster
	slug            string
	title           string
	navigationLabel string
	// The labels of the title and the navigation label.
	titleKey, navigationLabelKey *i18n.Label
	navigationIcon               schema.Icon
	navigationActiveIcon         schema.Icon
	navigationParent             any
	navigationGroup              i18n.Label
	navigationSort               *int64
	withoutNavigation            bool
	persistFilters               bool
	filtersInModal               bool
	columns                      schema.Responsive[int]
	visibleFor                   *users.Named
	visible                      users.Check
	// The widgets get the filters as an any that holds an *F.
	filtersType reflect.Type
	newFilters  func() any
	filters     func() (bind.Form, error)
	widgets     []WidgetItem
	actions     []action.Item
	without     []string
	// Every user sees the dashboard as declared, in a panel that keeps layouts too.
	withoutLayouts bool

	booted       bool
	bootErr      error
	form         bind.Form
	boundWidgets []bind.Widget
	boundActions []bind.ActionItem
}

// NewDashboard returns the dashboard at slug, "" for the panel's home.
func (Typed[U]) NewDashboard[F any](slug string) *Dashboard[U, F] {
	engine := &dashboard{
		site: callsite.Here(),
		user: reflect.TypeFor[U](), slug: slug,
		filtersType: reflect.TypeFor[F](), newFilters: func() any { return new(F) },
	}

	return &Dashboard[U, F]{pageMemberOf(engine), engine}
}

// Title sets the dashboard's title, which its page, its sidebar item and the
// command palette show.
// The home dashboard's defaults to the catalog's Dashboard.
func (d *Dashboard[U, F]) Title[T i18n.Words](title T) *Dashboard[U, F] {
	d.engine.title, d.engine.titleKey = messages.WordsOf(title)

	return d
}

// NavigationLabel sets the text of the dashboard's sidebar item and of its
// entry in the command palette, its title unless set.
func (d *Dashboard[U, F]) NavigationLabel[T i18n.Words](label T) *Dashboard[U, F] {
	d.engine.navigationLabel, d.engine.navigationLabelKey = messages.WordsOf(label)

	return d
}

// NavigationIcon sets the icon of the dashboard's sidebar item.
func (d *Dashboard[U, F]) NavigationIcon(icon schema.Icon) *Dashboard[U, F] {
	d.engine.navigationIcon = icon

	return d
}

// NavigationActiveIcon sets the icon of the dashboard's item in place of its
// NavigationIcon while the dashboard is open, such as a filled shape of the
// same picture.
func (d *Dashboard[U, F]) NavigationActiveIcon(icon schema.Icon) *Dashboard[U, F] {
	d.engine.navigationActiveIcon = icon

	return d
}

// NavigationParentItem shows the dashboard's item under the item of parent, a
// resource or another page of the panel in the same group.
func (d *Dashboard[U, F]) NavigationParentItem(parent navigation.Parent) *Dashboard[U, F] {
	d.engine.navigationParent = parentOf(parent)

	return d
}

// NavigationGroup places the dashboard's sidebar item in the group labeled
// group.
func (d *Dashboard[U, F]) NavigationGroup[T i18n.Words](group T) *Dashboard[U, F] {
	d.engine.navigationGroup = i18n.LabelOf(group)

	return d
}

// NavigationSort sets the place of the dashboard's item in its group,
// lowest first.
func (d *Dashboard[U, F]) NavigationSort(sort int) *Dashboard[U, F] {
	d.engine.navigationSort = new(int64(sort))

	return d
}

// WithoutNavigation leaves the dashboard out of the sidebar.
func (d *Dashboard[U, F]) WithoutNavigation() *Dashboard[U, F] {
	d.engine.withoutNavigation = true

	return d
}

// PersistFilters has the browser keep the filters that the user sets, for
// their next visit.
func (d *Dashboard[U, F]) PersistFilters() *Dashboard[U, F] {
	d.engine.persistFilters = true

	return d
}

// FiltersInModal opens the filters from the dashboard's header, rather than
// showing them above its widgets.
func (d *Dashboard[U, F]) FiltersInModal() *Dashboard[U, F] {
	d.engine.filtersInModal = true

	return d
}

// Columns sets the most columns of the widgets' grid, which shows as many of
// them as keep 14rem each in its container: one below md, two from md,
// three from 2xl, four from 4xl, five from 6xl, and every one from 7xl.
func (d *Dashboard[U, F]) Columns(columns int) *Dashboard[U, F] {
	d.engine.columns = grid.Columns(columns)
	if columns < 1 || columns > 255 {
		d.engine.columns = schema.NewResponsive(columns)
	}

	return d
}

// ResponsiveColumns sets the columns of the widgets' grid by the container's
// size, for other steps than Columns gives:
//
//	dashboard.ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3))
func (d *Dashboard[U, F]) ResponsiveColumns(columns schema.Responsive[int]) *Dashboard[U, F] {
	d.engine.columns = columns

	return d
}

// VisibleFor shows the dashboard, its page and its sidebar item, only to
// the users whom ability allows; any other gets a 403.
func (d *Dashboard[U, F]) VisibleFor[A ~func() auth.Ability[U]](ability A) *Dashboard[U, F] {
	engine := d.engine
	engine.visibleFor = users.NamedOf(ability)
	engine.visible = func(ctx context.Context) error {
		return decidedOnce(ctx, engine, users.Held(auth.User[U](ctx)), "authorize", func() error { return engine.visibleFor.Check(ctx) })
	}

	return d
}

// Filters sets the form of the dashboard's filters, built over a probe of F,
// whose validated values each widget reads with its Context's Filters. The
// browser keeps them in the query string, as filters[from].
func (d *Dashboard[U, F]) Filters[S FormSchema](build func(f *F) S) *Dashboard[U, F] {
	d.engine.filters = func() (bind.Form, error) {
		probe, f := bind.NewProbe[F]()

		return bind.Declared(func() (bind.Form, error) { return build(f).BindForm(probe) })
	}

	return d
}

// Widgets sets the dashboard's widgets, in order.
func (d *Dashboard[U, F]) Widgets(widgets ...WidgetItem) *Dashboard[U, F] {
	d.engine.widgets = widgets

	return d
}

// HeaderActions sets the actions in the dashboard's header, which run on no
// record: an action.NewPageAction, or an action.NewPageURLAction that opens a
// URL.
func (d *Dashboard[U, F]) HeaderActions(items ...action.Item) *Dashboard[U, F] {
	d.engine.actions = items

	return d
}

// DashboardPage is a dashboard of a panel of users U, a *Dashboard[U, F].
type DashboardPage[U auth.Authenticatable] interface {
	declared() any
	panelDashboard(*Panel[U]) *dashboard
	pageItemBinder
	parentItemBinder
}

// Dashboards adds dashboards to the panel: the one at the empty slug is its
// home, and each other has a page and a sidebar item of its own.
func (p *Panel[U]) Dashboards(dashboards ...DashboardPage[U]) *Panel[U] {
	for _, dashboard := range dashboards {
		engine := dashboard.panelDashboard(p)
		p.engine.dashboards = append(p.engine.dashboards, engine)
		p.engine.shell.registered = append(p.engine.shell.registered, engine)
	}

	return p
}

// Widgets adds widgets to the panel's home dashboard, after its own, which
// read no filters. A panel without a home dashboard shows none, so a plugin
// adds its widget whatever the panel's home is.
func (p *Panel[U]) Widgets(widgets ...WidgetItem) *Panel[U] {
	p.engine.widgets = append(p.engine.widgets, widgets...)

	return p
}

// Declared returns the dashboard's schema as its builder declares it, at no
// URL and without widgets, which each request adds for its user.
func (d *Dashboard[U, F]) Declared(ctx context.Context) (schema.Dashboard, error) {
	return d.engine.declaredFor(ctx)
}

func (d *dashboard) declaredFor(ctx context.Context) (schema.Dashboard, error) {
	if err := d.boot(); err != nil {
		return schema.Dashboard{}, err
	}
	declared := schema.Dashboard{Title: message(ctx, d.title, d.titleKey), Columns: d.columns, Widgets: []schema.Widget{}}
	if len(d.form.Schema.Components) > 0 {
		declared.Filters = new(d.form.Schema)
	}
	if d.persistFilters {
		declared.PersistFilters = new(true)
	}
	if d.filtersInModal {
		declared.FiltersInModal = new(true)
	}
	actions, err := actionSchema(ctx, d.boundActions)
	if err != nil {
		return schema.Dashboard{}, err
	}
	if len(actions) > 0 {
		declared.HeaderActions = actions
	}

	return declared, nil
}

func (d *dashboard) boot() error {
	if d.booted {
		return d.bootErr
	}
	d.booted = true
	problems := []error{d.visibleFor.Problem("its VisibleFor")}
	if !d.isHome() && strings.TrimSpace(d.title) == "" {
		problems = append(problems, fmt.Errorf("it is at %s and has no title, which its page and sidebar item show: give it one with Title", d.slug))
	}
	if d.in != nil && d.isHome() {
		problems = append(problems, fmt.Errorf("a home dashboard cannot join a cluster: give it a Slug, or leave the cluster"))
	}
	if d.slug != "" && !names.IsKebab(d.slug) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case, such as %q", d.slug, names.Kebab(d.slug)))
	}
	if n := d.columns.Default; n != nil && (*n < 1 || *n > 255) {
		problems = append(problems, fmt.Errorf("its grid has %d columns: give Columns 1 to 255", *n))
	}
	for _, size := range slices.Sorted(maps.Keys(d.columns.At)) {
		if columns := d.columns.At[size]; columns < 1 || columns > 255 {
			problems = append(problems, fmt.Errorf("its grid has %d columns from %s: give ResponsiveColumns 1 to 255 at each size", columns, size))
		}
	}
	if d.filters != nil {
		form, err := d.filters()
		if err != nil {
			problems = append(problems, callsite.Within("its filters", err))
		}
		d.form = form
		for _, input := range form.Inputs {
			switch {
			case input.Unique:
				problems = append(problems, input.Site.At(fmt.Errorf("its filters can't have the unique rule of %s, which needs a table: remove the rule", input.Field.Column)))
			case input.StateUpdated != nil:
				problems = append(problems, input.Site.At(fmt.Errorf("its filters can't run the AfterStateUpdated of %s: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state, so remove it", input.Field.Column)))
			case upload.TakesUploads(input):
				problems = append(problems, input.Site.At(fmt.Errorf("its filters can't upload files, as %s does: remove that field", input.Field.Column)))
			}
		}
		problems = append(problems, narrowingProblems(form.Inputs, d.user)...)
		problems = append(problems, bind.ModalProblems(form.Inputs, "its filters")...)
		if problem := bind.FormActionsProblem(form.Actions, "its filters"); problem != nil {
			problems = append(problems, problem)
		}
		if problem := bind.MarkupProblem(form.Entries, "its filters"); problem != nil {
			problems = append(problems, problem)
		}
	}
	target := bind.WidgetTarget{User: d.user, Filters: d.filtersType}
	widgets, more := bindWidgets(d.widgets, target, "widget")
	problems = append(problems, more...)
	for _, widget := range widgets {
		if len(widget.Pages) > 0 {
			problems = append(problems, widget.Site.At(fmt.Errorf("its widget %s is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets", widget.Name)))
		}
	}
	d.boundWidgets = widgets
	actions, actionProblems := bindHeaderActions(d.actions, d.user)
	d.boundActions = actions
	problems = append(problems, actionProblems...)
	d.bootErr = d.site.At(errors.Join(problems...))

	return d.bootErr
}

func (d *Dashboard[U, F]) panelDashboard(*Panel[U]) *dashboard { return d.engine }

func (d *Dashboard[U, F]) declared() any { return d.engine }

func (d *dashboard) isHome() bool {
	return d.slug == ""
}

func (d *dashboard) path() string {
	if d.isHome() {
		return ""
	}

	if d.in != nil {
		return "/" + d.in.path(d.slug)
	}
	return "/" + d.slug
}

func (d *dashboard) routes(route *routing.Router, panel *panel) {
	name := "dashboard."
	if !d.isHome() {
		name = "dashboards." + d.slug + "."
		route.Get(d.path(), func(r *web.Request) *web.Response { return d.show(r, panel) }).Name("dashboards." + d.slug)
	}
	if d.keepsLayouts(panel) {
		route.Put(d.path()+"/layout", func(r *web.Request) *web.Response { return d.updateLayout(r, panel) }).Name(name + "layout.update")
		route.Delete(d.path()+"/layout", func(r *web.Request) *web.Response { return d.destroyLayout(r, panel) }).Name(name + "layout.destroy")
	}
	reading(route).Get(d.path()+"/fields/{field}/options", func(r *web.Request) *web.Response { return d.options(r, panel) }).Name(name + "fields.options")
	run := func(r *web.Request) *web.Response { return d.runAction(r, panel) }
	precognitive(route).Post(d.path()+"/actions/{action}", run).Name(name + "actions")
	reading(route).Post(d.path()+"/actions/{action}/form-state", modalState(run)).Name(name + "actions.form-state")
	reading(route).Get(d.path()+"/actions/{action}/fields/{field}/options", modalOptions(run)).Name(name + "actions.fields.options")
	route.Get(d.path()+"/actions/downloads/{token}", func(r *web.Request) *web.Response {
		if err := d.authorize(r); err != nil {
			return web.Fail(err)
		}
		find := func(name string) (*bind.Action, bool) { return findAction(d.boundActions, name) }
		return (&resourcePages{panel: panel}).downloadAlone(r, find, d.actionPlace)
	}).Name(name + "actions.downloads")
}

func (d *dashboard) authorize(ctx context.Context) error {
	if d.visible == nil {
		return nil
	}

	return d.visible(ctx)
}

// HomeURL sends the user who opens the panel's own path to url, such as
// another site's address, and has the panel's logo lead there, as Filament's
// homeUrl, for a panel without a home dashboard: the sidebar has no
// Dashboard item then. A page of the panel's own is a URL that a request
// builds, which HomeURLFunc takes. The panel fails to boot when a dashboard
// is its home.
func (p *Panel[U]) HomeURL(url string) *Panel[U] {
	p.engine.checks.sets("HomeURL")
	p.engine.home = &homeURL{url: url, setter: "HomeURL"}

	return p
}

// HomeURLFunc sends the user who opens the panel's own path, or the home of
// their tenant in a panel with tenants, to the URL that url gives for them,
// and has the panel's logo lead there, as HomeURL does. The URL is one of
// the panel's own pages, such as a resource's list, which follows the
// request's tenant:
//
//	panel.HomeURLFunc(func(ctx context.Context, _ *models.User) (string, error) {
//		return admin.Orders().IndexURL(ctx)
//	})
func (p *Panel[U]) HomeURLFunc(url func(ctx context.Context, user *U) (string, error)) *Panel[U] {
	p.engine.checks.sets("HomeURLFunc")
	p.engine.home = &homeURL{build: users.ReadOf(url), setter: "HomeURLFunc"}

	return p
}

type homeURL struct {
	url    string
	build  func(ctx context.Context) (string, error)
	setter string
}

// Absent without a home URL, and null where the user has no home: outside a tenant, or a guest of HomeURLFunc.
func (p *panel) homeURLFor(r *web.Request, user auth.Authenticatable, inside bool) (schema.Nullable[string], error) {
	switch {
	case p.home == nil:
		return schema.Nullable[string]{}, nil
	case !inside:
		return schema.Null[string](), nil
	case p.home.build == nil:
		return schema.NewNullable(p.home.url), nil
	case user == nil:
		return schema.Null[string](), nil
	}
	url, err := p.home.build(r)
	if err != nil {
		return schema.Nullable[string]{}, err
	}

	return schema.NewNullable(url), nil
}

func (p *panel) dashboard(r *web.Request) *web.Response {
	for _, dashboard := range p.dashboards {
		if dashboard.isHome() {
			return dashboard.show(r, p)
		}
	}
	home, err := p.homeURLFor(r, p.users.Current(r), !p.isOutsideTenant(r))
	if err != nil {
		return web.Fail(err)
	}
	if url, ok := home.Value(); ok {
		return web.Redirect(url)
	}

	page, err := p.defaultHome(r)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.RenderPage(page)
}

func (d *dashboard) show(r *web.Request, panel *panel) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	filters, values, errs, err := d.readFilters(r)
	if err != nil {
		return web.Fail(err)
	}
	layout, err := d.userLayout(r, panel)
	if err != nil {
		return web.Fail(err)
	}
	panel.enterPage(r, schema.PageComponentDashboard)
	widgets := d.boundWidgets
	data := inertia.Props{}
	shown, err := panel.widgetProps(r, widgets, bind.WidgetRun{Filters: filters}, data)
	if err != nil {
		return web.Fail(err)
	}
	if d.isHome() {
		extra, err := panel.widgetProps(r, panel.homeWidgets(widgets, d.without), bind.WidgetRun{}, data)
		if err != nil {
			return web.Fail(err)
		}
		shown = append(shown, extra...)
	}
	declared, err := d.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	declared.URL = cmp.Or(panel.base(r)+d.path(), "/")
	if declared.Title == "" {
		declared.Title = panel.trans(r, "pages.dashboard.title", nil)
	}
	if layout != nil {
		offered := shown
		shown, declared.Layout = layout.arrange(d.declaredLayout(panel), offered, panel.base(r)+d.path()+"/layout")
		// The page has no data of a widget that it doesn't show.
		for _, widget := range declared.Layout.Hidden {
			delete(data, widgetProp(widget.Name))
		}
	}
	declared.Widgets = shown
	states, err := headerActionStates(panel, r, d.boundActions)
	if err != nil {
		return web.Fail(err)
	}
	header, err := headerSchema(r, d.boundActions, states)
	if err != nil {
		return web.Fail(err)
	}
	if len(header) > 0 {
		declared.HeaderActions = header
	}
	page := pages.Dashboard{
		Dashboard:    schema.NewNullable(declared),
		ActionBadges: actionBadges(r, d.boundActions, states),
		ActionStates: states,
		Filters:      schema.NewNullable(values),
		FilterErrors: schema.NewNullable(errs),
	}
	if declared.Filters != nil {
		form, labels, err := d.filtersFor(r, values)
		if err != nil {
			return web.Fail(err)
		}
		declared.Filters = &form
		page.Dashboard = schema.NewNullable(declared)
		page.OptionLabels = schema.NewNullable(labels)
	}

	return d.renderDashboard(r, panel, page, data)
}

func (p *panel) homeWidgets(own []bind.Widget, without []string) []bind.Widget {
	var added []bind.Widget
	for _, widget := range p.boundWidgets {
		if !slices.ContainsFunc(own, func(mine bind.Widget) bool { return mine.Name == widget.Name }) && !slices.Contains(without, widget.Name) {
			added = append(added, widget)
		}
	}

	return added
}

// Invalid filters give the widgets the defaults, and the form the request's values with their errors.
func (d *dashboard) readFilters(r *web.Request) (any, map[string]jsontext.Value, map[string]string, error) {
	errs := map[string]string{}
	if len(d.form.Inputs) == 0 {
		return d.newFilters(), map[string]jsontext.Value{}, errs, nil
	}
	access, err := bind.ResolveAccess(r, d.form.Inputs)
	if err != nil {
		return nil, nil, nil, err
	}
	texts := map[string]any{}
	for column, text := range filterTexts(r.URL.RawQuery) {
		if !access.IsHidden(column) && !access.IsLocked(column) {
			texts[column] = text
		}
	}
	filters := d.newFilters()
	values, failed, err := validate.Query(r, d.form.Inputs, texts, filters)
	if err != nil || len(failed) == 0 {
		return filters, values, errs, err
	}
	for field, messages := range failed.All() {
		if len(messages) > 0 {
			errs[field] = messages[0]
		}
	}
	_, _, err = validate.Query(r, d.form.Inputs, nil, filters)

	return filters, values, errs, err
}

func filterTexts(rawQuery string) map[string]any {
	values, err := url.ParseQuery(rawQuery)
	texts := map[string]any{}
	if err != nil {
		return texts
	}
	for key, sent := range values {
		name, ok := strings.CutPrefix(key, "filters[")
		if !ok {
			continue
		}
		name, rest, ok := strings.Cut(name, "]")
		if !ok || name == "" {
			continue
		}
		switch {
		case rest == "":
			texts[name] = sent[len(sent)-1]
		case rest == "[]" || strings.HasPrefix(rest, "[") && strings.TrimRight(strings.TrimLeft(rest, "[0123456789"), "]") == "":
			list, _ := texts[name].([]string)
			texts[name] = append(list, sent...)
		}
	}

	return texts
}

func (d *dashboard) filtersFor(ctx context.Context, values map[string]jsontext.Value) (schema.Form, schema.OptionLabels, error) {
	access, err := bind.ResolveAccess(ctx, d.form.Inputs)
	if err != nil {
		return schema.Form{}, nil, err
	}
	form, err := bind.Adjust(ctx, d.form.Adjustments, access.Form(d.form.Schema))
	if err != nil {
		return schema.Form{}, nil, err
	}
	shown := maps.Clone(values)
	access.Hide(shown)
	labels, err := formLabels(ctx, d.form.Inputs, schema.OperationCreate, access, shown)

	return form, labels, err
}

func (d *dashboard) options(r *web.Request, panel *panel) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}

	return panel.formOptions(r, d.form.Inputs)
}

func (d *dashboard) runAction(r *web.Request, panel *panel) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	action, ok := findPageAction(d.boundActions, r.PathValue("action"))
	if !ok {
		return web.Abort(http.StatusNotFound)
	}

	return (&resourcePages{panel: panel}).answerAlone(r, action, d.actionPlace(action, r.PathValue("action")))
}

// A dashboard's run counts under its slug and holds no transaction of the panel's.
func (d *dashboard) actionPlace(action *bind.Action, sent string) runPlace {
	place := onPage(strings.TrimPrefix(d.path(), "/"), action, sent)
	place.scope, place.target = "dashboards/"+d.slug+"|"+action.Schema.Name, files.PageActionTarget(d.slug, sent)
	place.transacts = false

	return place
}

func (d *dashboard) label(ctx context.Context) string {
	return cmp.Or(message(ctx, d.navigationLabel, d.navigationLabelKey), message(ctx, d.title, d.titleKey))
}

func (d *dashboard) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
	if d.isHome() || d.withoutNavigation {
		return navigationEntry{}, false, nil
	}
	allowed, err := isAllowed(d.authorize(ctx))
	if err != nil || !allowed {
		return navigationEntry{}, false, err
	}
	url := base + d.path()

	return navigationEntry{group: d.navigationGroup, item: schema.NavigationItem{
		Label:         d.label(ctx),
		URL:           url,
		ActivePattern: url + "*",
		Icon:          d.navigationIcon,
		ActiveIcon:    d.navigationActiveIcon,
		Sort:          d.navigationSort,
	}}, true, nil
}

func (p *panel) dashboardProblems() []error {
	var problems []error
	slugs := map[string]bool{}
	for _, resource := range p.resources {
		slugs["/"+resource.Labels().Slug] = true
	}
	homes := 0
	for _, dashboard := range p.dashboards {
		if err := dashboard.boot(); err != nil {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's dashboard at %q", p.id, dashboard.path()), err))
		}
		if dashboard.isHome() {
			homes++
			continue
		}
		if slugs[dashboard.path()] {
			problems = append(problems, dashboard.site.At(fmt.Errorf("halogen: the %s panel has a resource or another dashboard at %s: give the dashboard another slug", p.id, dashboard.path())))
		}
		slugs[dashboard.path()] = true
	}
	if homes > 1 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has %d dashboards at its home: give each but one a slug", p.id, homes))
	}
	if homes > 0 && p.home != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a home dashboard and a %s, which both claim the panel's own path: give the dashboard a slug, or drop the %s", p.id, p.home.setter, p.home.setter))
	}
	bound, more := bindWidgets(p.widgets, bind.WidgetTarget{User: p.users.Type(), Filters: reflect.TypeFor[struct{}]()}, "widget")
	for _, err := range more {
		problems = append(problems, callsite.Within("halogen: the "+p.id+" panel", err))
	}
	p.boundWidgets = bound

	return append(append(problems, p.leftOutProblems()...), p.dashboardLayoutProblems()...)
}

func (p *panel) base(r *web.Request) string {
	return p.basePath() + p.tenantPath(r)
}

func (d *dashboard) sidebarPlace() (name string, place pagePlacement) {
	place = pagePlacement{d.site, d.navigationGroup, d.navigationParent, d.navigationActiveIcon}
	if d.isHome() {
		return "the home dashboard", place
	}

	return "the " + d.slug + " dashboard", place
}

type navigationPage interface {
	navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error)
	sidebarPlace() (name string, place pagePlacement)
}

type pagePlacement struct {
	site  callsite.Site
	group i18n.Label
	// The engine of the resource or the page whose item holds the page's, or nil.
	parent any
	active schema.Icon
}

func (p *panel) dashboardRoutes(route *routing.Router) {
	for _, dashboard := range p.dashboards {
		dashboard.routes(route, p)
	}
}

// homeLabel is what the sidebar calls the home dashboard, or "" for one that the catalog names.
func (p *panel) homeLabel(ctx context.Context) string {
	for _, dashboard := range p.dashboards {
		if dashboard.isHome() {
			return dashboard.label(ctx)
		}
	}

	return ""
}

// The home dashboard's title is the catalog's Dashboard unless set.
func (d *dashboard) pageTitle(ctx context.Context) string {
	return cmp.Or(message(ctx, d.title, d.titleKey), translate(ctx, "pages.dashboard.title", nil))
}
