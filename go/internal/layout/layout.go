// Package layout is what a panel's root view paints before the renderer's
// bundle runs, from the props that the page already holds: the panel's
// layout, with placeholders where the page will be, or the login card's, so
// that the page has its shape from its first paint.
package layout

import (
	"encoding/json/v2"
	"fmt"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// Shell is what the root view paints before the renderer's bundle runs.
type Shell struct {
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
	Groups []Group
	// Breakpoint is the width below which the sidebar opens over the page.
	Breakpoint     string
	Collapsed      bool
	Width          string
	CollapsedWidth string
	WithNavigation bool
	WithTopbar     bool
	// Login is the login page's form, which the shell draws as a plain form
	// that logs in before the bundle runs, or nil on another page.
	Login *Login
}

// Login is the login page's form as the shell draws it: where it
// posts, its title, the login field with its label, its type, its default
// and the error that a refused login gives it, the password's and "Remember
// me"'s labels and the button's.
type Login struct {
	URL, Title                   string
	Field, FieldLabel, FieldType string
	Default, Error               string
	PasswordLabel, RememberLabel string
	PasswordDefault, SubmitLabel string
}

// Group is a group of the navigation as the shell paints it.
type Group struct {
	Label string
	Items []string
}

// Of returns the shell of the page component with props, as the root
// view's halogenShell function reads them.
func Of(component string, props map[string]any) Shell {
	painted := Shell{Locale: i18n.English, Direction: "ltr", Breakpoint: string(schema.ScreenSizeLG)}
	translations, _ := props["translations"].(map[string]string)
	if direction := translations["layout.direction"]; direction != "" {
		painted.Direction = direction
	}
	panel, ok := sharedPanel(props["panel"])
	if ok {
		painted.Locale = panel.Locale
	}
	switch {
	case component == string(schema.PageComponentError):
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

	first := Group{}
	if _, ok := panel.HomeURL.Value(); !ok {
		first.Items = append(first.Items, translations["pages.dashboard.title"])
	}
	var labelled []Group
	for _, group := range panel.Navigation {
		if group.Label == nil {
			first.Items = append(first.Items, itemLabels(group.Items)...)
			continue
		}
		painted := Group{Label: *group.Label}
		if !isTrue(group.Collapsible) || !isTrue(group.Collapsed) {
			painted.Items = itemLabels(group.Items)
		}
		labelled = append(labelled, painted)
	}
	painted.Groups = append([]Group{first}, labelled...)

	return painted
}

// loginOf returns the login page's form with props, of the panel whose
// login field is field: each field labeled as the page's form labels it, or
// else as the catalog does, and the login's error from the page's errors,
// which Inertia took from the session as it built the page.
func loginOf(props map[string]any, field string, translations map[string]string) *Login {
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
	login := &Login{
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
