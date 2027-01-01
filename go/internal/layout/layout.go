// Package layout is what a panel's root view paints before the renderer's
// bundle runs, from the props that the page already holds: the panel's
// layout, with placeholders where the page will be, or the login card's, so
// that the page has its shape from its first paint.
package layout

import (
	"cmp"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"html"
	"html/template"
	"maps"
	"slices"
	"strings"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/optional"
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
	// Tenant is the name in the tenant menu, or "" in a panel without one.
	Tenant string
	// Groups are the navigation's groups, the first holding the dashboard
	// and the items without a group.
	Groups []Group
	// Breakpoint is the width below which the sidebar opens over the page.
	Breakpoint string
	Collapsed  bool
	// Collapses is set where the sidebar starts as its icons on a narrow
	// window, since the user has chosen neither.
	Collapses      bool
	Width          string
	CollapsedWidth string
	WithNavigation bool
	WithTopbar     bool
	// Title is the page's, or "" where the renderer words it.
	Title string
	// ContentWidth is how wide the page is at most, by the name of the width,
	// or "" for the renderer's own.
	ContentWidth schema.Width
	// IsWide is set where the page goes on to 96rem without a width of its
	// own, as a dashboard and a list do.
	IsWide bool
	// FormWidth is the width of the form that narrows the page, or "".
	FormWidth schema.Width
	// HangsOnForm is set where the renderer alone knows whether the form
	// narrows the page, which then moves its title on a wide screen.
	HangsOnForm bool
	// Login is the login page's form, which the shell draws as a plain form
	// that logs in before the bundle runs, or nil on another page.
	Login *Login
}

// Login is the login page's form as the shell draws it: where it
// posts, its title, the login field with its label, its type, its default
// and the error that a refused login gives it, the password's label,
// "Remember me"'s, empty for a form without it, and the button's.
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
	Items []Item
}

// Item is an item of a group as the shell paints it: its label, after its
// icon's drawing, which is empty for an icon that the renderer or the host's
// asset module draws. A child of another item has no icon.
type Item struct {
	Label string
	Icon  template.HTML
	Child bool
}

// Of returns the shell of the page component with props, as the root
// view's halogenShell function reads them, with words for the messages of the
// request's locale by their keys.
func Of(component string, props map[string]any, words func(key string) string) Shell {
	painted := Shell{Locale: i18n.English, Direction: words("layout.direction"), Breakpoint: string(schema.ScreenSizeLG)}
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
			painted.Login = loginOf(props, panel.LoginField, words)
		}
		return painted
	}

	painted.Kind = "app"
	held := pageOf(props)
	painted.Title = held.title(component)
	painted.ContentWidth = cmp.Or(held.Resource.MaxContentWidth, panel.MaxContentWidth)
	painted.IsWide = component == string(schema.PageComponentDashboard) || component == string(schema.PageComponentResourcesIndex)
	if besideForm, ok := besideForms[schema.PageComponent(component)]; ok {
		painted.readForm(component, props, besideForm, panel.MaxContentWidth)
	}
	if !ok {
		return painted
	}
	painted.BrandName = panel.BrandName
	if tenant, ok := panel.Tenant.Value(); ok && tenant.Menu != nil {
		painted.Tenant = tenant.Name
	}
	painted.WithNavigation = !optional.Value(panel.TopNavigation) && !optional.Value(panel.WithoutNavigation)
	painted.WithTopbar = !optional.Value(panel.WithoutTopbar)
	if panel.Sidebar.Breakpoint != "" {
		painted.Breakpoint = string(panel.Sidebar.Breakpoint)
	}
	painted.Collapsed = optional.Value(panel.Sidebar.IsCollapsed)
	painted.Collapses = panel.Sidebar.IsCollapsed == nil && cmp.Or(panel.Sidebar.Collapsible, schema.SidebarCollapsibleIcon) == schema.SidebarCollapsibleIcon
	if panel.Sidebar.Width != nil {
		painted.Width = *panel.Sidebar.Width
	}
	if panel.Sidebar.CollapsedWidth != nil {
		painted.CollapsedWidth = *panel.Sidebar.CollapsedWidth
	}

	first := Group{}
	if _, ok := panel.HomeURL.Value(); !ok {
		first.Items = append(first.Items, Item{
			Label: cmp.Or(optional.Value(panel.HomeLabel), words("pages.dashboard.title")),
			Icon:  drawing(panel.IconNodes[panel.Icons[schema.IconAliasDashboardNavigationItem]]),
		})
	}
	var labelled []Group
	for _, group := range panel.Navigation {
		if group.Label == nil {
			first.Items = append(first.Items, itemsOf(group)...)
			continue
		}
		painted := Group{Label: *group.Label}
		if !optional.Value(group.Collapsible) || !optional.Value(group.Collapsed) {
			painted.Items = itemsOf(group)
		}
		labelled = append(labelled, painted)
	}
	painted.Groups = append([]Group{first}, labelled...)

	return painted
}

