package halogen

import (
	"context"
	"embed"
	"errors"
	"fmt"
	"html/template"
	"io/fs"
	"log/slog"
	"reflect"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/layout"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

//go:embed views
var views embed.FS

// Panel is a set of resources under one path, such as /admin, for the users
// of type U whom its access ability lets in. A panel is a Laravel package:
// list it in laravel.Options.Packages.
type Panel[U auth.Authenticatable] struct {
	engine *panel
}

func (p *Panel[U]) declared() any { return p.engine }

// The panel as it boots and serves, compiled once: only its setters, on Panel, know the type of its users.
type panel struct {
	site           callsite.Site
	users          users.Users
	jobs           panelJobs
	accounts       *accountflows.Accounts
	activity       panelActivity
	discussions    panelDiscussions
	collaboration  panelCollaboration
	palette        searchPalette
	grants         []func(ctx context.Context, user auth.Authenticatable, ability PolicyAbility) (*bool, error)
	resourcesFuncs []resourcesFunc
	additions      map[*resource]*boundAdditions
	presets        []*Theme
	id             string
	path           string
	sharesPath     bool
	siblings       *registry.Panels
	brandName      string
	loginField     string
	userName       func(ctx context.Context, user auth.Authenticatable) string
	access         *users.Named
	decided        func(ctx context.Context, user string) (struct{}, error)
	// createForms are the related resources that create a select's records through its CreateOptionFormWith, by that form.
	createForms map[*bind.Form]*resource
	// A panel without UI serves its MCP server, its API and its probe alone.
	withoutUI             bool
	renderer              Renderer
	rendererBundle        RendererBundle
	screenDocuments       screenDocuments
	resources             []*resource
	declared              []any
	tenancy               members
	tenantOptions         tenantOptions
	encryptHistory        bool
	readiness             bool
	ssr                   []byte
	databaseTransactions  bool
	createPageRedirect    RedirectPage
	editPageRedirect      RedirectPage
	languages             languages
	formDefaults          bind.FormDefaults
	filesDisk             string
	allowsPublicFilesDisk bool
	maxPendingUploadBytes int64
	exportsRetention      time.Duration
	workbooks             bind.WorkbookReader
	loginRateLimit        *rate.Limit
	sessionLock           sessionLock
	shell                 panelShell
	renderHooks           []*renderHook
	dashboards            []*dashboard
	widgets               []WidgetItem
	boundWidgets          []bind.Widget
	home                  *homeURL
	notifications         panelNotifications
	broadcasting          panelBroadcasting
	ai                    panelAI
	savedViews            SavedViewStore
	dashboardLayouts      DashboardLayoutStore
	pages                 []*schemaPage
	profile               *schemaPage
	withoutDevices        bool
	accountDeletion       *accountDeletion
	mfa                   *accounts.MultiFactorAuthentication
	factors               *accountflows.MultiFactor
	factorActions         map[string][]*bind.Action
	passwordReset         bool
	account               accountOptions
	customPages           []*customPage
	csp                   contentSecurityPolicy
	errorNotifications    errorNotifications
	checks                bootChecks
	extensions            panelExtensions
	look                  panelLook
	serving               panelServing

	// What Register sets up.
	web     *laravel.Middleware
	version string
	assets  *panelAssets
	fixed   inertia.Props
	// csp with the broadcast server that the browser connects to.
	served *contentSecurityPolicy
	// served's sources with the addresses of its disks.
	allowed func() map[string][]string
}

// NewPanel returns the panel id, served at /id, which lets in the users whom
// the ability that access returns allows, such as a shop's team, passed as
// the policy's function:
//
//	halogen.NewPanel("admin", policies.ViewPanel)
//
// A guest goes to the panel's login page, at /id/login, and a user whom
// access denies gets its denial.
func NewPanel[U auth.Authenticatable, A ~func() auth.Ability[U]](id string, access A) *Panel[U] {
	model := users.Of[U]()
	p := &panel{site: callsite.Here(), id: id, path: "/" + id, loginField: "email", users: model, jobs: jobsOf[U]{}, access: users.NamedOf(access), encryptHistory: true, accounts: accountflows.New(model)}
	p.shell.clusterTarget, p.shell.panel, p.shell.user = p.clusterTarget, id, model.Type()
	p.decided = laravel.OnceFor(func(ctx context.Context, _ string) (struct{}, error) {
		return struct{}{}, p.access.Check(ctx)
	})

	return &Panel[U]{p}
}

// Path serves the panel at path, such as /admin, in place of /id.
func (p *Panel[U]) Path(path string) *Panel[U] {
	p.engine.checks.sets("Path")
	p.engine.path = "/" + strings.Trim(path, "/")

	return p
}

// BrandName sets the name at the top of the panel, which is the application's
// name, APP_NAME, unless set.
func (p *Panel[U]) BrandName(name string) *Panel[U] {
	p.engine.checks.sets("BrandName")
	p.engine.brandName = name

	return p
}

// LoginField sets the user's attribute that they log in with, "email" unless
// set.
func (p *Panel[U]) LoginField(field string) *Panel[U] {
	p.engine.checks.sets("LoginField")
	p.engine.loginField = field

	return p
}

// UserNameFunc sets the name that the panel shows of the signed-in user,
// which name gives for the request of ctx, such as their name with their
// role in the request's locale:
//
//	panel.UserNameFunc(func(ctx context.Context, u *models.User) string {
//		return u.Name + " (" + u.Role.Label().Message(ctx) + ")"
//	})
//
// Without it, the panel shows the user's name attribute, or else their
// login.
func (p *Panel[U]) UserNameFunc(name func(ctx context.Context, user *U) string) *Panel[U] {
	p.engine.checks.sets("UserNameFunc")
	p.engine.userName = nil
	if name != nil {
		p.engine.userName = func(ctx context.Context, user auth.Authenticatable) string { return name(ctx, users.As[U](user)) }
	}

	return p
}

// Renderer sets the renderer that draws the panel's pages: the value that a
// renderer's package constructs, which the panel registers as a package.
func (p *Panel[U]) Renderer(renderer Renderer) *Panel[U] {
	p.engine.checks.sets("Renderer")
	p.engine.renderer = renderer
	if renderer != nil {
		p.engine.rendererBundle = renderer.Bundle()
	}

	return p
}

// Resources adds resources to the panel, in the order of its navigation:
// what NewResource and NewStoreResource return, for the panel's users.
func (p *Panel[U]) Resources(resources ...PanelResource[U]) *Panel[U] {
	for _, resource := range resources {
		engine := resource.panelResource(p)
		p.engine.resources = append(p.engine.resources, engine)
		p.engine.declared = append(p.engine.declared, resource)
		p.engine.shell.registered = append(p.engine.shell.registered, engine)
	}

	return p
}

// WithoutHistoryEncryption leaves the pages' state in the browser's history
// unencrypted. The panel encrypts it unless set, and clears it when the user
// logs out, so that the back button can't show a page of the panel to
// whoever uses the browser next. Only the host sets it: the panel fails to
// boot when a plugin does.
func (p *Panel[U]) WithoutHistoryEncryption() *Panel[U] {
	p.engine.checks.hostOnly("WithoutHistoryEncryption")
	p.engine.encryptHistory = false

	return p
}

// DatabaseTransactions runs each of the resources' creates, saves and
// deletes in a database transaction, with its hooks and write events, so
// that a hook that fails rolls the write back. A save that sends its
// record's version runs in one whatever the panel sets, since it locks the
// record until it has written, and so does a create or a save that links
// records through a belongs-to-many field, so that a link that fails writes
// nothing.
func (p *Panel[U]) DatabaseTransactions() *Panel[U] {
	p.engine.databaseTransactions = true

	return p
}

// ResourceCreatePageRedirect sets where every resource's create page goes
// once it creates a record, its edit page unless set. A resource's
// CreatePageRedirectFunc overrides it.
func (p *Panel[U]) ResourceCreatePageRedirect(page RedirectPage) *Panel[U] {
	p.engine.checks.sets("ResourceCreatePageRedirect")
	p.engine.createPageRedirect = page

	return p
}

// ResourceEditPageRedirect sets where every resource's edit page goes once
// it saves a record, the edit page unless set. A resource's
// EditPageRedirectFunc overrides it.
func (p *Panel[U]) ResourceEditPageRedirect(page RedirectPage) *Panel[U] {
	p.engine.checks.sets("ResourceEditPageRedirect")
	p.engine.editPageRedirect = page

	return p
}

// FormDefaults sets the settings that the panel gives the fields of its
// forms, which a field's own setters override, such as pickers without
// seconds:
//
//	panel.FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
//
// Each request gets its panel's, so a resource that two panels share takes
// each one's.
func (p *Panel[U]) FormDefaults(defaults *FormDefaults) *Panel[U] {
	p.engine.checks.sets("FormDefaults")
	p.engine.formDefaults = defaults.settings

	return p
}

// FormDefaults are the settings that a panel's forms give their fields: a
// text field trims its value, a picker shows its seconds, and a field waits
// for the form's submit to be validated, unless they say otherwise.
type FormDefaults struct {
	settings bind.FormDefaults
}

// NewFormDefaults returns the settings that a panel has unless it sets
// others.
func NewFormDefaults() *FormDefaults {
	return &FormDefaults{}
}

// WithoutTrim keeps the whitespace at the start and end of a text field's
// value, unless the field's Trim trims it.
func (d *FormDefaults) WithoutTrim() *FormDefaults {
	d.settings.WithoutTrim = true

	return d
}

// WithoutSeconds leaves the seconds out of the date and time pickers, unless
// a picker's Seconds shows them.
func (d *FormDefaults) WithoutSeconds() *FormDefaults {
	d.settings.WithoutSeconds = true

	return d
}

// LiveValidation validates each field on the server once the user leaves
// it after changing it, unless the field's WithoutLiveValidation says
// otherwise.
func (d *FormDefaults) LiveValidation() *FormDefaults {
	d.settings.LiveValidation = true

	return d
}

// Register installs the panel in an application: its renderer and its stores,
// once for the application's panels, what its plugins install, its routes,
// under its own middleware stack, and its root view, then boots its plugins.
// It fails with every problem of the
// panel's configuration, such as a field that isn't a column of its
// resource's model or two resources with one slug, so that the application
// fails when it starts rather than on a request. Laravel may call it more
// than once, and each call sets the panel up the same way.
func (p *Panel[U]) Register(app *laravel.Registrar) error {
	return p.engine.register(app)
}

func (p *panel) register(app *laravel.Registrar) error {
	if err := p.check(); err != nil {
		return err
	}
	if err := registry.For(app).Add(p, p.serving.domain, p.path); err != nil {
		return err
	}
	p.claimPasskeyEndpoints(app)
	p.accounts.ReadSocialClients(app.Env())
	p.siblings = registry.For(app)
	p.tellsApart(p.siblings.All())
	if err := p.registerIconSets(); err != nil {
		return err
	}
	if err := p.registerAI(app); err != nil {
		return err
	}
	if err := p.registerPackages(app); err != nil {
		return err
	}
	if err := p.installPlugins(app); err != nil {
		return err
	}
	if err := errors.Join(p.filesDiskProblems(app.Config().Filesystems)...); err != nil {
		return err
	}
	if err := p.idleTimeoutProblem(app.Config().Session.Lifetime); err != nil {
		return err
	}
	if p.factors != nil && p.factors.HasPasskeys() {
		if err := accountflows.CheckPasskeyURL(app.Config().App.URL); err != nil {
			return fmt.Errorf("halogen: the %s panel's %w", p.id, err)
		}
	}
	if p.discussions.store != nil {
		p.jobs.registerDiscussions(app)
	}
	if p.withoutUI {
		return p.registerWithoutUI(app)
	}
	if err := p.registerAssets(app); err != nil {
		return err
	}
	if p.brandName == "" {
		p.brandName = app.Config().App.Name
	}

	files, err := fs.Sub(views, "views")
	if err != nil {
		return err
	}
	p.broadcasting.register(app.Config())
	p.served = p.csp.clone()
	if p.broadcasting.connection != nil {
		p.served.add(DirectiveConnectSrc, websocketOrigin(p.broadcasting.connection))
	}
	p.allowed = p.served.withDisks(app.Config().Filesystems)
	if p.fixed, err = p.fixedPanel(); err != nil {
		return err
	}
	if p.broadcasting.enabled {
		app.Listeners(p.recordListeners()...)
	}
	app.Listeners(p.importListeners()...)
	app.Views(p.viewNamespace(), files)
	app.ViewFuncs(func(context.Context) template.FuncMap { return template.FuncMap{"halogenShell": layout.Of} })
	app.Middleware(func(m *laravel.Middleware) { p.web = m })
	app.Bare(func(route *routing.Router, _ *config.Config) { p.routes(route) })
	p.listenForActivity(app)
	p.schedulePrune(app)
	p.registerTransfers(app)

	return p.bootExtensions(app)
}

// A panel without UI registers no asset, view or stack of pages: its routes are its probe's, its MCP server's and its
// API's.
func (p *panel) registerWithoutUI(app *laravel.Registrar) error {
	if p.brandName == "" {
		p.brandName = app.Config().App.Name
	}
	app.Bare(func(route *routing.Router, _ *config.Config) {
		route = p.mounted(route)
		p.readinessRoute(route)
		p.aiRoutes(route)
		p.apiRoutes(route)
	})
	p.listenForActivity(app)
	p.schedulePrune(app)

	return p.bootExtensions(app)
}

// Halogen's own store is a value that tells its table, and a host's is itself alone.
func notificationRows(store DatabaseNotificationStore) any {
	if kept, ok := store.(*databasenotifications.Notifications); ok {
		return *kept
	}

	return store
}

// An application lists its panels alone, so each one adds what it is drawn and kept with.
func (p *panel) registerPackages(app *laravel.Registrar) error {
	if p.renderer != nil {
		app.Packages(p.renderer)
	}
	p.notifications.others = nil
	if store := p.notifications.store; store != nil {
		if users := registry.For(app).Bell(notificationRows(store), p.users.Type()); users != p.users.Type() {
			p.notifications.others = users
			slog.Warn(p.bellFinding().Text)
		}
	}
	for _, store := range []any{p.notifications.store, p.discussions.given} {
		pkg, ok := store.(laravel.Package)
		if !ok {
			continue
		}
		if err := registry.For(app).Keep("the "+p.id+" panel", pkg); err != nil {
			return err
		}
		app.Packages(pkg)
	}

	return nil
}

// A view namespace is one package's, so each panel has its own.
func (p *panel) viewNamespace() string {
	return "halogen-" + p.id
}

func (p *panel) problems() []error {
	var problems []error
	if !names.IsKebab(p.id) {
		problems = append(problems, fmt.Errorf("halogen: the panel's ID %q isn't in kebab case: use lowercase letters and digits between single dashes, such as admin", p.id))
	}
	if p.access.Problem("access") != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has no access ability: pass NewPanel the ability that lets its users in", p.id))
	}
	if p.renderer == nil && !p.withoutUI {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has no renderer: set one with Renderer", p.id))
	}
	problems = append(problems, p.uiProblems()...)
	problems = append(problems, p.tenancyProblems()...)
	problems = append(problems, p.setterProblems()...)
	problems = append(problems, p.settingProblems()...)
	problems = append(problems, p.layoutProblems()...)
	navigationAt := len(problems)
	problems = append(problems, p.renderHookProblems()...)
	problems = append(problems, p.dashboardProblems()...)
	slugs := map[string]bool{}
	var owned [][2]string
	booted := map[*resource]bool{}
	for i, resource := range p.resources {
		slug := resource.Labels().Slug
		owner := p.owner(slug+" resource", p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i))
		if err := resource.boot(); err != nil {
			problems = append(problems, callsite.Within("halogen: "+owner, err))
			continue
		}
		booted[resource] = true
		slug = resource.Labels().Slug
		problems = append(problems, p.liveChannelProblems(resource, owner)...)
		if err := resource.requiredColumnsProblem(); err != nil {
			problems = append(problems, resource.site.At(callsite.Within("halogen: "+owner, err)))
		}
		if p.notifications.store == nil {
			for _, transfer := range resource.notifiedTransfers() {
				problems = append(problems, resource.site.At(fmt.Errorf("halogen: %s: %s: add DatabaseNotifications to the panel", owner, transfer)))
			}
		}
		if resource.isNested() {
			problems = append(problems, p.nestedProblems(resource, owner)...)
		} else {
			if slugs[slug] {
				problems = append(problems, resource.site.At(fmt.Errorf("halogen: the %s panel has two resources with the slug %s: give one another with Slug", p.id, slug)))
			}
			slugs[slug] = true
			owned = append(owned, [2]string{slug, owner})
		}
		problems = append(problems, p.ownershipProblems(resource, owner)...)
		problems = append(problems, p.lensProblems(resource, owner)...)
	}
	problems = append(problems, p.wireParentOwners(booted)...)
	problems = append(problems, p.bindAdditions(booted)...)
	for i, page := range p.customPages {
		owner := p.owner(page.slug+" page", p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.pages }, i))
		problems = append(problems, callsite.Within("halogen: "+owner, page.boot()))
	}
	problems = append(problems, p.slugProblems(owned)...)
	problems = append(problems, p.addressProblems()...)
	// The navigation reads the resources once they boot, which gives a cluster's member its path, so that every
	// message names it alike, and reports where it always has.
	problems = slices.Insert(problems, navigationAt, p.shell.problems(p.shell.targets("", p.resources, p.inSidebar))...)
	problems = append(problems, p.clusterProblems()...)
	problems = append(problems, p.discussionProblems(booted)...)
	problems = append(problems, p.collaborationProblems(booted)...)

	problems = append(problems, p.managerProblems(booted)...)

	// A manager's selects are known once it boots.
	return append(problems, p.createFormProblems(booted)...)
}

