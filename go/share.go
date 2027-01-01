package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"sync"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// A denied user's error page shares these props too, so the user's data goes only to one whom the panel lets in.
func (p *panel) share(r *web.Request) (inertia.Props, error) {
	// Inertia shares from the request it received, before rootView puts the
	// panel on it and the tenant's route identifies the tenant, and a
	// navigation item's URLFunc builds the panel's URLs, under the tenant
	// that the path names, as the panel prop's own path is.
	bare := context.WithValue(r.Context(), panelKey{}, p)
	ctx := bare
	if _, identified := tenantOf(ctx); !identified && p.tenancy != nil && r.PathValue("tenant") != "" {
		ctx = p.withTenant(ctx, tenant.Current{Segment: r.PathValue("tenant")})
	}
	r = r.WithContext(ctx)
	logged := p.users.Current(r)
	var user *schema.PanelUser
	member := false
	// The verification prompt and a denied user's error page share these
	// props too, so the user's data goes only to a user the panel lets in.
	if logged != nil && p.mayUsePanel(logged) {
		gate, err := p.factorGate(r, logged)
		if err != nil {
			return nil, err
		}
		if gate == "" {
			if member, err = isAllowed(p.authorizeAccess(r)); err != nil {
				return nil, err
			}
		}
	}
	if member {
		panelUser, err := p.panelUser(r, logged)
		if err != nil {
			return nil, err
		}
		user = &panelUser
	}
	var admitted auth.Authenticatable
	if member {
		admitted = logged
	}
	inside, err := p.isInTenant(r, logged, member)
	if err != nil {
		return nil, err
	}
	if !inside {
		r = r.WithContext(bare)
	}
	base, opens := p.openBase(r, member, inside)
	shared := p.sharePanel(r, base, member, opens)
	if logged == nil {
		shared["loginUrl"] = p.loginURL(r)
	}
	if label := p.homeLabel(r); member && label != "" {
		shared["homeLabel"] = label
	}
	home, err := p.homeURLFor(r, admitted, inside)
	if err != nil {
		return nil, err
	}
	if !home.IsZero() {
		shared["homeUrl"] = home
	}
	hooks, err := p.visibleHooks(r, hookPath(r, base), member)
	if err != nil {
		return nil, err
	}
	if len(hooks) > 0 {
		shared["renderHooks"] = hooks
	}
	if opens {
		p.shareNavigation(r, shared, logged, base)
	}
	if admitted != nil {
		p.shareUserMenu(r, shared, admitted, base, opens)
	}
	hasBadges := member && opens && !optional.Value(p.shell.brand.WithoutNavigation) &&
		p.shell.hasBadges(logged, p.shell.targets(base, p.resources, p.inSidebar))
	if hasBadges {
		shared["hasNavigationBadges"] = true
	}
	props := inertia.Props{
		"auth":  schema.Auth{User: user, Impersonation: p.accounts.ImpersonationBanner(r)},
		"panel": shared,
	}
	p.shareTenant(r, shared, props, admitted)
	if member {
		maps.Copy(props, p.hookProps(r, logged, p.hookPlace(hookPath(r, base))))
	}
	if member {
		p.notifications.share(r, props, p.users.Type(), logged.AuthIdentifier(), p.broadcasting.isConnected())
		if opens {
			p.shareQueuedRuns(r, props, logged, base)
		}
	}
	if member && !opens {
		props["navigationBadges"] = inertia.Optional(func(context.Context) (map[string]schema.NavigationBadge, error) {
			return map[string]schema.NavigationBadge{}, nil
		})
	}
	if hasBadges {
		badges := inertia.Optional(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			ctx, open, err := p.openPage(ctx, r, logged)
			if err != nil || !open {
				return map[string]schema.NavigationBadge{}, err
			}
			return p.shell.badges(ctx, logged, p.shell.targets(base, p.resources, p.inSidebar))
		})
		props["navigationBadges"] = inertia.Lazy(func(ctx context.Context) (*inertia.Prop, error) {
			page, err := p.pageOf(ctx, r, logged)
			if err != nil {
				return nil, err
			}
			return p.liveBadges(page, badges)
		})
	}

	return props, nil
}

