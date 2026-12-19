// Package navigation builds what a panel adds to its sidebar and its user
// menu beside its resources: the groups that gather the sidebar's items, its
// own items, such as a link to another site or a resource's item with
// settings of its own, the navigation that a panel builds for each user,
// and the user menu's links and actions.
package navigation

import (
	"cmp"
	"context"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// Group is a group of the sidebar, which items join by its label's key, a
// catalog's key or the words themselves, and which shows in the order that
// the panel declares its groups.
type Group struct {
	label       i18n.Label
	icon        schema.Icon
	collapsible bool
	collapsed   bool
}

// NewGroup returns the group labeled label: words, or a catalog's label,
// which reads in the request's locale. An item joins it by the same words
// or label:
//
//	navigation.NewGroup(newsroom.Label(DeskNewsroom))
func NewGroup[T i18n.Words](label T) *Group {
	return &Group{label: i18n.LabelOf(label)}
}

// Icon sets the icon that stands for the group in a sidebar collapsed to its
// icons.
func (g *Group) Icon(icon schema.Icon) *Group {
	g.icon = icon

	return g
}

// Collapsible lets the user fold the group away.
func (g *Group) Collapsible() *Group {
	g.collapsible = true

	return g
}

// Collapsed folds the group away until the user opens it, which makes it
// collapsible.
func (g *Group) Collapsed() *Group {
	g.collapsible, g.collapsed = true, true

	return g
}

// Label returns the group's label, whose key its items name.
func (g *Group) Label() i18n.Label {
	return g.label
}

// Schema returns the group as the sidebar receives it in the locale of ctx,
// with no items yet.
func (g *Group) Schema(ctx context.Context) schema.NavigationGroup {
	return schema.NavigationGroup{
		Label:       new(g.label.Message(ctx)),
		Icon:        g.icon,
		Collapsible: optional.Of(g.collapsible),
		Collapsed:   optional.Of(g.collapsed),
		Items:       []schema.NavigationItem{},
	}
}

// Item is an item of the sidebar: a link beside the resources' and pages'
// items, or the item of a resource or a page of the panel with settings of
// its own, such as another group or a parent.
type Item struct {
	itemBinding

	bound bind.NavigationItem
}

// Their own names keep the bindings' and the binders' types out of the
// documentation.
type (
	itemBinding        = bind.NavigationItemBinding
	itemsBinding       = bind.NavigationItemsBinding
	menuItemBinding    = bind.MenuItemBinding
	resourceItemBinder = bind.ResourceItemBinder
	pageItemBinder     = bind.PageItemBinder
	clusterItemBinder  = bind.ClusterItemBinder
	parentItemBinder   = bind.ParentItemBinder
	panelActionBinder  = bind.PanelActionBinder
)

func newItem(bound bind.NavigationItem) *Item {
	item := &Item{bound: bound}
	item.itemBinding = bind.NavigationItemOf(&item.bound)

	return item
}

// NewItem returns the item labeled label, which leads nowhere until URL or
// URLFunc sets where: words, or a catalog's label, which reads in the
// request's locale:
//
//	navigation.NewItem(portal.Label(PortalMeetups))
func NewItem[T i18n.Words](label T) *Item {
	item := newItem(bind.NavigationItem{})
	item.bound.Label, item.bound.CatalogLabel = messages.WordsOf(label)

	return item
}

// Resource is a resource of a panel, a *halogen.Resource or a
// *halogen.StoreResource, as NewResourceItem takes it.
type Resource interface {
	resourceItemBinder
}

// Page is a page of a panel, a *halogen.Page, a *halogen.CustomPage or a
// *halogen.Dashboard, as NewPageItem takes it.
type Page interface {
	pageItemBinder
}

// Cluster is a *halogen.Cluster, as NewClusterItem takes it.
type Cluster interface {
	clusterItemBinder
}

// Parent is a resource or a page of a panel, whose item ParentItem nests
// another under.
type Parent interface {
	parentItemBinder
}

// NewResourceItem returns the item of resource, a resource that the panel
// registers, which leads to its list: with its navigation label, icon,
// group, sort and badge unless the item sets its own, and shown only to the
// users whom its policy's ViewAny allows. It shows in place of the item that
// the panel adds for the resource, even one that WithoutNavigation leaves
// out.
func NewResourceItem(resource Resource) *Item {
	return newItem(bind.NavigationItem{Target: resource.BindResourceItem().Member})
}

// NewPageItem returns the item of page, a schema page, a custom page or a
// dashboard that the panel registers: with its navigation label, icon, group
// and sort unless the item sets its own, and shown only to the users who may
// open it. A page that WithoutNavigation leaves out has no item to show.
func NewPageItem(page Page) *Item {
	return newItem(bind.NavigationItem{Target: page.BindPageItem().Member})
}

// NewClusterItem returns the item of cluster, which the panel's resources or
// pages join, and which leads to the first member that the user may open:
// with the cluster's navigation label, icon, group and sort unless the item
// sets its own, and shown only to the users who may open one of its members.
func NewClusterItem(cluster Cluster) *Item {
	return newItem(bind.NavigationItem{Target: cluster.BindClusterItem().Member})
}

// URL sets where the item leads, such as another site.
func (i *Item) URL(url string) *Item {
	i.bound.URL = url

	return i
}

// URLFunc sets where the item leads for the user, from a typed target such
// as a resource's page under the request's tenant, or from the user, as a
// link to their own records:
//
//	item.URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
//		return posts.CreateURL(ctx)
//	})
func (i *Item) URLFunc[U any](url func(ctx context.Context, user *U) (string, error)) *Item {
	i.bound.Users.Add[U]()
	i.bound.URLFunc = users.ReadOf(url)

	return i
}

// Icon sets the icon beside the item's label.
func (i *Item) Icon(icon schema.Icon) *Item {
	i.bound.Icon = icon

	return i
}

// ActiveIcon sets the icon that the item shows while its page is open.
func (i *Item) ActiveIcon(icon schema.Icon) *Item {
	i.bound.ActiveIcon = icon

	return i
}

// Group puts the item in the group labeled label: words, or a catalog's
// label, matched by its key.
func (i *Item) Group[T i18n.Words](label T) *Item {
	i.bound.Group = i18n.LabelOf(label)

	return i
}

// ParentItem nests the item under the item of parent, a resource or a page
// that the panel registers, in place of the parent that its resource
// declares with NavigationParentItem: the sidebar shows it below its parent,
// whose children always show. Both items are in the same group, and a child
// has no children of its own. A user who doesn't see the parent sees the
// item in its place.
func (i *Item) ParentItem(parent Parent) *Item {
	i.bound.Parent = parent.BindParentItem().Member

	return i
}

// Sort places the item among its group's: the items with a sort come
// first, lowest first.
func (i *Item) Sort(sort int) *Item {
	i.bound.Sort = new(int64(sort))

	return i
}

// OpenURLInNewTab opens the item's URL in a new tab.
func (i *Item) OpenURLInNewTab() *Item {
	i.bound.NewTab = true

	return i
}

// VisibleFor shows the item to the users whom the ability allows.
func (i *Item) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *Item {
	i.bound.Users.Add[U]()
	i.bound.Visible = users.NamedOf(ability)

	return i
}

// BadgeFunc shows the badge that badge returns for the user beside the
// item's label, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (i *Item) BadgeFunc[U any](badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Item {
	i.bound.Users.Add[U]()
	i.bound.Badge = users.ReadOf(badge)

	return i
}

