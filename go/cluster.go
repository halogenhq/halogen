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
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// Cluster gathers resources and pages under one item of the sidebar, at
// {panel}/{slug}, which leads to the first member that the user may open.
// Each member's page shows the cluster's members in a sub-navigation and
// starts its breadcrumbs with the cluster's:
//
//	website := halogen.NewCluster("Website").NavigationIcon("globe")
//	halogen.NewPage[Settings, models.User]("Settings", policies.ViewSettings).Cluster(website)
//
// A member's path is the cluster's slug, then its own, as website/settings.
type Cluster struct {
	title      string
	slug       string
	label      string
	breadcrumb string
	// The catalog's labels of the title, the label and the breadcrumb,
	// which a request reads in its locale.
	titleKey, labelKey, breadcrumbKey *i18n.Label
	icon                              schema.Icon
	group                             string
	sort                              *int64
}

// NewCluster returns the cluster titled title, words or a catalog's label,
// which reads in the request's locale, at the slug that the naming rule
// gives the title's words.
func NewCluster[T i18n.Words](title T) *Cluster {
	c := &Cluster{}
	c.title, c.titleKey = wordsOf(title)
	c.slug = names.Kebab(c.title)

	return c
}

// Slug serves the cluster and its members under slug, in place of its
// title's.
func (c *Cluster) Slug(slug string) *Cluster {
	c.slug = slug

	return c
}

// NavigationLabel sets the text of the cluster's item in the sidebar, in
// place of its title: words, or a catalog's label.
func (c *Cluster) NavigationLabel[T i18n.Words](label T) *Cluster {
	c.label, c.labelKey = wordsOf(label)

	return c
}

// NavigationIcon sets the icon of the cluster's item in the sidebar.
func (c *Cluster) NavigationIcon(icon schema.Icon) *Cluster {
	c.icon = icon

	return c
}

// NavigationGroup puts the cluster's item in the sidebar's group labeled
// label: words, or a catalog's label.
func (c *Cluster) NavigationGroup[T i18n.Words](label T) *Cluster {
	c.group, _ = wordsOf(label)

	return c
}

// GroupLabel returns the label of the sidebar group that holds the
// cluster's item, empty for none, as a plugin that files its own items
// beside the cluster reads it.
func (c *Cluster) GroupLabel() string {
	return c.group
}

// NavigationSort orders the cluster's item in its group: the items with a
// sort come first, lowest first.
func (c *Cluster) NavigationSort(sort int) *Cluster {
	c.sort = new(int64(sort))

	return c
}

// Breadcrumb sets the breadcrumb that its members' pages start with, in
// place of its title: words, or a catalog's label.
func (c *Cluster) Breadcrumb[T i18n.Words](label T) *Cluster {
	c.breadcrumb, c.breadcrumbKey = wordsOf(label)

	return c
}

// navigationLabel returns the text of the cluster's item, in the locale of
// ctx.
func (c *Cluster) navigationLabel(ctx context.Context) string {
	return cmp.Or(message(ctx, c.label, c.labelKey), message(ctx, c.title, c.titleKey))
}

// message returns words, or the catalog's label's message in the locale of
// ctx when there is one.
func message(ctx context.Context, words string, label *i18n.Label) string {
	if label != nil {
		return label.Message(ctx)
	}

	return words
}

// path returns the path of the member at slug: {cluster}/{slug}.
func (c *Cluster) path(slug string) string {
	return c.slug + "/" + slug
}

// crumb returns the breadcrumb that its members' pages under base start
// with, in the locale of ctx, which leads to the cluster.
func (c *Cluster) crumb(ctx context.Context, base string) schema.Breadcrumb {
	title := cmp.Or(message(ctx, c.breadcrumb, c.breadcrumbKey), message(ctx, c.title, c.titleKey))

	return schema.Breadcrumb{Title: title, URL: new(base + "/" + c.slug)}
}

// clusterMember is a resource or a page that joins a cluster.
type clusterMember interface {
	cluster() *Cluster
}

// clusterOf returns the cluster that member joins, or nil.
func clusterOf(member any) *Cluster {
	if joined, ok := member.(clusterMember); ok {
		return joined.cluster()
	}

	return nil
}

// clusters returns the clusters that the panel's resources and pages join,
// in the order of their first members.
func (p *Panel[U]) clusters() []*Cluster {
	var clusters []*Cluster
	for _, member := range p.clusterMembers() {
		if c := clusterOf(member); c != nil && !slices.Contains(clusters, c) {
			clusters = append(clusters, c)
		}
	}

	return clusters
}

// clusterMembers returns the panel's resources, then its pages, then its
// custom pages, any of which may join a cluster.
func (p *Panel[U]) clusterMembers() []any {
	members := make([]any, 0, len(p.resources)+len(p.pages)+len(p.customPages))
	for _, resource := range p.resources {
		members = append(members, resource)
	}
	for _, dashboard := range p.dashboards {
		members = append(members, dashboard)
	}
	for _, page := range p.pages {
		members = append(members, page)
	}
	for _, page := range p.customPages {
		members = append(members, page)
	}

	return members
}

