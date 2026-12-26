// Package enums checks the values of the wire's enums, which Go takes any
// untyped string for, against those that the contract lists.
package enums

import (
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"reflect"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/schema"
)

// An enum is a definition that is an enum, or a oneOf of constants alone. One that takes a pattern too, as a color
// does, is open.
var values = sync.OnceValue(func() map[string][]string {
	// What only a builder takes, which the contract doesn't have.
	found := map[string][]string{
		"SearchMode": {string(schema.SearchModeContains), string(schema.SearchModeTrigram), string(schema.SearchModeFullText), string(schema.SearchModeEngine)},
		"ThemeMode":  {string(schema.ThemeModeLight), string(schema.ThemeModeDark), string(schema.ThemeModeSystem)},
	}
	names, err := fs.Glob(schema.Contract(), "*.schema.json")
	if err != nil {
		panic(err)
	}
	for _, name := range names {
		var file struct {
			Defs map[string]definition `json:"$defs"`
		}
		data, err := fs.ReadFile(schema.Contract(), name)
		if err != nil {
			panic(err)
		}
		if err := json.Unmarshal(data, &file); err != nil {
			panic(fmt.Errorf("halogen: the contract's %s: %w", name, err))
		}
		for name, definition := range file.Defs {
			if listed := definition.constants(); listed != nil {
				found[name] = listed
			}
		}
	}

	return found
})

type definition struct {
	Enum  []any `json:"enum"`
	OneOf []struct {
		Const any `json:"const"`
	} `json:"oneOf"`
}

func (d definition) constants() []string {
	listed := d.Enum
	for _, option := range d.OneOf {
		listed = append(listed, option.Const)
	}
	var texts []string
	for _, value := range listed {
		text, ok := value.(string)
		if !ok {
			return nil
		}
		texts = append(texts, text)
	}

	return texts
}

// Of returns the values that an enum of package schema lists, nil for any other type.
func Of(t reflect.Type) []string {
	if t.Kind() != reflect.String || t.PkgPath() != reflect.TypeFor[schema.Component]().PkgPath() {
		return nil
	}

	return values()[t.Name()]
}

// Unknown is a value that its enum doesn't list.
type Unknown struct {
	// Component is the component that holds it, such as "the title TextInput",
	// or "" outside one.
	Component string
	Type      reflect.Type
	Value     string
}

func (u Unknown) Error() string {
	owner := ""
	if u.Component != "" {
		owner = u.Component + ": "
	}
	known := Of(u.Type)
	if near := nearest(u.Value, known); near != "" {
		return fmt.Sprintf("%s%q isn't a schema.%s: did you mean %q?", owner, u.Value, u.Type.Name(), near)
	}

	return fmt.Sprintf("%s%q isn't a schema.%s, which is one of %s", owner, u.Value, u.Type.Name(), strings.Join(known, ", "))
}

// In returns every value within value that its enum doesn't list, each once.
// An open component, column or filter is read as the built-in that it is.
func In(value any) []error {
	w := walk{}
	w.value(reflect.ValueOf(value), "")

	return w.found
}

type walk struct {
	found []error
}

func (w *walk) value(v reflect.Value, component string) {
	switch v.Kind() {
	case reflect.Pointer, reflect.Interface:
		if !v.IsNil() {
			w.value(v.Elem(), component)
		}
	case reflect.Slice, reflect.Array:
		if v.Type().Elem().Kind() == reflect.Uint8 {
			return
		}
		for i := range v.Len() {
			w.value(v.Index(i), component)
		}
	case reflect.Map:
		for _, key := range v.MapKeys() {
			w.value(key, component)
			w.value(v.MapIndex(key), component)
		}
	case reflect.Struct:
		if own, name, ok := typed(v); ok {
			w.value(own, name)
			return
		}
		for field, value := range v.Fields() {
			if field.IsExported() {
				w.value(value, component)
			}
		}
	case reflect.String:
		text := v.String()
		if known := Of(v.Type()); text == "" || known == nil || slices.Contains(known, text) {
			return
		}
		if unknown := (Unknown{component, v.Type(), text}); !slices.Contains(w.found, error(unknown)) {
			w.found = append(w.found, unknown)
		}
	default:
	}
}

// nearest returns the one of known that a slip of value's spelling is, or "".
func nearest(value string, known []string) string {
	found, least := "", max(2, len(value)/3)+1
	for _, other := range known {
		if edits := distance(value, other); edits < least {
			found, least = other, edits
		}
	}

	return found
}

// The Levenshtein distance.
func distance(a, b string) int {
	row := make([]int, len(b)+1)
	for j := range row {
		row[j] = j
	}
	for i := range len(a) {
		diagonal := row[0]
		row[0] = i + 1
		for j := range len(b) {
			substituted := diagonal
			if a[i] != b[j] {
				substituted++
			}
			diagonal = row[j+1]
			row[j+1] = min(substituted, row[j]+1, diagonal+1)
		}
	}

	return row[len(b)]
}
