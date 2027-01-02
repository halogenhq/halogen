package halogen

import (
	"cmp"
	"context"
	"fmt"
	"net/http"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// Cluster gathers resources and pages under one item of the sidebar, at
// {panel}/{slug}, which leads to the first member that the user may open.
// Each member's page shows the cluster's members in a sub-navigation and
// starts its breadcrumbs with the cluster's:
//
//	website := halogen.NewCluster("Website").NavigationIcon(schema.IconGlobe)
//	halogen.NewPage[Settings]("Settings", policies.ViewSettings).Cluster(website)
//
// A member's path is the cluster's slug, then its own, as website/settings.
type Cluster struct {
	clusterItem

	site callsite.Site

	title      string
	slug       string
	label      string
	breadcrumb string
	// The labels of the title, the label and the breadcrumb, which a request reads in its locale.
	titleKey, labelKey, breadcrumbKey *i18n.Label
	icon                              schema.Icon
	group                             i18n.Label
	sort                              *int64
}

// NewCluster returns the cluster titled title, at the slug that the naming
// rule gives the title's words.
func NewCluster[T i18n.Words](title T) *Cluster {
	c := &Cluster{site: callsite.Here()}
	c.clusterItem = bind.ClusterItemOf(c)
	c.title, c.titleKey = messages.WordsOf(title)
	c.slug = names.Kebab(c.title)

	return c
}

// Slug serves the cluster and its members under slug, in place of its
// title's.
func (c *Cluster) Slug(slug string) *Cluster {
	c.slug = slug

	return c
}

// NavigationLabel sets the text of the cluster's item in the sidebar, in place
// of its title.
func (c *Cluster) NavigationLabel[T i18n.Words](label T) *Cluster {
	c.label, c.labelKey = messages.WordsOf(label)

	return c
}

// NavigationIcon sets the icon of the cluster's item in the sidebar.
func (c *Cluster) NavigationIcon(icon schema.Icon) *Cluster {
	c.icon = icon

	return c
}

// NavigationGroup puts the cluster's item in the sidebar's group labeled
// label, matched by its English.
func (c *Cluster) NavigationGroup[T i18n.Words](label T) *Cluster {
	c.group = i18n.LabelOf(label)

	return c
}

// GroupLabel returns the label of the sidebar group that holds the
// cluster's item, whose key is empty for none, as a plugin that files its
// own items beside the cluster reads it.
func (c *Cluster) GroupLabel() i18n.Label {
	return c.group
}

// NavigationSort orders the cluster's item in its group: the items with a
// sort come first, lowest first.
func (c *Cluster) NavigationSort(sort int) *Cluster {
	c.sort = new(int64(sort))

	return c
}

// Breadcrumb sets the breadcrumb that its members' pages start with, in place
// of its title.
func (c *Cluster) Breadcrumb[T i18n.Words](label T) *Cluster {
	c.breadcrumb, c.breadcrumbKey = messages.WordsOf(label)

	return c
}

func (c *Cluster) navigationLabel(ctx context.Context) string {
	return cmp.Or(message(ctx, c.label, c.labelKey), message(ctx, c.title, c.titleKey))
}

func message(ctx context.Context, words string, label *i18n.Label) string {
	if label != nil {
		return label.Message(ctx)
	}

	return words
}

func (c *Cluster) path(slug string) string {
	return c.slug + "/" + slug
}

func (c *Cluster) crumb(ctx context.Context, base string) schema.Breadcrumb {
	title := cmp.Or(message(ctx, c.breadcrumb, c.breadcrumbKey), message(ctx, c.title, c.titleKey))

	return schema.Breadcrumb{Title: title, URL: new(base + "/" + c.slug)}
}

type clusterMember interface {
	cluster() *Cluster
}

func clusterOf(member any) *Cluster {
	if joined, ok := member.(clusterMember); ok {
		return joined.cluster()
	}

	return nil
}

func (p *panel) clusters() []*Cluster {
	var clusters []*Cluster
	for _, member := range p.clusterMembers() {
		if c := clusterOf(member); c != nil && !slices.Contains(clusters, c) {
			clusters = append(clusters, c)
		}
	}

	return clusters
}

// The resources, then the pages in the order that the panel added them, whatever their kind.
func (p *panel) clusterMembers() []any {
	members := make([]any, 0, len(p.resources)+len(p.shell.registered))
	for _, resource := range p.resources {
		members = append(members, resource)
	}
	for _, page := range p.shell.registered {
		if _, ok := page.(*resource); !ok {
			members = append(members, page)
		}
	}

	return members
}

type subNavigationItem struct {
	item     schema.SubNavigationItem
	sort     *int64
	badge    func(ctx context.Context) (*schema.NavigationBadge, error)
	resource *resource
}

func (p *panel) subNavigation(ctx context.Context, c *Cluster, base, active string) ([]subNavigationItem, error) {
	var items []subNavigationItem
	for _, member := range p.clusterMembers() {
		if clusterOf(member) != c {
			continue
		}
		var entry navigationEntry
		var badged *resource
		var ok bool
		var err error
		switch member := member.(type) {
		case *resource:
			if member.navigationPlace().Without {
				continue
			}
			if ok, err = isAllowed(member.authorizeViewAny(ctx)); ok {
				entry.item = member.navigationItem(ctx, base)
				if member.hasNavigationBadge() {
					entry.badge, badged = member.navigationBadge, member
				}
			}
		case *customPage:
			entry, ok, err = member.navigationEntry(ctx, base)
			if ok && member.badge != nil {
				entry.badge = func(ctx context.Context) (*schema.NavigationBadge, error) {
					_, shown, err := member.navigationBadge(ctx, base)
					return shown, err
				}
			}
		case navigationPage:
			entry, ok, err = member.navigationEntry(ctx, base)
		}
		if err != nil {
			return nil, err
		}
		if !ok {
			continue
		}
		item := schema.SubNavigationItem{Label: entry.item.Label, Icon: entry.item.Icon, URL: entry.item.URL}
		if active != "" && item.URL == base+"/"+active {
			item.IsActive = new(true)
		}
		items = append(items, subNavigationItem{item: item, sort: entry.item.Sort, badge: entry.badge, resource: badged})
		if resource, ok := member.(*resource); ok {
			lenses, err := resource.lensItems(ctx, base, active)
			if err != nil {
				return nil, err
			}
			for _, lens := range lenses {
				items = append(items, subNavigationItem{item: lens, sort: entry.item.Sort})
			}
		}
	}
	slices.SortStableFunc(items, func(a, b subNavigationItem) int {
		switch {
		case a.sort == nil && b.sort == nil:
			return 0
		case a.sort == nil:
			return 1
		case b.sort == nil:
			return -1
		}
		return cmp.Compare(*a.sort, *b.sort)
	})

	return items, nil
}

func (p *panel) clusterProps(r *web.Request, c *Cluster, path string) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	base := p.base(r)
	items, err := p.subNavigation(r, c, base, path)
	if err != nil {
		return nil, nil, err
	}
	shown := make([]schema.SubNavigationItem, len(items))
	badged := false
	var listeners []liveListener
	for i, item := range items {
		shown[i] = item.item
		badged = badged || item.badge != nil
		if item.resource != nil {
			listeners = append(listeners, p.resourceListeners(r, item.resource)...)
		}
	}
	if !badged {
		return shown, nil, nil
	}
	badges := inertia.Defer(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
		return subNavigationBadges(ctx, items), nil
	})
	if len(listeners) > 0 {
		badges = live(badges, listeners)
	}

	return shown, badges, nil
}

