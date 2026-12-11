package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// status is an enum that the panel shows with its label, color and icon
// wherever it shows it, as a product's and an order's statuses.
type status interface {
	~string
	Label() string
	Color() schema.Color
	Icon() schema.Icon
}

// statusOptions are statuses as a filter offers them.
func statusOptions[S status](statuses []S) []schema.SelectOption {
	options := make([]schema.SelectOption, 0, len(statuses))
	for _, s := range statuses {
		options = append(options, form.Option(string(s), s.Label()))
	}

	return options
}

// statusLabels are the labels of statuses, as a list's badge shows them.
func statusLabels[S status](statuses []S) []schema.ValueLabel {
	labels := make([]schema.ValueLabel, 0, len(statuses))
	for _, s := range statuses {
		labels = append(labels, table.ValueLabel(s, s.Label()))
	}

	return labels
}

// statusColors are the colors of statuses, as a list's badge shows them.
func statusColors[S status](statuses []S) []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(statuses))
	for _, s := range statuses {
		colors = append(colors, table.ValueColor(s, s.Color()))
	}

	return colors
}

// statusButtonColors are the colors of statuses by their values, as a form's
// buttons show the chosen one.
func statusButtonColors[S status](statuses []S) map[string]schema.Color {
	colors := make(map[string]schema.Color, len(statuses))
	for _, s := range statuses {
		colors[string(s)] = s.Color()
	}

	return colors
}

// statusIcons are the icons of statuses by their values, as a form's buttons
// show them.
func statusIcons[S status](statuses []S) map[string]schema.Icon {
	icons := make(map[string]schema.Icon, len(statuses))
	for _, s := range statuses {
		icons[string(s)] = s.Icon()
	}

	return icons
}
