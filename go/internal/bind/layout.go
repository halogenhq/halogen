package bind

import (
	"slices"

	"halogenhq.dev/halogen/schema"
)

// ShownLayout returns layout with only the columns for which shown holds,
// and without the layouts that are left without a column.
func ShownLayout(layout []schema.ColumnLayout, shown func(name string) bool) []schema.ColumnLayout {
	var kept []schema.ColumnLayout
	for _, part := range layout {
		if part.Type == schema.ColumnLayoutTypeColumn {
			if part.Name != nil && shown(*part.Name) {
				kept = append(kept, part)
			}
			continue
		}
		part.Components = ShownLayout(part.Components, shown)
		if len(part.Components) > 0 {
			kept = append(kept, part)
		}
	}

	return kept
}

// ShownColumnGroups returns groups with only the columns for which shown
// holds, and without the groups that are left without a column.
func ShownColumnGroups(groups []schema.ColumnGroup, shown func(name string) bool) []schema.ColumnGroup {
	var kept []schema.ColumnGroup
	for _, group := range groups {
		group.Columns = slices.DeleteFunc(slices.Clone(group.Columns), func(name string) bool { return !shown(name) })
		if len(group.Columns) > 0 {
			kept = append(kept, group)
		}
	}

	return kept
}
