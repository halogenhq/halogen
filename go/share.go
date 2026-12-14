package halogen

import (
	"cmp"
	"context"
	"crypto/rand"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"strconv"
	"sync"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/bundle"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// share returns the props that every page of the panel shares: the user,
// the panel and the catalog of the request's locale, which the browser keeps
// from page to page until the locale or one of its messages changes. The
// user's data goes only to a user whom the panel lets in, since a denied
// user's error page shares these props too.
func (p *Panel[U]) share(r *web.Request) (inertia.Props, error) {
	// Inertia shares from the request it received, before rootView puts the
	// panel on it and the tenant's route identifies the tenant, and a
	// navigation item's URLFunc builds the panel's URLs, under the tenant
	// that the path names, as the panel prop's own path is.
	ctx := context.WithValue(r.Context(), panelKey{}, requestPanel(p))
	if _, identified := tenantOf(ctx); !identified && p.tenancy != nil && r.PathValue("tenant") != "" {
		ctx = p.withTenant(ctx, tenant.Current{Segment: r.PathValue("tenant")})
	}
	r = r.WithContext(ctx)
	logged := auth.User[U](r)
	var user *schema.PanelUser
	member := false
	// The verification prompt and a denied user's error page share these
	// props too, so the user's data goes only to a user the panel lets in.
	if logged != nil && p.mayUsePanel(logged) && p.factorGate(r, logged) == "" {
		allowed, err := isAllowed(auth.Authorize(r, p.access))
		if err != nil {
			return nil, err
		}
		member = allowed
	}
	if member {
		panelUser, err := p.panelUser(logged)
		if err != nil {
			return nil, err
		}
		user = &panelUser
	}
	panel, base, err := p.panel(r, logged, member)
	if err != nil {
		return nil, err
	}
	if logged == nil {
		panel.LoginURL = new(p.loginURL(r))
	}
	var admitted *U
	if member {
		admitted = logged
	}
	if panel.HomeURL, err = p.homeURLFor(r, admitted); err != nil {
		return nil, err
	}
	catalog := p.languages.catalog(r)

	if panel.RenderHooks, err = p.visibleHooks(r, member); err != nil {
		return nil, err
	}
	p.notifications.shell(&panel)
	p.broadcasting.shell(&panel, member, panel.Path)
	shared, err := propsOf(panel)
	if err != nil {
		return nil, err
	}
	if base != "" {
		if err := p.shareNavigation(r, shared, logged, base, catalog.key); err != nil {
			return nil, err
		}
	}
	props := inertia.Props{
		"auth":         schema.Auth{User: user, Impersonation: p.ImpersonationBanner(r)},
		"panel":        shared,
		"translations": inertia.Once(catalog.messages).As(catalog.key),
	}
	p.shareTenant(r, shared, props, admitted)
	if member && p.hasLazyHookProps() {
		page := p.hookPage(r.URL.Path, panel.Path)
		props["renderHookProps"] = inertia.Optional(func(ctx context.Context) (map[string]jsontext.Value, error) {
			return p.renderHookProps(ctx, page)
		})
	}
	if member {
		p.notifications.share(r, props, (*logged).AuthIdentifier(), p.broadcasting.isConnected())
		p.shareQueuedRuns(props, (*logged).AuthIdentifier(), base)
	}
	if deref(panel.HasNavigationBadges) {
		base := panel.Path
		badges := inertia.Optional(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			return p.shell.badges(ctx, p.shell.targets(base, p.resources, p.sidebarPages(), p.customPages))
		})
		if props["navigationBadges"], err = p.liveBadges(r, badges); err != nil {
			return nil, err
		}
	}

	return props, nil
}

// panelShell is how the panel looks around its pages: its brand and layout,
// the sidebar's groups and its own items, and the user menu's links.
type panelShell[U auth.Authenticatable] struct {
	brand        schema.Panel
	groups       []*navigation.Group
	items        []*navigation.Item[U]
	menu         [][]*navigation.MenuItem[U]
	menuActions  map[*navigation.MenuItem[U]]*bind.Action
	menuPosition schema.UserMenuPosition
	pages        []navigationPage
	build        func(user *U) *navigation.Builder[U]
	// clusterTarget returns a cluster's item, which stands for its members.
	clusterTarget func(c *Cluster, base string) navigationTarget
}

// problems returns what keeps the sidebar and the user menu from showing as
// set: the problems of the sidebar's items, which [panelShell.itemProblems]
// lists, and the user menu's, which [panelShell.bindMenu] lists.
func (s *panelShell[U]) problems(targets []navigationTarget) []error {
	return append(s.itemProblems(targets), s.bindMenu()...)
}

// navigationEntry is an item of the sidebar before it joins its group and
// its parent: target is the resource or the page whose item it is, which a
// child names as its parent, and badge, when set, returns its badge.
type navigationEntry struct {
	group  string
	target any
	parent any
	item   schema.NavigationItem
	badge  func(ctx context.Context) (*schema.NavigationBadge, error)
}

