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
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// Dashboard is a page of widgets for the users of type U, over the filters
// of type F that its form sets above them, which each widget reads, or
// struct{} for none. The dashboard at the empty slug is the panel's home,
// at the panel's own path; any other is at its slug, with an item in the
// sidebar:
//
//	halogen.NewDashboard[models.User, AudienceFilters]("audience").Title("Audience")
type Dashboard[U auth.Authenticatable, F any] struct {
	in              *Cluster
	slug            string
	title           string
	navigationLabel string
	// The catalog's labels of the title and the navigation label.
	titleKey, navigationLabelKey *i18n.Label
	navigationIcon               schema.Icon
	navigationGroup              i18n.Label
	navigationSort               *int64
	withoutNavigation            bool
	persistFilters               bool
	filtersInModal               bool
	columns                      schema.Responsive[int]
	visible                      func(ctx context.Context) error
	filters                      func(probe *bind.Probe, f *F) (bind.Form, error)
	widgets                      []WidgetItem
	actions                      []action.Item
	without                      []string

	booted       bool
	bootErr      error
	form         bind.Form
	boundWidgets []bind.Widget
	boundActions []bind.ActionItem
}

// NewDashboard returns the dashboard at slug, "" for the panel's home, of
// two columns from the md container size.
func NewDashboard[U auth.Authenticatable, F any](slug string) *Dashboard[U, F] {
	return &Dashboard[U, F]{slug: slug, columns: grid.Columns(2)}
}

// Title sets the dashboard's title, which its page and its sidebar item
// show: words, or a catalog's label, which reads in the request's locale.
// The home dashboard's defaults to the catalog's Dashboard.
func (d *Dashboard[U, F]) Title[T i18n.Words](title T) *Dashboard[U, F] {
	d.title, d.titleKey = wordsOf(title)

	return d
}

// NavigationLabel sets the text of the dashboard's sidebar item, its title
// unless set: words, or a catalog's label.
func (d *Dashboard[U, F]) NavigationLabel[T i18n.Words](label T) *Dashboard[U, F] {
	d.navigationLabel, d.navigationLabelKey = wordsOf(label)

	return d
}

// NavigationIcon sets the icon of the dashboard's sidebar item.
func (d *Dashboard[U, F]) NavigationIcon(icon schema.Icon) *Dashboard[U, F] {
	d.navigationIcon = icon

	return d
}

// NavigationGroup places the dashboard's sidebar item in the group labeled
// group: words, or a catalog's label.
func (d *Dashboard[U, F]) NavigationGroup[T i18n.Words](group T) *Dashboard[U, F] {
	d.navigationGroup = i18n.LabelOf(group)

	return d
}

// NavigationSort sets the place of the dashboard's item in its group,
// lowest first.
func (d *Dashboard[U, F]) NavigationSort(sort int) *Dashboard[U, F] {
	place := int64(sort)
	d.navigationSort = &place

	return d
}

// WithoutNavigation leaves the dashboard out of the sidebar.
func (d *Dashboard[U, F]) WithoutNavigation() *Dashboard[U, F] {
	d.withoutNavigation = true

	return d
}

// PersistFilters has the browser keep the filters that the user sets, for
// their next visit.
func (d *Dashboard[U, F]) PersistFilters() *Dashboard[U, F] {
	d.persistFilters = true

	return d
}

// FiltersInModal opens the filters from the dashboard's header, rather than
// showing them above its widgets.
func (d *Dashboard[U, F]) FiltersInModal() *Dashboard[U, F] {
	d.filtersInModal = true

	return d
}

// Columns sets the most columns of the widgets' grid, which shows as many of
// them as keep 14rem each in its container: one below md, two from md,
// three from 2xl, four from 4xl, five from 6xl, and every one from 7xl.
func (d *Dashboard[U, F]) Columns(columns int) *Dashboard[U, F] {
	d.columns = grid.Columns(columns)
	if columns < 1 || columns > 255 {
		d.columns = schema.NewResponsive(columns)
	}

	return d
}

// ResponsiveColumns sets the columns of the widgets' grid by the container's
// size, for other steps than Columns gives:
//
//	dashboard.ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeMD, 2).From(schema.ContainerSize2XL, 3))
func (d *Dashboard[U, F]) ResponsiveColumns(columns schema.Responsive[int]) *Dashboard[U, F] {
	d.columns = columns

	return d
}

// VisibleFor shows the dashboard, its page and its sidebar item, only to
// the users whom ability allows; any other gets a 403.
func (d *Dashboard[U, F]) VisibleFor(ability func() auth.Ability[U]) *Dashboard[U, F] {
	d.visible = func(ctx context.Context) error { return auth.Authorize(ctx, ability()) }

	return d
}