// Inertia renders an error page from the request that it received, so what the page asks for later enters the panel and
// the URL's tenant here. It is false under a tenant that the user may not access.
func (p *panel) openPage(ctx context.Context, r *web.Request, user auth.Authenticatable) (context.Context, bool, error) {
	if ctx.Value(panelKey{}) != nil {
		return ctx, true, nil
	}
	ctx = context.WithValue(ctx, panelKey{}, p)
	if p.tenancy == nil || p.isOutsideTenant(r) {
		return ctx, true, nil
	}
	current, err := p.openTenant(r, user)
	switch {
	case err == nil:
		return p.withTenant(ctx, current), true, nil
	case web.StatusOf(err) == http.StatusNotFound:
		return ctx, false, nil
	}

	return ctx, false, err
}

type tenantVisit struct {
	panel   *panel
	segment string
	user    any
}

type openedTenant struct {
	once    sync.Once
	current tenant.Current
	err     error
}

// The tenant's route and the page's shared props ask for one tenant, which a request identifies once.
var openedTenants = laravel.OnceFor(func(context.Context, tenantVisit) (*openedTenant, error) { return &openedTenant{}, nil })

func (p *panel) openTenant(r *web.Request, user auth.Authenticatable) (tenant.Current, error) {
	opened, err := openedTenants(r, tenantVisit{p, r.PathValue("tenant"), user.AuthIdentifier()})
	if err != nil {
		return tenant.Current{}, err
	}
	opened.once.Do(func() { opened.current, opened.err = p.tenancy.identify(r, user) })

	return opened.current, opened.err
}

// Whether a member may access the tenant that the page's URL names. A panel without tenants has every page inside.
func (p *panel) isInTenant(r *web.Request, user auth.Authenticatable, member bool) (bool, error) {
	if p.tenancy == nil || !member || p.isOutsideTenant(r) {
		return !p.isOutsideTenant(r), nil
	}
	_, err := p.openTenant(r, user)
	if web.StatusOf(err) == http.StatusNotFound {
		return false, nil
	}

	return err == nil, err
}

// The panel asks its policies under the tenant that the page's route identified, as the page itself does.
func (p *panel) pageOf(ctx context.Context, r *web.Request, user auth.Authenticatable) (*web.Request, error) {
	page, open, err := p.openPage(ctx, r, user)
	if err != nil || !open {
		return r, err
	}

	return r.WithContext(page), nil
}

type panelShell struct {
	brand          schema.Panel
	declaredGroups *navigation.Builder
	groups         []*bind.NavigationGroup
	items          []*bind.NavigationItem
	menu           [][]*bind.MenuItem
	menuActions    map[*bind.MenuItem]*bind.Action
	menuPosition   schema.UserMenuPosition
	// registered holds the panel's resources and pages in the order that
	// they were added, which places each page, and each cluster at its
	// first member, in the sidebar.
	registered    []any
	build         func(user auth.Authenticatable) *builtNavigation
	clusterTarget func(c *Cluster, base string) navigationTarget
	// The panel's ID and its user type.
	panel string
	user  reflect.Type
}

func (s *panelShell) problems(targets []navigationTarget) []error {
	actions, problems := bindMenuItems("the "+s.panel+" panel's user menu", s.user, slices.Concat(s.menu...))
	s.menuActions = actions

	return append(s.itemProblems(targets), problems...)
}

type navigationEntry struct {
	group  i18n.Label
	target any
	parent any
	item   schema.NavigationItem
	badge  func(ctx context.Context) (*schema.NavigationBadge, error)
}

// A nested resource creates its records under a parent record, so it is left out.
func creatable(r *web.Request, base string, resources []*resource) ([]schema.CreatableResource, error) {
	found := []schema.CreatableResource{}
	for _, resource := range resources {
		if resource.isNested() || !resource.hasPages() {
			continue
		}
		creates, err := isAllowed(resource.authorizeCreate(r))
		if err != nil {
			return nil, err
		}
		if creates && resource.isSimple() {
			// The list draws the modal that a simple resource creates in.
			creates, err = isAllowed(resource.authorizeViewAny(r))
			if err != nil {
				return nil, err
			}
		}
		if !creates {
			continue
		}
		labels := resource.Labels().In(r)
		url := base + "/" + labels.Slug + "/create"
		if resource.isSimple() {
			url = base + "/" + labels.Slug + "?create=1"
		}
		found = append(found, schema.CreatableResource{ModelLabel: labels.ModelLabel, URL: url})
	}

	return found, nil
}