func (p *panel) layoutProblems() []error {
	brand := p.shell.brand
	top, sidebarless, topbarless := optional.Value(brand.TopNavigation), optional.Value(brand.WithoutNavigation), optional.Value(brand.WithoutTopbar)
	conflicts := []struct {
		conflict bool
		problem  string
	}{
		{top && topbarless, "it has TopNavigation and WithoutTopbar, but the top navigation shows in the topbar: drop one of them"},
		{top && sidebarless, "it has TopNavigation and WithoutNavigation: drop one of them"},
		{sidebarless && topbarless, "it has WithoutNavigation and WithoutTopbar, which leave its user menu no place: keep one of the sidebar and the topbar"},
	}
	var problems []error
	for _, conflict := range conflicts {
		if conflict.conflict {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %s", p.id, conflict.problem))
		}
	}

	return problems
}

// A manager takes its policy and scope from the related resource, and waits for one that didn't boot.
func (p *panel) managerProblems(booted map[*resource]bool) []error {
	var problems []error
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		for _, entry := range resource.relationManagers() {
			manager := entry.manager
			related, ok := p.resourceOf(manager.relatedModel())
			if !ok {
				problems = append(problems, manager.site.At(fmt.Errorf("halogen: the %s panel's %s resource's %s relation manager: the panel has no resource of %s: %s, whose policy and scope bound the manager's records", p.id, resource.Labels().Slug, manager.name(), manager.relatedModel().Name(), p.withResourceOf(manager.relatedModel()))))
				continue
			}
			if !booted[related] {
				continue
			}
			if err := manager.boot(related); err != nil {
				problems = append(problems, manager.site.At(callsite.Within(fmt.Sprintf("halogen: the %s panel's %s resource's %s relation manager", p.id, resource.Labels().Slug, manager.name()), err)))
				continue
			}
			if moves := manager.unbound(related); moves != nil && p.notifications.store == nil {
				for _, transfer := range moves.notifiedTransfers() {
					problems = append(problems, manager.site.At(fmt.Errorf("halogen: the %s panel's %s resource's %s relation manager: %s: add DatabaseNotifications to the panel", p.id, resource.Labels().Slug, manager.name(), transfer)))
				}
			}
		}
	}

	return problems
}

