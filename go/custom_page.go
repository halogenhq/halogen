package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// CustomPageDefinition is a page of the panel whose content a host's component draws,
// under the name that its asset module registers, with the props P that the
// page gives the user for the query string's parameters Q, a struct that
// Laravel's query binding reads, struct{} for none:
//
//	type ReportsPage struct{}
//
//	func (ReportsPage) Component() string             { return "Reports" }
//	func (ReportsPage) Slug() string                  { return "reports" }
//	func (ReportsPage) Title(context.Context) string  { return "Reports" }
//
//	func (ReportsPage) Authorize(ctx context.Context, user *models.User) error {
//		return policies.ViewReports()(ctx, user)
//	}
//
//	func (ReportsPage) Props(ctx context.Context, user *models.User, _ struct{}) (ReportsProps, error) {
//		posts, err := model.Query[models.Post]().Count(ctx)
//		return ReportsProps{Posts: posts}, err
//	}
//
//	panel.CustomPages(halogen.NewCustomPage(ReportsPage{}))
//
// A visit to the page swaps only the content: the sidebar stays, as between
// Halogen's own pages. Its props are a partial prop, which the component
// reloads alone for other parameters, such as the month that a calendar
// shows.
type CustomPageDefinition[U auth.Authenticatable, P, Q any] interface {
	// Component returns the name that the asset module registers the page's
	// component under.
	Component() string
	// Slug returns the page's path under the panel, such as reports. A
	// segment after the first may hold a value, as providers/{id}, which
	// [PathValue] reads and [PageURL] takes. Such a page has no item in the
	// sidebar.
	Slug() string
	// Title returns the page's heading and the title of its browser tab, in
	// the request's locale.
	Title(ctx context.Context) string
	// Authorize says whether user may open the page: a user whom it denies
	// neither sees the page's item nor opens the page, which is a 403 with
	// the denial's message.
	Authorize(ctx context.Context, user *U) error
	// Props returns what the page's component receives for user and the
	// query string's parameters.
	Props(ctx context.Context, user *U, query Q) (P, error)
}

// PageHandler is a typed POST handler of a custom page, at
// {panel}/{slug}/{name}, such as moving a meetup to the day that the user
// drops it on, which takes the JSON input I and answers the JSON output O:
//
//	type MoveMeetup struct{}
//
//	func (MoveMeetup) Name() string { return "move-meetup" }
//
//	func (MoveMeetup) Handle(ctx context.Context, user *models.User, input MoveMeetupInput) (MovedMeetup, error) { … }
//
// Its input is a struct that Laravel's validation reads from the body, as a
// handler's r.Validate does, so invalid input is a 422 with the fields'
// errors. A handler with an Authorize(ctx context.Context, user *U) error
// method runs only for the users whom it allows, beside the page's own
// Authorize: a denial is a 403 with its message.
type PageHandler[U, I, O any] interface {
	// Name returns the handler's path segment under the page, in kebab case.
	Name() string
	// Handle handles the validated input for user.
	Handle(ctx context.Context, user *U, input I) (O, error)
}

// CustomPage is a custom page as the panel registers it: its title, its
// sidebar item, its content's width, the actions in its header and its
// handlers. Each panel registers a value of its own, so one page shows in
// two panels with options of each:
//
//	admin.CustomPages(halogen.NewCustomPage(CalendarPage{}).NavigationGroup("Events"))
//	portal.CustomPages(halogen.NewCustomPage(CalendarPage{}).Title("Calendar"))
type CustomPage[U auth.Authenticatable] struct {
	pageMember
	engine *customPage
}

type customPage struct {
	site       callsite.Site
	user       reflect.Type
	component  string
	slug       string
	title      func(ctx context.Context) string
	opens      *users.Named
	authorize  users.Check
	props      func(r *web.Request) (any, error)
	navigation pageNavigation
	badge      func(ctx context.Context) (*schema.NavigationBadge, error)
	width      schema.Width
	in         *Cluster
	actions    []action.Item
	bound      []bind.ActionItem
	handlers   []pageHandler
	problems   []error
	// Nil follows the panel.
	subscription *bool
	// The names of the values in the slug, as id in providers/{id}.
	values []string
}

