package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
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
		ctx = context.WithValue(ctx, tenantKey{}, currentTenant{segment: r.PathValue("tenant")})
	}
	r = r.WithContext(ctx)
	logged := auth.User[U](r)
	var user *schema.PanelUser
	member := false
	// The verification prompt and a denied user's error page share these
	// props too, so the user's data goes only to a user the panel lets in.
	if logged != nil && p.mayUsePanel(logged) {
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
	panel, err := p.panel(r, member)
	if err != nil {
		return nil, err
	}
	if logged == nil {
		panel.LoginURL = new(urls.To(r, p.path+"/"+p.loginSlug()))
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
	p.notifications.shell(&panel, member, panel.Path)
	props := inertia.Props{
		"auth":         schema.Auth{User: user},
		"panel":        panel,
		"translations": inertia.Once(catalog.messages).As(catalog.key),
	}
	if member && p.hasLazyHookProps() {
		page := p.hookPage(r.URL.Path, panel.Path)
		props["renderHookProps"] = inertia.Optional(func(ctx context.Context) (map[string]jsontext.Value, error) {
			return p.renderHookProps(ctx, page)
		})
	}
	if member {
		p.notifications.share(r, props, (*logged).AuthIdentifier())
	}
	if deref(panel.HasNavigationBadges) {
		base := panel.Path
		props["navigationBadges"] = inertia.Optional(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			return p.shell.badges(ctx, p.shell.targets(base, p.resources, p.sidebarPages(), p.customPages))
		})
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

// creatable gives panel the resources whose create page the user may open
// under base, for the command palette's create items.
func creatable(r *web.Request, base string, resources []AnyResource, panel *schema.Panel) error {
	for _, resource := range resources {
		creates, err := isAllowed(resource.AuthorizeCreate(r))
		if err != nil {
			return err
		}
		if !creates {
			continue
		}
		labels := resource.Labels()
		url := base + "/" + labels.Slug + "/create"
		if resource.IsSimple() {
			url = base + "/" + labels.Slug + "?create=1"
		}
		panel.CreatableResources = append(panel.CreatableResources, schema.CreatableResource{
			ModelLabel: labels.ModelLabel,
			URL:        url,
		})
	}

	return nil
}

// member gives panel, as a member sees it under base, the sidebar and the
// user menu: the items that [panelShell.entries] gives, grouped as [group]
// says, and whether any item has a badge. The profile, when the member may
// open it, leads the user menu.
func (s *panelShell[U]) member(r *web.Request, base string, resources []AnyResource, pages []PanelPage[U], customPages []*RegisteredPage[U], profile *schema.MenuItem, panel *schema.Panel) error {
	if deref(panel.WithoutNavigation) {
		return s.userMenu(r, profile, panel)
	}
	entries, groups, err := s.entries(r, s.targets(base, resources, pages, customPages))
	if err != nil {
		return err
	}
	panel.Navigation = group(groups, entries)
	if slices.ContainsFunc(entries, func(entry navigationEntry) bool { return entry.badge != nil }) {
		panel.HasNavigationBadges = new(true)
	}

	return s.userMenu(r, profile, panel)
}

// group returns entries in the sidebar's groups: the items without a group
// lead, in a group without a label, then the declared groups in their order,
// then any other group in the order that its first item comes. In each
// group, the items with a sort come first, lowest first, then the others in
// their order, and each child follows under its parent. A group without an
// item is left out.
func group(declared []*navigation.Group, entries []navigationEntry) []schema.NavigationGroup {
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
		groups = append(groups, group.Schema())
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

// userMenu gives panel the user menu's items that the member may see, led
// by profile's when they may open it.
func (s *panelShell[U]) userMenu(r *web.Request, profile *schema.MenuItem, panel *schema.Panel) error {
	var groups [][]schema.MenuItem
	for _, declared := range s.menu {
		var group []schema.MenuItem
		for _, item := range declared {
			shown, ok, err := s.menuItem(r, item)
			if err != nil {
				return err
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
	if len(groups) > 0 || s.menuPosition != "" {
		panel.UserMenu = &schema.UserMenu{Groups: groups, Position: s.menuPosition}
	}

	return nil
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

// panel returns the panel's configuration as the user sees it, with the
// resources that a member may list in its navigation and those whose
// records they may create, which the command palette offers Create for:
// the create page, or a simple resource's list with its create modal open.
// In a panel with
// tenants, a member's path and navigation are under the tenant that the
// request's URL names, as /admin/forge. The tenant's own route
// identifies it after the shared props, so a URL under a tenant that the
// member doesn't belong to answers 404 before its page shows them.
func (p *Panel[U]) panel(r *web.Request, member bool) (schema.Panel, error) {
	panel := p.shell.brand
	panel.BrandName = p.brandName
	panel.Density = cmp.Or(panel.Density, schema.DensityComfortable)
	panel.FormattingLocale = i18n.FormattingLocale(r)
	panel.Locale = i18n.Locale(r)
	panel.LoginField = p.loginField
	panel.Path = p.path
	panel.Timezone = i18n.Timezone(r).String()
	p.shareErrorNotifications(&panel)
	p.shareLook(r, &panel)
	if p.account.withoutRevealablePasswords {
		panel.WithoutRevealablePasswords = new(true)
	}
	if !member {
		return panel, nil
	}
	base := p.path
	if segment := r.PathValue("tenant"); p.tenancy != nil && segment != "" {
		// The renderer builds the URLs of the tenant's pages on the path.
		base += "/" + segment
		panel.Path = base
	} else if p.tenancy != nil {
		// Outside a tenant, a member has no resources to open yet.
		return panel, nil
	}
	profile, ok, err := p.profileItem(r, base)
	if err != nil {
		return panel, err
	}
	var shown *schema.MenuItem
	if ok {
		shown = &profile
	}
	if err := p.shell.member(r, base, p.resources, p.sidebarPages(), p.customPages, shown, &panel); err != nil {
		return schema.Panel{}, err
	}
	if p.look.withoutUserMenu {
		panel.UserMenu = nil
	}

	return panel, creatable(r, base, p.resources, &panel)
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
