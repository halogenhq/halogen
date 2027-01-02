package halogen

import (
	"context"
	"fmt"
	"iter"
	"reflect"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// NavigationFunc builds the sidebar for each member, in place of the one
// that the panel builds from its resources, pages, groups and items:
//
//	panel.NavigationFunc(func(user *models.User) *navigation.Builder {
//		builder := navigation.NewBuilder().Items(navigation.NewResourceItem(posts))
//		if user.Role == models.RoleAdmin {
//			builder.Group(navigation.NewGroup("Administration"), navigation.NewResourceItem(staff))
//		}
//		return builder
//	})
//
// An item of a resource or a page still shows only to the users whom its
// policy lets open it, and an item's VisibleFor still applies. An item that
// names a resource or a page that the panel doesn't register, or whose
// functions take another user type, fails the request that builds it.
func (p *Panel[U]) NavigationFunc(build func(user *U) *navigation.Builder) *Panel[U] {
	p.engine.checks.sets("NavigationFunc")
	p.engine.shell.build = nil
	if build != nil {
		p.engine.shell.build = func(user auth.Authenticatable) *builtNavigation {
			builder := build(users.As[U](user))
			if builder == nil {
				return nil
			}

			return &builtNavigation{groups: builder.BindGroups(), items: builder.BindItems()}
		}
	}

	return p
}

type builtNavigation struct {
	groups []*bind.NavigationGroup
	items  iter.Seq2[i18n.Label, *bind.NavigationItem]
}

type navigationTarget struct {
	value  any
	name   string
	group  i18n.Label
	parent any
	// False with a resource's WithoutNavigation.
	own   bool
	entry func(ctx context.Context) (navigationEntry, bool, error)
}

// The panel's own sidebar, before its navigation sorts: the resources outside a cluster in their order, then the pages
// in the order that the panel added them, each cluster where its first member, a resource or a page, was added.
// sidebar says which schema pages show there.
func (s *panelShell) targets(base string, resources []*resource, sidebar func(*schemaPage) bool) []navigationTarget {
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
		if clusterOf(resource) != nil || resource.isNested() || !resource.hasPages() {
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
		name, place := page.sidebarPlace()

		return navigationTarget{value: page, name: name, group: place.group, parent: place.parent, own: true, entry: func(ctx context.Context) (navigationEntry, bool, error) {
			entry, ok, err := page.navigationEntry(ctx, base)
			entry.target, entry.parent, entry.badge = page, place.parent, badge

			return entry, ok, err
		}}
	}
	for _, value := range s.registered {
		switch value := value.(type) {
		case *resource:
			clustered(value)
		case *dashboard:
			if !clustered(value) {
				targets = append(targets, page(value, nil))
			}
		case *schemaPage:
			if sidebar(value) && !clustered(value) {
				targets = append(targets, page(value, value.navigationBadge()))
			}
		case *customPage:
			if clustered(value) {
				continue
			}
			var badge func(ctx context.Context) (*schema.NavigationBadge, error)
			if value.badge != nil {
				badge = func(ctx context.Context) (*schema.NavigationBadge, error) {
					_, shown, err := value.navigationBadge(ctx, base)

					return shown, err
				}
			}
			targets = append(targets, page(value, badge))
		}
	}

	return targets
}

func (s *panelShell) entries(ctx context.Context, user auth.Authenticatable, targets []navigationTarget) ([]navigationEntry, []*bind.NavigationGroup, error) {
	var entries []navigationEntry
	add := func(entry navigationEntry, ok bool, err error) error {
		if ok {
			entries = append(entries, entry)
		}

		return err
	}
	if s.build != nil && user != nil {
		built := s.build(user)
		if built == nil {
			return nil, nil, nil
		}
		for group, item := range built.items {
			entry, ok, err := s.itemEntry(ctx, targets, item)
			entry.group = group
			if err := add(entry, ok, err); err != nil {
				return nil, nil, err
			}
		}

		return entries, built.groups, nil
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
		if item.Target != nil {
			continue
		}
		if err := add(s.itemEntry(ctx, targets, item)); err != nil {
			return nil, nil, err
		}
	}

	return entries, s.groups, nil
}

// hasPlace tells whether the menu that the panel builds itself has a place for
// resource, for a user whom its policy lets in. A menu of the host's has the
// places that the host chose.
func (s *panelShell) hasPlace(ctx context.Context, resource *resource) (bool, error) {
	if s.build != nil || optional.Value(s.brand.WithoutNavigation) || resource.isNested() || !resource.hasPages() {
		return false, nil
	}
	registered := !resource.navigationPlace().Without
	var target any = resource
	if c := clusterOf(resource); c != nil {
		if !registered {
			return false, nil
		}
		target = c
	}
	if own := s.ownItem(target); own != nil {
		return own.IsVisible(ctx)
	}

	return registered, nil
}

func (s *panelShell) itemEntry(ctx context.Context, targets []navigationTarget, item *bind.NavigationItem) (navigationEntry, bool, error) {
	if err := s.itemProblem(item); err != nil {
		return navigationEntry{}, false, err
	}
	if item.Target == nil {
		shown, group, ok, err := item.Resolve(ctx)

		return navigationEntry{group: group, parent: engineOf(item.Parent), item: shown, badge: item.Badge}, ok, err
	}
	target := engineOf(item.Target)
	index := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, target) })
	if index < 0 {
		return navigationEntry{}, false, fmt.Errorf("halogen: a navigation item names %s, which the panel doesn't register: add it to the panel", targetName(item.Target))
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
	if parent := engineOf(item.Parent); parent != nil {
		entry.parent = parent
	}
	if item.Badge != nil {
		entry.badge = item.Badge
	}

	return entry, true, nil
}

