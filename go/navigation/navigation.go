// Package navigation builds what a panel adds to its sidebar and its user
// menu beside its resources: the groups that gather the sidebar's items, its
// own items, such as a link to another site or a resource's item with
// settings of its own, the navigation that a panel builds for each user,
// and the user menu's links and actions.
//
//	panel.NavigationGroups(navigation.NewGroup("Newsroom").Icon("newspaper").Collapsible()).
//		NavigationItems(navigation.NewItem[models.User]("Analytics").URL("https://analytics.example").Group("Administration"))
package navigation

import (
	"cmp"
	"context"
	"errors"
	"iter"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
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

// wordsOf returns words as they read at boot, a catalog's label's message
// in en, with the label that a request reads in its locale.
func wordsOf[T i18n.Words](words T) (string, *i18n.Label) {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message(context.Background()), &label
	}

	return any(words).(string), nil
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
		Collapsible: flag(g.collapsible),
		Collapsed:   flag(g.collapsed),
		Items:       []schema.NavigationItem{},
	}
}

// Item is an item of the sidebar: a link beside the resources' and pages'
// items, or the item of a resource or a page of the panel with settings of
// its own, such as another group or a parent.
type Item[U any] struct {
	label string
	// catalogLabel is the catalog's label that label is the en message of.
	catalogLabel *i18n.Label
	url          string
	urlFunc      func(ctx context.Context, user *U) (string, error)
	target       any
	parent       any
	icon         schema.Icon
	active       schema.Icon
	group        i18n.Label
	sort         *int64
	newTab       bool
	visible      func() auth.Ability[U]
	badge        func(ctx context.Context, user *U) (*schema.NavigationBadge, error)
}

// NewItem returns the item labeled label, which leads nowhere until URL or
// URLFunc sets where: words, or a catalog's label, which reads in the
// request's locale:
//
//	navigation.NewItem[models.User](portal.Label(PortalMeetups))
func NewItem[U any, T i18n.Words](label T) *Item[U] {
	item := &Item[U]{}
	item.label, item.catalogLabel = wordsOf(label)

	return item
}

// NewResourceItem returns the item of resource, a resource that the panel
// registers, which leads to its list: with its navigation label, icon,
// group, sort and badge unless the item sets its own, and shown only to the
// users whom its policy's ViewAny allows. It shows in place of the item that
// the panel adds for the resource, even one that WithoutNavigation leaves
// out.
func NewResourceItem[U any](resource any) *Item[U] {
	return &Item[U]{target: resource}
}

// NewPageItem returns the item of page, a schema page, a custom page or a
// dashboard that the panel registers: with its navigation label, icon, group
// and sort unless the item sets its own, and shown only to the users who may
// open it. A page that WithoutNavigation leaves out has no item to show.
func NewPageItem[U any](page any) *Item[U] {
	return &Item[U]{target: page}
}

// NewClusterItem returns the item of cluster, a *halogen.Cluster that the
// panel's resources or pages join, which leads to the first member that the
// user may open: with the cluster's navigation label, icon, group and sort
// unless the item sets its own, and shown only to the users who may open one
// of its members.
func NewClusterItem[U any](cluster any) *Item[U] {
	return &Item[U]{target: cluster}
}

// URL sets where the item leads, such as another site.
func (i *Item[U]) URL(url string) *Item[U] {
	i.url = url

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
	i.urlFunc = url

	return i
}

// Icon sets the icon beside the item's label.
func (i *Item[U]) Icon(icon schema.Icon) *Item[U] {
	i.icon = icon

	return i
}

// ActiveIcon sets the icon that the item shows while its page is open.
func (i *Item[U]) ActiveIcon(icon schema.Icon) *Item[U] {
	i.active = icon

	return i
}

// Group puts the item in the group labeled label: words, or a catalog's
// label, matched by its key.
func (i *Item[U]) Group[T i18n.Words](label T) *Item[U] {
	i.group = i18n.LabelOf(label)

	return i
}

// ParentItem nests the item under the item of parent, a resource or a page
// that the panel registers, in place of the parent that its resource
// declares with NavigationParentItem: the sidebar shows it below its parent,
// whose children always show. Both items are in the same group, and a child
// has no children of its own. A user who doesn't see the parent sees the
// item in its place.
func (i *Item[U]) ParentItem(parent any) *Item[U] {
	i.parent = parent

	return i
}

// Sort places the item among its group's: the items with a sort come
// first, lowest first.
func (i *Item[U]) Sort(sort int) *Item[U] {
	i.sort = new(int64(sort))

	return i
}

// OpenURLInNewTab opens the item's URL in a new tab.
func (i *Item[U]) OpenURLInNewTab() *Item[U] {
	i.newTab = true

	return i
}

// VisibleFor shows the item to the users whom the ability allows.
func (i *Item[U]) VisibleFor(ability func() auth.Ability[U]) *Item[U] {
	i.visible = ability

	return i
}