func (s *panelShell) navigation(r *web.Request, user auth.Authenticatable, targets []navigationTarget) ([]schema.NavigationGroup, error) {
	entries, groups, err := s.entries(r, user, targets)
	if err != nil {
		return nil, err
	}

	return group(r, groups, entries), nil
}

// Read before the policies say which items the user sees.
func (s *panelShell) hasBadges(user auth.Authenticatable, targets []navigationTarget) bool {
	badged := func(target any) bool {
		switch target := engineOf(target).(type) {
		case *resource:
			return target.hasNavigationBadge()
		case *customPage:
			return target.badge != nil
		case *schemaPage:
			return target.navigationBadge() != nil
		}
		return false
	}
	if s.build != nil && user != nil {
		built := s.build(user)
		if built == nil {
			return false
		}
		for _, item := range built.items {
			if item.Badge != nil || badged(item.Target) {
				return true
			}
		}
		return false
	}
	for _, target := range targets {
		own := s.ownItem(target.value)
		if (own != nil && own.Badge != nil) || ((own != nil || target.own) && badged(target.value)) {
			return true
		}
	}

	return slices.ContainsFunc(s.items, func(item *bind.NavigationItem) bool { return item.Target == nil && item.Badge != nil })
}

func group(ctx context.Context, declared []*bind.NavigationGroup, entries []navigationEntry) []schema.NavigationGroup {
	slices.SortStableFunc(entries, func(a, b navigationEntry) int {
		switch {
		case a.item.Sort == nil && b.item.Sort == nil:
			return 0
		case a.item.Sort == nil:
			return 1
		case b.item.Sort == nil:
			return -1
		}

		return cmp.Compare(*a.item.Sort, *b.item.Sort)
	})
	groups := []schema.NavigationGroup{{Items: []schema.NavigationItem{}}}
	labels := []i18n.Label{{}}
	for _, group := range declared {
		groups = append(groups, group.Schema(ctx))
		labels = append(labels, group.Label)
	}
	for _, entry := range nest(entries) {
		index := slices.IndexFunc(labels, func(label i18n.Label) bool { return label.English() == entry.group.English() })
		if index < 0 {
			groups = append(groups, schema.NavigationGroup{Label: new(entry.group.Message(ctx)), Items: []schema.NavigationItem{}})
			labels = append(labels, entry.group)
			index = len(groups) - 1
		}
		groups[index].Items = append(groups[index].Items, entry.item)
	}

	groups = slices.DeleteFunc(groups, func(group schema.NavigationGroup) bool { return len(group.Items) == 0 })
	for i := range groups {
		groups[i].IconNodes = icons.Of(groups[i])
	}

	return groups
}

// A child whose parent the user doesn't see stays in its place.
func nest(entries []navigationEntry) []navigationEntry {
	parents := make([]int, len(entries))
	for index, entry := range entries {
		parents[index] = -1
		if entry.parent != nil {
			parents[index] = slices.IndexFunc(entries, func(other navigationEntry) bool {
				return other.parent == nil && other.group.English() == entry.group.English() && sameTarget(other.target, entry.parent)
			})
		}
	}
	nested := make([]navigationEntry, 0, len(entries))
	for index, parent := range parents {
		if parent >= 0 {
			entries[parent].item.Children = append(entries[parent].item.Children, entries[index].item)
		}
	}
	for index, entry := range entries {
		if parents[index] < 0 {
			nested = append(nested, entry)
		}
	}

	return nested
}

func (s *panelShell) userMenu(r *web.Request, profile *schema.MenuItem) (schema.UserMenu, error) {
	groups := [][]schema.MenuItem{}
	for _, declared := range s.menu {
		var group []schema.MenuItem
		for _, item := range declared {
			shown, ok, err := s.menuItem(r, item)
			if err != nil {
				return schema.UserMenu{}, err
			}
			if ok {
				group = append(group, shown)
			}
		}
		if len(group) > 0 {
			groups = append(groups, group)
		}
	}
	if profile != nil {
		if len(groups) == 0 {
			groups = append(groups, nil)
		}
		groups[0] = append([]schema.MenuItem{*profile}, groups[0]...)
	}

	return schema.UserMenu{Groups: groups, IconNodes: icons.Of(groups), Position: s.menuPosition}, nil
}