// BrandLogo shows the logo at url, such as /images/logo.svg, instead of the
// brand name in the sidebar and on the login page. The brand name stays its
// text alternative and the page titles' suffix.
func (p *Panel[U]) BrandLogo(url string) *Panel[U] {
	p.engine.checks.sets("BrandLogo")
	p.engine.shell.brand.BrandLogo = &url

	return p
}

// DarkModeBrandLogo shows the logo at url in dark mode instead of the
// BrandLogo.
func (p *Panel[U]) DarkModeBrandLogo(url string) *Panel[U] {
	p.engine.checks.sets("DarkModeBrandLogo")
	p.engine.shell.brand.DarkModeBrandLogo = &url

	return p
}

// BrandLogoHeight sets the logo's height, a CSS length such as 2rem.
func (p *Panel[U]) BrandLogoHeight(height string) *Panel[U] {
	p.engine.checks.sets("BrandLogoHeight")
	p.engine.shell.brand.BrandLogoHeight = &height

	return p
}

// BrandLogoCollapsed shows the logo at url, such as a square mark, while
// the sidebar is collapsed to its icons.
func (p *Panel[U]) BrandLogoCollapsed(url string) *Panel[U] {
	p.engine.checks.sets("BrandLogoCollapsed")
	p.engine.shell.brand.BrandLogoCollapsed = &url

	return p
}

