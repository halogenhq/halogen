package halogen

import (
	"context"
	"fmt"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// NavigationFunc builds the sidebar for each member, in place of the one
// that the panel builds from its resources, pages, groups and items:
//
//	panel.NavigationFunc(func(user *models.User) *navigation.Builder[models.User] {
//		builder := navigation.NewBuilder[models.User]().Items(navigation.NewResourceItem[models.User](posts))
//		if user.Role == models.RoleAdmin {
//			builder.Group(navigation.NewGroup("Administration"), navigation.NewResourceItem[models.User](staff))
//		}
//		return builder
//	})
//
// An item of a resource or a page still shows only to the users whom its
// policy lets open it, and an item's VisibleFor still applies. An item that
// names a resource or a page that the panel doesn't register fails the
// request that builds it.
func (p *Panel[U]) NavigationFunc(build func(user *U) *navigation.Builder[U]) *Panel[U] {
	p.checks.sets("NavigationFunc")
	p.shell.build = build

	return p
}

// navigationTarget is a resource or a page of the panel, which a navigation
// item may stand for or nest under.
type navigationTarget struct {
	value  any
	name   string
	group  i18n.Label
	parent any
	// own is whether the panel adds the target's item itself, which a
	// resource's WithoutNavigation turns off.
	own bool
	// entry returns the target's own item for the user on ctx, and false
	// when they may not open it.
	entry func(ctx context.Context) (navigationEntry, bool, error)
}

// targets returns the resources and the pages whose items lead under base,
// in the panel's order: the resources, the dashboards, the pages and the
// custom pages, each cluster's in place of its first member's, and no
// nested resource's, which its parent record's pages lead to.
func (s *panelShell[U]) targets(base string, resources []resourceFor[U], pages []PanelPage[U], customPages []*CustomPage[U]) []navigationTarget {
	var targets []navigationTarget
	var clusters []*Cluster
	// clustered adds, in place of a member's item, its cluster's, once.
	clustered := func(member any) bool {
		c := clusterOf(member)
		if c != nil && !slices.Contains(clusters, c) {
			clusters = append(clusters, c)
			targets = append(targets, s.clusterTarget(c, base))
		}
		return c != nil
	}
	for _, resource := range resources {
		if clustered(resource) || resource.isNested() {
			continue
		}
		place := resource.navigationPlace()
		var parent any
		if place.Parent != nil {
			parent = place.Parent
		}
		targets = append(targets, navigationTarget{
			value:  resource,
			name:   "the " + resource.Labels().Slug + " resource",
			group:  place.Group,
			parent: parent,
			own:    !place.Without,
			entry: func(ctx context.Context) (navigationEntry, bool, error) {
				allowed, err := isAllowed(resource.authorizeViewAny(ctx))
				if err != nil || !allowed {
					return navigationEntry{}, false, err
				}
				entry := navigationEntry{group: place.Group, target: resource, parent: parent, item: resource.navigationItem(ctx, base)}
				if resource.hasNavigationBadge() {
					entry.badge = resource.navigationBadge
				}

				return entry, true, nil
			},
		})
	}
	page := func(page navigationPage, badge func(ctx context.Context) (*schema.NavigationBadge, error)) navigationTarget {
		name, group := page.sidebarPlace()

		return navigationTarget{value: page, name: name, group: group, own: true, entry: func(ctx context.Context) (navigationEntry, bool, error) {
			entry, ok, err := page.navigationEntry(ctx, base)
			entry.target, entry.badge = page, badge

			return entry, ok, err
		}}
	}
	for _, dashboard := range s.pages {
		if !clustered(dashboard) {
			targets = append(targets, page(dashboard, nil))
		}
	}
	for _, schemaPage := range pages {
		if clustered(schemaPage) {
			continue
		}
		var badge func(ctx context.Context) (*schema.NavigationBadge, error)
		if badged, ok := schemaPage.(badgedPage); ok {
			badge = badged.navigationBadge()
		}
		targets = append(targets, page(schemaPage, badge))
	}
	for _, customPage := range customPages {
		if clustered(customPage) {
			continue
		}
		var badge func(ctx context.Context) (*schema.NavigationBadge, error)
		if customPage.badge != nil {
			badge = func(ctx context.Context) (*schema.NavigationBadge, error) {
				_, shown, err := customPage.navigationBadge(ctx, base)

				return shown, err
			}
		}
		targets = append(targets, page(customPage, badge))
	}

	return targets
}

// entries returns the sidebar's items that the user on ctx may see, before
// they join their groups and parents, and the groups that they join: those
// that the panel's NavigationFunc builds for a member, or else the panel's
// own, where the items of the resources and the pages come in the panel's
// order, each in place of the item that the panel adds for it, then the
// panel's other items.
func (s *panelShell[U]) entries(ctx context.Context, targets []navigationTarget) ([]navigationEntry, []*navigation.Group, error) {
	var entries []navigationEntry
	add := func(entry navigationEntry, ok bool, err error) error {
		if ok {
			entries = append(entries, entry)
		}

		return err
	}
	if user := auth.User[U](ctx); s.build != nil && user != nil {
		builder := s.build(user)
		if builder == nil {
			return nil, nil, nil
		}
		for group, item := range builder.All() {
			entry, ok, err := s.itemEntry(ctx, targets, item)
			entry.group = group
			if err := add(entry, ok, err); err != nil {
				return nil, nil, err
			}
		}

		return entries, builder.Groups(), nil
	}
	for _, target := range targets {
		var err error
		if own := s.ownItem(target.value); own != nil {
			err = add(s.itemEntry(ctx, targets, own))
		} else if target.own {
			err = add(target.entry(ctx))
		}
		if err != nil {
			return nil, nil, err
		}
	}
	for _, item := range s.items {
		if item.Target() != nil {
			continue
		}
		if err := add(s.itemEntry(ctx, targets, item)); err != nil {
			return nil, nil, err
		}
	}

	return entries, s.groups, nil
}

// itemEntry returns item as the user on ctx sees it, over the item of the
// resource or the page that it stands for, and false when its VisibleFor,
// or the policy of its resource or page, hides it from them.
func (s *panelShell[U]) itemEntry(ctx context.Context, targets []navigationTarget, item *navigation.Item[U]) (navigationEntry, bool, error) {
	if err := item.Problem(); err != nil {
		return navigationEntry{}, false, fmt.Errorf("halogen: %w", err)
	}
	var badge func(ctx context.Context) (*schema.NavigationBadge, error)
	if item.HasBadge() {
		badge = func(ctx context.Context) (*schema.NavigationBadge, error) { return item.Badge(ctx, auth.User[U](ctx)) }
	}
	if item.Target() == nil {
		shown, group, ok, err := item.Resolve(ctx)

		return navigationEntry{group: group, parent: targetOf[U](item.Parent()), item: shown, badge: badge}, ok, err
	}
	target := targetOf[U](item.Target())
	index := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, target) })
	if index < 0 {
		return navigationEntry{}, false, fmt.Errorf("halogen: a navigation item names %s, which the panel doesn't register: add it to the panel", targetName(target))
	}
	visible, err := item.IsVisible(ctx)
	if err != nil || !visible {
		return navigationEntry{}, false, err
	}
	entry, ok, err := targets[index].entry(ctx)
	if err != nil || !ok {
		return navigationEntry{}, false, err
	}
	entry.item, entry.group = item.Overlay(entry.item, entry.group)
	if parent := targetOf[U](item.Parent()); parent != nil {
		entry.parent = parent
	}
	if badge != nil {
		entry.badge = badge
	}

	return entry, true, nil
}

