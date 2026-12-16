// Package navigation builds what a panel adds to its sidebar and its user
// menu beside its resources: the groups that gather the sidebar's items, its
// own items, such as a link to another site or a resource's item with
// settings of its own, the navigation that a panel builds for each user,
// and the user menu's links and actions.
package navigation

import (
	"cmp"
	"context"
	"iter"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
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
type Item[U any] struct {
	bound bind.NavigationItem
}

// NewItem returns the item labeled label, which leads nowhere until URL or
// URLFunc sets where: words, or a catalog's label, which reads in the
// request's locale:
//
//	navigation.NewItem[models.User](portal.Label(PortalMeetups))
func NewItem[U any, T i18n.Words](label T) *Item[U] {
	item := &Item[U]{}
	item.bound.Label, item.bound.CatalogLabel = i18n.WordsOf(label)

	return item
}

// NewResourceItem returns the item of resource, a resource that the panel
// registers, which leads to its list: with its navigation label, icon,
// group, sort and badge unless the item sets its own, and shown only to the
// users whom its policy's ViewAny allows. It shows in place of the item that
// the panel adds for the resource, even one that WithoutNavigation leaves
// out.
func NewResourceItem[U any](resource any) *Item[U] {
	return &Item[U]{bound: bind.NavigationItem{Target: resource}}
}

// NewPageItem returns the item of page, a schema page, a custom page or a
// dashboard that the panel registers: with its navigation label, icon, group
// and sort unless the item sets its own, and shown only to the users who may
// open it. A page that WithoutNavigation leaves out has no item to show.
func NewPageItem[U any](page any) *Item[U] {
	return &Item[U]{bound: bind.NavigationItem{Target: page}}
}

// NewClusterItem returns the item of cluster, a *halogen.Cluster that the
// panel's resources or pages join, which leads to the first member that the
// user may open: with the cluster's navigation label, icon, group and sort
// unless the item sets its own, and shown only to the users who may open one
// of its members.
func NewClusterItem[U any](cluster any) *Item[U] {
	return &Item[U]{bound: bind.NavigationItem{Target: cluster}}
}

// URL sets where the item leads, such as another site.
func (i *Item[U]) URL(url string) *Item[U] {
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
func (i *Item[U]) URLFunc(url func(ctx context.Context, user *U) (string, error)) *Item[U] {
	i.bound.URLFunc = func(ctx context.Context) (string, error) { return url(ctx, auth.User[U](ctx)) }

	return i
}

// Icon sets the icon beside the item's label.
func (i *Item[U]) Icon(icon schema.Icon) *Item[U] {
	i.bound.Icon = icon

	return i
}

// ActiveIcon sets the icon that the item shows while its page is open.
func (i *Item[U]) ActiveIcon(icon schema.Icon) *Item[U] {
	i.bound.ActiveIcon = icon

	return i
}

// Group puts the item in the group labeled label: words, or a catalog's
// label, matched by its key.
func (i *Item[U]) Group[T i18n.Words](label T) *Item[U] {
	i.bound.Group = i18n.LabelOf(label)

	return i
}

// ParentItem nests the item under the item of parent, a resource or a page
// that the panel registers, in place of the parent that its resource
// declares with NavigationParentItem: the sidebar shows it below its parent,
// whose children always show. Both items are in the same group, and a child
// has no children of its own. A user who doesn't see the parent sees the
// item in its place.
func (i *Item[U]) ParentItem(parent any) *Item[U] {
	i.bound.Parent = parent

	return i
}

// Sort places the item among its group's: the items with a sort come
// first, lowest first.
func (i *Item[U]) Sort(sort int) *Item[U] {
	i.bound.Sort = new(int64(sort))

	return i
}

// OpenURLInNewTab opens the item's URL in a new tab.
func (i *Item[U]) OpenURLInNewTab() *Item[U] {
	i.bound.NewTab = true

	return i
}

// VisibleFor shows the item to the users whom the ability allows.
func (i *Item[U]) VisibleFor(ability func() auth.Ability[U]) *Item[U] {
	i.bound.Visible = users.CheckOf(ability)

	return i
}

// BadgeFunc shows the badge that badge returns for the user beside the
// item's label, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (i *Item[U]) BadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Item[U] {
	i.bound.Badge = func(ctx context.Context) (*schema.NavigationBadge, error) { return badge(ctx, auth.User[U](ctx)) }

	return i
}

// BindItem returns the item as the panel reads it.
func (i *Item[U]) BindItem() *bind.NavigationItem {
	return &i.bound
}

// Builder is the navigation that a panel's NavigationFunc builds for a
// user: the items without a group, then the groups, each with its items, in
// the order that the builder adds them.
type Builder[U any] struct {
	groups []*Group
	items  []grouped
}

type grouped struct {
	group i18n.Label
	item  *bind.NavigationItem
}

// NewBuilder returns a navigation without items.
func NewBuilder[U any]() *Builder[U] {
	return &Builder[U]{}
}

// Items adds items without a group, which lead the navigation. An item's own
// Group is set aside.
func (b *Builder[U]) Items(items ...*Item[U]) *Builder[U] {
	for _, item := range items {
		b.items = append(b.items, grouped{item: item.BindItem()})
	}

	return b
}

// Group adds group, with its label, icon and folding, and its items, in
// place of their own Group. A group added twice keeps its first place and
// settings, takes from the second those that the first leaves unset, and
// takes the items of both.
func (b *Builder[U]) Group(group *Group, items ...*Item[U]) *Builder[U] {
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
		b.items = append(b.items, grouped{group: group.label, item: item.BindItem()})
	}

	return b
}

