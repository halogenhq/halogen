package halogen

import (
	"fmt"
	"strings"

	"halogenhq.dev/halogen/schema"
)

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
