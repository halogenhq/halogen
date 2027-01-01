package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// then adds to patch what a hook changed after it, whose paths name the items by where that one left them, and which
// left the form with values.
func then(patch, next schema.FormStatePatch, values map[string]jsontext.Value) schema.FormStatePatch {
	for list := range next.State {
		dropItems(&patch, list)
	}
	// The outer lists come first, whose places the paths of the others name.
	lists := slices.Sorted(maps.Keys(next.Items))
	for _, list := range lists {
		patch = itemsPlaced(patch, list, next.Items[list])
	}
	// A list that was set whole goes whole again.
	for set := range patch.State {
		if slices.ContainsFunc(lists, func(list string) bool { return list == set || isIn(list, set) }) {
			dropItems(&patch, set)
			patch.State[set] = valueAt(values, set)
			dropItems(&next, set)
		}
	}
	patch.State = filled(patch.State, next.State)
	for path, field := range next.Fields {
		shown := patch.Fields[path]
		if field.Options != nil {
			shown.Options = field.Options
		}
		shown.Hidden = orElse(field.Hidden, shown.Hidden)
		shown.Required = orElse(field.Required, shown.Required)
		shown.Disabled = orElse(field.Disabled, shown.Disabled)
		patch.Fields = filled(patch.Fields, map[string]schema.FieldPatch{path: shown})
	}

	return tidied(patch)
}

// An empty map would tell that the hook changed what it didn't.
func tidied(patch schema.FormStatePatch) schema.FormStatePatch {
	return schema.FormStatePatch{
		State: orNil(patch.State), Fields: orNil(patch.Fields), Items: orNil(patch.Items), IconNodes: icons.Of(patch.Fields),
	}
}

func orNil[V any](entries map[string]V) map[string]V {
	if len(entries) == 0 {
		return nil
	}

	return entries
}

func filled[V any](held, with map[string]V) map[string]V {
	if held == nil {
		held = map[string]V{}
	}
	maps.Copy(held, with)

	return held
}

func orElse(value, other *bool) *bool {
	if value != nil {
		return value
	}

	return other
}

// isIn reports whether path is that of a field in an item of the list name.
func isIn(path, name string) bool {
	return strings.HasPrefix(path, name+".")
}

// dropItems leaves out what patch says of the items of the list name, as its items are other ones.
func dropItems(patch *schema.FormStatePatch, name string) {
	maps.DeleteFunc(patch.State, func(path string, _ jsontext.Value) bool { return isIn(path, name) })
	maps.DeleteFunc(patch.Fields, func(path string, _ schema.FieldPatch) bool { return isIn(path, name) })
	maps.DeleteFunc(patch.Items, func(path string, _ []*int) bool { return path == name || isIn(path, name) })
}

// itemsPlaced names what patch says of the items of list by the places that they have after a change of them, from which
// each comes.
func itemsPlaced(patch schema.FormStatePatch, list string, from []*int) schema.FormStatePatch {
	after := map[string]string{}
	for place, before := range from {
		if before != nil {
			after[strconv.Itoa(*before)] = strconv.Itoa(place)
		}
	}
	places := slices.Clone(from)
	if before, ok := patch.Items[list]; ok {
		for i, place := range from {
			if place != nil {
				places[i] = before[*place]
			}
		}
	}
	moved := schema.FormStatePatch{
		State: placedPaths(patch.State, list, after), Fields: placedPaths(patch.Fields, list, after), Items: placedPaths(patch.Items, list, after),
	}
	moved.Items[list] = places

	return moved
}

func placedPaths[V any](entries map[string]V, list string, after map[string]string) map[string]V {
	moved := map[string]V{}
	for path, value := range entries {
		if rest, ok := strings.CutPrefix(path, list+"."); ok {
			before, name, _ := strings.Cut(rest, ".")
			place, stays := after[before]
			if !stays {
				continue
			}
			path = list + "." + place + "." + name
		}
		moved[path] = value
	}

	return moved
}

// applied returns values with what patch changed in them, as the page shows them.
func applied(values map[string]jsontext.Value, patch schema.FormStatePatch, lists map[string]bind.StateList) map[string]jsontext.Value {
	values = maps.Clone(values)
	for _, path := range slices.Sorted(maps.Keys(patch.Items)) {
		var sent []jsontext.Value
		if raw := valueAt(values, path); len(raw) > 0 && json.Unmarshal(raw, &sent) != nil {
			continue
		}
		start, err := json.Marshal(listAt(lists, path).Start)
		if err != nil {
			continue
		}
		items := make([]jsontext.Value, len(patch.Items[path]))
		for i, place := range patch.Items[path] {
			items[i] = start
			if place != nil {
				items[i] = sent[*place]
			}
		}
		if list, err := json.Marshal(items); err == nil {
			setAt(values, path, list)
		}
	}
	for path, value := range patch.State {
		setAt(values, path, value)
	}

	return values
}

func listAt(lists map[string]bind.StateList, path string) bind.StateList {
	name, rest, nested := strings.Cut(path, ".")
	if !nested {
		return lists[name]
	}
	_, rest, _ = strings.Cut(rest, ".")

	return listAt(lists[name].Lists, rest)
}

// valueAt returns the value at path, a field's name or an item's field's path, as sections.1.data.title.
func valueAt(values map[string]jsontext.Value, path string) jsontext.Value {
	name, rest, nested := strings.Cut(path, ".")
	raw := values[name]
	if !nested {
		return raw
	}
	held := map[string]jsontext.Value{}
	if raw.Kind() == '{' {
		if json.Unmarshal(raw, &held) != nil {
			return nil
		}
		return valueAt(held, rest)
	}
	var listed []jsontext.Value
	index, field, _ := strings.Cut(rest, ".")
	at, err := strconv.Atoi(index)
	if err != nil || json.Unmarshal(raw, &listed) != nil || at < 0 || at >= len(listed) || json.Unmarshal(listed[at], &held) != nil {
		return nil
	}

	return valueAt(held, field)
}

// Sets the value at path, a field's name or an item's field's path, as sections.1.data.title.
func setAt(values map[string]jsontext.Value, path string, value jsontext.Value) {
	name, rest, nested := strings.Cut(path, ".")
	if !nested {
		values[name] = value
		return
	}
	var held any
	if raw := values[name]; raw.Kind() == '{' {
		var related map[string]jsontext.Value
		if json.Unmarshal(raw, &related) != nil {
			return
		}
		setAt(related, rest, value)
		held = related
	} else {
		var listed []map[string]jsontext.Value
		index, field, _ := strings.Cut(rest, ".")
		at, err := strconv.Atoi(index)
		if err != nil || json.Unmarshal(raw, &listed) != nil || at < 0 || at >= len(listed) || listed[at] == nil {
			return
		}
		setAt(listed[at], field, value)
		held = listed
	}
	if encoded, err := json.Marshal(held, json.Deterministic(true)); err == nil {
		values[name] = encoded
	}
}

func within(path string, patch schema.FormStatePatch) schema.FormStatePatch {
	return schema.FormStatePatch{
		State: inside(path, patch.State), Fields: inside(path, patch.Fields), Items: inside(path, patch.Items), IconNodes: patch.IconNodes,
	}
}

func inside[V any](path string, entries map[string]V) map[string]V {
	if entries == nil {
		return nil
	}
	moved := make(map[string]V, len(entries))
	for name, value := range entries {
		moved[path+"."+name] = value
	}

	return moved
}