// creatable returns the resources whose create page the user on r may open
// under base, for the command palette's create items: the create page, or a
// simple resource's list with its create modal open. A nested resource
// creates its records under a parent record, so it has none.
func creatable(r *web.Request, base string, resources []AnyResource) ([]schema.CreatableResource, error) {
	found := []schema.CreatableResource{}
	for _, resource := range resources {
		if parentOf(resource) != nil {
			continue
		}
		creates, err := isAllowed(resource.AuthorizeCreate(r))
		if err != nil {
			return nil, err
		}
		if !creates {
			continue
		}
		labels := resource.Labels().In(r)
		url := base + "/" + labels.Slug + "/create"
		if resource.IsSimple() {
			url = base + "/" + labels.Slug + "?create=1"
		}
		found = append(found, schema.CreatableResource{ModelLabel: labels.ModelLabel, URL: url})
	}

	return found, nil
}

// navigation returns the sidebar as the member on r sees it under base:
// the items that [panelShell.entries] gives, grouped as [group] says.
func (s *panelShell[U]) navigation(r *web.Request, targets []navigationTarget) ([]schema.NavigationGroup, error) {
	entries, groups, err := s.entries(r, targets)
	if err != nil {
		return nil, err
	}

	return group(r, groups, entries), nil
}

// hasBadges reports whether any item of the sidebar that user may see has a
// badge, before their policies say which items they see: an item, a
// resource or a custom page that counts something.
func (s *panelShell[U]) hasBadges(user *U, targets []navigationTarget) bool {
	badged := func(target any) bool {
		switch target := target.(type) {
		case ResourceNavigationBadge:
			return target.HasNavigationBadge()
		case *RegisteredPage[U]:
			return target.badge != nil
		case badgedPage:
			return target.navigationBadge() != nil
		}
		return false
	}
	if s.build != nil && user != nil {
		builder := s.build(user)
		if builder == nil {
			return false
		}
		for _, item := range builder.All() {
			if item.HasBadge() || badged(item.Target()) {
				return true
			}
		}
		return false
	}
	for _, target := range targets {
		own := s.ownItem(target.value)
		if (own != nil && own.HasBadge()) || ((own != nil || target.own) && badged(target.value)) {
			return true
		}
	}

	return slices.ContainsFunc(s.items, func(item *navigation.Item[U]) bool { return item.Target() == nil && item.HasBadge() })
}

// group returns entries in the sidebar's groups: the items without a group
// lead, in a group without a label, then the declared groups in their order,
// then any other group in the order that its first item comes. In each
// group, the items with a sort come first, lowest first, then the others in
// their order, and each child follows under its parent. A group without an
// item is left out.
func group(ctx context.Context, declared []*navigation.Group, entries []navigationEntry) []schema.NavigationGroup {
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
	labels := []string{""}
	for _, group := range declared {
		groups = append(groups, group.Schema(ctx))
		labels = append(labels, group.Label())
	}
	for _, entry := range nest(entries) {
		index := slices.Index(labels, entry.group)
		if index < 0 {
			groups = append(groups, schema.NavigationGroup{Label: new(entry.group), Items: []schema.NavigationItem{}})
			labels = append(labels, entry.group)
			index = len(groups) - 1
		}
		groups[index].Items = append(groups[index].Items, entry.item)
	}

	return slices.DeleteFunc(groups, func(group schema.NavigationGroup) bool { return len(group.Items) == 0 })
}

