package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// A page's props are a go/schema page type, which embeds the shared props
// as the contract describes a whole page. Inertia gives a page's own prop
// precedence over a shared one of the same name, so a page sends only its
// own props: what the type's embedded SharedProps holds stays the panel's.

// sharedKeys are the props that every page shares, by their names on the
// wire.
var sharedKeys = jsonNames(reflect.TypeFor[schema.SharedProps]())

// jsonNames returns the names that encoding/json/v2 gives the fields of the
// struct t.
func jsonNames(t reflect.Type) []string {
	var names []string
	for i := range t.NumField() {
		name, _, _ := strings.Cut(t.Field(i).Tag.Get("json"), ",")
		if name != "" && name != "-" {
			names = append(names, name)
		}
	}

	return names
}

// render renders the page component with page, a go/schema page type that
// holds its props, without the shared props, and with lazy, the props that
// the page sends as Inertia's props of their own kind, such as a once prop,
// in place of the type's.
func render(component string, page any, lazy inertia.Props) *web.Response {
	props, err := pageProps(page)
	if err != nil {
		return web.Fail(err)
	}
	maps.Copy(props, lazy)

	return inertia.Render(component, props)
}

// pageProps returns the props that page holds, as the contract writes them,
// without the shared props.
func pageProps(page any) (inertia.Props, error) {
	encoded, err := json.Marshal(page)
	if err != nil {
		return nil, err
	}
	var fields map[string]jsontext.Value
	if err := json.Unmarshal(encoded, &fields); err != nil {
		return nil, err
	}
	props := inertia.Props{}
	for name, value := range fields {
		if !slices.Contains(sharedKeys, name) {
			props[name] = value
		}
	}

	return props, nil
}