// page is what the props of a panel's page hold of its title and its width.
type page struct {
	Title     string             `json:"title"`
	Heading   schema.PageHeading `json:"heading"`
	Dashboard struct {
		Title string `json:"title"`
	} `json:"dashboard"`
	Resource struct {
		NavigationLabel string       `json:"navigationLabel"`
		MaxContentWidth schema.Width `json:"maxContentWidth"`
	} `json:"resource"`
	View struct {
		Title string `json:"title"`
	} `json:"view"`
}

// title returns the first of the page's props that holds its title.
func (p page) title(component string) string {
	switch schema.PageComponent(component) {
	case schema.PageComponentDashboard:
		return p.Dashboard.Title
	case schema.PageComponentScreensShow:
		return p.View.Title
	case schema.PageComponentActivityIndex:
		return p.Resource.NavigationLabel
	case schema.PageComponentResourcesRelated:
		return p.Title
	case schema.PageComponentResourcesIndex:
		return cmp.Or(optional.Value(p.Heading.Heading), optional.Value(p.Heading.Title), p.Resource.NavigationLabel)
	case schema.PageComponentResourcesEdit, schema.PageComponentResourcesView:
		return cmp.Or(optional.Value(p.Heading.Heading), optional.Value(p.Heading.Title))
	}

	return ""
}

// The pages that the renderer narrows to their form, unless one of these props holds something beside it.
var besideForms = map[schema.PageComponent][]string{
	schema.PageComponentResourcesEdit: {"relationManagers", "headerWidgets", "footerWidgets", "subNavigation"},
	schema.PageComponentResourcesView: {"relationManagers", "headerWidgets", "footerWidgets", "subNavigation"},
	schema.PageComponentPagesShow:     {"isProfile", "aiAccess", "table", "headerWidgets", "footerWidgets", "subNavigation"},
}

// shown is what a page that its form may narrow holds: a custom page, or the resource of a record.
type shown struct {
	Title                string       `json:"title"`
	MaxContentWidth      schema.Width `json:"maxContentWidth"`
	RecordTitleAttribute string       `json:"recordTitleAttribute"`
	RecordRouteKeyName   string       `json:"recordRouteKeyName"`
	Infolist             *struct{}    `json:"infolist"`
	Form                 struct {
		MaxWidth        schema.Width `json:"maxWidth"`
		TableOfContents bool         `json:"tableOfContents"`
	} `json:"form"`
}

// readForm sets the title of a page that its form may narrow, and its widths.
func (s *Shell) readForm(component string, props map[string]any, beside []string, width schema.Width) {
	name := "resource"
	if component == string(schema.PageComponentPagesShow) {
		name = "page"
	}
	var page shown
	if encoded, err := json.Marshal(props[name]); err != nil || json.Unmarshal(encoded, &page) != nil {
		return
	}
	s.ContentWidth = cmp.Or(page.MaxContentWidth, width)
	s.Title = cmp.Or(s.Title, page.Title, page.recordTitle(props["record"]))
	if page.Form.TableOfContents || slices.ContainsFunc(beside, func(name string) bool { return holds(props[name]) }) {
		return
	}
	switch form := page.Form.MaxWidth; {
	case form == "":
		s.HangsOnForm = true
	case page.Infolist != nil:
		// The renderer leaves the width of an infolist that holds a list or an editor to the page.
		s.Title = ""
	case slices.Index(widths, form) < slices.Index(widths, cmp.Or(s.ContentWidth, schema.Width7XL)):
		s.FormWidth = form
	}
}

