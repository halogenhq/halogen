package halogen

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/dashboardlayouts"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// DashboardLayoutStore keeps how each user arranges the dashboards, which
// package dashboardlayouts implements over a table of the application's
// database: one layout of a dashboard for each user, by the panel's scope
// and the dashboard's path below the panel, "" for its home. A user is their
// key as text.
type DashboardLayoutStore interface {
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// Get returns user's layout of the dashboard, or false without one.
	Get(ctx context.Context, user, scope, dashboard string) ([]dashboardlayouts.Widget, bool, error)
	// Put stores widgets as user's layout of the dashboard, in place of the
	// one before.
	Put(ctx context.Context, user, scope, dashboard string, widgets []dashboardlayouts.Widget) error
	// Delete drops user's layout of the dashboard.
	Delete(ctx context.Context, user, scope, dashboard string) error
}

// DashboardLayouts lets each user move, add, remove and widen the widgets of
// a dashboard, unless it is WithoutLayouts, and keeps their layout in store:
//
//	admin.DashboardLayouts(dashboardlayouts.New("dashboard_layouts"))
//
// A widget that the application adds shows in its declared place to those
// who have a layout too, unless it is HiddenByDefault. Each tenant keeps its
// own layouts.
func (p *Panel[U]) DashboardLayouts(store DashboardLayoutStore) *Panel[U] {
	p.engine.checks.sets("DashboardLayouts")
	p.engine.dashboardLayouts = storeOrNone(store)

	return p
}

// WithoutLayouts shows the dashboard to every user as it is declared, in a
// panel with DashboardLayouts.
func (d *Dashboard[U, F]) WithoutLayouts() *Dashboard[U, F] {
	d.engine.withoutLayouts = true

	return d
}

const mostPlacedWidgets = 200

type layoutInput struct {
	Widgets []shownWidget `json:"widgets"`
	Hidden  []string      `json:"hidden"`
}

type shownWidget struct {
	Name       string `json:"name"`
	ColumnSpan any    `json:"columnSpan"`
}

// Rules has each widget named.
func (w *shownWidget) Rules() validation.Rules {
	return validation.For(w, validate.Worded(rule.Field(&w.Name, rule.Required))...)
}

func (d *dashboard) keepsLayouts(panel *panel) bool {
	return panel.dashboardLayouts != nil && !d.withoutLayouts
}

func (d *dashboard) layoutPath() string {
	return strings.TrimPrefix(d.path(), "/")
}

// Every widget that the dashboard shows or offers, whoever may see it.
func (d *dashboard) placedWidgets(panel *panel) []bind.Widget {
	if !d.isHome() {
		return d.boundWidgets
	}

	return slices.Concat(d.boundWidgets, panel.homeWidgets(d.boundWidgets, d.without))
}

func (d *dashboard) declaredLayout(panel *panel) []dashboardlayouts.Widget {
	placed := d.placedWidgets(panel)
	declared := make([]dashboardlayouts.Widget, len(placed))
	for i, widget := range placed {
		declared[i] = dashboardlayouts.Widget{Name: widget.Name, Hidden: widget.HiddenByDefault}
	}

	return declared
}

// userLayout returns what the page of the user's own layout has beside its widgets, or nil where nobody arranges them.
func (d *dashboard) userLayout(r *web.Request, panel *panel) (*userLayout, error) {
	user := auth.ID(r)
	if !d.keepsLayouts(panel) || user == "" {
		return nil, nil
	}
	stored, customized, err := panel.dashboardLayouts.Get(r, user, viewScope(r, panel.rowsPath()), d.layoutPath())
	if err != nil {
		return nil, err
	}

	return &userLayout{stored: stored, isCustomized: customized}, nil
}

type userLayout struct {
	stored       []dashboardlayouts.Widget
	isCustomized bool
}

// arrange splits widgets, those that the user may see as declared, into the ones to show and the ones to offer.
func (l *userLayout) arrange(declared []dashboardlayouts.Widget, widgets []schema.Widget, url string) ([]schema.Widget, *schema.DashboardLayout) {
	shown := make([]schema.Widget, 0, len(widgets))
	for _, placed := range arranged(declared, l.stored) {
		at := slices.IndexFunc(widgets, func(widget schema.Widget) bool { return widget.Name == placed.Name })
		if placed.Hidden || at < 0 {
			continue
		}
		widget := widgets[at]
		if placed.ColumnSpan != nil {
			widget.ColumnSpan = new(schema.NewResponsive(*placed.ColumnSpan))
		}
		shown = append(shown, widget)
	}
	layout := &schema.DashboardLayout{Hidden: []schema.Widget{}, URL: url}
	for _, widget := range widgets {
		if slices.ContainsFunc(shown, func(one schema.Widget) bool { return one.Name == widget.Name }) {
			continue
		}
		if at := indexNamed(l.stored, widget.Name); at >= 0 && l.stored[at].ColumnSpan != nil {
			widget.ColumnSpan = new(schema.NewResponsive(*l.stored[at].ColumnSpan))
		}
		layout.Hidden = append(layout.Hidden, widget)
	}
	if l.isCustomized {
		layout.IsCustomized = new(true)
	}

	return shown, layout
}

