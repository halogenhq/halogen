package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strconv"
	"strings"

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
		resource, _, _ := strings.Cut(strings.TrimPrefix(strings.TrimPrefix(r.URL.Path, panel.Path), "/"), "/")
		props["renderHookProps"] = inertia.Optional(func(ctx context.Context) (map[string]jsontext.Value, error) {
			return p.renderHookProps(ctx, HookPage{Resource: resource})
		})
	}
	if member {
		p.notifications.share(r, props, (*logged).AuthIdentifier())
	}
	if deref(panel.HasNavigationBadges) {
		base := panel.Path
		props["navigationBadges"] = inertia.Optional(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			return p.shell.badges(ctx, base, p.resources, p.customPages)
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
}

// problems returns what keeps the sidebar and the user menu from showing as
// set: an item without a label or a URL, and a resource whose parent item
// isn't a resource of the panel in its group, or is itself under another.
func (s *panelShell[U]) problems(resources []AnyResource) []error {
	var problems []error
	for _, item := range s.items {
		if err := item.Problem(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: %w", err))
		}
	}
	problems = append(problems, s.bindMenu()...)
	for _, resource := range resources {
		place := placeOf(resource)
		if place.Parent == nil {
			continue
		}
		slug := resource.Labels().Slug
		parent := placeOf(place.Parent)
		switch {
		case !slices.Contains(resources, place.Parent):
			problems = append(problems, fmt.Errorf("halogen: the %s resource's item is under the %s resource's, which the panel doesn't register: add it to Resources", slug, place.Parent.Labels().Slug))
		case parent.Group != place.Group:
			problems = append(problems, fmt.Errorf("halogen: the %s resource's item is under the %s resource's, which is in another group: give both one NavigationGroup", slug, place.Parent.Labels().Slug))
		case parent.Parent != nil:
			problems = append(problems, fmt.Errorf("halogen: the %s resource's item is under the %s resource's, which is itself under another: nest one level deep", slug, place.Parent.Labels().Slug))
		}
	}

	return problems
}

// navigationEntry is an item of the sidebar before it joins its group and
// its parent.
type navigationEntry struct {
	group    string
	resource AnyResource
	parent   AnyResource
	item     schema.NavigationItem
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
// user menu: the items of the resources that they may list, in the panel's
// order, then those of the dashboards, the pages and the custom pages that
// they may open, then the panel's own items that they may see, grouped as
// [panelShell.group] says, and whether any item has a badge. The profile,
// when the member may open it, leads the user menu.
func (s *panelShell[U]) member(r *web.Request, base string, resources []AnyResource, pages []PanelPage[U], customPages []*RegisteredPage[U], profile *schema.MenuItem, panel *schema.Panel) error {
	if deref(panel.WithoutNavigation) {
		return s.userMenu(r, profile, panel)
	}
	var entries []navigationEntry
	badges := false
	for _, resource := range resources {
		place := placeOf(resource)
		if place.Without {
			continue
		}
		allowed, err := isAllowed(resource.AuthorizeViewAny(r))
		if err != nil {
			return err
		}
		if !allowed {
			continue
		}
		entries = append(entries, navigationEntry{group: place.Group, resource: resource, parent: place.Parent, item: resource.NavigationItem(base)})
		if badged, ok := resource.(ResourceNavigationBadge); ok && badged.HasNavigationBadge() {
			badges = true
		}
	}
	for _, page := range s.pages {
		entry, ok, err := page.navigationEntry(r, base)
		if err != nil {
			return err
		}
		if ok {
			entries = append(entries, entry)
		}
	}
	for _, page := range pages {
		entry, ok, err := page.navigationEntry(r, base)
		if err != nil {
			return err
		}
		if ok {
			entries = append(entries, entry)
		}
	}
	for _, page := range customPages {
		entry, ok, err := page.navigationEntry(r, base)
		if err != nil {
			return err
		}
		if ok {
			entries = append(entries, entry)
			badges = badges || page.badge != nil
		}
	}
	for _, item := range s.items {
		shown, group, ok, err := item.Resolve(r)
		if err != nil {
			return err
		}
		if ok {
			entries = append(entries, navigationEntry{group: group, item: shown})
			badges = badges || item.HasBadge()
		}
	}
	panel.Navigation = s.group(entries)
	if badges {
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
func (s *panelShell[U]) group(entries []navigationEntry) []schema.NavigationGroup {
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
	for _, declared := range s.groups {
		groups = append(groups, declared.Schema())
		labels = append(labels, declared.Label())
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

// nest returns entries with each child moved under its parent's item: a
// child whose parent the user doesn't see stays in its place.
func nest(entries []navigationEntry) []navigationEntry {
	nested := make([]navigationEntry, 0, len(entries))
	children := map[AnyResource][]schema.NavigationItem{}
	shown := map[AnyResource]bool{}
	for _, entry := range entries {
		if entry.resource != nil {
			shown[entry.resource] = true
		}
	}
	for _, entry := range entries {
		if entry.parent != nil && shown[entry.parent] {
			children[entry.parent] = append(children[entry.parent], entry.item)
		}
	}
	for _, entry := range entries {
		if entry.parent != nil && shown[entry.parent] {
			continue
		}
		if entry.resource != nil {
			entry.item.Children = children[entry.resource]
		}
		nested = append(nested, entry)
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
// see, by the items' URLs under base.
func (s *panelShell[U]) badges(ctx context.Context, base string, resources []AnyResource, pages []*RegisteredPage[U]) (map[string]schema.NavigationBadge, error) {
	badges := map[string]schema.NavigationBadge{}
	for _, resource := range resources {
		badged, ok := resource.(ResourceNavigationBadge)
		if !ok || !badged.HasNavigationBadge() || placeOf(resource).Without {
			continue
		}
		allowed, err := isAllowed(resource.AuthorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		badge, err := badged.NavigationBadge(ctx)
		if err != nil {
			return nil, err
		}
		if badge != nil {
			badges[resource.NavigationItem(base).URL] = *badge
		}
	}
	for _, page := range pages {
		url, badge, err := page.navigationBadge(ctx, base)
		if err != nil {
			return nil, err
		}
		if badge != nil {
			badges[url] = *badge
		}
	}
	user := auth.User[U](ctx)
	for _, item := range s.items {
		url, badge, err := item.Badge(ctx, user)
		if err != nil {
			return nil, err
		}
		if badge != nil {
			badges[url] = *badge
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

	return schema.PanelUser{ID: id, Name: name, Email: text("email"), AvatarURL: text("avatar_url")}, nil
}
