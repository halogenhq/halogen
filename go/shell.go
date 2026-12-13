package halogen

import (
	"encoding/json/v2"
	"fmt"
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
	// Login is the login page's form, which the shell draws as a plain form
	// that logs in before the bundle runs, or nil on another page.
	Login *shellLogin
}

// shellLogin is the login page's form as the shell draws it: where it
// posts, its title, the login field with its label, its type, its default
// and the error that a refused login gives it, the password's and "Remember
// me"'s labels and the button's.
type shellLogin struct {
	URL, Title                   string
	Field, FieldLabel, FieldType string
	Default, Error               string
	PasswordLabel, RememberLabel string
	PasswordDefault, SubmitLabel string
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
	panel, ok := sharedPanel(props["panel"])
	if ok {
		painted.Locale = panel.Locale
	}
	switch {
	case component == errorPage:
		return painted
	case strings.HasPrefix(component, "Halogen/Auth/"), strings.HasPrefix(component, "Halogen/OAuth/"):
		painted.Kind = "auth"
		if component == string(schema.PageComponentAuthLogin) && ok {
			painted.Login = loginOf(props, panel.LoginField, translations)
		}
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

// loginOf returns the login page's form with props, of the panel whose
// login field is field: each field labeled as the page's form labels it, or
// else as the catalog does, and the login's error from the page's errors,
// which Inertia took from the session as it built the page.
func loginOf(props map[string]any, field string, translations map[string]string) *shellLogin {
	var page struct {
		URL    string         `json:"url"`
		Errors map[string]any `json:"errors"`
		Form   struct {
			Components []struct {
				Name    string `json:"name"`
				Label   string `json:"label"`
				Default any    `json:"default"`
			} `json:"components"`
		} `json:"form"`
	}
	if encoded, err := json.Marshal(props); err != nil || json.Unmarshal(encoded, &page) != nil {
		return nil
	}
	login := &shellLogin{
		URL:           page.URL,
		Title:         translations["auth.login.title"],
		Field:         field,
		FieldLabel:    translations["auth.login.fields.email"],
		FieldType:     "email",
		PasswordLabel: translations["auth.login.fields.password"],
		RememberLabel: translations["auth.login.fields.remember"],
		SubmitLabel:   translations["auth.login.actions.login"],
	}
	if field != "email" {
		login.FieldLabel, login.FieldType = strings.ReplaceAll(field, "_", " "), "text"
		if login.FieldLabel != "" {
			login.FieldLabel = strings.ToUpper(login.FieldLabel[:1]) + login.FieldLabel[1:]
		}
	}
	for _, component := range page.Form.Components {
		var label *string
		switch component.Name {
		case field:
			label = &login.FieldLabel
			if component.Default != nil {
				login.Default = fmt.Sprint(component.Default)
			}
		case "password":
			label = &login.PasswordLabel
			if component.Default != nil {
				login.PasswordDefault = fmt.Sprint(component.Default)
			}
		case "remember":
			label = &login.RememberLabel
		}
		if label != nil && component.Label != "" {
			*label = component.Label
		}
	}
	switch message := page.Errors[field].(type) {
	case string:
		login.Error = message
	case []any:
		if len(message) > 0 {
			login.Error = fmt.Sprint(message[0])
		}
	}

	return login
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

// Sidebar is the sidebar of Panel.Sidebar: by default, it collapses to a
// strip of its icons, where each group with an icon is one menu of its
// items. The toggle in the header and Ctrl or Cmd+B collapse it, and it
// stays collapsed across the user's visits. On a screen narrower than its
// Breakpoint, it opens over the page.
type Sidebar struct {
	schema   schema.Sidebar
	problems []error
}

// NewSidebar returns a sidebar that collapses to its icons, at the
// renderer's widths.
func NewSidebar() *Sidebar {
	return &Sidebar{}
}

// FullyCollapsible collapses the sidebar out of the page entirely.
func (s *Sidebar) FullyCollapsible() *Sidebar {
	s.schema.Collapsible = schema.SidebarCollapsibleOffcanvas

	return s
}

// WithoutCollapsing keeps the sidebar open on a wide screen, without its
// toggle.
func (s *Sidebar) WithoutCollapsing() *Sidebar {
	s.schema.Collapsible = schema.SidebarCollapsibleNone

	return s
}

// Width sets the sidebar's width, a CSS length such as 18rem.
func (s *Sidebar) Width(width string) *Sidebar {
	s.schema.Width = s.length(width)

	return s
}

// CollapsedWidth sets the sidebar's width collapsed to its icons, a CSS
// length such as 4rem.
func (s *Sidebar) CollapsedWidth(width string) *Sidebar {
	s.schema.CollapsedWidth = s.length(width)

	return s
}

// Breakpoint sets the breakpoint below which the sidebar opens over the
// page, from its toggle, rather than beside it: schema.ScreenSizeLG, 64rem,
// unless set, which leaves a portrait tablet the whole width for the page.
// Below it the sidebar opens over the page even when it never collapses.
func (s *Sidebar) Breakpoint(breakpoint schema.ScreenSize) *Sidebar {
	s.schema.Breakpoint = breakpoint

	return s
}

// length returns width, noting a problem when it is no CSS length.
func (s *Sidebar) length(width string) *string {
	if strings.TrimSpace(width) == "" || strings.ContainsAny(width, ";{}<>") {
		s.problems = append(s.problems, fmt.Errorf("the sidebar's width %q isn't a CSS length: give one such as 18rem or 280px", width))
	}

	return &width
}

// Sidebar sets how the sidebar collapses on a wide screen, and its widths:
//
//	panel.Sidebar(halogen.NewSidebar().FullyCollapsible().Width("18rem"))
func (p *Panel[U]) Sidebar(sidebar *Sidebar) *Panel[U] {
	p.checks.sets("Sidebar")
	p.look.sidebar = sidebar
	if sidebar != nil {
		for _, problem := range sidebar.problems {
			p.checks.problem(problem)
		}
	}

	return p
}

// sharedPanel returns the shared panel prop, which the page holds as props
// that its once props join.
func sharedPanel(prop any) (schema.Panel, bool) {
	var panel schema.Panel
	if prop == nil {
		return panel, false
	}
	encoded, err := json.Marshal(prop)
	if err != nil {
		return panel, false
	}

	return panel, json.Unmarshal(encoded, &panel) == nil
}