// BadgeFunc shows the badge that badge returns for the user beside the
// item's label, such as a count, or none when it returns nil. The page
// loads the badges after it shows.
func (i *Item[U]) BadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Item[U] {
	i.badge = badge

	return i
}

// Problem returns what keeps the item from showing, or nil.
func (i *Item[U]) Problem() error {
	if i.target != nil {
		if i.url != "" || i.urlFunc != nil {
			return errors.New("a resource's or a page's navigation item leads to its page: remove its URL and URLFunc")
		}

		return nil
	}
	if i.label == "" {
		return errors.New("a navigation item has no label: name it in NewItem")
	}
	if i.url == "" && i.urlFunc == nil {
		return errors.New("the " + i.label + " navigation item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// Label returns the item's label, empty for a resource's or a page's.
func (i *Item[U]) Label() string {
	return i.label
}

// Target returns the resource or the page that the item stands for, or nil.
func (i *Item[U]) Target() any {
	return i.target
}

// Parent returns the resource or the page whose item the item nests under,
// or nil.
func (i *Item[U]) Parent() any {
	return i.parent
}

// GroupLabel returns the label of the item's own group, whose key is empty
// for none.
func (i *Item[U]) GroupLabel() i18n.Label {
	return i.group
}

// IsVisible reports whether the item's VisibleFor allows the user on ctx.
func (i *Item[U]) IsVisible(ctx context.Context) (bool, error) {
	return allows(ctx, i.visible)
}

// Overlay returns target, the item of the resource or the page that the
// item stands for, in group, with the item's own group, icon, active icon,
// sort and new tab in place of the target's.
func (i *Item[U]) Overlay(target schema.NavigationItem, group i18n.Label) (schema.NavigationItem, i18n.Label) {
	if i.icon != "" {
		target.Icon = i.icon
	}
	if i.active != "" {
		target.ActiveIcon = i.active
	}
	if i.sort != nil {
		target.Sort = i.sort
	}
	target.OpenURLInNewTab = flag(i.newTab)
	if i.group.Key() != "" {
		group = i.group
	}

	return target, group
}

// Resolve returns the item and the label of its group for the user on ctx,
// and false when its VisibleFor hides it from them.
func (i *Item[U]) Resolve(ctx context.Context) (schema.NavigationItem, i18n.Label, bool, error) {
	visible, err := allows(ctx, i.visible)
	if err != nil || !visible {
		return schema.NavigationItem{}, i18n.Label{}, false, err
	}
	url, err := leadsTo(ctx, i.url, i.urlFunc)
	if err != nil {
		return schema.NavigationItem{}, i18n.Label{}, false, err
	}

	label := i.label
	if i.catalogLabel != nil {
		label = i.catalogLabel.Message(ctx)
	}

	return schema.NavigationItem{
		Label: label,
		URL:   url,
		// Exact, since a URL such as / would otherwise be the prefix of
		// every page.
		ActivePattern:   url,
		Icon:            i.icon,
		ActiveIcon:      i.active,
		Sort:            i.sort,
		OpenURLInNewTab: flag(i.newTab),
	}, i.group, true, nil
}

// HasBadge reports whether the item shows a badge.
func (i *Item[U]) HasBadge() bool {
	return i.badge != nil
}

// Badge returns the item's badge for user, or nil when it has none, which
// the panel asks for only of an item that the user sees.
func (i *Item[U]) Badge(ctx context.Context, user *U) (*schema.NavigationBadge, error) {
	if i.badge == nil {
		return nil, nil
	}

	return i.badge(ctx, user)
}

// Builder is the navigation that a panel's NavigationFunc builds for a
// user: the items without a group, then the groups, each with its items, in
// the order that the builder adds them.
type Builder[U any] struct {
	groups []*Group
	items  []grouped[U]
}

// grouped is an item of a Builder in the group labeled group.
type grouped[U any] struct {
	group i18n.Label
	item  *Item[U]
}

// NewBuilder returns a navigation without items.
func NewBuilder[U any]() *Builder[U] {
	return &Builder[U]{}
}

// Items adds items without a group, which lead the navigation. An item's own
// Group is set aside.
func (b *Builder[U]) Items(items ...*Item[U]) *Builder[U] {
	for _, item := range items {
		b.items = append(b.items, grouped[U]{item: item})
	}

	return b
}

// Group adds group, with its label, icon and folding, and its items, in
// place of their own Group. A group added twice keeps its first place and
// settings, takes from the second those that the first leaves unset, and
// takes the items of both.
func (b *Builder[U]) Group(group *Group, items ...*Item[U]) *Builder[U] {
	index := slices.IndexFunc(b.groups, func(known *Group) bool { return known.label.Key() == group.label.Key() })
	if index < 0 {
		// A copy, since a host may add one group to the builders of many
		// requests.
		added := *group
		b.groups = append(b.groups, &added)
	} else {
		known := b.groups[index]
		known.icon = cmp.Or(known.icon, group.icon)
		known.collapsible = known.collapsible || group.collapsible
		known.collapsed = known.collapsed || group.collapsed
	}
	for _, item := range items {
		b.items = append(b.items, grouped[U]{group: group.label, item: item})
	}

	return b
}

// Groups returns the groups that the builder adds, in their order.
func (b *Builder[U]) Groups() []*Group {
	return b.groups
}

// All returns each item with the label of its group, whose key is empty for
// none, in the order that the builder adds them.
func (b *Builder[U]) All() iter.Seq2[i18n.Label, *Item[U]] {
	return func(yield func(i18n.Label, *Item[U]) bool) {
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
	label        string
	catalogLabel *i18n.Label
	url          string
	urlFunc      func(ctx context.Context, user *U) (string, error)
	icon         schema.Icon
	color        schema.Color
	newTab       bool
	visible      func() auth.Ability[U]
	action       MenuAction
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
	item.label, item.catalogLabel = wordsOf(label)

	return item
}

// NewActionMenuItem returns the user menu's item that runs action for the
// user, after its modal when it has one. The action's definition labels
// it, and its Authorize, beside the item's VisibleFor, decides who sees
// it:
//
//	navigation.NewActionMenuItem[models.User](action.NewUserMenuAction(ClearMyDrafts{}))
func NewActionMenuItem[U any](action MenuAction) *MenuItem[U] {
	return &MenuItem[U]{action: action}
}

// URL sets where the link leads.
func (m *MenuItem[U]) URL(url string) *MenuItem[U] {
	m.url = url

	return m
}

// URLFunc sets where the link leads for the user, as an item's URLFunc
// does.
func (m *MenuItem[U]) URLFunc(url func(ctx context.Context, user *U) (string, error)) *MenuItem[U] {
	m.urlFunc = url

	return m
}

// Icon sets the icon beside the item's label, in place of its action's.
func (m *MenuItem[U]) Icon(icon schema.Icon) *MenuItem[U] {
	m.icon = icon

	return m
}

// Color sets the item's color, in place of its action's.
func (m *MenuItem[U]) Color(color schema.Color) *MenuItem[U] {
	m.color = color

	return m
}

// OpenURLInNewTab opens the link in a new tab.
func (m *MenuItem[U]) OpenURLInNewTab() *MenuItem[U] {
	m.newTab = true

	return m
}

// VisibleFor shows the item to the users whom the ability allows.
func (m *MenuItem[U]) VisibleFor(ability func() auth.Ability[U]) *MenuItem[U] {
	m.visible = ability

	return m
}

// Action returns the action that the item runs, or nil for a link.
func (m *MenuItem[U]) Action() MenuAction {
	return m.action
}

// Problem returns what keeps the item from showing, or nil.
func (m *MenuItem[U]) Problem() error {
	if m.action != nil {
		if m.url != "" || m.urlFunc != nil {
			return errors.New("a user menu item runs an action and leads to a URL: give it one of them")
		}
		return nil
	}
	if m.label == "" {
		return errors.New("a user menu item has no label: name it in NewMenuItem")
	}
	if m.url == "" && m.urlFunc == nil {
		return errors.New("the " + m.label + " user menu item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// Resolve returns the item for the user on ctx, and false when its
// VisibleFor hides it from them. An action's item holds its own icon and
// color alone, which the panel completes with its action.
func (m *MenuItem[U]) Resolve(ctx context.Context) (schema.MenuItem, bool, error) {
	visible, err := allows(ctx, m.visible)
	if err != nil || !visible {
		return schema.MenuItem{}, false, err
	}
	if m.action != nil {
		return schema.MenuItem{Icon: m.icon, Color: m.color}, true, nil
	}
	url, err := leadsTo(ctx, m.url, m.urlFunc)
	if err != nil {
		return schema.MenuItem{}, false, err
	}

	label := m.label
	if m.catalogLabel != nil {
		label = m.catalogLabel.Message(ctx)
	}

	return schema.MenuItem{Label: label, URL: &url, Icon: m.icon, Color: m.color, OpenURLInNewTab: flag(m.newTab)}, true, nil
}

// leadsTo returns url, or where urlFunc leads the user on ctx, whom a guest
// has no URL of.
func leadsTo[U any](ctx context.Context, url string, urlFunc func(context.Context, *U) (string, error)) (string, error) {
	if urlFunc == nil {
		return url, nil
	}
	user := auth.User[U](ctx)
	if user == nil {
		return "", nil
	}

	return urlFunc(ctx, user)
}

// allows reports whether ability, when set, allows the user on ctx.
func allows[U any](ctx context.Context, ability func() auth.Ability[U]) (bool, error) {
	if ability == nil {
		return true, nil
	}
	err := auth.Authorize(ctx, ability())
	var denial *auth.Denial
	if errors.As(err, &denial) {
		return false, nil
	}

	return err == nil, err
}

func flag(on bool) *bool {
	if !on {
		return nil
	}

	return &on
}