func subNavigationBadges(ctx context.Context, items []subNavigationItem) map[string]schema.NavigationBadge {
	badges := map[string]schema.NavigationBadge{}
	for _, item := range items {
		if item.badge == nil {
			continue
		}
		if badge := shownBadge(ctx, item.badge); badge != nil {
			badges[item.item.URL] = *badge
		}
	}

	return badges
}

func (p *panel) clusterRoutes(route *routing.Router) {
	for _, c := range p.clusters() {
		route.Get("/"+c.slug, func(r *web.Request) *web.Response {
			items, err := p.subNavigation(r, c, p.base(r), "")
			if err != nil {
				return web.Fail(err)
			}
			if len(items) == 0 {
				return web.Fail(web.Errorf(http.StatusForbidden, "Forbidden"))
			}
			return web.Redirect(items[0].item.URL)
		}).Name(c.slug)
	}
}

func (p *panel) clusterTarget(c *Cluster, base string) navigationTarget {
	return navigationTarget{value: c, name: "the " + c.slug + " cluster", group: c.group, own: true, entry: func(ctx context.Context) (navigationEntry, bool, error) {
		items, err := p.subNavigation(ctx, c, base, "")
		if err != nil || len(items) == 0 {
			return navigationEntry{}, false, err
		}
		url := base + "/" + c.slug

		return navigationEntry{group: c.group, target: c, item: schema.NavigationItem{
			Label:         c.navigationLabel(ctx),
			URL:           url,
			ActivePattern: url + "*",
			Icon:          c.icon,
			Sort:          c.sort,
			IsCluster:     new(true),
		}}, true, nil
	}}
}