// ownItem returns the panel's item that stands for target, or nil.
func (s *panelShell[U]) ownItem(target any) *navigation.Item[U] {
	index := slices.IndexFunc(s.items, func(item *navigation.Item[U]) bool { return sameTarget(targetOf[U](item.Target()), target) })
	if index < 0 {
		return nil
	}

	return s.items[index]
}

// itemProblems returns what keeps the panel's own items from showing as
// set: an item without a label or a URL, an item that names a resource or a
// page that the panel doesn't register, two items that name one, and a
// parent, which an item or a resource names, that the item can't nest
// under.
func (s *panelShell[U]) itemProblems(targets []navigationTarget) []error {
	var problems []error
	type child struct {
		what   string
		value  any
		group  i18n.Label
		parent any
	}
	var children []child
	for index, item := range s.items {
		if err := item.Problem(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: %w", err))
			continue
		}
		what, group := "the "+item.Label()+" navigation item", item.GroupLabel()
		if target := targetOf[U](item.Target()); target != nil {
			found := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, target) })
			if found < 0 {
				problems = append(problems, fmt.Errorf("halogen: a navigation item names %s, which the panel doesn't register: add it to the panel", targetName(target)))
				continue
			}
			if slices.ContainsFunc(s.items[:index], func(other *navigation.Item[U]) bool { return sameTarget(targetOf[U](other.Target()), target) }) {
				problems = append(problems, fmt.Errorf("halogen: two navigation items name %s: keep one", targets[found].name))
			}
			what = targets[found].name + "'s item"
			if group.Key() == "" {
				group = targets[found].group
			}
		}
		if parent := targetOf[U](item.Parent()); parent != nil {
			children = append(children, child{what, targetOf[U](item.Target()), group, parent})
		}
	}
	for _, target := range targets {
		own := s.ownItem(target.value)
		if target.parent == nil || (own != nil && own.Parent() != nil) {
			continue
		}
		group := target.group
		if own != nil && own.GroupLabel().Key() != "" {
			group = own.GroupLabel()
		}
		children = append(children, child{target.name + "'s item", target.value, group, target.parent})
	}
	for _, child := range children {
		index := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, child.parent) })
		if sameTarget(child.value, child.parent) {
			problems = append(problems, fmt.Errorf("halogen: %s is under itself: nest it under another item", child.what))
			continue
		}
		if index < 0 {
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which the panel doesn't register: add it to the panel", child.what, targetName(child.parent)))
			continue
		}
		parent := targets[index]
		group, grandparent := parent.group, parent.parent
		if own := s.ownItem(parent.value); own != nil {
			if own.GroupLabel().Key() != "" {
				group = own.GroupLabel()
			}
			if parent := targetOf[U](own.Parent()); parent != nil {
				grandparent = parent
			}
		}
		switch {
		case group.Key() != child.group.Key():
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which is in another group: give both one NavigationGroup", child.what, parent.name))
		case grandparent != nil:
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which is itself under another: nest one level deep", child.what, parent.name))
		}
	}

	return problems
}

// sameTarget reports whether a and b are one resource or page, which a
// value whose type can't be compared never is.
func sameTarget(a, b any) bool {
	if a == nil || b == nil {
		return false
	}
	kind := reflect.TypeOf(a)

	return kind == reflect.TypeOf(b) && kind.Comparable() && a == b
}

// targetOf returns target, a resource or a page that a navigation item
// names, as the panel holds it: a resource as the panel reads it.
func targetOf[U auth.Authenticatable](target any) any {
	if resource, ok := target.(PanelResource[U]); ok {
		return resource.panelResource()
	}

	return target
}

// targetName names target, which the panel doesn't register, in a problem.
func targetName(target any) string {
	if resource, ok := target.(anyResource); ok {
		return "the " + resource.Labels().Slug + " resource"
	}

	return fmt.Sprintf("a %T", target)
}