func (d *dashboard) updateLayout(r *web.Request, panel *panel) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	var input layoutInput
	if err := r.ValidateInto(&input, validate.Worded(
		rule.Field(&input.Widgets, rule.Present, rule.List, rule.Max(mostPlacedWidgets)),
		rule.Field(&input.Hidden, rule.Present, rule.List, rule.Max(mostPlacedWidgets), rule.Each(rule.Required)),
	)...); err != nil {
		return web.Fail(err)
	}
	sent := make([]dashboardlayouts.Widget, 0, len(input.Widgets)+len(input.Hidden))
	for i, widget := range input.Widgets {
		if indexNamed(sent, widget.Name) >= 0 {
			return refusedLayout(r, panel, fmt.Sprintf("widgets.%d.name", i), "validation.distinct")
		}
		span, ok := chosenSpan(widget.ColumnSpan)
		if !ok {
			return refusedLayout(r, panel, fmt.Sprintf("widgets.%d.columnSpan", i), "validation.in")
		}
		sent = append(sent, dashboardlayouts.Widget{Name: widget.Name, ColumnSpan: span})
	}
	for i, name := range input.Hidden {
		if indexNamed(sent, name) >= 0 {
			return refusedLayout(r, panel, fmt.Sprintf("hidden.%d", i), "validation.distinct")
		}
		sent = append(sent, dashboardlayouts.Widget{Name: name, Hidden: true})
	}
	var denied []string
	for _, widget := range d.placedWidgets(panel) {
		visible, err := panel.canViewWidget(r, widget)
		if err != nil {
			return web.Fail(err)
		}
		if !visible {
			denied = append(denied, widget.Name)
		}
	}
	user, scope, path := auth.ID(r), viewScope(r, panel.rowsPath()), d.layoutPath()
	stored, _, err := panel.dashboardLayouts.Get(r, user, scope, path)
	if err != nil {
		return web.Fail(err)
	}
	if err := panel.dashboardLayouts.Put(r, user, scope, path, keptLayout(d.declaredLayout(panel), denied, stored, sent)); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

func refusedLayout(r *web.Request, panel *panel, field, message string) *web.Response {
	return web.Invalid(field, panel.trans(r, message, map[string]string{"attribute": field}))
}

func chosenSpan(value any) (*schema.ColumnSpan, bool) {
	if value == nil {
		return nil, true
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, false
	}
	var span schema.ColumnSpan
	if err := json.Unmarshal(encoded, &span); err != nil {
		return nil, false
	}

	return &span, true
}

func (d *dashboard) destroyLayout(r *web.Request, panel *panel) *web.Response {
	if err := d.authorize(r); err != nil {
		return web.Fail(err)
	}
	if err := panel.dashboardLayouts.Delete(r, auth.ID(r), viewScope(r, panel.rowsPath()), d.layoutPath()); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

// arranged returns every declared widget, the shown ones in the user's order. The application changes its widgets after a
// layout was stored: one that it adds comes in its declared place, hidden when it is hidden by default.
func arranged(declared, stored []dashboardlayouts.Widget) []dashboardlayouts.Widget {
	placed := knownWidgets(declared, stored)
	for i, widget := range declared {
		if indexNamed(placed, widget.Name) < 0 {
			placed = placeWidget(placed, widget, declared[:i])
		}
	}

	return placed
}

// keptLayout returns what a write stores. A widget that the user may not see is in none of the page's lists, and keeps its
// place.
func keptLayout(declared []dashboardlayouts.Widget, denied []string, stored, sent []dashboardlayouts.Widget) []dashboardlayouts.Widget {
	stored = knownWidgets(declared, stored)
	placed := []dashboardlayouts.Widget{}
	for _, widget := range knownWidgets(declared, sent) {
		if slices.Contains(denied, widget.Name) {
			continue
		}
		if at := indexNamed(stored, widget.Name); widget.ColumnSpan == nil && at >= 0 {
			widget.ColumnSpan = stored[at].ColumnSpan
		}
		placed = append(placed, widget)
	}
	for i, widget := range stored {
		if slices.Contains(denied, widget.Name) {
			placed = placeWidget(placed, widget, stored[:i])
		}
	}

	return placed
}

func knownWidgets(declared, widgets []dashboardlayouts.Widget) []dashboardlayouts.Widget {
	return slices.DeleteFunc(slices.Clone(widgets), func(widget dashboardlayouts.Widget) bool { return indexNamed(declared, widget.Name) < 0 })
}

// placeWidget puts a shown widget after the last of those before it that shows, or first.
func placeWidget(placed []dashboardlayouts.Widget, widget dashboardlayouts.Widget, before []dashboardlayouts.Widget) []dashboardlayouts.Widget {
	if widget.Hidden {
		return append(placed, widget)
	}
	for _, one := range slices.Backward(before) {
		if at := indexNamed(placed, one.Name); at >= 0 && !placed[at].Hidden {
			return slices.Insert(placed, at+1, widget)
		}
	}

	return slices.Insert(placed, 0, widget)
}

func indexNamed(widgets []dashboardlayouts.Widget, name string) int {
	return slices.IndexFunc(widgets, func(widget dashboardlayouts.Widget) bool { return widget.Name == name })
}

func (p *panel) dashboardLayoutProblems() []error {
	var problems []error
	if p.dashboardLayouts != nil && len(p.dashboards) == 0 {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has DashboardLayouts and no dashboard to arrange: add one with Dashboards", p.id))
	}
	for _, dashboard := range p.dashboards {
		if dashboard.keepsLayouts(p) {
			continue
		}
		for _, problem := range hiddenByDefaultProblems(dashboard.placedWidgets(p), "a dashboard with layouts, in a panel with DashboardLayouts") {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's dashboard at %q: %w", p.id, dashboard.path(), problem))
		}
	}

	return problems
}

func hiddenByDefaultProblems(widgets []bind.Widget, where string) []error {
	var problems []error
	for _, widget := range widgets {
		if widget.HiddenByDefault {
			problems = append(problems, widget.Site.At(fmt.Errorf("its widget %s is HiddenByDefault, and nobody can add it there: leave that to %s", widget.Name, where)))
		}
	}

	return problems
}