type pageHandler struct {
	name      string
	run       func(r *web.Request) (any, error)
	authorize *users.Named
}

// NewCustomPage returns the custom page that page declares, which the
// panel's CustomPages registers, with its setters for the panel's sidebar
// and the page's header:
//
//	halogen.NewCustomPage(CalendarPage{}).NavigationIcon(schema.IconCalendar).NavigationGroup("Events")
func NewCustomPage[U auth.Authenticatable, P, Q any](page CustomPageDefinition[U, P, Q]) *CustomPage[U] {
	engine := &customPage{
		site:      callsite.Here(),
		user:      reflect.TypeFor[U](),
		component: page.Component(),
		slug:      page.Slug(),
		title:     page.Title,
		opens:     users.NamedAs(bind.AuthorizeName(bind.TypeOf(page)), page.Authorize),
	}
	engine.values, engine.problems = addressValues(engine.slug)
	engine.navigation.without = len(engine.values) > 0
	engine.authorize = func(ctx context.Context) error {
		return decidedOnce(ctx, engine, users.Held(auth.User[U](ctx)), "authorize", func() error { return engine.opens.Check(ctx) })
	}
	if query := reflect.TypeFor[Q](); query.Kind() != reflect.Struct {
		engine.problems = append(engine.problems, fmt.Errorf("its query string's parameters, of type %s, aren't a struct: take struct{} for none", query))
		return &CustomPage[U]{pageMemberOf(engine), engine}
	}
	engine.props = func(r *web.Request) (any, error) {
		query, err := r.Query[Q]()
		if err != nil {
			return nil, err
		}

		return page.Props(r, auth.User[U](r), query)
	}

	return &CustomPage[U]{pageMemberOf(engine), engine}
}

// Title sets the page's heading and the title of its browser tab in this
// panel, in place of the page's Title.
func (c *CustomPage[U]) Title[T i18n.Words](title T) *CustomPage[U] {
	c.engine.title = i18n.LabelOf(title).Message

	return c
}

// NavigationLabel sets the label of the page's item in the sidebar, its title
// unless set.
func (c *CustomPage[U]) NavigationLabel[T i18n.Words](label T) *CustomPage[U] {
	c.engine.navigation.label = i18n.LabelOf(label).Message

	return c
}

// Cluster puts the page in cl, under its path, as website/redirect-check,
// with cl's sub-navigation and breadcrumbs, in place of its own item in the
// sidebar.
func (c *CustomPage[U]) Cluster(cl *Cluster) *CustomPage[U] {
	if c.engine.in == nil {
		c.engine.in, c.engine.slug = cl, cl.path(c.engine.slug)
	}

	return c
}

func (c *CustomPage[U]) declared() any { return c.engine }

func (c *customPage) cluster() *Cluster { return c.in }

// NavigationIcon sets the icon of the page's item in the sidebar.
func (c *CustomPage[U]) NavigationIcon(icon schema.Icon) *CustomPage[U] {
	c.engine.navigation.icon = icon

	return c
}

// NavigationActiveIcon sets the icon of the page's item in place of its
// NavigationIcon while the page is open, such as a filled shape of the same
// picture.
func (c *CustomPage[U]) NavigationActiveIcon(icon schema.Icon) *CustomPage[U] {
	c.engine.navigation.active = icon

	return c
}

// NavigationParentItem shows the page's item under the item of parent, a
// resource or another page of the panel in the same group.
func (c *CustomPage[U]) NavigationParentItem(parent navigation.Parent) *CustomPage[U] {
	c.engine.navigation.parent = parentOf(parent)

	return c
}

