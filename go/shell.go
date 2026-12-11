package halogen

import (
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// shell is what the root view paints before the renderer's bundle runs,
// from the props that the page already holds: the panel's layout, with
// placeholders where the page will be, or the login card's, so that the
// page has its shape from its first paint.
type shell struct {
	// Kind is "app" for a panel's page, "auth" for a login page, and "" for
	// the error page, which paints none.
	Kind string
	// Locale and Direction are the page's language and its direction, ltr or
	// rtl.
	Locale    string
	Direction string
	BrandName string
	// Groups are the navigation's groups, the first holding the dashboard
	// and the items without a group.
	Groups []shellGroup
	// Breakpoint is the width below which the sidebar opens over the page.
	Breakpoint     string
	Collapsed      bool
	Width          string
	CollapsedWidth string
	WithNavigation bool
	WithTopbar     bool
}

// shellGroup is a group of the navigation as the shell paints it.
type shellGroup struct {
	Label string
	Items []string
}

// shellOf returns the shell of the page component with props, as the root
// view's halogenShell function reads them.
func shellOf(component string, props map[string]any) shell {
	painted := shell{Locale: i18n.English, Direction: "ltr", Breakpoint: string(schema.ScreenSizeLG)}
	translations, _ := props["translations"].(map[string]string)
	if direction := translations["layout.direction"]; direction != "" {
		painted.Direction = direction
	}
	panel, ok := props["panel"].(schema.Panel)
	if ok {
		painted.Locale = panel.Locale
	}
	switch {
	case component == errorPage:
		return painted
	case strings.HasPrefix(component, "Halogen/Auth/"), strings.HasPrefix(component, "Halogen/OAuth/"):
		painted.Kind = "auth"
		return painted
	}

	painted.Kind = "app"
	if !ok {
		return painted
	}
	painted.BrandName = panel.BrandName
	painted.WithNavigation = !isTrue(panel.TopNavigation) && !isTrue(panel.WithoutNavigation)
	painted.WithTopbar = !isTrue(panel.WithoutTopbar)
	if panel.Sidebar.Breakpoint != "" {
		painted.Breakpoint = string(panel.Sidebar.Breakpoint)
	}
	painted.Collapsed = isTrue(panel.Sidebar.IsCollapsed)
	if panel.Sidebar.Width != nil {
		painted.Width = *panel.Sidebar.Width
	}
	if panel.Sidebar.CollapsedWidth != nil {
		painted.CollapsedWidth = *panel.Sidebar.CollapsedWidth
	}

	first := shellGroup{}
	if _, ok := panel.HomeURL.Value(); !ok {
		first.Items = append(first.Items, translations["pages.dashboard.title"])
	}
	var labelled []shellGroup
	for _, group := range panel.Navigation {
		if group.Label == nil {
			first.Items = append(first.Items, itemLabels(group.Items)...)
			continue
		}
		painted := shellGroup{Label: *group.Label}
		if !isTrue(group.Collapsible) || !isTrue(group.Collapsed) {
			painted.Items = itemLabels(group.Items)
		}
		labelled = append(labelled, painted)
	}
	painted.Groups = append([]shellGroup{first}, labelled...)

	return painted
}

// itemLabels returns the labels of items and their children, in order.
func itemLabels(items []schema.NavigationItem) []string {
	var labels []string
	for _, item := range items {
		labels = append(labels, item.Label)
		for _, child := range item.Children {
			labels = append(labels, child.Label)
		}
	}

	return labels
}

// isTrue reports whether an optional flag is set and true.
func isTrue(flag *bool) bool {
	return flag != nil && *flag
}