// Filters sets the form of the dashboard's filters, built over a probe of F,
// whose validated values each widget reads with its Context's Filters. The
// browser keeps them in the query string, as filters[from].
func (d *Dashboard[U, F]) Filters[S FormSchema](build func(f *F) S) *Dashboard[U, F] {
	d.filters = func(probe *bind.Probe, f *F) (bind.Form, error) { return build(f).BindForm(probe) }

	return d
}

// Widgets sets the dashboard's widgets, in order.
func (d *Dashboard[U, F]) Widgets(widgets ...WidgetItem) *Dashboard[U, F] {
	d.widgets = widgets

	return d
}

// HeaderActions sets the actions in the dashboard's header, page actions
// that run on no record.
func (d *Dashboard[U, F]) HeaderActions(items ...action.Item) *Dashboard[U, F] {
	d.actions = items

	return d
}

// DashboardPage is a dashboard of a panel of users U, a *Dashboard[U, F].
type DashboardPage[U auth.Authenticatable] interface {
	boot() error
	isHome() bool
	leftOut() []string
	path() string
	routes(route *routing.Router, panel *Panel[U])
	show(r *web.Request, panel *Panel[U]) *web.Response
	navigationPage
}

// Dashboards adds dashboards to the panel: the one at the empty slug is its
// home, and each other has a page and a sidebar item of its own.
func (p *Panel[U]) Dashboards(dashboards ...DashboardPage[U]) *Panel[U] {
	p.dashboards = append(p.dashboards, dashboards...)
	for _, dashboard := range dashboards {
		p.shell.pages = append(p.shell.pages, dashboard)
	}

	return p
}

// Widgets adds widgets to the panel's home dashboard, after its own, which
// read no filters.
func (p *Panel[U]) Widgets(widgets ...WidgetItem) *Panel[U] {
	p.widgets = append(p.widgets, widgets...)

	return p
}