// NavigationGroup puts the page's item in the sidebar's group labeled label,
// which the panel's NavigationGroups declares.
func (c *CustomPage[U]) NavigationGroup[T i18n.Words](label T) *CustomPage[U] {
	c.engine.navigation.group = i18n.LabelOf(label)

	return c
}

// NavigationSort places the page's item among its group's: the items with a
// sort come first, lowest first.
func (c *CustomPage[U]) NavigationSort(sort int) *CustomPage[U] {
	c.engine.navigation.sort = new(int64(sort))

	return c
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the page's item, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (c *CustomPage[U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *CustomPage[U] {
	c.engine.badge = users.ReadOf(badge)

	return c
}

// WithoutNavigation leaves the page's item out of the sidebar, while the
// page stays open to the users whom its Authorize allows.
func (c *CustomPage[U]) WithoutNavigation() *CustomPage[U] {
	c.engine.navigation.without = true

	return c
}

// MaxContentWidth sets how wide the page's content grows, the panel's width
// unless set.
func (c *CustomPage[U]) MaxContentWidth(width schema.Width) *CustomPage[U] {
	c.engine.width = width

	return c
}

// HeaderActions sets the actions in the page's header, which run on no
// record: an action.NewPageAction, or an action.NewPageURLAction that opens a
// URL. The panel draws them in the
// header, whatever draws the page's content, and runs them at
// {panel}/{slug}/actions/{action} under the page's Authorize and the
// action's own.
func (c *CustomPage[U]) HeaderActions(items ...action.Item) *CustomPage[U] {
	c.engine.actions = items

	return c
}

type handlerAuthorizer[U auth.Authenticatable] interface {
	Authorize(ctx context.Context, user *U) error
}

// Handler adds a typed POST handler of the page, which each panel that
// registers the page routes at {panel}/{slug}/{name}:
//
//	halogen.NewCustomPage(CalendarPage{}).Handler(MoveMeetup{})
//
// The page fails to boot when its name isn't one kebab-case path segment,
// is actions, which the header actions take, or is another handler's.
func (c *CustomPage[U]) Handler[I, O any](handler PageHandler[U, I, O]) *CustomPage[U] {
	name := handler.Name()
	switch {
	case !names.IsKebab(name):
		c.engine.problems = append(c.engine.problems, fmt.Errorf("its handler name %q isn't one kebab-case path segment", name))
		return c
	case name == "actions":
		c.engine.problems = append(c.engine.problems, fmt.Errorf("its handler name actions is the header actions' path: give the handler another"))
		return c
	case slices.ContainsFunc(c.engine.handlers, func(added pageHandler) bool { return added.name == name }):
		c.engine.problems = append(c.engine.problems, fmt.Errorf("its handler %s is added twice: add it once", name))
		return c
	}
	if input := reflect.TypeFor[I](); input.Kind() != reflect.Struct {
		c.engine.problems = append(c.engine.problems, fmt.Errorf("its handler %s's input, of type %s, isn't a struct that validation reads the body into: take struct{} for none", name, input))
		return c
	}
	var own *users.Named
	if authorize, ok := any(handler).(handlerAuthorizer[U]); ok {
		own = users.NamedAs(bind.AuthorizeName(bind.TypeOf(handler)), authorize.Authorize)
	} else if problem := signature.Mismatch[handlerAuthorizer[U]](handler, "Authorize(ctx context.Context, user *"+reflect.TypeFor[U]().String()+") error"); problem != "" {
		c.engine.problems = append(c.engine.problems, fmt.Errorf("its handler %s has %s", name, problem))
		return c
	}
	c.engine.handlers = append(c.engine.handlers, pageHandler{name: name, authorize: own, run: func(r *web.Request) (any, error) {
		if own != nil {
			if err := own.Check(r); err != nil {
				return nil, err
			}
		}
		input, err := r.Validate[I]()
		if err != nil {
			return nil, err
		}

		return handler.Handle(r, auth.User[U](r), input)
	}})

	return c
}

