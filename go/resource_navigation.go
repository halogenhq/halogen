package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

type navigationPlacement struct {
	Group   i18n.Label
	Parent  *resource
	Without bool
}

type resourceNavigation struct {
	icon   schema.Icon
	active schema.Icon
	group  i18n.Label
	sort   *int64
	parent *resource
	hidden bool
}

// NavigationIcon sets the icon of the resource's item in the sidebar.
func (r *Resource[M, U]) NavigationIcon(icon schema.Icon) *Resource[M, U] {
	r.engine.navigation.icon = icon

	return r
}

// NavigationActiveIcon sets the icon of the resource's item in place of its
// NavigationIcon while its pages are open, such as a filled shape of the
// same picture.
func (r *Resource[M, U]) NavigationActiveIcon(icon schema.Icon) *Resource[M, U] {
	r.engine.navigation.active = icon

	return r
}

// NavigationGroup puts the resource's item in the sidebar's group labeled
// label, words or a catalog's label, matched by its key, which the panel's
// NavigationGroups declares.
func (r *Resource[M, U]) NavigationGroup[T i18n.Words](label T) *Resource[M, U] {
	r.engine.navigation.group = i18n.LabelOf(label)

	return r
}

// NavigationSort places the resource's item among its group's: the items
// with a sort come first, lowest first.
func (r *Resource[M, U]) NavigationSort(sort int) *Resource[M, U] {
	r.engine.navigation.sort = new(int64(sort))

	return r
}

// NavigationParentItem shows the resource's item under the item of parent,
// another resource of the panel in the same group.
func (r *Resource[M, U]) NavigationParentItem(parent PanelResource[U]) *Resource[M, U] {
	r.engine.navigation.parent = parent.panelResource(nil)

	return r
}

// NavigationBadgeFunc shows the badge that badge returns for the user beside
// the resource's item, such as a count, or none when it returns nil. The
// page loads the badges after it shows.
func (r *Resource[M, U]) NavigationBadgeFunc(badge func(ctx context.Context, user *U) (*schema.NavigationBadge, error)) *Resource[M, U] {
	r.engine.badge = nil
	if badge != nil {
		r.engine.badge = func(ctx context.Context) (*schema.NavigationBadge, error) { return badge(ctx, auth.User[U](ctx)) }
	}

	return r
}

// WithoutNavigation leaves the resource's item out of the sidebar, while its
// pages stay open to the users whom its policy allows.
func (r *Resource[M, U]) WithoutNavigation() *Resource[M, U] {
	r.engine.navigation.hidden = true

	return r
}

func (r *resource) navigationItem(ctx context.Context, base string) schema.NavigationItem {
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

func (r *resource) navigationPlace() navigationPlacement {
	return navigationPlacement{Group: r.navigation.group, Parent: r.navigation.parent, Without: r.navigation.hidden}
}

func (r *resource) hasNavigationBadge() bool {
	return r.badge != nil
}

func (r *resource) navigationBadge(ctx context.Context) (*schema.NavigationBadge, error) {
	if r.badge == nil {
		return nil, nil
	}

	return r.badge(ctx)
}
