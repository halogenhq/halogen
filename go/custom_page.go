package halogen

import (
	"context"
	"fmt"
	"net/http"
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
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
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
	// Slug returns the page's path segment under the panel, such as reports.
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
//	portal.CustomPages(halogen.NewCustomPage(CalendarPage{}).Title(portal.Label(PortalCalendar)))
type CustomPage[U auth.Authenticatable] struct {
	component       string
	slug            string
	title           func(ctx context.Context) string
	navigationLabel func(ctx context.Context) string
	authorize       func(ctx context.Context, user *U) error
	ownAuthorize    func(ctx context.Context, user *U) error
	props           func(r *web.Request, user *U) (any, error)
	navigation      resourceNavigation
	badge           func(ctx context.Context, user *U) (*schema.NavigationBadge, error)
	width           schema.Width
	in              *Cluster
	actions         []action.Item
	bound           []bind.ActionItem
	handlers        []pageHandler[U]
	problems        []error
	// subscription is whether the page needs the tenant's subscription,
	// nil to follow the panel.
	subscription *bool
}

// pageHandler is a handler of a custom page: its name, and its run for the
// request's user, which validates the request's input.
type pageHandler[U any] struct {
	name string
	run  func(r *web.Request, user *U) (any, error)
}

// NewCustomPage returns the custom page that page declares, which the
// panel's CustomPages registers, with its setters for the panel's sidebar
// and the page's header:
//
//	halogen.NewCustomPage(CalendarPage{}).NavigationIcon("calendar").NavigationGroup("Events")
func NewCustomPage[U auth.Authenticatable, P, Q any](page CustomPageDefinition[U, P, Q]) *CustomPage[U] {
	c := &CustomPage[U]{
		component:    page.Component(),
		slug:         page.Slug(),
		title:        page.Title,
		ownAuthorize: page.Authorize,
	}
	c.authorize = func(ctx context.Context, user *U) error {
		return granted(ctx, c.ability(), page.Authorize)(ctx, user)
	}
	if query := reflect.TypeFor[Q](); query.Kind() != reflect.Struct {
		c.problems = append(c.problems, fmt.Errorf("its query string's parameters, of type %s, aren't a struct: take struct{} for none", query))
		return c
	}
	c.props = func(r *web.Request, user *U) (any, error) {
		query, err := r.Query[Q]()
		if err != nil {
			return nil, err
		}

		return page.Props(r, user, query)
	}

	return c
}

// Title sets the page's heading and the title of its browser tab in this
// panel, in place of the page's Title: words, or a catalog's label, which
// reads in the request's locale.
func (c *CustomPage[U]) Title[T i18n.Words](title T) *CustomPage[U] {
	c.title = wordsFunc(title)

	return c
}

// NavigationLabel sets the label of the page's item in the sidebar, its
// title unless set: words, or a catalog's label.
func (c *CustomPage[U]) NavigationLabel[T i18n.Words](label T) *CustomPage[U] {
	c.navigationLabel = wordsFunc(label)

	return c
}

// wordsFunc returns the function that reads words in a request's locale.
func wordsFunc[T i18n.Words](words T) func(ctx context.Context) string {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message
	}
	text := any(words).(string)

	return func(context.Context) string { return text }
}

// Cluster puts the page in cl, under its path, as website/redirect-check,
// with cl's sub-navigation and breadcrumbs, in place of its own item in the
// sidebar.
func (c *CustomPage[U]) Cluster(cl *Cluster) *CustomPage[U] {
	if c.in == nil {
		c.in, c.slug = cl, cl.path(c.slug)
	}

	return c
}

func (c *CustomPage[U]) cluster() *Cluster { return c.in }

// NavigationIcon sets the icon of the page's item in the sidebar.
func (c *CustomPage[U]) NavigationIcon(icon schema.Icon) *CustomPage[U] {
	c.navigation.icon = icon

	return c
}

// NavigationGroup puts the page's item in the sidebar's group labeled
// label, words or a catalog's label, which the panel's NavigationGroups
// declares.
func (c *CustomPage[U]) NavigationGroup[T i18n.Words](label T) *CustomPage[U] {
	c.navigation.group = i18n.LabelOf(label)

	return c
}

