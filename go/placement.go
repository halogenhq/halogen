package halogen

import "halogenhq.dev/halogen/i18n"

// Placement is where a plugin files its resources and pages in the
// application's panel: the application's cluster, or else a sidebar group,
// the plugin's own until the application names another. A plugin keeps one,
// its setters forward the application's choice to it, and its Register hands
// it to each resource and page with their Placement:
//
//	func (p *Plugin[U]) Cluster(c *halogen.Cluster) *Plugin[U] {
//		p.placement.Cluster(c)
//
//		return p
//	}
//
//	func (p *Plugin[U]) Register(panel *halogen.Panel[U]) {
//		panel.Resources(failedJobs[U]().Placement(&p.placement))
//	}
//
// In a cluster, the items go to the cluster's sub-navigation and take no
// group.
type Placement struct {
	cluster *Cluster
	group   *i18n.Label
}

// Cluster files them in the application's cluster c, under its path and in
// its sub-navigation.
func (p *Placement) Cluster(c *Cluster) *Placement {
	p.cluster = c

	return p
}

// NavigationGroup files their items under the sidebar group labeled label
// outside a cluster, words or a catalog's label, matched by its key.
func (p *Placement) NavigationGroup[T i18n.Words](label T) *Placement {
	group := i18n.LabelOf(label)
	p.group = &group

	return p
}

// SidebarGroup returns the sidebar group of an item that the plugin adds
// beside its resources and pages, such as a link: the cluster's own group in
// a cluster, whose sub-navigation holds no such item, or else the
// placement's. A zero Label is no group.
func (p *Placement) SidebarGroup() i18n.Label {
	switch {
	case p.cluster != nil:
		return p.cluster.GroupLabel()
	case p.group != nil:
		return *p.group
	default:
		return i18n.Label{}
	}
}

// Placement files the resource where placement says, in a cluster or else
// under a sidebar group.
func (r *Resource[M, U]) Placement(placement *Placement) *Resource[M, U] {
	switch {
	case placement.cluster != nil:
		r.Cluster(placement.cluster)
	case placement.group != nil:
		r.NavigationGroup(*placement.group)
	}

	return r
}

// Placement files the resource where placement says, as
// [Resource.Placement] does.
func (s *StoreResource[R, U]) Placement(placement *Placement) *StoreResource[R, U] {
	s.resource.Placement(placement)

	return s
}

// Placement files the page where placement says, in a cluster or else
// under a sidebar group.
func (c *CustomPage[U]) Placement(placement *Placement) *CustomPage[U] {
	switch {
	case placement.cluster != nil:
		c.Cluster(placement.cluster)
	case placement.group != nil:
		c.NavigationGroup(*placement.group)
	}

	return c
}

// Placement files the page where placement says, in a cluster or else
// under a sidebar group.
func (pg *Page[D, U]) Placement(placement *Placement) *Page[D, U] {
	switch {
	case placement.cluster != nil:
		pg.Cluster(placement.cluster)
	case placement.group != nil:
		pg.NavigationGroup(*placement.group)
	}

	return pg
}