// Builder is the navigation that a panel's NavigationFunc builds for a
// user: the items without a group, then the groups, each with its items, in
// the order that the builder adds them.
type Builder struct {
	itemsBinding

	groups []*Group
	items  []bind.GroupedItem
}

// NewBuilder returns a navigation without items.
func NewBuilder() *Builder {
	b := &Builder{}
	b.itemsBinding = bind.NavigationItemsOf(&b.items)

	return b
}

// Items adds items without a group, which lead the navigation. An item's own
// Group is set aside.
func (b *Builder) Items(items ...*Item) *Builder {
	for _, item := range items {
		b.items = append(b.items, bind.GroupedItem{Item: &item.bound})
	}

	return b
}

// Group adds group, with its label, icon and folding, and its items, in
// place of their own Group. A group added twice keeps its first place and
// settings, takes from the second those that the first leaves unset, and
// takes the items of both.
func (b *Builder) Group(group *Group, items ...*Item) *Builder {
	index := slices.IndexFunc(b.groups, func(known *Group) bool { return known.label.Equal(group.label) })
	if index < 0 {
		// A copy, since a host may add one group to the builders of many
		// requests.
		b.groups = append(b.groups, new(*group))
	} else {
		known := b.groups[index]
		known.icon = cmp.Or(known.icon, group.icon)
		known.collapsible = known.collapsible || group.collapsible
		known.collapsed = known.collapsed || group.collapsed
	}
	for _, item := range items {
		b.items = append(b.items, bind.GroupedItem{Group: group.label, Item: &item.bound})
	}

	return b
}