// A badge that fails is reported and left out: a count that can't be read
// holds up neither the page nor the other badges.
func shownBadge(ctx context.Context, read func(ctx context.Context) (*schema.NavigationBadge, error)) *schema.NavigationBadge {
	badge, err := read(ctx)
	if err != nil {
		laravel.Report(ctx, err)

		return nil
	}

	return badge
}

func (s *panelShell) badges(ctx context.Context, user auth.Authenticatable, targets []navigationTarget) (map[string]schema.NavigationBadge, error) {
	entries, _, err := s.entries(ctx, user, targets)
	if err != nil {
		return nil, err
	}
	badges := map[string]schema.NavigationBadge{}
	for _, entry := range entries {
		if entry.badge == nil {
			continue
		}
		if badge := shownBadge(ctx, entry.badge); badge != nil {
			badges[entry.item.URL] = *badge
		}
	}

	return badges, nil
}

// The members of the panel prop that no request changes, each encoded once as the panel registers.
func (p *panel) fixedPanel() (inertia.Props, error) {
	panel := p.shell.brand
	panel.BrandName = p.brandName
	panel.Density = cmp.Or(panel.Density, schema.DensityComfortable)
	panel.Locales = p.languages.offered
	panel.LoginField = p.loginField
	panel.Icons = p.icons()
	panel.IconNodes = icons.Named(slices.Collect(maps.Values(panel.Icons))...)
	if p.look.withoutSwitcher {
		panel.WithoutThemeSwitcher = new(true)
	}
	if p.account.withoutRevealablePasswords {
		panel.WithoutRevealablePasswords = new(true)
	}
	if p.errorNotifications.disabled {
		panel.WithoutErrorNotifications = new(true)
	}
	p.notifications.shell(&panel)

	return propsOf(panel)
}

// base is openBase's.
func (p *panel) sharePanel(r *web.Request, base string, member, opens bool) inertia.Props {
	panel := maps.Clone(p.fixed)
	panel["catalogUrl"] = p.catalogURL(r)
	panel["formattingLocale"] = i18n.FormattingLocale(r)
	panel["locale"] = i18n.Locale(r)
	panel["path"] = base
	panel["sidebar"] = p.look.sidebarSchema(r)
	panel["timezone"] = i18n.Timezone(r).String()
	if p.look.environment != nil {
		if indicator := p.look.environment(config.From(r).App.Env); indicator != nil {
			panel["environment"] = indicator.schema(r)
		}
	}
	if len(p.errorNotifications.statuses) > 0 {
		panel["errorNotifications"] = p.errorNotifications.worded(r)
	}
	if p.assets != nil && len(p.assets.modules) > 0 {
		panel["assetModules"] = p.assets.moduleSchemas(r)
	}
	if member && p.broadcasting.isConnected() {
		panel["broadcasting"] = p.broadcasting.connectionAt(base)
	}
	// A session on a tenant's domain doesn't reach the confirm page's, so a run there leads to it.
	if member && (p.tenancy == nil || p.tenantOptions.domain == "") {
		panel["passwordConfirmationUrl"] = p.ownURL(r, p.basePath()+"/confirm-password")
	}
	if member && p.account.idleTimeout > 0 {
		panel["idleTimeout"] = int64(p.account.idleTimeout / time.Second)
	}
	if member && p.account.loginLifetime > 0 {
		panel["loginSecondsLeft"] = wholeSeconds(p.loginLeft(r))
	}
	if member && p.countsActivity(r) {
		panel["reportsActivity"] = true
	}
	if palette := p.paletteOptions(); member && opens && palette != nil {
		panel["globalSearch"] = palette
	}
	if member && opens && p.savedViews != nil {
		panel["hasSavedViews"] = true
	}
	if shown := p.assistantProp(r, base); member && opens && shown != nil {
		panel["assistant"] = shown
	}

	return panel
}

// The path that the renderer builds the URLs of the tenant's pages on, "" at the root of a host, and whether the user has
// resources to open there, unlike a denied user and a member outside a tenant.
func (p *panel) openBase(r *web.Request, member, inside bool) (string, bool) {
	switch {
	case p.accounts.IsGuestRead(r):
		return p.basePath(), true
	case !member || !inside:
		return p.basePath(), false
	}

	return p.base(r), true
}