func (s *panelShell) itemProblem(item *bind.NavigationItem) error {
	if err := item.Problem(); err != nil {
		return item.Site.At(callsite.Within("halogen", err))
	}

	if err := item.Users.Check(s.user); err != nil {
		name := item.Label + " navigation item"
		if item.Target != nil {
			name = "navigation item of " + targetName(item.Target)
		}

		return item.Site.At(fmt.Errorf("halogen: the %s panel's %s %w", s.panel, name, err))
	}

	return nil
}

func (s *panelShell) ownItem(target any) *bind.NavigationItem {
	index := slices.IndexFunc(s.items, func(item *bind.NavigationItem) bool { return sameTarget(engineOf(item.Target), target) })
	if index < 0 {
		return nil
	}

	return s.items[index]
}

func (s *panelShell) itemProblems(targets []navigationTarget) []error {
	var problems []error
	type child struct {
		what   string
		value  any
		group  i18n.Label
		parent any
	}
	var children []child
	for index, item := range s.items {
		if err := s.itemProblem(item); err != nil {
			problems = append(problems, err)
			continue
		}
		what, group := "the "+item.Label+" navigation item", item.Group
		if target := engineOf(item.Target); target != nil {
			found := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, target) })
			if found < 0 {
				if c := clusterOf(target); c != nil {
					problems = append(problems, item.Site.At(fmt.Errorf("halogen: a navigation item names %s, which joins the cluster %q and shows in its sub-navigation: name the cluster with navigation.NewClusterItem", targetName(item.Target), c.title)))
					continue
				}
				problems = append(problems, item.Site.At(fmt.Errorf("halogen: a navigation item names %s, which the panel doesn't register: add it to the panel", targetName(item.Target))))
				continue
			}
			if slices.ContainsFunc(s.items[:index], func(other *bind.NavigationItem) bool { return sameTarget(engineOf(other.Target), target) }) {
				problems = append(problems, item.Site.At(fmt.Errorf("halogen: two navigation items name %s: keep one", targets[found].name)))
			}
			what = targets[found].name + "'s item"
			if group.English() == "" {
				group = targets[found].group
			}
		}
		if item.Parent != nil {
			children = append(children, child{what, engineOf(item.Target), group, item.Parent})
		}
	}
	for _, target := range targets {
		own := s.ownItem(target.value)
		if target.parent == nil || (own != nil && own.Parent != nil) {
			continue
		}
		group := target.group
		if own != nil && own.Group.English() != "" {
			group = own.Group
		}
		children = append(children, child{target.name + "'s item", target.value, group, target.parent})
	}
	for _, child := range children {
		parentTarget := engineOf(child.parent)
		index := slices.IndexFunc(targets, func(known navigationTarget) bool { return sameTarget(known.value, parentTarget) })
		if sameTarget(child.value, parentTarget) {
			problems = append(problems, fmt.Errorf("halogen: %s is under itself: nest it under another item", child.what))
			continue
		}
		if index < 0 {
			if c := clusterOf(parentTarget); c != nil {
				problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which joins the cluster %q and shows in its sub-navigation: nest it under another item", child.what, targetName(child.parent), c.title))
				continue
			}
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which the panel doesn't register: add it to the panel", child.what, targetName(child.parent)))
			continue
		}
		parent := targets[index]
		group, grandparent := parent.group, parent.parent
		if own := s.ownItem(parent.value); own != nil {
			if own.Group.English() != "" {
				group = own.Group
			}
			if parent := engineOf(own.Parent); parent != nil {
				grandparent = parent
			}
		}
		switch {
		case group.English() != child.group.English():
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which is in another group: give both one NavigationGroup", child.what, parent.name))
		case grandparent != nil:
			problems = append(problems, fmt.Errorf("halogen: %s is under %s's, which is itself under another: nest one level deep", child.what, parent.name))
		}
	}

	return problems
}

// A value whose type can't be compared is never the same.
func sameTarget(a, b any) bool {
	if a == nil || b == nil {
		return false
	}
	kind := reflect.TypeOf(a)

	return kind == reflect.TypeOf(b) && kind.Comparable() && a == b
}

func parentOf(parent navigation.Parent) any {
	return engineOf(parent.BindParentItem().Member)
}

func targetName(target any) string {
	if resource, ok := runtimeOf(target); ok {
		return "the " + resource.Labels().Slug + " resource"
	}
	if page, ok := engineOf(target).(navigationPage); ok {
		name, _ := page.sidebarPlace()

		return name
	}

	return fmt.Sprintf("a %T", target)
}