var widths = []schema.Width{
	schema.WidthSM, schema.WidthMD, schema.WidthLG, schema.WidthXL, schema.Width2XL, schema.Width3XL,
	schema.Width4XL, schema.Width5XL, schema.Width6XL, schema.Width7XL, schema.WidthFull,
}

// A prop as the browser reads it: a list with an item, or a value that isn't null, false or empty.
func holds(prop any) bool {
	encoded, err := json.Marshal(prop)

	return err == nil && !slices.Contains([]string{"null", "false", "[]", `""`}, string(encoded))
}

func (s shown) recordTitle(record any) string {
	var values map[string]jsontext.Value
	if encoded, err := json.Marshal(record); err != nil || json.Unmarshal(encoded, &values) != nil {
		return ""
	}
	value, ok := values["$title"]
	if !ok || value.Kind() == 'n' {
		if value, ok = values[s.RecordTitleAttribute]; !ok {
			value = values[s.RecordRouteKeyName]
		}
	}
	switch value.Kind() {
	case '"':
		var title string
		if json.Unmarshal(value, &title) != nil {
			return ""
		}
		return title
	case '0':
		return string(value)
	}

	return ""
}

func pageOf(props map[string]any) page {
	read := map[string]any{}
	for _, name := range []string{"dashboard", "heading", "resource", "title", "view"} {
		if prop, ok := props[name]; ok {
			read[name] = prop
		}
	}
	var decoded page
	encoded, err := json.Marshal(read)
	// A host's page may hold others under these names.
	if err != nil || json.Unmarshal(encoded, &decoded) != nil {
		return page{}
	}

	return decoded
}

// Inertia took the login's error from the session as it built the page, so it comes from the page's errors.
func loginOf(props map[string]any, field string, words func(key string) string) *Login {
	var page struct {
		URL    string         `json:"url"`
		Errors map[string]any `json:"errors"`
		Form   *struct {
			Components []struct {
				Name    string `json:"name"`
				Label   string `json:"label"`
				Default any    `json:"default"`
			} `json:"components"`
		} `json:"form"`
	}
	if encoded, err := json.Marshal(props); err != nil || json.Unmarshal(encoded, &page) != nil || page.Form == nil {
		return nil
	}
	login := &Login{
		URL:           page.URL,
		Title:         words("auth.login.title"),
		Field:         field,
		FieldLabel:    words("auth.login.fields.email"),
		FieldType:     "email",
		PasswordLabel: words("auth.login.fields.password"),
		SubmitLabel:   words("auth.login.actions.login"),
	}
	if field != "email" {
		login.FieldLabel, login.FieldType = str.UpperFirst(strings.ReplaceAll(field, "_", " ")), "text"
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
			login.RememberLabel = words("auth.login.fields.remember")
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

func itemsOf(group schema.NavigationGroup) []Item {
	var items []Item
	for _, item := range group.Items {
		items = append(items, Item{Label: item.Label, Icon: drawing(group.IconNodes[item.Icon])})
		for _, child := range item.Children {
			items = append(items, Item{Label: child.Label, Child: true})
		}
	}

	return items
}

// A template can't write a tag's name, so the drawing is written here, each attribute escaped.
func drawing(nodes jsontext.Value) template.HTML {
	elements := icons.Elements(nodes)
	if elements == nil {
		return ""
	}
	var svg strings.Builder
	svg.WriteString(`<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">`)
	for _, element := range elements {
		svg.WriteString("<" + html.EscapeString(element.Tag))
		for _, name := range slices.Sorted(maps.Keys(element.Attributes)) {
			fmt.Fprintf(&svg, ` %s="%s"`, html.EscapeString(name), html.EscapeString(element.Attributes[name]))
		}
		svg.WriteString("/>")
	}
	svg.WriteString("</svg>")

	return template.HTML(svg.String())
}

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