// Density sets how much room the panel's controls, rows and sections take,
// comfortable unless set.
func (p *Panel[U]) Density(density schema.Density) *Panel[U] {
	p.engine.checks.sets("Density")
	p.engine.shell.brand.Density = density

	return p
}

// MaxContentWidth sets how wide the pages' content grows.
func (p *Panel[U]) MaxContentWidth(width schema.Width) *Panel[U] {
	p.engine.checks.sets("MaxContentWidth")
	p.engine.shell.brand.MaxContentWidth = width

	return p
}

// SimplePageMaxContentWidth sets how wide the content of a page outside the
// panel's layout grows, such as the login page's.
func (p *Panel[U]) SimplePageMaxContentWidth(width schema.Width) *Panel[U] {
	p.engine.checks.sets("SimplePageMaxContentWidth")
	p.engine.shell.brand.SimplePageMaxContentWidth = width

	return p
}

// WithoutUnsavedChangesAlerts lets the user leave a form with changes they
// haven't saved without asking first.
func (p *Panel[U]) WithoutUnsavedChangesAlerts() *Panel[U] {
	p.engine.shell.brand.WithoutUnsavedChangesAlerts = new(true)

	return p
}

// TopNavigation shows the navigation in the bar above the page instead of
// the sidebar.
func (p *Panel[U]) TopNavigation() *Panel[U] {
	p.engine.shell.brand.TopNavigation = new(true)

	return p
}

