package halogen

import (
	"slices"

	"halogenhq.dev/halogen/internal/bind"
)

var builtinWidgets = []string{"StatsOverviewWidget", "ChartWidget", "TableWidget", "CalendarWidget", "PlannerWidget"}

func (p *panel) renderedByManagersAndWidgets(booted map[*resource]bool) []renderedComponent {
	var rendered []renderedComponent
	for i, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		plugin := p.checks.pluginOf(func(plugin installedPlugin) [2]int { return plugin.resources }, i)
		owner := p.owner(resource.Labels().Slug+" resource", plugin)
		for _, entry := range resource.relationManagers() {
			related, ok := p.resourceOf(entry.manager.relatedModel())
			if !ok || !booted[related] {
				continue
			}
			inner := entry.manager.unbound(related)
			if inner == nil {
				continue
			}
			for _, component := range hostComponentsOf(inner.declaredSchema()) {
				rendered = append(rendered, renderedComponent{owner + "'s " + entry.manager.name() + " relation manager", component, false, plugin})
			}
		}
		header, footer := resource.placedWidgets()
		for _, component := range customWidgets(slices.Concat(header, footer)) {
			rendered = append(rendered, renderedComponent{owner, component, false, plugin})
		}
	}
	for _, component := range customWidgets(p.boundWidgets) {
		rendered = append(rendered, renderedComponent{owner: p.owner("home dashboard", ""), component: component})
	}
	for _, dashboard := range p.dashboards {
		for _, component := range customWidgets(dashboard.boundWidgets) {
			rendered = append(rendered, renderedComponent{owner: p.owner(dashboardName(dashboard), ""), component: component})
		}
	}

	return rendered
}

func customWidgets(widgets []bind.Widget) []string {
	var components []string
	for _, widget := range widgets {
		if !slices.Contains(builtinWidgets, widget.Component) && !slices.Contains(components, widget.Component) {
			components = append(components, widget.Component)
		}
	}

	return components
}
