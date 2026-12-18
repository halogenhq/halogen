package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

// A product's and an order's statuses each implement it.
type status interface {
	~string
	Label() string
	Color() schema.Color
	Icon() schema.Icon
}

func statusOptions[S status](statuses []S) []schema.SelectOption {
	options := make([]schema.SelectOption, 0, len(statuses))
	for _, s := range statuses {
		options = append(options, form.Option(string(s), s.Label()))
	}

	return options
}

func statusLabels[S status](statuses []S) []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, 0, len(statuses))
	for _, s := range statuses {
		labels = append(labels, table.ValueLabel(s, s.Label()))
	}

	return labels
}

func statusColors[S status](statuses []S) []schema.ValueColor {
	colors := make([]schema.ValueColor, 0, len(statuses))
	for _, s := range statuses {
		colors = append(colors, table.ValueColor(s, s.Color()))
	}

	return colors
}

// By their values, as a form's buttons read them.
func statusButtonColors[S status](statuses []S) map[string]schema.Color {
	colors := make(map[string]schema.Color, len(statuses))
	for _, s := range statuses {
		colors[string(s)] = s.Color()
	}

	return colors
}

// By their values, as a form's buttons read them.
func statusIcons[S status](statuses []S) map[string]schema.Icon {
	icons := make(map[string]schema.Icon, len(statuses))
	for _, s := range statuses {
		icons[string(s)] = s.Icon()
	}

	return icons
}