// WithoutBreadcrumbs leaves the breadcrumbs out of the pages' headers.
func (p *Panel[U]) WithoutBreadcrumbs() *Panel[U] {
	p.engine.shell.brand.WithoutBreadcrumbs = new(true)

	return p
}

// WithoutNavigation leaves the sidebar out, and with it the navigation.
func (p *Panel[U]) WithoutNavigation() *Panel[U] {
	p.engine.shell.brand.WithoutNavigation = new(true)

	return p
}

// WithoutTopbar leaves out the bar above the page.
func (p *Panel[U]) WithoutTopbar() *Panel[U] {
	p.engine.shell.brand.WithoutTopbar = new(true)

	return p
}

// SubNavigationPosition sets where a record's pages show their
// sub-navigation.
func (p *Panel[U]) SubNavigationPosition(position schema.SubNavigationPosition) *Panel[U] {
	p.engine.checks.sets("SubNavigationPosition")
	p.engine.shell.brand.SubNavigationPosition = position

	return p
}

// UserMenuPosition sets where the user menu shows, at the end of the bar
// above the page unless set.
func (p *Panel[U]) UserMenuPosition(position schema.UserMenuPosition) *Panel[U] {
	p.engine.checks.sets("UserMenuPosition")
	p.engine.shell.menuPosition = position

	return p
}

