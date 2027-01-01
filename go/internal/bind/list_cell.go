package bind

import (
	"encoding/json/jsontext"
	"slices"
	"strings"
)

// isNested reports whether items are lists themselves, such as a key-value
// field's pairs in order, which a cell holds as JSON.
func isNested(items []jsontext.Value) bool {
	return slices.ContainsFunc(items, func(item jsontext.Value) bool { return item.Kind() == '[' })
}

// joinList returns the cell that an export writes for items, as
// conformance/vectors/list-cells.json has it: each that separator would split
// is in quotes.
func joinList(items []string, separator string) string {
	// An import trims its items, so a comma alone splits one too where the separator is a comma and a space.
	mark := strings.TrimSpace(separator)
	if mark == "" {
		mark = separator
	}
	for i, item := range items {
		if strings.HasPrefix(item, `"`) || mark != "" && strings.Contains(item, mark) {
			items[i] = `"` + strings.ReplaceAll(item, `"`, `""`) + `"`
		}
	}

	return strings.Join(items, separator)
}

// SplitList returns the items of cell, without the blank ones. An empty
// separator is a comma.
func SplitList(cell, separator string) []string {
	if separator == "" {
		separator = ","
	}
	items := []string{}
	for rest := strings.TrimSpace(cell); rest != ""; rest = strings.TrimSpace(rest) {
		item, after, ok := quotedItem(rest, separator)
		if !ok {
			item, after, _ = strings.Cut(rest, separator)
		}
		if item = strings.TrimSpace(item); item != "" {
			items = append(items, item)
		}
		rest = after
	}

	return items
}

// quotedItem returns the item in quotes that text starts with, and what follows its separator.
func quotedItem(text, separator string) (string, string, bool) {
	rest, ok := strings.CutPrefix(text, `"`)
	if !ok {
		return "", "", false
	}
	var item strings.Builder
	for {
		before, after, closed := strings.Cut(rest, `"`)
		if !closed {
			return "", "", false
		}
		item.WriteString(before)
		if rest, ok = strings.CutPrefix(after, `"`); !ok {
			break
		}
		item.WriteByte('"')
	}
	if after, ok := strings.CutPrefix(rest, separator); ok {
		return item.String(), after, true
	}
	rest = strings.TrimSpace(rest)
	after, ok := strings.CutPrefix(rest, separator)

	return item.String(), after, ok || rest == ""
}
