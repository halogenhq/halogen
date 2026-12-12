package halogen

import (
	"slices"

	"halogenhq.dev/halogen/internal/bind"
)

// builtinWidgets are the widgets' components that Halogen draws itself.
var builtinWidgets = []string{"StatsOverviewWidget", "ChartWidget", "TableWidget"}

// renderedByManagersAndWidgets returns the host's components that the
// relation managers' own forms and tables of the resources that booted
// render, and those that draw the widgets of those resources' pages, of the
// panel's home and of its dashboards.
func (p *Panel[U]) renderedByManagersAndWidgets(booted map[AnyResource]bool) []renderedComponent {
	var rendered []renderedComponent
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		if managed, ok := resource.(interface{ relationManagers() []registeredManager }); ok {
			for _, entry := range managed.relationManagers() {
				related, ok := p.resourceOf(entry.manager.relatedModel())
				if !ok || !booted[related] {
					continue
				}
				inner, ok := entry.manager.unbound(related).(interface{ declaredSchema() any })
				if !ok {
					continue
				}
				for _, component := range hostComponentsOf(inner.declaredSchema()) {
					rendered = append(rendered, renderedComponent{owner + "'s " + entry.manager.name() + " relation manager", component, false, plugin})
				}
			}
		}
		if placed, ok := resource.(interface {
			placedWidgets() (header, footer []bind.Widget)
		}); ok {
			header, footer := placed.placedWidgets()
			for _, component := range customWidgets(slices.Concat(header, footer)) {
				rendered = append(rendered, renderedComponent{owner, component, false, plugin})
			}
		}
	}
	for _, component := range customWidgets(p.boundWidgets) {
		rendered = append(rendered, renderedComponent{owner: p.owner("home dashboard", ""), component: component})
	}
	for _, dashboard := range p.dashboards {
		if placed, ok := dashboard.(interface{ dashboardWidgets() []bind.Widget }); ok {
			for _, component := range customWidgets(placed.dashboardWidgets()) {
				rendered = append(rendered, renderedComponent{owner: p.owner(dashboardName(dashboard), ""), component: component})
			}
		}
	}

	return rendered
}

// dashboardWidgets returns the dashboard's widgets, as they bound.
func (d *Dashboard[U, F]) dashboardWidgets() []bind.Widget {
	return d.boundWidgets
}

// customWidgets returns the components of the host's that draw widgets,
// each once.
func customWidgets(widgets []bind.Widget) []string {
	var components []string
	for _, widget := range widgets {
		if !slices.Contains(builtinWidgets, widget.Component) && !slices.Contains(components, widget.Component) {
			components = append(components, widget.Component)
		}
	}

	return components
}
