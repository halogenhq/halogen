package admin

//#region getting-started/tutorial/products-9
import (
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type status interface {
	~string
	Label() string
	Color() schema.Color
	Icon() schema.Icon
}

func statusLabels[S status](values []S) []i18n.ValueLabel {
	labels := make([]i18n.ValueLabel, len(values))
	for i, s := range values {
		labels[i] = table.ValueLabel(s, s.Label())
	}
	return labels
}

func statusColors[S status](values []S) []schema.ValueColor {
	colors := make([]schema.ValueColor, len(values))
	for i, s := range values {
		colors[i] = table.ValueColor(s, s.Color())
	}
	return colors
}

func buttonColors[S status](values []S) map[string]schema.Color {
	colors := make(map[string]schema.Color, len(values))
	for _, s := range values {
		colors[string(s)] = s.Color()
	}
	return colors
}

func buttonIcons[S status](values []S) map[string]schema.Icon {
	icons := make(map[string]schema.Icon, len(values))
	for _, s := range values {
		icons[string(s)] = s.Icon()
	}
	return icons
}

//#endregion getting-started/tutorial/products-9