// PageURL returns the URL of page in the panel of the request on ctx, under
// its tenant. params are the names and the values that the page's address
// holds:
//
//	halogen.PageURL(ctx, ProviderPage{}, "id", provider.ID)
func PageURL[U auth.Authenticatable, P, Q any](ctx context.Context, page CustomPageDefinition[U, P, Q], params ...any) (string, error) {
	return customPageURL(ctx, page.Slug(), "show", params...)
}

// HandlerURL returns the URL that handler, a handler of page, answers at in
// the panel of the request on ctx, under its tenant, which the page's
// component posts to. The values in the page's address are the request's:
//
//	moveURL, err := halogen.HandlerURL(ctx, page, MoveMeetup{})
func HandlerURL[U auth.Authenticatable, P, Q, I, O any](ctx context.Context, page CustomPageDefinition[U, P, Q], handler PageHandler[U, I, O]) (string, error) {
	slug := page.Slug()
	values, _ := addressValues(slug)
	if len(values) == 0 {
		return customPageURL(ctx, slug, "handlers", "handler", handler.Name())
	}
	params := make([]any, 0, 2*len(values))
	for _, name := range values {
		params = append(params, name, pageValues(ctx)[name])
	}
	at, err := customPageURL(ctx, slug, "show", params...)
	if err != nil {
		return "", err
	}

	return at + "/" + handler.Name(), nil
}

// CustomPages registers custom pages in the panel, whose items join the
// sidebar beside the resources'.
func (p *Panel[U]) CustomPages(pages ...*CustomPage[U]) *Panel[U] {
	for _, page := range pages {
		p.engine.customPages = append(p.engine.customPages, page.engine)
		p.engine.shell.registered = append(p.engine.shell.registered, page.engine)
	}

	return p
}

func (c *customPage) boot() error {
	problems := slices.Clone(c.problems)
	if slices.ContainsFunc(strings.Split(c.slug, "/"), func(segment string) bool { return !isAddressSegment(segment) }) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case: use lowercase letters and digits between single dashes, such as reports", c.slug))
	}
	switch {
	case strings.TrimSpace(c.component) == "":
		problems = append(problems, fmt.Errorf("its component is empty: give it the name that the asset module registers"))
	case strings.HasPrefix(c.component, "Halogen/"):
		problems = append(problems, fmt.Errorf("its component %s is in Halogen's own Halogen/ namespace: give it a name of its own", c.component))
	}
	bound, actionProblems := bindHeaderActions(c.actions, c.user)
	c.bound = bound
	problems = append(problems, actionProblems...)

	return c.site.At(errors.Join(append(problems, c.valueProblems()...)...))
}

func bindHeaderActions(items []action.Item, user reflect.Type) ([]bind.ActionItem, []error) {
	var bound []bind.ActionItem
	var problems []error
	target := bind.ActionTarget{User: user}
	seen := map[string]bool{}
	for _, item := range items {
		item, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, callsite.Within("its header actions", err))
			continue
		}
		bound = append(bound, item)
		for _, action := range bind.Actions([]bind.ActionItem{item}) {
			name := action.Schema.Name
			switch {
			case action.Kind == bind.ActionURL && !action.OnPage:
				problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action, whose URL isn't a page's: declare it with action.NewPageURLAction", name)))
			case action.Kind != bind.ActionPage && action.Kind != bind.ActionURL:
				problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action, which isn't a page's: declare it with action.NewPageAction", name)))
			case seen[name]:
				problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action twice: show it once", name)))
			case queuedProblem(action) != "":
				problems = append(problems, action.Site.At(fmt.Errorf("its header actions hold the %s action, %s", name, queuedProblem(action))))
			}
			seen[name] = true
		}
	}
	var header []schema.Action
	for _, action := range bind.Actions(bound) {
		header = append(header, action.Schema)
	}

	return bound, append(problems, keyBindingClashes("header", header, nil)...)
}

