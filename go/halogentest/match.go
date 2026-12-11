package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strconv"
	"strings"
)

// match compares actual with want, where "$any" matches any value and an object with "$etc": true
// allows keys that it doesn't name, and adds a problem for each difference, at its path.
func match(want, actual any, at string, problems *[]string) {
	if want == "$any" {
		return
	}
	switch want := want.(type) {
	case map[string]any:
		object, ok := actual.(map[string]any)
		if !ok {
			break
		}
		etc := want["$etc"] == true
		for _, key := range slices.Sorted(maps.Keys(want)) {
			if key == "$etc" {
				continue
			}
			value, ok := object[key]
			if !ok {
				*problems = append(*problems, fmt.Sprintf("%s.%s is missing", at, key))
				continue
			}
			match(want[key], value, at+"."+key, problems)
		}
		if !etc {
			for _, key := range slices.Sorted(maps.Keys(object)) {
				if _, named := want[key]; !named {
					*problems = append(*problems, fmt.Sprintf("%s.%s is unexpected: %s", at, key, encode(object[key])))
				}
			}
		}
		return
	case []any:
		list, ok := actual.([]any)
		if !ok || len(list) != len(want) {
			break
		}
		for i := range want {
			match(want[i], list[i], fmt.Sprintf("%s[%d]", at, i), problems)
		}
		return
	}
	if !reflect.DeepEqual(want, actual) {
		*problems = append(*problems, fmt.Sprintf("%s is %s, not %s", at, encode(actual), encode(want)))
	}
}

// difference returns the JSON pointer of the first place where actual differs from expected, under
// path, or "" when they are equal.
func difference(expected, actual any, path string) (string, bool) {
	switch expected := expected.(type) {
	case map[string]any:
		object, ok := actual.(map[string]any)
		if !ok {
			return path, true
		}
		keys := slices.Sorted(maps.Keys(expected))
		for key := range object {
			if _, ok := expected[key]; !ok {
				keys = append(keys, key)
			}
		}
		slices.Sort(keys)
		for _, key := range slices.Compact(keys) {
			want, inExpected := expected[key]
			got, inActual := object[key]
			if !inExpected || !inActual {
				return path + "/" + escape(key), true
			}
			if at, differs := difference(want, got, path+"/"+escape(key)); differs {
				return at, true
			}
		}
		return "", false
	case []any:
		list, ok := actual.([]any)
		if !ok || len(list) != len(expected) {
			return path, true
		}
		for i := range expected {
			if at, differs := difference(expected[i], list[i], path+"/"+strconv.Itoa(i)); differs {
				return at, true
			}
		}
		return "", false
	default:
		if reflect.DeepEqual(expected, actual) {
			return "", false
		}
		return path, true
	}
}

// pointer returns the value at the JSON pointer in value, and whether there is one.
func pointer(value any, at string) (any, bool) {
	if at == "" {
		return value, true
	}
	for _, token := range strings.Split(strings.TrimPrefix(at, "/"), "/") {
		token = unescape(token)
		switch node := value.(type) {
		case map[string]any:
			next, ok := node[token]
			if !ok {
				return nil, false
			}
			value = next
		case []any:
			i, err := strconv.Atoi(token)
			if err != nil || i < 0 || i >= len(node) {
				return nil, false
			}
			value = node[i]
		default:
			return nil, false
		}
	}

	return value, true
}

// replace sets the value at the JSON pointer in value, whose parent must be there.
func replace(value any, at string, with any) error {
	slash := strings.LastIndex(at, "/")
	if slash < 0 {
		return fmt.Errorf("%q isn't a JSON pointer", at)
	}
	parent, ok := pointer(value, at[:slash])
	if !ok {
		return fmt.Errorf("%s has no parent to go in", at)
	}
	key := unescape(at[slash+1:])
	switch node := parent.(type) {
	case map[string]any:
		node[key] = with
	case []any:
		i, err := strconv.Atoi(key)
		if err != nil || i < 0 || i >= len(node) {
			return fmt.Errorf("%s is past its list", at)
		}
		node[i] = with
	default:
		return fmt.Errorf("%s has no object or list to go in", at)
	}

	return nil
}

func escape(token string) string {
	return strings.NewReplacer("~", "~0", "/", "~1").Replace(token)
}

func unescape(token string) string {
	return strings.NewReplacer("~1", "/", "~0", "~").Replace(token)
}

// decode reads JSON into a value of maps, lists, strings, float64 numbers, booleans and nil.
func decode(data []byte) (any, error) {
	var value any
	err := json.Unmarshal(data, &value)

	return value, err
}

// encode writes a value as JSON, for a message.
func encode(value any) string {
	data, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		return fmt.Sprintf("%v", value)
	}

	return string(data)
}
