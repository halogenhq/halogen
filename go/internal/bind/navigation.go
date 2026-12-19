package bind

import (
	"context"
	"errors"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// NavigationTarget is a resource, a page or a cluster of a panel, as a
// navigation item names it.
type NavigationTarget struct {
	// Member is the panel's own value of it.
	Member any
}

// NavigationItem is an item of the sidebar, as package navigation binds it.
type NavigationItem struct {
	Label string
	// CatalogLabel is the catalog's label that Label is the en message of.
	CatalogLabel *i18n.Label
	URL          string
	// URLFunc gives the URL of the user on ctx.
	URLFunc func(ctx context.Context) (string, error)
	// Target is the resource or the page that the item stands for, and Parent
	// the one whose item it nests under.
	Target, Parent any
	Icon           schema.Icon
	ActiveIcon     schema.Icon
	Group          i18n.Label
	Sort           *int64
	NewTab         bool
	Visible        *users.Named
	// Badge is asked for only of an item that the user sees, nil without one.
	Badge func(ctx context.Context) (*schema.NavigationBadge, error)
	// Users is what URLFunc, Visible and Badge take.
	Users users.Taken
}

// Problem returns what keeps the item from showing, or nil.
func (i *NavigationItem) Problem() error {
	if i.Target != nil {
		if i.URL != "" || i.URLFunc != nil {
			return errors.New("a resource's or a page's navigation item leads to its page: remove its URL and URLFunc")
		}

		return nil
	}
	if i.Label == "" {
		return errors.New("a navigation item has no label: name it in NewItem")
	}
	if i.URL == "" && i.URLFunc == nil {
		return errors.New("the " + i.Label + " navigation item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// IsVisible reports whether the item's VisibleFor allows the user on ctx.
func (i *NavigationItem) IsVisible(ctx context.Context) (bool, error) {
	return i.Visible.Allows(ctx)
}

// Overlay returns target, the item of the resource or the page that the
// item stands for, in group, with the item's own group, icon, active icon,
// sort and new tab in place of the target's.
func (i *NavigationItem) Overlay(target schema.NavigationItem, group i18n.Label) (schema.NavigationItem, i18n.Label) {
	if i.Icon != "" {
		target.Icon = i.Icon
	}
	if i.ActiveIcon != "" {
		target.ActiveIcon = i.ActiveIcon
	}
	if i.Sort != nil {
		target.Sort = i.Sort
	}
	target.OpenURLInNewTab = optional.Of(i.NewTab)
	if i.Group.Key() != "" {
		group = i.Group
	}

	return target, group
}

// Resolve returns the item and the label of its group for the user on ctx,
// and false when its VisibleFor hides it from them.
func (i *NavigationItem) Resolve(ctx context.Context) (schema.NavigationItem, i18n.Label, bool, error) {
	visible, err := i.Visible.Allows(ctx)
	if err != nil || !visible {
		return schema.NavigationItem{}, i18n.Label{}, false, err
	}
	url, err := leadsTo(ctx, i.URL, i.URLFunc)
	if err != nil {
		return schema.NavigationItem{}, i18n.Label{}, false, err
	}

	label := i.Label
	if i.CatalogLabel != nil {
		label = i.CatalogLabel.Message(ctx)
	}

	return schema.NavigationItem{
		Label: label,
		URL:   url,
		// Exact, since a URL such as / would otherwise be the prefix of
		// every page.
		ActivePattern:   url,
		Icon:            i.Icon,
		ActiveIcon:      i.ActiveIcon,
		Sort:            i.Sort,
		OpenURLInNewTab: optional.Of(i.NewTab),
	}, i.Group, true, nil
}

// MenuItem is an item of the user menu or the tenant menu, as package
// navigation binds it.
type MenuItem struct {
	Label        string
	CatalogLabel *i18n.Label
	URL          string
	URLFunc      func(ctx context.Context) (string, error)
	Icon         schema.Icon
	Color        schema.Color
	NewTab       bool
	Visible      *users.Named
	// Users is what URLFunc and Visible take.
	Users users.Taken
	// Action is the action that the item runs, or nil for a link.
	Action interface {
		BindPanelAction(target ActionTarget) (*Action, error)
	}
}

// Problem returns what keeps the item from showing, or nil.
func (m *MenuItem) Problem() error {
	if m.Action != nil {
		if m.URL != "" || m.URLFunc != nil {
			return errors.New("a user menu item runs an action and leads to a URL: give it one of them")
		}

		return nil
	}
	if m.Label == "" {
		return errors.New("a user menu item has no label: name it in NewMenuItem")
	}
	if m.URL == "" && m.URLFunc == nil {
		return errors.New("the " + m.Label + " user menu item leads nowhere: set its URL or URLFunc")
	}

	return nil
}

// Resolve returns the item for the user on ctx, and false when its
// VisibleFor hides it from them. An action's item holds its own icon and
// color alone, which the panel completes with its action.
func (m *MenuItem) Resolve(ctx context.Context) (schema.MenuItem, bool, error) {
	visible, err := m.Visible.Allows(ctx)
	if err != nil || !visible {
		return schema.MenuItem{}, false, err
	}
	if m.Action != nil {
		return schema.MenuItem{Icon: m.Icon, Color: m.Color}, true, nil
	}
	url, err := leadsTo(ctx, m.URL, m.URLFunc)
	if err != nil {
		return schema.MenuItem{}, false, err
	}

	label := m.Label
	if m.CatalogLabel != nil {
		label = m.CatalogLabel.Message(ctx)
	}

	return schema.MenuItem{Label: label, URL: &url, Icon: m.Icon, Color: m.Color, OpenURLInNewTab: optional.Of(m.NewTab)}, true, nil
}

// A guest has no URL of urlFunc's.
func leadsTo(ctx context.Context, url string, urlFunc func(context.Context) (string, error)) (string, error) {
	if urlFunc == nil {
		return url, nil
	}
	if !auth.Check(ctx) {
		return "", nil
	}

	return urlFunc(ctx)
}