func (c *customPage) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
	if c.navigation.without {
		return navigationEntry{}, false, nil
	}
	allowed, err := isAllowed(c.authorize(ctx))
	if err != nil || !allowed {
		return navigationEntry{}, false, err
	}
	url := base + "/" + c.slug
	label := c.title
	if c.navigation.label != nil {
		label = c.navigation.label
	}

	return navigationEntry{group: c.navigation.group, item: schema.NavigationItem{
		Label:         label(ctx),
		URL:           url,
		ActivePattern: url + "*",
		Icon:          c.navigation.icon,
		ActiveIcon:    c.navigation.active,
		Sort:          c.navigation.sort,
	}}, true, nil
}

func (c *customPage) sidebarPlace() (name string, place pagePlacement) {
	return "the " + c.slug + " page", pagePlacement{c.site, c.navigation.group, c.navigation.parent, c.navigation.active}
}

func (c *customPage) navigationBadge(ctx context.Context, base string) (string, *schema.NavigationBadge, error) {
	if c.badge == nil || c.navigation.without {
		return "", nil, nil
	}
	allowed, err := isAllowed(c.authorize(ctx))
	if err != nil || !allowed {
		return "", nil, err
	}
	badge, err := c.badge(ctx)

	return base + "/" + c.slug, badge, err
}

func (c *customPage) routes(p *panel, route *routing.Router) {
	if len(c.values) > 0 {
		c.valuedRoutes(p, route)
		return
	}
	route.Prefix("/" + c.slug).Name(dotted(c.slug) + ".").Group(func(route *routing.Router) {
		route.Get("/", func(r *web.Request) *web.Response { return c.show(p, r) }).Name("show")
		run := func(r *web.Request) *web.Response { return c.runAction(p, r) }
		precognitive(route).Post("/actions/{action}", run).Name("actions")
		reading(route).Post("/actions/{action}/form-state", modalState(run)).Name("actions.form-state")
		reading(route).Get("/actions/{action}/fields/{field}/options", modalOptions(run)).Name("actions.fields.options")
		route.Get("/actions/downloads/{token}", func(r *web.Request) *web.Response { return c.download(p, r) }).Name("actions.downloads")
		if len(c.handlers) > 0 {
			route.Post("/{handler}", func(r *web.Request) *web.Response { return c.handle(p, r) }).Name("handlers")
		}
	})
}

func (c *customPage) show(p *panel, r *web.Request) *web.Response {
	if err := c.authorize(r); err != nil {
		return web.Fail(err)
	}
	states, err := headerActionStates(p, r, c.bound)
	if err != nil {
		return web.Fail(err)
	}
	header, err := headerSchema(r, c.bound, states)
	if err != nil {
		return web.Fail(err)
	}
	width := schema.Null[schema.Width]()
	if c.width != "" {
		width = schema.NewNullable(c.width)
	}

	p.enterPage(r, schema.PageComponent(c.component))
	page := pages.NewHostPage(c.component)
	page.Title, page.MaxContentWidth, page.HeaderActions, page.ActionStates = c.title(r), width, header, states
	page.ActionBadges = actionBadges(r, c.bound, states)
	page.Props = inertia.Lazy(func(ctx context.Context) (any, error) {
		return c.props(r.WithContext(withPageValues(ctx, pageValues(r))))
	})
	if page.Breadcrumbs, err = c.crumbs(r, p); err != nil {
		return web.Fail(err)
	}
	if c.in != nil {
		if page.SubNavigation, page.SubNavigationBadges, err = p.clusterProps(r, c.in, c.fixedPath()); err != nil {
			return web.Fail(err)
		}
		page.Breadcrumbs = slices.Insert(page.Breadcrumbs, 0, c.in.crumb(r, p.base(r)))
	}
	if len(page.Breadcrumbs) > 0 {
		page.Breadcrumbs = append(page.Breadcrumbs, schema.Breadcrumb{Title: page.Title})
	}
	page.IconNodes = icons.Prop(header, states, page.SubNavigation)

	return pages.RenderInBrowser(r, page)
}