// NavigationSort places the page's item among its group's: the items with a
// sort come first, lowest first.
func (c *CustomPage[U]) NavigationSort(sort int) *CustomPage[U] {
	c.navigation.sort = new(int64(sort))

	return c
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the page's item, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (c *CustomPage[U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *CustomPage[U] {
	c.badge = badge

	return c
}

// WithoutNavigation leaves the page's item out of the sidebar, while the
// page stays open to the users whom its Authorize allows.
func (c *CustomPage[U]) WithoutNavigation() *CustomPage[U] {
	c.navigation.hidden = true

	return c
}

// MaxContentWidth sets how wide the page's content grows, the panel's width
// unless set.
func (c *CustomPage[U]) MaxContentWidth(width schema.Width) *CustomPage[U] {
	c.width = width

	return c
}

// HeaderActions sets the actions in the page's header, which run on no
// record, such as an action.NewPageAction. The panel draws them in the
// header, whatever draws the page's content, and runs them at
// {panel}/{slug}/actions/{action} under the page's Authorize and the
// action's own.
func (c *CustomPage[U]) HeaderActions(items ...action.Item) *CustomPage[U] {
	c.actions = items

	return c
}

// handlerAuthorizer is a custom page's handler that says who may run it.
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
		c.problems = append(c.problems, fmt.Errorf("its handler name %q isn't one kebab-case path segment", name))
		return c
	case name == "actions":
		c.problems = append(c.problems, fmt.Errorf("its handler name actions is the header actions' path: give the handler another"))
		return c
	case slices.ContainsFunc(c.handlers, func(added pageHandler[U]) bool { return added.name == name }):
		c.problems = append(c.problems, fmt.Errorf("its handler %s is added twice: add it once", name))
		return c
	}
	if input := reflect.TypeFor[I](); input.Kind() != reflect.Struct {
		c.problems = append(c.problems, fmt.Errorf("its handler %s's input, of type %s, isn't a struct that validation reads the body into: take struct{} for none", name, input))
		return c
	}
	authorize, _ := any(handler).(handlerAuthorizer[U])
	c.handlers = append(c.handlers, pageHandler[U]{name: name, run: func(r *web.Request, user *U) (any, error) {
		if authorize != nil {
			if err := authorize.Authorize(r, user); err != nil {
				return nil, err
			}
		}
		input, err := r.Validate[I]()
		if err != nil {
			return nil, err
		}

		return handler.Handle(r, user, input)
	}})

	return c
}

// PageURL returns the URL of page in the panel of the request on ctx, under
// its tenant.
func PageURL[U auth.Authenticatable, P, Q any](ctx context.Context, page CustomPageDefinition[U, P, Q]) (string, error) {
	return panelURL(ctx, page.Slug(), "show")
}

// HandlerURL returns the URL that handler, a handler of page, answers at in
// the panel of the request on ctx, under its tenant, which the page's
// component posts to:
//
//	moveURL, err := halogen.HandlerURL(ctx, page, MoveMeetup{})
func HandlerURL[U auth.Authenticatable, P, Q, I, O any](ctx context.Context, page CustomPageDefinition[U, P, Q], handler PageHandler[U, I, O]) (string, error) {
	return panelURL(ctx, page.Slug(), "handlers", "handler", handler.Name())
}

// CustomPages registers custom pages in the panel, whose items join the
// sidebar beside the resources'.
func (p *Panel[U]) CustomPages(pages ...*CustomPage[U]) *Panel[U] {
	p.customPages = append(p.customPages, pages...)

	return p
}

// boot binds the page's header actions for the user type U, and returns
// every problem of the page.
func (c *CustomPage[U]) boot() []error {
	problems := slices.Clone(c.problems)
	if slices.ContainsFunc(strings.Split(c.slug, "/"), func(segment string) bool { return !names.IsKebab(segment) }) {
		problems = append(problems, fmt.Errorf("its slug %q isn't in kebab case: use lowercase letters and digits between single dashes, such as reports", c.slug))
	}
	switch {
	case strings.TrimSpace(c.component) == "":
		problems = append(problems, fmt.Errorf("its component is empty: give it the name that the asset module registers"))
	case strings.HasPrefix(c.component, "Halogen/"):
		problems = append(problems, fmt.Errorf("its component %s is in Halogen's own Halogen/ namespace: give it a name of its own", c.component))
	}
	bound, actionProblems := bindHeaderActions(c.actions, reflect.TypeFor[U]())
	c.bound = bound

	return append(problems, actionProblems...)
}

