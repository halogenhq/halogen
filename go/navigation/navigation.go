// Package navigation builds what a panel adds to its sidebar and its user
// menu beside its resources: the groups that gather the sidebar's items, its
// own items, such as a link to another site, and the user menu's links.
//
//	panel.NavigationGroups(navigation.NewGroup("Newsroom").Icon("newspaper").Collapsible()).
//		NavigationItems(navigation.NewItem[models.User]("Analytics").URL("https://analytics.example").Group("Administration"))
package navigation

import (
	"context"
	"errors"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/schema"
)

// Group is a group of the sidebar, which items join by its label, and which
// shows in the order that the panel declares its groups.
type Group struct {
	label       string
	icon        schema.Icon
	collapsible bool
	collapsed   bool
}

// NewGroup returns the group labeled label.
func NewGroup(label string) *Group {
	return &Group{label: label}
}

// Icon sets the icon beside the group's label.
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

// Label returns the group's label, which its items name.
func (g *Group) Label() string {
	return g.label
}

// Schema returns the group as the sidebar receives it, with no items yet.
func (g *Group) Schema() schema.NavigationGroup {
	return schema.NavigationGroup{
		Label:       new(g.label),
		Icon:        g.icon,
		Collapsible: flag(g.collapsible),
		Collapsed:   flag(g.collapsed),
		Items:       []schema.NavigationItem{},
	}
}

// Item is an item that the panel adds to its sidebar beside its resources'.
type Item[U any] struct {
	label   string
	url     string
	urlFunc func(base string) string
	icon    schema.Icon
	active  schema.Icon
	group   string
	sort    *int64
	newTab  bool
	visible func() auth.Ability[U]
	badge   func(ctx context.Context, user *U) (*schema.NavigationBadge, error)
}

// NewItem returns the item labeled label, which leads nowhere until URL or
// URLFunc sets where.
func NewItem[U any](label string) *Item[U] {
	return &Item[U]{label: label}
}

// URL sets where the item leads, such as another site.
func (i *Item[U]) URL(url string) *Item[U] {
	i.url = url

	return i
}

// URLFunc sets where the item leads from the panel's path under the
// request's tenant, such as /admin/forge, which build receives:
//
//	item.URLFunc(func(base string) string { return base + "/posts/create" })
func (i *Item[U]) URLFunc(build func(base string) string) *Item[U] {
	i.urlFunc = build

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

// Group puts the item in the group labeled label.
func (i *Item[U]) Group(label string) *Item[U] {
	i.group = label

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
	if i.label == "" {
		return errors.New("a navigation item has no label: name it in NewItem")
	}
	if i.url == "" && i.urlFunc == nil {
		return errors.New("the " + i.label + " navigation item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// Resolve returns the item under base, the panel's path under the request's
// tenant, and the label of its group, for the user on ctx, and false when
// its VisibleFor hides it from them.
func (i *Item[U]) Resolve(ctx context.Context, base string) (schema.NavigationItem, string, bool, error) {
	visible, err := allows(ctx, i.visible)
	if err != nil || !visible {
		return schema.NavigationItem{}, "", false, err
	}
	url := i.urlOf(base)

	return schema.NavigationItem{
		Label: i.label,
		URL:   url,
		// Exact, since a URL such as / would otherwise be the prefix of
		// every page.
		ActivePattern:         url,
		Icon:                  i.icon,
		ActiveIcon:            i.active,
		Sort:                  i.sort,
		ShouldOpenURLInNewTab: flag(i.newTab),
	}, i.group, true, nil
}

// HasBadge reports whether the item shows a badge.
func (i *Item[U]) HasBadge() bool {
	return i.badge != nil
}

// Badge returns the item's URL under base and its badge for user, or nil
// when it shows none to them.
func (i *Item[U]) Badge(ctx context.Context, base string, user *U) (string, *schema.NavigationBadge, error) {
	if i.badge == nil {
		return "", nil, nil
	}
	visible, err := allows(ctx, i.visible)
	if err != nil || !visible {
		return "", nil, err
	}
	badge, err := i.badge(ctx, user)

	return i.urlOf(base), badge, err
}

func (i *Item[U]) urlOf(base string) string {
	if i.urlFunc != nil {
		return i.urlFunc(base)
	}

	return i.url
}

// MenuItem is a link of the user menu.
type MenuItem[U any] struct {
	label   string
	url     string
	urlFunc func(base string) string
	icon    schema.Icon
	color   schema.Color
	newTab  bool
	visible func() auth.Ability[U]
}

// NewMenuItem returns the user menu's link labeled label, which leads
// nowhere until URL or URLFunc sets where.
func NewMenuItem[U any](label string) *MenuItem[U] {
	return &MenuItem[U]{label: label}
}

// URL sets where the link leads.
func (m *MenuItem[U]) URL(url string) *MenuItem[U] {
	m.url = url

	return m
}

// URLFunc sets where the link leads from the panel's path under the
// request's tenant, which build receives.
func (m *MenuItem[U]) URLFunc(build func(base string) string) *MenuItem[U] {
	m.urlFunc = build

	return m
}

// Icon sets the icon beside the link's label.
func (m *MenuItem[U]) Icon(icon schema.Icon) *MenuItem[U] {
	m.icon = icon

	return m
}

// Color sets the link's color.
func (m *MenuItem[U]) Color(color schema.Color) *MenuItem[U] {
	m.color = color

	return m
}

// OpenURLInNewTab opens the link in a new tab.
func (m *MenuItem[U]) OpenURLInNewTab() *MenuItem[U] {
	m.newTab = true

	return m
}

// VisibleFor shows the link to the users whom the ability allows.
func (m *MenuItem[U]) VisibleFor(ability func() auth.Ability[U]) *MenuItem[U] {
	m.visible = ability

	return m
}

// Problem returns what keeps the link from showing, or nil.
func (m *MenuItem[U]) Problem() error {
	if m.label == "" {
		return errors.New("a user menu item has no label: name it in NewMenuItem")
	}
	if m.url == "" && m.urlFunc == nil {
		return errors.New("the " + m.label + " user menu item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// Resolve returns the link under base for the user on ctx, and false when
// its VisibleFor hides it from them.
func (m *MenuItem[U]) Resolve(ctx context.Context, base string) (schema.MenuItem, bool, error) {
	visible, err := allows(ctx, m.visible)
	if err != nil || !visible {
		return schema.MenuItem{}, false, err
	}
	url := m.url
	if m.urlFunc != nil {
		url = m.urlFunc(base)
	}

	return schema.MenuItem{Label: m.label, URL: &url, Icon: m.icon, Color: m.color, ShouldOpenURLInNewTab: flag(m.newTab)}, true, nil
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