// Groups returns the groups that the builder adds, in their order.
func (b *Builder[U]) Groups() []*Group {
	return b.groups
}

// BindItems returns each item with the label of its group, whose key is empty
// for none, in the order that the builder adds them.
func (b *Builder[U]) BindItems() iter.Seq2[i18n.Label, *bind.NavigationItem] {
	return func(yield func(i18n.Label, *bind.NavigationItem) bool) {
		for _, entry := range b.items {
			if !yield(entry.group, entry.item) {
				return
			}
		}
	}
}

// MenuItem is an item of the user menu: a link, or an action that runs
// for the user.
type MenuItem[U any] struct {
	bound bind.MenuItem
}

// MenuAction is an action of the user menu, as action.NewUserMenuAction
// returns it.
type MenuAction interface {
	BindMenuAction(target bind.ActionTarget) (*bind.Action, error)
}

// NewMenuItem returns the user menu's link labeled label, words or a
// catalog's label, which leads nowhere until URL or URLFunc sets where.
func NewMenuItem[U any, T i18n.Words](label T) *MenuItem[U] {
	item := &MenuItem[U]{}
	item.bound.Label, item.bound.CatalogLabel = i18n.WordsOf(label)

	return item
}

// NewActionMenuItem returns the user menu's item that runs action for the
// user, after its modal when it has one. The action's definition labels
// it, and its Authorize, beside the item's VisibleFor, decides who sees
// it:
//
//	navigation.NewActionMenuItem[models.User](action.NewUserMenuAction(ClearMyDrafts{}))
func NewActionMenuItem[U any](action MenuAction) *MenuItem[U] {
	return &MenuItem[U]{bound: bind.MenuItem{Action: action}}
}

// URL sets where the link leads.
func (m *MenuItem[U]) URL(url string) *MenuItem[U] {
	m.bound.URL = url

	return m
}

// URLFunc sets where the link leads for the user, as an item's URLFunc
// does.
func (m *MenuItem[U]) URLFunc(url func(ctx context.Context, user *U) (string, error)) *MenuItem[U] {
	m.bound.URLFunc = func(ctx context.Context) (string, error) { return url(ctx, auth.User[U](ctx)) }

	return m
}

// Icon sets the icon beside the item's label, in place of its action's.
func (m *MenuItem[U]) Icon(icon schema.Icon) *MenuItem[U] {
	m.bound.Icon = icon

	return m
}

// Color sets the item's color, in place of its action's.
func (m *MenuItem[U]) Color(color schema.Color) *MenuItem[U] {
	m.bound.Color = color

	return m
}

// OpenURLInNewTab opens the link in a new tab.
func (m *MenuItem[U]) OpenURLInNewTab() *MenuItem[U] {
	m.bound.NewTab = true

	return m
}

// VisibleFor shows the item to the users whom the ability allows.
func (m *MenuItem[U]) VisibleFor(ability func() auth.Ability[U]) *MenuItem[U] {
	m.bound.Visible = users.CheckOf(ability)

	return m
}

// BindMenuItem returns the item as the panel reads it.
func (m *MenuItem[U]) BindMenuItem() *bind.MenuItem {
	return &m.bound
}
