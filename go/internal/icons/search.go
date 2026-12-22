package icons

import (
	"maps"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/schema"
)

// PerPage is how many icons a page of an icon picker's search holds.
const PerPage = 120

var lucide = sync.OnceValue(func() []schema.Icon { return slices.Sorted(maps.Keys(drawings())) })

// IsDrawn reports whether Lucide or a registered icon set draws icon.
func IsDrawn(icon schema.Icon) bool {
	if _, ok := drawings()[icon]; ok {
		return true
	}
	_, ok := registeredDrawing(icon)

	return ok
}

// Offered returns the icons that a panel of the icon sets sets, by ID,
// offers to pick: the sets' in their order, then Lucide's.
func Offered(sets []string) []schema.Icon {
	var offered []schema.Icon
	for _, set := range sets {
		offered = append(offered, iconsOf(set)...)
	}

	return append(offered, lucide()...)
}

// Options returns the page, from 1, of what search finds among offered, with
// the icons' drawings.
func Options(offered []schema.Icon, search string, page int) schema.IconOptions {
	found := find(offered, search)
	start := min(min(max(page, 1)-1, len(found))*PerPage, len(found))
	end := min(start+PerPage, len(found))
	options := schema.IconOptions{
		Icons:     append([]schema.Icon{}, found[start:end]...),
		IconNodes: Named(found[start:end]...),
		Total:     len(found),
		HasMore:   end < len(found),
	}
	if options.IconNodes == nil {
		options.IconNodes = schema.IconNodes{}
	}

	return options
}

// The order that contract/README.md gives a search, "Find an icon".
func find(offered []schema.Icon, search string) []schema.Icon {
	words := strings.FieldsFunc(strings.ToLower(search), func(r rune) bool { return r == '-' || r == ' ' })
	if len(words) == 0 {
		return offered
	}
	whole := strings.Join(words, "-")
	var ranks [4][]schema.Icon
	for _, icon := range offered {
		name := strings.TrimPrefix(string(icon), "custom:")
		if slices.ContainsFunc(words, func(word string) bool { return !strings.Contains(name, word) }) {
			continue
		}
		rank := 3
		switch {
		case name == whole:
			rank = 0
		case strings.HasPrefix(name, whole):
			rank = 1
		case !slices.ContainsFunc(words, func(word string) bool { return !strings.Contains("-"+name, "-"+word) }):
			rank = 2
		}
		ranks[rank] = append(ranks[rank], icon)
	}

	return slices.Concat(ranks[:]...)
}