// subNavigationItem is a member's item of its cluster's sub-navigation,
// with its sort and its badge.
type subNavigationItem struct {
	item  schema.SubNavigationItem
	sort  *int64
	badge func(ctx context.Context) (*schema.NavigationBadge, error)
	// resource is the resource whose badge the item shows, whose writes
	// reload it in a panel that broadcasts.
	resource AnyResource
}

// subNavigation returns the items of c's sub-navigation that the user on
// ctx may open under base: each resource that they may list and each page
// that they may open, of those with an item in the sidebar, those with a
// sort first, lowest first, then in the panel's order. The item at active
// is the page that shows.
func (p *Panel[U]) subNavigation(ctx context.Context, c *Cluster, base, active string) ([]subNavigationItem, error) {
	var items []subNavigationItem
	for _, member := range p.clusterMembers() {
		if clusterOf(member) != c {
			continue
		}
		var entry navigationEntry
		var badged AnyResource
		var ok bool
		var err error
		switch member := member.(type) {
		case AnyResource:
			if placeOf(member).Without {
				continue
			}
			if ok, err = isAllowed(member.AuthorizeViewAny(ctx)); ok {
				entry.item = member.NavigationItem(ctx, base)
				if counted, has := member.(ResourceNavigationBadge); has && counted.HasNavigationBadge() {
					entry.badge, badged = counted.NavigationBadge, member
				}
			}
		case *RegisteredPage[U]:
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

// clusterProps returns the props of c's member page at path under base: its
// sub-navigation, and its items' badges as the deferred subNavigationBadges
// when one of them has a badge, which the page loads after it shows, and
// which the writes of the resources whose badges it shows reload in a panel
// that broadcasts.
func (p *Panel[U]) clusterProps(r *web.Request, c *Cluster, path string) ([]schema.SubNavigationItem, inertia.Props, error) {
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
	props := inertia.Props{}
	if badged {
		badges := inertia.Defer(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			return subNavigationBadges(ctx, items)
		})
		if len(listeners) > 0 {
			badges = live(badges, listeners)
		}
		props["subNavigationBadges"] = badges
	}

	return shown, props, nil
}

// subNavigationBadges returns the badges of items that show one, by their
// URLs.
func subNavigationBadges(ctx context.Context, items []subNavigationItem) (map[string]schema.NavigationBadge, error) {
	badges := map[string]schema.NavigationBadge{}
	for _, item := range items {
		if item.badge == nil {
			continue
		}
		badge, err := item.badge(ctx)
		if err != nil {
			return nil, err
		}
		if badge != nil {
			badges[item.item.URL] = *badge
		}
	}

	return badges, nil
}

// clusterRoutes registers each cluster's own path, halogen.<panel>.<cluster>,
// which leads to the first member of its sub-navigation, or answers 403 when
// the user may open none.
func (p *Panel[U]) clusterRoutes(route *routing.Router) {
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

// clusterTarget returns c's item in the sidebar under base, which stands for
// its members and shows to the users who may open one of them.
func (p *Panel[U]) clusterTarget(c *Cluster, base string) navigationTarget {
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
		}}, true, nil
	}}
}

// clusterProblems returns what keeps the panel's clusters from booting: two
// clusters at one slug, one with no label, and a nested resource that joins
// one, whose pages live under its parent record.
func (p *Panel[U]) clusterProblems() []error {
	var problems []error
	clusters := p.clusters()
	for i, c := range clusters {
		if c.navigationLabel(context.Background()) == "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's cluster at %q has an empty label: give NewCluster a title", p.id, c.slug))
		}
		if !names.IsKebab(c.slug) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's cluster %q has the slug %q, which isn't in kebab case: set one with Slug, such as %q", p.id, c.title, c.slug, names.Kebab(c.slug)))
		}
		if other := slices.IndexFunc(clusters[:i], func(o *Cluster) bool { return o.slug == c.slug }); other >= 0 {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's clusters %q and %q share the slug %q: give one another", p.id, clusters[other].title, c.title, c.slug))
		}
	}
	for _, resource := range p.resources {
		if c := clusterOf(resource); c != nil && parentOf(resource) != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource is nested under a parent's records and joins the cluster %q: its pages live under its parent record, so let its parent join the cluster instead", p.id, resource.Labels().Slug, c.title))
		}
	}

	return problems
}

// Cluster places the dashboard under a cluster's prefix and navigation.
func (d *Dashboard[U, F]) Cluster(c *Cluster) *Dashboard[U, F] {
	d.in = c
	return d
}

func (d *Dashboard[U, F]) cluster() *Cluster { return d.in }

func (d *Dashboard[U, F]) renderDashboard(r *web.Request, p *Panel[U], page schema.DashboardProps, lazy inertia.Props) *web.Response {
	if d.in != nil {
		items, badges, err := p.clusterProps(r, d.in, d.in.path(d.slug))
		if err != nil {
			return web.Fail(err)
		}
		page.SubNavigation = items
		page.Breadcrumbs = []schema.Breadcrumb{d.in.crumb(r, p.base(r)), {Title: message(r, d.title, d.titleKey)}}
		if lazy == nil {
			lazy = inertia.Props{}
		}
		for name, value := range badges {
			lazy[name] = value
		}
	}
	return render(pageDashboard, page, lazy)
}