// nest returns entries with each child moved under its parent's item, after
// the parent's other children: a child whose parent the user doesn't see in
// the child's group stays in its place. A parent names no parent of its own,
// so it is never taken as a child.
func nest(entries []navigationEntry) []navigationEntry {
	parents := make([]int, len(entries))
	for index, entry := range entries {
		parents[index] = -1
		if entry.parent != nil {
			parents[index] = slices.IndexFunc(entries, func(other navigationEntry) bool {
				return other.parent == nil && other.group == entry.group && sameTarget(other.target, entry.parent)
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

// userMenu returns the user menu's items that the member on r may see, led
// by profile's when they may open it.
func (s *panelShell[U]) userMenu(r *web.Request, profile *schema.MenuItem) (schema.UserMenu, error) {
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

	return schema.UserMenu{Groups: groups, Position: s.menuPosition}, nil
}

// badges returns the badges of the sidebar's items that the user on ctx may
// see, by the items' URLs, of the items that targets lead to and the panel's
// own.
func (s *panelShell[U]) badges(ctx context.Context, targets []navigationTarget) (map[string]schema.NavigationBadge, error) {
	entries, _, err := s.entries(ctx, targets)
	if err != nil {
		return nil, err
	}
	badges := map[string]schema.NavigationBadge{}
	for _, entry := range entries {
		if entry.badge == nil {
			continue
		}
		badge, err := entry.badge(ctx)
		if err != nil {
			return nil, err
		}
		if badge != nil {
			badges[entry.item.URL] = *badge
		}
	}

	return badges, nil
}

// placeOf returns where the sidebar shows resource's item.
func placeOf(resource AnyResource) NavigationPlace {
	if placed, ok := resource.(ResourceNavigationPlace); ok {
		return placed.NavigationPlace()
	}

	return NavigationPlace{}
}

// panel returns the panel's configuration as the user sees it, and the
// path that a member's navigation leads under, "" for a user whom the panel
// doesn't let in or a member outside a tenant, who has no resources to open
// yet. In a panel with tenants, a member's path is under the tenant that
// the request's URL names, as /admin/forge. The tenant's own route
// identifies it after the shared props, so a URL under a tenant that the
// member doesn't belong to answers 404 before its page shows them.
func (p *Panel[U]) panel(r *web.Request, user *U, member bool) (schema.Panel, string, error) {
	panel := p.shell.brand
	panel.BrandName = p.brandName
	panel.Density = cmp.Or(panel.Density, schema.DensityComfortable)
	panel.FormattingLocale = i18n.FormattingLocale(r)
	panel.Locale = i18n.Locale(r)
	panel.Locales = p.languages.offered
	panel.LoginField = p.loginField
	panel.Path = p.path
	panel.Timezone = i18n.Timezone(r).String()
	p.shareErrorNotifications(&panel)
	p.shareLook(r, &panel)
	if p.account.withoutRevealablePasswords {
		panel.WithoutRevealablePasswords = new(true)
	}
	if p.IsGuestRead(r) {
		return panel, p.path, nil
	}
	if !member {
		return panel, "", nil
	}
	if p.isOutsideTenant(r) {
		return panel, "", nil
	}
	// The renderer builds the URLs of the tenant's pages on the path.
	base := p.base(r)
	panel.Path = base
	panel.GlobalSearch = p.paletteOptions()
	if !deref(panel.WithoutNavigation) && p.shell.hasBadges(user, p.shell.targets(base, p.resources, p.sidebarPages(), p.customPages)) {
		panel.HasNavigationBadges = new(true)
	}

	return panel, base, nil
}

// shareNavigation adds to panel, the shared panel prop of user, a member,
// the sidebar, the user menu and the resources that the command palette
// offers Create for, as they see them under base, as once props under a key
// of theirs: the browser keeps them from page to page, and a visit from a
// page that has them computes none of them.
func (p *Panel[U]) shareNavigation(r *web.Request, panel inertia.Props, user *U, base, catalog string) error {
	key, err := p.navigationKey(r, user, catalog)
	if err != nil {
		return err
	}
	if !deref(p.shell.brand.WithoutNavigation) {
		panel["navigation"] = inertia.Lazy(func(context.Context) ([]schema.NavigationGroup, error) {
			return p.shell.navigation(r, p.shell.targets(base, p.resources, p.sidebarPages(), p.customPages))
		}).Once().As("halogen.navigation." + key)
	}
	panel["creatableResources"] = inertia.Lazy(func(context.Context) ([]schema.CreatableResource, error) {
		return creatable(r, base, p.resources)
	}).Once().As("halogen.creatableResources." + key)
	if user == nil || p.look.withoutUserMenu {
		return nil
	}
	panel["userMenu"] = inertia.Lazy(func(context.Context) (schema.UserMenu, error) {
		profile, ok, err := p.profileItem(r, base)
		if err != nil || !ok {
			return p.shell.userMenu(r, nil)
		}
		return p.shell.userMenu(r, &profile)
	}).Once().As("halogen.userMenu." + key)

	return nil
}

// navigationRun tells this run of the application from the others, so that
// a deploy, which may change which items a user sees, sends each member's
// navigation again.
var navigationRun = sync.OnceValue(rand.Text)

// navigationKey returns the key under which the browser keeps user's
// navigation and user menu. It changes with the panel, the user and any of
// their attributes, such as their role, the tenant whose segment the URL
// names, the locale, the catalog of the panel's messages and the
// application's run, and the browser then asks for them again.
func (p *Panel[U]) navigationKey(r *web.Request, user *U, catalog string) (string, error) {
	attributes, err := json.Marshal(user)
	if err != nil {
		return "", err
	}
	parts, err := json.Marshal([]string{p.path, string(attributes), r.PathValue("tenant"), i18n.Locale(r), catalog, navigationRun()})
	if err != nil {
		return "", err
	}

	return bundle.ContentHash(parts), nil
}

// propsOf returns panel as props, whose members the panel's once props join.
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

// panelUser returns what the panel shows of user: their ID, the name that
// the panel's UserNameFunc gives, or else their name attribute, or else
// their login, and their email and avatar_url attributes
// when they have them. It carries no more of the user, since page props live
// on in the browser's history.
func (p *Panel[U]) panelUser(user *U) (schema.PanelUser, error) {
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

	identifier := (*user).AuthIdentifier()
	id := schema.StringKey(identifier)
	if n, err := strconv.ParseInt(identifier, 10, 64); err == nil {
		id = schema.IntKey(n)
	}
	name := identifier
	if p.userName != nil {
		name = p.userName(user)
	} else if named := text("name"); named != nil {
		name = *named
	} else if login := text(p.loginField); login != nil {
		name = *login
	}

	return schema.PanelUser{ID: id, Name: name, Email: text("email"), AvatarURL: p.avatarOf(user, text("avatar_url"))}, nil
}