func (p *panel) shareNavigation(r *web.Request, panel inertia.Props, user auth.Authenticatable, base string) {
	page := func(ctx context.Context) (*web.Request, error) { return p.pageOf(ctx, r, user) }
	if !optional.Value(p.shell.brand.WithoutNavigation) {
		panel["navigation"] = keptProp("navigation", page, func(r *web.Request) ([]schema.NavigationGroup, error) {
			groups, err := p.shell.navigation(r, user, p.shell.targets(base, p.resources, p.inSidebar))
			if err != nil || user == nil {
				return groups, err
			}
			return p.screensNavigation(r, base, groups)
		})
	}
	panel["creatableResources"] = keptProp("creatableResources", page, func(r *web.Request) ([]schema.CreatableResource, error) {
		return creatable(r, base, p.resources)
	})
}

// A member outside a tenant, as on the page that registers one, has the menu
// too, without the profile, which lives under a tenant.
func (p *panel) shareUserMenu(r *web.Request, panel inertia.Props, user auth.Authenticatable, base string, opens bool) {
	if p.look.withoutUserMenu {
		return
	}
	page := func(ctx context.Context) (*web.Request, error) { return p.pageOf(ctx, r, user) }
	panel["userMenu"] = keptProp("userMenu", page, func(r *web.Request) (schema.UserMenu, error) {
		if !opens {
			return p.shell.userMenu(r, nil)
		}
		profile, ok, err := p.profileItem(r, base)
		if err != nil || !ok {
			return p.shell.userMenu(r, nil)
		}
		return p.shell.userMenu(r, &profile)
	})
}

// A once prop under a key of its contents. The policies answer for every
// visit, so that a role or a permission that changed shows at once wherever
// the application keeps it, and every process of a deploy gives what they
// answer one key. A partial reload that doesn't ask for the prop computes
// nothing.
func keptProp[T any](name string, page func(ctx context.Context) (*web.Request, error), compute func(r *web.Request) (T, error)) *inertia.Prop {
	return inertia.Lazy(func(ctx context.Context) (*inertia.Prop, error) {
		r, err := page(ctx)
		if err != nil {
			return nil, err
		}
		value, err := compute(r)
		if err != nil {
			return nil, err
		}
		key, err := onceKey(name, value)
		if err != nil {
			return nil, err
		}

		return inertia.Once(value).As(key), nil
	})
}

func onceKey(name string, value any) (string, error) {
	encoded, err := canonical(value)
	if err != nil {
		return "", err
	}

	return "halogen." + name + "." + bundle.ContentHash(encoded), nil
}

// A schema holds raw JSON encoded from maps, whose members come in any order.
func canonical(value any) ([]byte, error) {
	return json.Marshal(value, json.Deterministic(true), jsontext.ReorderRawObjects(true))
}

func propsOf(panel schema.Panel) (inertia.Props, error) {
	encoded, err := json.Marshal(panel)
	if err != nil {
		return nil, err
	}
	var members map[string]jsontext.Value
	if err := json.Unmarshal(encoded, &members); err != nil {
		return nil, err
	}
	props := make(inertia.Props, len(members))
	for name, value := range members {
		props[name] = value
	}

	return props, nil
}

// No more of the user goes here, since page props live on in the browser's history.
func (p *panel) panelUser(ctx context.Context, user auth.Authenticatable) (schema.PanelUser, error) {
	encoded, err := json.Marshal(user)
	if err != nil {
		return schema.PanelUser{}, err
	}
	var attributes map[string]any
	if err := json.Unmarshal(encoded, &attributes); err != nil {
		return schema.PanelUser{}, err
	}
	text := func(key string) *string {
		if value, ok := attributes[key].(string); ok {
			return &value
		}
		return nil
	}

	identifier := user.AuthIdentifier()
	id := schema.StringKey(identifier)
	if n, err := strconv.ParseInt(identifier, 10, 64); err == nil {
		id = schema.IntKey(n)
	}
	name := identifier
	if p.userName != nil {
		name = p.userName(ctx, user)
	} else if named := text("name"); named != nil {
		name = *named
	} else if login := text(p.loginField); login != nil {
		name = *login
	}

	return schema.PanelUser{ID: id, Name: name, Email: text("email"), AvatarURL: p.avatarOf(user, text("avatar_url"))}, nil
}