// Groups returns the groups that the builder adds, in their order.
func (b *Builder) Groups() []*Group {
	return b.groups
}

// MenuItem is an item of the user menu: a link, or an action that runs
// for the user.
type MenuItem struct {
	menuItemBinding

	bound bind.MenuItem
}

// PanelAction is an action of the panel, as action.NewPanelAction returns it.
type PanelAction interface {
	panelActionBinder
}

func newMenuItem(bound bind.MenuItem) *MenuItem {
	item := &MenuItem{bound: bound}
	item.menuItemBinding = bind.MenuItemOf(&item.bound)

	return item
}

// NewMenuItem returns the user menu's link labeled label, words or a
// catalog's label, which leads nowhere until URL or URLFunc sets where.
func NewMenuItem[T i18n.Words](label T) *MenuItem {
	item := newMenuItem(bind.MenuItem{})
	item.bound.Label, item.bound.CatalogLabel = messages.WordsOf(label)

	return item
}

// NewActionMenuItem returns the user menu's item that runs action for the
// user, after its modal when it has one. The action's definition labels
// it, and its Authorize, beside the item's VisibleFor, decides who sees
// it:
//
//	navigation.NewActionMenuItem(action.NewPanelAction(ClearMyDrafts{}))
func NewActionMenuItem(action PanelAction) *MenuItem {
	return newMenuItem(bind.MenuItem{Action: action})
}

// URL sets where the link leads.
func (m *MenuItem) URL(url string) *MenuItem {
	m.bound.URL = url

	return m
}

// URLFunc sets where the link leads for the user, as an item's URLFunc
// does.
func (m *MenuItem) URLFunc[U any](url func(ctx context.Context, user *U) (string, error)) *MenuItem {
	m.bound.Users.Add[U]()
	m.bound.URLFunc = users.ReadOf(url)

	return m
}

// Icon sets the icon beside the item's label, in place of its action's.
func (m *MenuItem) Icon(icon schema.Icon) *MenuItem {
	m.bound.Icon = icon

	return m
}

// Color sets the item's color, in place of its action's.
func (m *MenuItem) Color(color schema.Color) *MenuItem {
	m.bound.Color = color

	return m
}

// OpenURLInNewTab opens the link in a new tab.
func (m *MenuItem) OpenURLInNewTab() *MenuItem {
	m.bound.NewTab = true

	return m
}

// VisibleFor shows the item to the users whom the ability allows.
func (m *MenuItem) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *MenuItem {
	m.bound.Users.Add[U]()
	m.bound.Visible = users.NamedOf(ability)

	return m
}
