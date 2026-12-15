package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// navigationPlacement is where a panel's sidebar shows a resource's item: in
// the group labeled Group, under the item of Parent, or nowhere.
type navigationPlacement struct {
	Group   i18n.Label
	Parent  anyResource
	Without bool
}

// resourceNavigation is where a resource's item shows in the sidebar and
// what it shows beside its label.
type resourceNavigation struct {
	icon   schema.Icon
	active schema.Icon
	group  i18n.Label
	sort   *int64
	parent anyResource
	hidden bool
}

// NavigationIcon sets the icon of the resource's item in the sidebar.
func (r *Resource[M, U]) NavigationIcon(icon schema.Icon) *Resource[M, U] {
	r.navigation.icon = icon

	return r
}

// NavigationActiveIcon sets the icon of the resource's item in place of its
// NavigationIcon while its pages are open, such as a filled shape of the
// same picture.
func (r *Resource[M, U]) NavigationActiveIcon(icon schema.Icon) *Resource[M, U] {
	r.navigation.active = icon

	return r
}

// NavigationGroup puts the resource's item in the sidebar's group labeled
// label, words or a catalog's label, matched by its key, which the panel's
// NavigationGroups declares.
func (r *Resource[M, U]) NavigationGroup[T i18n.Words](label T) *Resource[M, U] {
	r.navigation.group = i18n.LabelOf(label)

	return r
}

// NavigationSort places the resource's item among its group's: the items
// with a sort come first, lowest first.
func (r *Resource[M, U]) NavigationSort(sort int) *Resource[M, U] {
	r.navigation.sort = new(int64(sort))

	return r
}

// NavigationParentItem shows the resource's item under the item of parent,
// another resource of the panel in the same group.
func (r *Resource[M, U]) NavigationParentItem(parent PanelResource[U]) *Resource[M, U] {
	r.navigation.parent = parent.panelResource()

	return r
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the resource's item, such as a count, or none when it returns nil. The
// page loads the badges after it shows.
func (r *Resource[M, U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Resource[M, U] {
	r.badge = badge

	return r
}

// WithoutNavigation leaves the resource's item out of the sidebar, while its
// pages stay open to the users whom its policy allows.
func (r *Resource[M, U]) WithoutNavigation() *Resource[M, U] {
	r.navigation.hidden = true

	return r
}

// navigationItem returns the resource's item in the navigation of the panel
// whose resources are under base, such as /admin, in the locale of ctx.
func (r *Resource[M, U]) navigationItem(ctx context.Context, base string) schema.NavigationItem {
	url := base + "/" + r.labels.Slug

	return schema.NavigationItem{
		Label:         r.labels.In(ctx).NavigationLabel,
		URL:           url,
		ActivePattern: url + "*",
		Icon:          r.navigation.icon,
		ActiveIcon:    r.navigation.active,
		Sort:          r.navigation.sort,
	}
}

// navigationPlace returns where the sidebar shows the resource's item.
func (r *Resource[M, U]) navigationPlace() navigationPlacement {
	return navigationPlacement{Group: r.navigation.group, Parent: r.navigation.parent, Without: r.navigation.hidden}
}

// hasNavigationBadge reports whether the resource's item shows a badge.
func (r *Resource[M, U]) hasNavigationBadge() bool {
	return r.badge != nil
}

// navigationBadge returns the badge of the resource's item for the user on
// ctx, or nil.
func (r *Resource[M, U]) navigationBadge(ctx context.Context) (*schema.NavigationBadge, error) {
	if r.badge == nil {
		return nil, nil
	}

	return r.badge(ctx, auth.User[U](ctx))
}