// bindHeaderActions binds items, the header actions of a custom page, a
// schema page or a dashboard, for the user type user, and refuses an action
// that isn't a page's or that the header holds twice, and key bindings that
// clash.
func bindHeaderActions(items []action.Item, user reflect.Type) ([]bind.ActionItem, []error) {
	var bound []bind.ActionItem
	var problems []error
	target := bind.ActionTarget{User: user}
	seen := map[string]bool{}
	for i, item := range items {
		item, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, fmt.Errorf("its header action %d: %w", i+1, err))
			continue
		}
		bound = append(bound, item)
		for _, action := range bind.Actions([]bind.ActionItem{item}) {
			name := action.Schema.Name
			switch {
			case action.Kind != bind.ActionPage:
				problems = append(problems, fmt.Errorf("its header actions hold the %s action, which isn't a page's: declare it with action.NewPageAction", name))
			case seen[name]:
				problems = append(problems, fmt.Errorf("its header actions hold the %s action twice: show it once", name))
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

// navigationEntry returns the page's item in the sidebar of the panel whose
// pages are under base, for the user on ctx, and false when the sidebar
// leaves it out or the user may not open the page.
func (c *CustomPage[U]) navigationEntry(ctx context.Context, base string) (navigationEntry, bool, error) {
	if c.navigation.hidden {
		return navigationEntry{}, false, nil
	}
	allowed, err := isAllowed(c.authorize(ctx, auth.User[U](ctx)))
	if err != nil || !allowed {
		return navigationEntry{}, false, err
	}
	url := base + "/" + c.slug
	label := c.title
	if c.navigationLabel != nil {
		label = c.navigationLabel
	}

	return navigationEntry{group: c.navigation.group, item: schema.NavigationItem{
		Label:         label(ctx),
		URL:           url,
		ActivePattern: url,
		Icon:          c.navigation.icon,
		Sort:          c.navigation.sort,
	}}, true, nil
}

func (c *CustomPage[U]) sidebarPlace() (name string, group i18n.Label) {
	return "the " + c.slug + " page", c.navigation.group
}

// navigationBadge returns the badge of the page's item for the user on ctx,
// with the item's URL under base, or nil.
func (c *CustomPage[U]) navigationBadge(ctx context.Context, base string) (string, *schema.NavigationBadge, error) {
	if c.badge == nil || c.navigation.hidden {
		return "", nil, nil
	}
	user := auth.User[U](ctx)
	allowed, err := isAllowed(c.authorize(ctx, user))
	if err != nil || !allowed {
		return "", nil, err
	}
	badge, err := c.badge(ctx, user)

	return base + "/" + c.slug, badge, err
}

// routes registers the page's routes, named halogen.<panel>.<slug>.<verb>:
// show, actions for its header actions' runs, and handlers for its
// handlers.
func (c *CustomPage[U]) routes(p *Panel[U], route *routing.Router) {
	route.Prefix("/" + c.slug).Name(dotted(c.slug) + ".").Group(func(route *routing.Router) {
		route.Get("/", func(r *web.Request) *web.Response { return c.show(p, r) }).Name("show")
		route.Post("/actions/{action}", func(r *web.Request) *web.Response { return c.runAction(p, r) }).
			Name("actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
		if len(c.handlers) > 0 {
			route.Post("/{handler}", func(r *web.Request) *web.Response { return c.handle(p, r) }).Name("handlers")
		}
	})
}

// show renders the page under its Authorize: its component with its title,
// its content's width, the header actions that the user may see and the
// props that the page gives the user for the query string, which a partial
// reload of props asks for alone.
func (c *CustomPage[U]) show(p *Panel[U], r *web.Request) *web.Response {
	user := auth.User[U](r)
	if err := c.authorize(r, user); err != nil {
		return web.Fail(err)
	}
	header, err := actionSchema(r, c.bound)
	if err != nil {
		return web.Fail(err)
	}
	states, err := headerActionStates(p, r, c.bound)
	if err != nil {
		return web.Fail(err)
	}
	width := schema.Null[schema.Width]()
	if c.width != "" {
		width = schema.NewNullable(c.width)
	}

	page := pages.NewHostPage(c.component)
	page.Title, page.MaxContentWidth, page.HeaderActions, page.ActionStates = c.title(r), width, header, states
	page.Props = inertia.Lazy(func(ctx context.Context) (any, error) {
		return c.props(r.WithContext(ctx), user)
	})
	if c.in != nil {
		if page.SubNavigation, page.SubNavigationBadges, err = p.clusterProps(r, c.in, c.slug); err != nil {
			return web.Fail(err)
		}
		page.Breadcrumbs = []schema.Breadcrumb{c.in.crumb(r, p.base(r)), {Title: page.Title}}
	}

	return inertia.RenderPage(page)
}

// headerActionStates returns what each of a page's header actions, bound,
// is for the user, by name.
func headerActionStates[U auth.Authenticatable](p *Panel[U], r *web.Request, bound []bind.ActionItem) (map[string]schema.RecordActionState, error) {
	pages := &resourcePages[U]{panel: p}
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

// runAction runs a header action, POST actions/{action}, with the modal's
// input as the body, under the page's Authorize and the action's own, in a
// transaction when the panel runs its writes in one, then shows its toast
// and goes where it leads, or back. A precognitive run validates the modal's
// input and runs nothing. An action that the page doesn't have is a 404,
// one that the page doesn't offer the user a 403, invalid input a 422 and a
// run over the action's rate limit a 429; any other error of the action's
// own that the user caused shows as a danger toast.
func (c *CustomPage[U]) runAction(p *Panel[U], r *web.Request) *web.Response {
	if err := c.authorize(r, auth.User[U](r)); err != nil {
		return web.Fail(err)
	}

	return runHeaderAction(p, r, c.bound, c.slug)
}

// runHeaderAction runs the header action of bound that the path names, on
// the page at slug, whose access the caller checked.
func runHeaderAction[U auth.Authenticatable](p *Panel[U], r *web.Request, bound []bind.ActionItem, slug string) *web.Response {
	action, ok := findAction(bound, r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	pages := &resourcePages[U]{panel: p}
	if err := pages.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if _, ok := precognitionOf(r); ok {
		_, err := action.Prepare(r)
		return prepared(r, err)
	}
	if err := pages.throttle(r, action.RateLimit, slug+"|"+action.Schema.Name); err != nil {
		return web.Fail(err)
	}
	input, err := action.Prepare(r)
	if err != nil {
		return web.Fail(err)
	}
	input, stored, err := storeActionFiles(r, files.PageActionTarget(slug, r.PathValue("action")), action, input)
	if err != nil {
		return web.Fail(err)
	}
	var result *bind.Result
	err = inPanelTransaction(p, r, func(r *web.Request) error {
		// The action may write the stored files before it fails.
		stored.Hold(r)
		result, err = action.Handle(r, nil, input)
		return err
	})
	if err = stored.Settle(r, err); err != nil {
		return pages.actionFailed(r, err)
	}

	return p.respond(r, result)
}

// handle runs the handler that the path names for the user, under the
// page's Authorize, in a transaction when the panel runs its writes in one,
// and answers its output as JSON. A name that the page has no handler of is
// a 404.
func (c *CustomPage[U]) handle(p *Panel[U], r *web.Request) *web.Response {
	index := slices.IndexFunc(c.handlers, func(handler pageHandler[U]) bool { return handler.name == r.PathValue("handler") })
	if index < 0 {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	user := auth.User[U](r)
	if err := c.authorize(r, user); err != nil {
		return web.Fail(err)
	}
	var output any
	err := inPanelTransaction(p, r, func(r *web.Request) error {
		var err error
		output, err = c.handlers[index].run(r, user)
		return err
	})
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(output)
}

// inPanelTransaction runs run in a database transaction when the panel runs
// its writes in one.
func inPanelTransaction[U auth.Authenticatable](p *Panel[U], r *web.Request, run func(r *web.Request) error) error {
	if !p.databaseTransactions {
		return run(r)
	}

	return upload.InWriteTransaction(r, func(ctx context.Context) error { return run(r.WithContext(ctx)) })
}
