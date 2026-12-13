package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// NavigationPlace is where a panel's sidebar shows a resource's item: in the
// group labeled Group, under the item of Parent, or nowhere.
type NavigationPlace struct {
	Group   string
	Parent  AnyResource
	Without bool
}

// ResourceNavigationPlace is a resource that places its item in the sidebar,
// which a resource without leads the sidebar, outside any group.
type ResourceNavigationPlace interface {
	NavigationPlace() NavigationPlace
}

// ResourceNavigationBadge is a resource whose item shows a badge, such as
// a count, which the page loads after it shows.
type ResourceNavigationBadge interface {
	HasNavigationBadge() bool
	// NavigationBadge returns the badge for the user on ctx, or nil when
	// it shows none.
	NavigationBadge(ctx context.Context) (*schema.NavigationBadge, error)
}

// resourceNavigation is where a resource's item shows in the sidebar and
// what it shows beside its label.
type resourceNavigation struct {
	icon   schema.Icon
	active schema.Icon
	group  string
	sort   *int64
	parent AnyResource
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
// label, words or a catalog's label, which the panel's NavigationGroups
// declares.
func (r *Resource[M, U]) NavigationGroup[T i18n.Words](label T) *Resource[M, U] {
	r.navigation.group, _ = wordsOf(label)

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
func (r *Resource[M, U]) NavigationParentItem(parent AnyResource) *Resource[M, U] {
	r.navigation.parent = parent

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

// NavigationItem returns the resource's item in the navigation of the panel
// whose resources are under base, such as /admin, in the locale of ctx.
func (r *Resource[M, U]) NavigationItem(ctx context.Context, base string) schema.NavigationItem {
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

// NavigationPlace returns where the sidebar shows the resource's item.
func (r *Resource[M, U]) NavigationPlace() NavigationPlace {
	return NavigationPlace{Group: r.navigation.group, Parent: r.navigation.parent, Without: r.navigation.hidden}
}

// HasNavigationBadge reports whether the resource's item shows a badge.
func (r *Resource[M, U]) HasNavigationBadge() bool {
	return r.badge != nil
}

// NavigationBadge returns the badge of the resource's item for the user on
// ctx, or nil.
func (r *Resource[M, U]) NavigationBadge(ctx context.Context) (*schema.NavigationBadge, error) {
	if r.badge == nil {
		return nil, nil
	}

	return r.badge(ctx, auth.User[U](ctx))
}