// Declared returns the dashboard's schema as its builder declares it, at no
// URL and without widgets, which each request adds for its user.
func (d *Dashboard[U, F]) Declared(ctx context.Context) (schema.Dashboard, error) {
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

// boot binds the dashboard's filters, widgets and header actions, once.
func (d *Dashboard[U, F]) boot() error {
	if d.booted {
		return d.bootErr
	}
	d.booted = true
	var problems []error
	if !d.isHome() && strings.TrimSpace(d.title) == "" {
		problems = append(problems, fmt.Errorf("it is at %s and has no title, which its page and sidebar item show: give it one with Title", d.slug))
	}
	if d.in != nil && d.isHome() {
		problems = append(problems, fmt.Errorf("a home dashboard cannot join a cluster"))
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
		probe, f := bind.NewProbe[F]()
		form, err := d.filters(probe, f)
		if err != nil {
			problems = append(problems, fmt.Errorf("its filters: %w", err))
		}
		d.form = form
		for _, input := range form.Inputs {
			switch {
			case input.Unique:
				problems = append(problems, fmt.Errorf("its filters can't have the unique rule of %s, which needs a table", input.Field.Column))
			case input.StateUpdated != nil:
				problems = append(problems, fmt.Errorf("its filters can't have the AfterStateUpdated of %s, which only a resource's form runs", input.Field.Column))
			case upload.TakesUploads(input):
				problems = append(problems, fmt.Errorf("its filters can't upload files, as %s does", input.Field.Column))
			}
		}
		if problem := bind.FormActionsProblem(form.Actions, "its filters"); problem != nil {
			problems = append(problems, problem)
		}
	}
	target := bind.WidgetTarget{User: reflect.TypeFor[U](), Filters: reflect.TypeFor[F]()}
	widgets, more := bindWidgets(d.widgets, target, "widget")
	problems = append(problems, more...)
	for _, widget := range widgets {
		if len(widget.Pages) > 0 {
			problems = append(problems, fmt.Errorf("its widget %s is placed on a resource's page with On, but a dashboard shows each of its widgets: leave On to a resource's header and footer widgets", widget.Name))
		}
	}
	d.boundWidgets = widgets
	actions, actionProblems := bindHeaderActions(d.actions, reflect.TypeFor[U]())
	d.boundActions = actions
	problems = append(problems, actionProblems...)
	d.bootErr = errors.Join(problems...)

	return d.bootErr
}

// isHome reports whether the dashboard is the panel's home.
func (d *Dashboard[U, F]) isHome() bool {
	return d.slug == ""
}

// path returns the dashboard's path under the panel's base.
func (d *Dashboard[U, F]) path() string {
	if d.isHome() {
		return ""
	}

	if d.in != nil {
		return "/" + d.in.path(d.slug)
	}
	return "/" + d.slug
}

// routes registers the dashboard's routes, named dashboards.<slug> or, for
// the home, dashboard: its page, but the home's, which the panel's own path
// answers, the options of its filters that load them, and the runs of its
// header actions.
func (d *Dashboard[U, F]) routes(route *routing.Router, panel *Panel[U]) {
	name := "dashboard."
	if !d.isHome() {
		name = "dashboards." + d.slug + "."
		route.Get(d.path(), func(r *web.Request) *web.Response { return d.show(r, panel) }).Name("dashboards." + d.slug)
	}
	route.Get(d.path()+"/fields/{field}/options", func(r *web.Request) *web.Response { return d.options(r, panel) }).Name(name + "fields.options")
	route.Post(d.path()+"/actions/{action}", func(r *web.Request) *web.Response { return d.runAction(r, panel) }).
		Name(name + "actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

// authorize checks that the user may see the dashboard.
func (d *Dashboard[U, F]) authorize(ctx context.Context) error {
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
	p.checks.sets("HomeURL")
	p.home = &homeURL[U]{url: url, setter: "HomeURL"}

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
	p.checks.sets("HomeURLFunc")
	p.home = &homeURL[U]{build: url, setter: "HomeURLFunc"}

	return p
}

// homeURL is where the panel's own path and its logo lead in place of a
// home dashboard: url, or the URL that build gives for the user. setter
// names the setter that set it, which a boot problem quotes.
type homeURL[U any] struct {
	url    string
	build  func(ctx context.Context, user *U) (string, error)
	setter string
}

// homeURLFor returns where the panel's own path and its logo lead user, nil
// for a guest or a user whom the panel doesn't let in: absent without a
// home URL, and null outside a tenant in a panel with tenants, whose home is
// a tenant's, and for a nil user when HomeURLFunc builds the URL.
func (p *Panel[U]) homeURLFor(r *web.Request, user *U) (schema.Nullable[string], error) {
	switch {
	case p.home == nil:
		return schema.Nullable[string]{}, nil
	case p.tenancy != nil && r.PathValue("tenant") == "":
		return schema.Null[string](), nil
	case p.home.build == nil:
		return schema.NewNullable(p.home.url), nil
	case user == nil:
		return schema.Null[string](), nil
	}
	url, err := p.home.build(r, user)
	if err != nil {
		return schema.Nullable[string]{}, err
	}

	return schema.NewNullable(url), nil
}

// dashboard answers the panel's home: its home dashboard, or else a
// redirect to its home URL, or a page without widgets when it has neither.
func (p *Panel[U]) dashboard(r *web.Request) *web.Response {
	for _, dashboard := range p.dashboards {
		if dashboard.isHome() {
			return dashboard.show(r, p)
		}
	}
	home, err := p.homeURLFor(r, auth.User[U](r))
	if err != nil {
		return web.Fail(err)
	}
	if url, ok := home.Value(); ok {
		return web.Redirect(url)
	}

	return inertia.RenderPage(pages.Dashboard{})
}

// show answers the dashboard's page, under its ability: its widgets that
// the user may see, with the filters that the query string sets, validated,
// and its header actions.
func (d *Dashboard[U, F]) show(r *web.Request, panel *Panel[U]) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	filters, values, errs, err := d.readFilters(r)
	if err != nil {
		return web.Fail(err)
	}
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
	declared, err := d.Declared(r)
	if err != nil {
		return web.Fail(err)
	}
	declared.URL = panel.base(r) + d.path()
	if declared.Title == "" {
		declared.Title = panel.trans(r, "pages.dashboard.title", nil)
	}
	declared.Widgets = shown
	pg := &resourcePages[U]{panel: panel}
	states := map[string]schema.RecordActionState{}
	for _, action := range bind.Actions(d.boundActions) {
		state, err := pg.actionState(r, action, nil)
		if err != nil {
			return web.Fail(err)
		}
		if state != nil {
			states[action.Schema.Name] = *state
		}
	}
	page := pages.Dashboard{
		Dashboard:    schema.NewNullable(declared),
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

// homeWidgets returns the panel's widgets that its home dashboard shows
// after own: those that own doesn't list and without doesn't name.
func (p *Panel[U]) homeWidgets(own []bind.Widget, without []string) []bind.Widget {
	var added []bind.Widget
	for _, widget := range p.boundWidgets {
		if !slices.ContainsFunc(own, func(mine bind.Widget) bool { return mine.Name == widget.Name }) && !slices.Contains(without, widget.Name) {
			added = append(added, widget)
		}
	}

	return added
}

// readFilters returns the dashboard's filters that the query string sets,
// validated, with their values by field and no errors; or else, when they
// are invalid, the defaults for the widgets, with the request's values and
// each field's first error, which the form shows.
func (d *Dashboard[U, F]) readFilters(r *web.Request) (*F, map[string]jsontext.Value, map[string]string, error) {
	errs := map[string]string{}
	if len(d.form.Inputs) == 0 {
		return new(F), map[string]jsontext.Value{}, errs, nil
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
	filters, values, failed, err := validate.Query[F](r, d.form.Inputs, texts)
	if err != nil || len(failed) == 0 {
		return filters, values, errs, err
	}
	for field, messages := range failed.All() {
		if len(messages) > 0 {
			errs[field] = messages[0]
		}
	}
	filters, _, _, err = validate.Query[F](r, d.form.Inputs, nil)

	return filters, values, errs, err
}

// filterTexts returns the dashboard's filters in rawQuery, filters[name] as
// a text and filters[name][] as a list, by name.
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

// filtersFor returns the filters' form as the user sees it, and the labels
// of the records that its relationship selects hold in values.
func (d *Dashboard[U, F]) filtersFor(ctx context.Context, values map[string]jsontext.Value) (schema.Form, schema.OptionLabels, error) {
	access, err := bind.ResolveAccess(ctx, d.form.Inputs)
	if err != nil {
		return schema.Form{}, nil, err
	}
	form, err := bind.Adjust(ctx, d.form.Adjustments, access.Form(d.form.Schema))
	if err != nil {
		return schema.Form{}, nil, err
	}
	labels := schema.OptionLabels{}
	for _, input := range d.form.Inputs {
		value, ok := values[input.Field.Column]
		if input.OptionLabels == nil || input.Related == nil || !ok || access.IsHidden(input.Field.Column) {
			continue
		}
		var keys []any
		if json.Unmarshal(value, &keys) != nil {
			var key any
			if json.Unmarshal(value, &key) != nil || key == nil {
				continue
			}
			keys = []any{key}
		}
		texts := make([]string, len(keys))
		for i, key := range keys {
			texts[i] = fmt.Sprint(key)
		}
		found, err := input.OptionLabels(ctx, texts)
		if err != nil {
			return schema.Form{}, nil, err
		}
		switch {
		case input.Link != nil || value[0] == '[':
			labels[input.Field.Column] = schema.OptionLabel{Options: nonNil(found)}
		case len(found) > 0:
			labels[input.Field.Column] = schema.OptionLabel{Label: found[0].Label}
		}
	}

	return form, labels, nil
}

// options answers GET {dashboard}/fields/{field}/options with the options
// of the filter that loads them, [{ "value", "label" }]: a relationship
// select's are the records that ?search= finds, within the scope of the
// related model's resource in the panel, which must let the user list them;
// a select whose options follow other filters' gets them for ?parent=. A
// filter hidden from the user, or one they may not change, is a 403, and
// any other field a 404.
func (d *Dashboard[U, F]) options(r *web.Request, panel *Panel[U]) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	field := r.PathValue("field")
	index := slices.IndexFunc(d.form.Inputs, func(input bind.Input) bool {
		return input.Field.Column == field && input.Options != nil
	})
	if index < 0 {
		return web.Abort(http.StatusNotFound)
	}
	input := d.form.Inputs[index]
	access, err := bind.ResolveAccess(r, d.form.Inputs)
	if err != nil {
		return web.Fail(err)
	}
	if access.IsHidden(field) || access.IsLocked(field) {
		return web.Abort(http.StatusForbidden)
	}
	query := optionsQueryOf(r)
	if input.Related != nil {
		related, ok := panel.resourceOf(input.Related)
		if !ok {
			return web.Abort(http.StatusNotFound)
		}
		allowed, err := isAllowed(related.authorizeViewAny(r))
		if err != nil {
			return web.Fail(err)
		}
		if !allowed {
			return web.Abort(http.StatusForbidden)
		}
		query.Related = related
	}
	found, err := input.Options(r, boundQuery(r, query))
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(nonNil(found))
}

// runAction answers POST {dashboard}/actions/{action}, which runs a header
// action of the dashboard: an action that it doesn't have is a 404, one
// that it doesn't offer the user a 403, invalid input a 422 and a run over
// the action's rate limit a 429.
func (d *Dashboard[U, F]) runAction(r *web.Request, panel *Panel[U]) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	action, ok := findAction(d.boundActions, r.PathValue("action"))
	if !ok || action.Kind != bind.ActionPage {
		return web.Abort(http.StatusNotFound)
	}
	pg := &resourcePages[U]{panel: panel}
	if err := pg.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if _, ok := precognitionOf(r); ok {
		_, err := action.Prepare(r)
		return prepared(r, err)
	}
	if err := pg.throttle(r, action.RateLimit, "dashboards/"+d.slug+"|"+action.Schema.Name); err != nil {
		return web.Fail(err)
	}
	input, err := action.Prepare(r)
	if err != nil {
		return web.Fail(err)
	}
	input, stored, err := storeActionFiles(r, files.PageActionTarget(d.slug, r.PathValue("action")), action, input)
	if err != nil {
		return web.Fail(err)
	}
	// The action may write the stored files before it fails.
	stored.Hold(r)
	result, err := action.Handle(r, nil, input)
	if err = stored.Settle(r, err); err != nil {
		return pg.actionFailed(r, err)
	}

	return panel.respond(r, result)
}

// navigationEntry returns the dashboard's sidebar item for the user, and
// false for the home, which is the panel's own item, for a dashboard
// without one, and for a user who may not see it.
func (d *Dashboard[U, F]) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
	if d.isHome() || d.withoutNavigation {
		return navigationEntry{}, false, nil
	}
	allowed, err := isAllowed(d.authorize(ctx))
	if err != nil || !allowed {
		return navigationEntry{}, false, err
	}
	url := base + d.path()
	label := cmp.Or(message(ctx, d.navigationLabel, d.navigationLabelKey), message(ctx, d.title, d.titleKey))

	return navigationEntry{group: d.navigationGroup, item: schema.NavigationItem{
		Label:         label,
		URL:           url,
		ActivePattern: url + "*",
		Icon:          d.navigationIcon,
		Sort:          d.navigationSort,
	}}, true, nil
}

// dashboardProblems boots the panel's dashboards and its widgets, and
// refuses two homes, two dashboards of one slug, or one at a resource's.
func (p *Panel[U]) dashboardProblems() []error {
	var problems []error
	slugs := map[string]bool{}
	for _, resource := range p.resources {
		slugs["/"+resource.Labels().Slug] = true
	}
	homes := 0
	for _, dashboard := range p.dashboards {
		if err := dashboard.boot(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's dashboard at %q: %w", p.id, dashboard.path(), err))
		}
		if dashboard.isHome() {
			homes++
			continue
		}
		if slugs[dashboard.path()] {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has a resource or another dashboard at %s: give the dashboard another slug", p.id, dashboard.path()))
		}
		slugs[dashboard.path()] = true
	}
	if homes > 1 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has %d dashboards at its home: give each but one a slug", p.id, homes))
	}
	if homes > 0 && p.home != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a home dashboard and a %s, which both claim the panel's own path: give the dashboard a slug, or drop the %s", p.id, p.home.setter, p.home.setter))
	}
	if len(p.widgets) > 0 && homes == 0 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel's widgets show on its home dashboard, which it has none of: add one with Dashboards", p.id))
	}
	bound, more := bindWidgets(p.widgets, bind.WidgetTarget{User: reflect.TypeFor[U](), Filters: reflect.TypeFor[struct{}]()}, "widget")
	for _, err := range more {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: %w", p.id, err))
	}
	p.boundWidgets = bound

	return append(problems, p.leftOutProblems()...)
}

// base returns the path of the panel's pages for the request: the panel's
// own, under the request's tenant in a panel with tenants, whose host holds
// the tenant with a tenant domain.
func (p *Panel[U]) base(r *web.Request) string {
	return p.path + p.tenantPath(r)
}

// sidebarPlace names the dashboard in a boot problem and returns the
// group of its item.
func (d *Dashboard[U, F]) sidebarPlace() (name string, group i18n.Label) {
	if d.isHome() {
		return "the home dashboard", d.navigationGroup
	}

	return "the " + d.slug + " dashboard", d.navigationGroup
}

// navigationPage is a page of the panel that may have an item in the
// sidebar.
type navigationPage interface {
	navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error)
	sidebarPlace() (name string, group i18n.Label)
}

// dashboardRoutes registers each dashboard's routes.
func (p *Panel[U]) dashboardRoutes(route *routing.Router) {
	for _, dashboard := range p.dashboards {
		dashboard.routes(route, p)
	}
}
