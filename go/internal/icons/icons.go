// Package icons holds the drawings of Lucide's icons and of the icon sets
// that the application's panels register, which a response sends for the
// icons that it names, and the rules of an icon set. icon-nodes.json is CI's
// copy of lucide-static's file at the release that the contract names, or an
// empty object until CI writes it.
package icons

import (
	"context"
	_ "embed"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strings"
	"sync"

	"go.laravel.com/inertia"

	"halogenhq.dev/halogen/schema"
)

//go:embed icon-nodes.json
var file []byte

var drawings = sync.OnceValue(func() schema.IconNodes {
	nodes := schema.IconNodes{}
	if err := json.Unmarshal(file, &nodes); err != nil {
		panic(fmt.Sprintf("halogen: icon-nodes.json holds no drawings: %v", err))
	}

	return nodes
})

// Of returns the drawings of the icons that values name, Lucide's and those
// of a registered icon set, by the contract's naming rule: an icon is a
// property named icon or ..Icon, or a value of a map named icons. It returns
// nil when they name none.
func Of(values ...any) schema.IconNodes {
	var nodes schema.IconNodes
	var tree any
	// What doesn't encode fails where the response sends it.
	if encoded, err := json.Marshal(values); err != nil || json.Unmarshal(encoded, &tree) != nil {
		return nil
	}
	collect(&nodes, tree)

	return nodes
}

// Undrawn returns the icons that response, a decoded one, names and draws
// nowhere, though Lucide or a registered icon set has their drawings.
func Undrawn(response any) []schema.Icon {
	var nodes schema.IconNodes
	collect(&nodes, response)
	dropCarried(nodes, response)

	return slices.Sorted(maps.Keys(nodes))
}

func dropCarried(nodes schema.IconNodes, value any) {
	drop := func(carried any) {
		carriedNodes, _ := carried.(map[string]any)
		for name := range carriedNodes {
			delete(nodes, schema.Icon(name))
		}
	}
	switch value := value.(type) {
	case []any:
		for _, item := range value {
			dropCarried(nodes, item)
		}
	case map[string]any:
		for name, property := range value {
			labels, object := property.(map[string]any)
			switch {
			case name == "iconNodes" || name == "recordIconNodes":
				drop(property)
			case name == "optionLabels" && object:
				for _, label := range labels {
					drop(label)
				}
			default:
				dropCarried(nodes, property)
			}
		}
	}
}

// Named returns the drawings of icons, or nil when neither Lucide nor a
// registered icon set draws any.
func Named(icons ...schema.Icon) schema.IconNodes {
	var nodes schema.IconNodes
	for _, icon := range icons {
		add(&nodes, icon)
	}

	return nodes
}

// Entry is an icon entry whose value names its icon, or a repeated entry
// with the entries of its items.
type Entry struct {
	name  string
	items []Entry
}

// Entries returns the icon entries of components, an infolist's, that map no
// value to an icon, and the repeated ones.
func Entries(components []schema.Component) []Entry {
	var tree any
	if encoded, err := json.Marshal(components); err != nil || json.Unmarshal(encoded, &tree) != nil {
		return nil
	}

	return entriesIn(tree)
}

func entriesIn(node any) []Entry {
	var found []Entry
	switch node := node.(type) {
	case []any:
		for _, item := range node {
			found = append(found, entriesIn(item)...)
		}
	case map[string]any:
		name, _ := node["name"].(string)
		switch node["component"] {
		case "IconEntry":
			if node["icons"] == nil && node["boolean"] == nil {
				found = append(found, Entry{name: name})
			}
		case "RepeatableEntry":
			found = append(found, Entry{name: name, items: append([]Entry{}, entriesIn(node["children"])...)})
		default:
			for _, child := range node {
				found = append(found, entriesIn(child)...)
			}
		}
	}

	return found
}

// OfRecord returns the drawings of the icons that values, a record's by
// entry name, name in entries, and of those that the entries have on the
// record, or nil for none.
func OfRecord(entries []Entry, values map[string]jsontext.Value) schema.IconNodes {
	var nodes schema.IconNodes
	addValues(&nodes, entries, values)

	return nodes
}

func addValues(nodes *schema.IconNodes, entries []Entry, values map[string]jsontext.Value) {
	var states map[string]schema.EntryState
	if encoded := values[schema.EntryStatesKey]; len(encoded) > 0 && json.Unmarshal(encoded, &states) == nil {
		for _, state := range states {
			add(nodes, state.Icon)
		}
	}
	for _, entry := range entries {
		addValue(nodes, entry, values[entry.name])
	}
}

func addValue(nodes *schema.IconNodes, entry Entry, encoded jsontext.Value) {
	if entry.items == nil {
		for _, icon := range InValue(encoded) {
			add(nodes, icon)
		}
		return
	}
	var items []schema.EntryStates
	if len(encoded) == 0 || json.Unmarshal(encoded, &items) != nil {
		return
	}
	for _, item := range items {
		addValues(nodes, entry.items, item.Values)
	}
}

// InValue returns the icon that value names, or those of a list's items.
func InValue(value jsontext.Value) []schema.Icon {
	switch value.Kind() {
	case '"':
		var icon schema.Icon
		_ = json.Unmarshal(value, &icon)

		return []schema.Icon{icon}
	case '[':
		var icons []schema.Icon
		_ = json.Unmarshal(value, &icons)

		return icons
	default:
		return nil
	}
}

// Merge returns the drawings of every one of nodes.
func Merge(nodes ...schema.IconNodes) schema.IconNodes {
	var merged schema.IconNodes
	for _, nodes := range nodes {
		if merged == nil {
			merged = maps.Clone(nodes)
			continue
		}
		maps.Copy(merged, nodes)
	}

	return merged
}

// Prop returns a page's iconNodes, the drawings of the icons that values
// name, which a partial reload that leaves them out doesn't collect.
func Prop(values ...any) *inertia.Prop {
	return inertia.Lazy(func(context.Context) (schema.IconNodes, error) { return Of(values...), nil })
}

func collect(nodes *schema.IconNodes, value any) {
	switch value := value.(type) {
	case []any:
		for _, item := range value {
			collect(nodes, item)
		}
	case map[string]any:
		for name, property := range value {
			icon, text := property.(string)
			icons, object := property.(map[string]any)
			switch {
			case text && (name == "icon" || strings.HasSuffix(name, "Icon")):
				add(nodes, schema.Icon(icon))
			case object && name == "icons":
				for _, icon := range icons {
					name, _ := icon.(string)
					add(nodes, schema.Icon(name))
				}
			default:
				collect(nodes, property)
			}
		}
	}
}

func add(nodes *schema.IconNodes, icon schema.Icon) {
	drawing, ok := drawings()[icon]
	if !ok {
		drawing, ok = registeredDrawing(icon)
	}
	if !ok {
		return
	}
	if *nodes == nil {
		*nodes = schema.IconNodes{}
	}
	(*nodes)[icon] = drawing
}

// Element is an SVG element of a drawing: its tag, such as path, and its
// attributes.
type Element struct {
	Tag        string
	Attributes map[string]string
}

// Elements returns the elements of drawing, in order, or nil for a drawing
// that isn't one.
func Elements(drawing jsontext.Value) []Element {
	var pairs [][2]jsontext.Value
	if json.Unmarshal(drawing, &pairs) != nil {
		return nil
	}
	elements := make([]Element, len(pairs))
	for i, pair := range pairs {
		if json.Unmarshal(pair[0], &elements[i].Tag) != nil || json.Unmarshal(pair[1], &elements[i].Attributes) != nil {
			return nil
		}
	}

	return elements
}