// NavigationGroups declares the sidebar's groups, in their order, which
// the resources and the items join by label. The items without a group lead
// the sidebar, and a group that no declaration names follows the declared
// ones, in the order its first item comes. A group declared twice, such as
// by the host and a plugin, keeps its first place and settings and takes
// from the second those that the first leaves unset.
func (p *Panel[U]) NavigationGroups(groups ...*navigation.Group) *Panel[U] {
	if p.engine.shell.declaredGroups == nil {
		p.engine.shell.declaredGroups = navigation.NewBuilder()
	}
	for _, group := range groups {
		p.engine.shell.declaredGroups.Group(group)
	}
	p.engine.shell.groups = p.engine.shell.declaredGroups.BindGroups()

	return p
}

// NavigationItems adds items to the sidebar beside the resources', such as
// a link to another site, after them in their group unless their sort says
// otherwise.
func (p *Panel[U]) NavigationItems(items ...*navigation.Item) *Panel[U] {
	for _, item := range items {
		p.engine.shell.items = append(p.engine.shell.items, item.BindItem())
	}

	return p
}

// UserMenuItems adds a group of the user menu's links and actions, which a
// divider parts from the next.
func (p *Panel[U]) UserMenuItems(items ...*navigation.MenuItem) *Panel[U] {
	group := make([]*bind.MenuItem, len(items))
	for i, item := range items {
		group[i] = item.BindMenuItem()
	}
	p.engine.shell.menu = append(p.engine.shell.menu, group)

	return p
}

// An interface that holds a nil pointer, such as an unset *savedviews.Views, isn't nil.
func storeOrNone[S any](store S) S {
	if isNil(store) {
		var none S
		return none
	}

	return store
}

func isNil[T any](value T) bool {
	v := reflect.ValueOf(value)

	return v.Kind() == reflect.Pointer && v.IsNil()
}