func (p *panel) clusterProblems() []error {
	var problems []error
	clusters := p.clusters()
	for i, c := range clusters {
		if c.navigationLabel(context.Background()) == "" {
			problems = append(problems, c.site.At(fmt.Errorf("halogen: the %s panel's cluster at %q has an empty label: give NewCluster a title", p.id, c.slug)))
		}
		if !names.IsKebab(c.slug) {
			problems = append(problems, c.site.At(fmt.Errorf("halogen: the %s panel's cluster %q has the slug %q, which isn't in kebab case: set one with Slug, such as %q", p.id, c.title, c.slug, names.Kebab(c.slug))))
		}
		if other := slices.IndexFunc(clusters[:i], func(o *Cluster) bool { return o.slug == c.slug }); other >= 0 {
			problems = append(problems, c.site.At(fmt.Errorf("halogen: the %s panel's clusters %q and %q share the slug %q: give one another", p.id, clusters[other].title, c.title, c.slug)))
		}
	}
	for _, resource := range p.resources {
		c := clusterOf(resource)
		if c == nil {
			continue
		}
		if resource.isNested() {
			problems = append(problems, resource.site.At(fmt.Errorf("halogen: the %s panel's %s resource is nested under a parent's records and joins the cluster %q: its pages live under its parent record, so let its parent join the cluster instead", p.id, resource.Labels().Slug, c.title)))
		}
	}
	for _, member := range p.clusterMembers() {
		c := clusterOf(member)
		if c == nil {
			continue
		}
		var name string
		var place pagePlacement
		switch member := member.(type) {
		case *resource:
			name = "the " + member.Labels().Slug + " resource"
			place = pagePlacement{site: member.site, group: member.navigation.group, active: member.navigation.active}
			if parent := member.navigation.parent; parent != nil {
				place.parent = parent
			}
		case navigationPage:
			name, place = member.sidebarPlace()
		}
		if place.parent != nil {
			problems = append(problems, place.site.At(fmt.Errorf("halogen: %s joins the %s panel's cluster %q, whose sub-navigation doesn't nest: drop its parent, %s", name, p.id, c.title, targetName(place.parent))))
		}
		if place.active != "" {
			problems = append(problems, place.site.At(fmt.Errorf("halogen: %s joins the %s panel's cluster %q, whose sub-navigation keeps its items' icons: drop its NavigationActiveIcon", name, p.id, c.title)))
		}
		if group := place.group; group.English() != "" {
			problems = append(problems, fmt.Errorf("halogen: %s joins the %s panel's cluster %q and the navigation group %q: a member of a cluster shows in the cluster's sub-navigation, and the cluster's item takes the group, so give the group to the cluster instead", name, p.id, c.title, group.English()))
		}
	}

	return problems
}

// Cluster places the dashboard under a cluster's prefix and navigation.
func (d *Dashboard[U, F]) Cluster(c *Cluster) *Dashboard[U, F] {
	d.engine.in = c
	return d
}

func (d *dashboard) cluster() *Cluster { return d.in }

func (d *dashboard) renderDashboard(r *web.Request, p *panel, page pages.Dashboard, widgets inertia.Props) *web.Response {
	if d.in != nil {
		var err error
		if page.SubNavigation, page.SubNavigationBadges, err = p.clusterProps(r, d.in, d.in.path(d.slug)); err != nil {
			return web.Fail(err)
		}
		page.Breadcrumbs = []schema.Breadcrumb{d.in.crumb(r, p.base(r)), {Title: message(r, d.title, d.titleKey)}}
	}
	page.IconNodes = icons.Prop(page.Dashboard, page.ActionStates, page.SubNavigation)
	return pages.Render(page, widgets)
}
