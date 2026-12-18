package form

import (
	"errors"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// Tabs show the components of one of their [Tab]s at a time, with the tabs
// listed above them, or beside them when Vertical. The page keeps the open
// tab's key, the slug of its label, in the tab query string, and marks each
// tab whose fields have errors.
type Tabs struct {
	layout[*Tabs]

	tabs             []*Tab
	activeTab        int
	vertical         bool
	withoutContainer bool
	persistTab       bool
	inlineLabel      bool
}

// NewTabs returns tabs, which Tab adds to:
//
//	form.NewTabs().Tab(form.NewTab("Content").Schema(...)).Tab(form.NewTab("Search").Schema(...))
func NewTabs() *Tabs {
	t := &Tabs{}
	t.self = t

	return t
}

// Tab adds tab after the others.
func (t *Tabs) Tab(tab *Tab) *Tabs {
	t.tabs = append(t.tabs, tab)

	return t
}

// ActiveTab opens the tab at position, counted from one, when the URL names
// none. The first opens otherwise, and when no tab is at position.
func (t *Tabs) ActiveTab(position int) *Tabs {
	t.activeTab = position

	return t
}

// Vertical lists the tabs beside their components rather than above them,
// from the window's md breakpoint up. Below it, they read across in a strip
// that scrolls.
func (t *Tabs) Vertical() *Tabs {
	t.vertical = true

	return t
}

// WithoutContainer leaves out the box around the tabs and their content, for
// tabs that a section already holds.
func (t *Tabs) WithoutContainer() *Tabs {
	t.withoutContainer = true

	return t
}

// PersistTab has the browser remember the tab that the user opened, which
// opens on their next visit when the URL names none.
func (t *Tabs) PersistTab() *Tabs {
	t.persistTab = true

	return t
}

// InlineLabel puts the labels of the fields inside beside their inputs,
// unless a nested layout says otherwise, from the sm container size up.
func (t *Tabs) InlineLabel() *Tabs {
	t.inlineLabel = true

	return t
}

func (t *Tabs) bindWithin(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	shown, err := t.visibility(probe, outer, "tabs")
	problems := []error{err}
	children := []schema.Component{}
	var inputs []bind.Input
	for _, tab := range t.tabs {
		child, bound, err := tab.bindTab(probe, shown)
		if err != nil {
			problems = append(problems, err)
			continue
		}
		gate(&child, tab, shown)
		markTexts(&child, outer, tab.texts)
		children = append(children, child)
		inputs = append(inputs, bound...)
	}
	schemaTabs := &schema.Tabs{
		Visibility:  shown.schema(),
		Children:    children,
		ColumnOrder: t.columnOrder,
		ColumnSpan:  t.columnSpan,
		ColumnStart: t.columnStart,
		InlineLabel: optional.Of(t.inlineLabel),
		PersistTab:  optional.Of(t.persistTab),
		Vertical:    optional.Of(t.vertical),
	}
	if t.activeTab > 0 && t.activeTab <= len(t.tabs) {
		schemaTabs.ActiveTab = new(t.tabs[t.activeTab-1].key())
	}
	if t.withoutContainer {
		schemaTabs.Contained = new(false)
	}

	return builtin(schema.BuiltinComponent{Tabs: schemaTabs}, inputs, problems...)
}

// Tab is one tab of [Tabs], which lays its components out in its own
// columns, or else in the form's.
type Tab struct {
	pane[*Tab]

	label      string
	icon       schema.Icon
	badge      string
	texts      textKeys
	badgeColor schema.Color
	badgeCount any
	columns    *schema.Responsive[int]
	components []Component
}

// NewTab returns a tab whose text is label, words or a catalog's label, which
// reads in the request's locale, and whose key in the tab query string is
// the slug of its words in en.
func NewTab[T i18n.Words](label T) *Tab {
	words, key := messages.WordsOf(label)
	t := &Tab{label: words}
	t.texts.set("label", key)
	t.self = t

	return t
}

// Schema adds components to the tab.
func (t *Tab) Schema(components ...Component) *Tab {
	t.components = append(t.components, components...)

	return t
}

// Icon sets the icon before the tab's text.
func (t *Tab) Icon(icon schema.Icon) *Tab {
	t.icon = icon

	return t
}

// Badge sets the badge after the tab's text: words, or a catalog's label,
// which reads in the request's locale.
func (t *Tab) Badge[T i18n.Words](badge T) *Tab {
	var key *i18n.Label
	t.badge, key = messages.WordsOf(badge)
	t.texts.set("badge", key)

	return t
}

// BadgeColor sets the badge's color, gray unless set.
func (t *Tab) BadgeColor(color schema.Color) *Tab {
	t.badgeColor = color

	return t
}

// BadgeCount shows after the tab's text how many items the relationship
// field of relation, a pointer to a relationship's field of the probe,
// holds, as the user picks them, such as a writer's beats:
//
//	form.NewTab("Beats").BadgeCount(&u.Beats)
func (t *Tab) BadgeCount[R any](relation *R) *Tab {
	t.badgeCount = relation

	return t
}

// Columns lays the tab's components out in as many of columns as its
// container fits, one on a narrow screen.
func (t *Tab) Columns(columns int) *Tab {
	t.columns = new(grid.Columns(columns))

	return t
}

// ResponsiveColumns lays the tab's components out in columns that follow the
// container's size.
func (t *Tab) ResponsiveColumns(columns schema.Responsive[int]) *Tab {
	t.columns = new(grid.Counts(columns))

	return t
}

func (t *Tab) key() string {
	return names.Kebab(t.label)
}

func (t *Tab) bindTab(probe *bind.Probe, outer visibility) (schema.Component, []bind.Input, error) {
	what := fmt.Sprintf("the %q tab", t.label)
	shown, err := t.visibility(probe, outer, what)
	children, inputs, childErr := bindChildren(probe, shown, what, t.components)
	tab := &schema.Tab{
		Visibility: shown.schema(),
		Badge:      optional.Of(t.badge),
		BadgeColor: t.badgeColor,
		Children:   children,
		Columns:    t.columns,
		Icon:       t.icon,
		Key:        t.key(),
		Label:      t.label,
	}
	var countErr error
	if t.badgeCount != nil {
		relation, err := probe.Relation(t.badgeCount)
		if err != nil {
			countErr = fmt.Errorf("%s's badge count: %w", what, err)
		} else {
			tab.BadgeCount = new(relation.Name)
		}
	}

	return builtin(schema.BuiltinComponent{Tab: tab}, inputs, errors.Join(err, childErr, countErr))
}