func headerActionStates(p *panel, r *web.Request, bound []bind.ActionItem) (map[string]schema.RecordActionState, error) {
	pages := &resourcePages{panel: p}
	states := map[string]schema.RecordActionState{}
	for _, action := range bind.Actions(bound) {
		state, err := pages.actionState(r, action, nil)
		if err != nil {
			return nil, err
		}
		if state != nil {
			states[action.Schema.Name] = *state
		}
	}

	return states, nil
}

func (c *customPage) download(p *panel, r *web.Request) *web.Response {
	if err := c.authorize(r); err != nil {
		return web.Fail(err)
	}

	return headerDownload(p, r, c.bound, pathAt(r, c.slug))
}

func (c *customPage) runAction(p *panel, r *web.Request) *web.Response {
	if err := c.authorize(r); err != nil {
		return web.Fail(err)
	}

	return runHeaderAction(p, r, c.bound, pathAt(r, c.slug))
}

// headerAction finds the action name of the header of the page at path, with the check that the page makes of its
// user and the place that the action runs at, as the page's own route finds them, for a queued run's job.
func (p *panel) headerAction(path, name string) (*bind.Action, func(context.Context) error, runPlace, bool) {
	for _, d := range p.dashboards {
		if action, ok := findPageAction(d.boundActions, name); ok && strings.TrimPrefix(d.path(), "/") == path {
			return action, d.authorize, d.actionPlace(action, name), true
		}
	}
	for _, pg := range p.pages {
		if action, ok := findPageAction(pg.boundHeader, name); ok && pg.path() == path {
			return action, pg.allows, onPage(path, action, name), true
		}
	}
	for _, c := range p.customPages {
		if action, ok := findPageAction(c.bound, name); ok && c.slug == path {
			return action, c.authorize, onPage(path, action, name), true
		}
	}

	return nil, nil, runPlace{}, false
}

// findPageAction finds the action name of a page's header that runs on the server, which a URL action doesn't.
func findPageAction(bound []bind.ActionItem, name string) (*bind.Action, bool) {
	action, ok := findAction(bound, name)

	return action, ok && action.Kind == bind.ActionPage
}

func runHeaderAction(p *panel, r *web.Request, bound []bind.ActionItem, slug string) *web.Response {
	action, ok := findPageAction(bound, r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}

	return (&resourcePages{panel: p}).answerAlone(r, action, onPage(slug, action, r.PathValue("action")))
}

// headerDownload answers the link of a download that the header of the page at slug holds.
func headerDownload(p *panel, r *web.Request, bound []bind.ActionItem, slug string) *web.Response {
	find := func(name string) (*bind.Action, bool) { return findPageAction(bound, name) }

	return (&resourcePages{panel: p}).downloadAlone(r, find, func(action *bind.Action, sent string) runPlace { return onPage(slug, action, sent) })
}

func (c *customPage) handle(p *panel, r *web.Request) *web.Response {
	index := slices.IndexFunc(c.handlers, func(handler pageHandler) bool { return handler.name == r.PathValue("handler") })
	if index < 0 {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := c.authorize(r); err != nil {
		return web.Fail(err)
	}
	var output any
	err := inPanelTransaction(p, r, func(r *web.Request) error {
		var err error
		output, err = c.handlers[index].run(r)
		return err
	})
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(output)
}

func inPanelTransaction(p *panel, r *web.Request, run func(r *web.Request) error) error {
	if !p.databaseTransactions {
		return run(r)
	}

	return db.Transaction(r, func(ctx context.Context) error { return run(r.WithContext(ctx)) })
}
