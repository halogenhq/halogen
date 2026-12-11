package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// Adjustment is what one component of a bound form changes for each
// request: whether the user sees it at all, as a layout's VisibleFor
// decides, and the props that the request gives it, such as a label from a
// catalog in the request's locale or a picker's seconds by the panel's
// FormDefaults. Path is the component's place in the form: its index among
// the form's components, then among its parent's children, and so on down.
type Adjustment struct {
	Path []int
	// VisibleFor, when set, reports whether the user on ctx sees the
	// component, which the form leaves out with everything in it otherwise.
	VisibleFor func(ctx context.Context) (bool, error)
	// Props, when set, returns the props that the component takes for the
	// request on ctx, or none.
	Props func(ctx context.Context) (map[string]any, error)
}

// Adjust returns form with the adjustments of its components for the
// request on ctx: without the components that their VisibleFor leaves out,
// and with the props that the others take. It reads the form as it was
// bound, so it runs before anything that leaves fields out.
func Adjust(ctx context.Context, adjustments []Adjustment, form schema.Form) (schema.Form, error) {
	dropped := map[string]bool{}
	props := map[string]map[string]jsontext.Value{}
	for _, adjustment := range adjustments {
		key := pathKey(adjustment.Path)
		if adjustment.VisibleFor != nil {
			visible, err := adjustment.VisibleFor(ctx)
			if err != nil {
				return schema.Form{}, err
			}
			if !visible {
				dropped[key] = true
				continue
			}
		}
		if adjustment.Props == nil {
			continue
		}
		set, err := adjustment.Props(ctx)
		if err != nil {
			return schema.Form{}, err
		}
		for name, value := range set {
			encoded, err := json.Marshal(value)
			if err != nil {
				return schema.Form{}, err
			}
			if props[key] == nil {
				props[key] = map[string]jsontext.Value{}
			}
			props[key][name] = encoded
		}
	}
	if len(dropped) == 0 && len(props) == 0 {
		return form, nil
	}
	within := map[string]bool{}
	for key := range dropped {
		markWithin(within, key)
	}
	for key := range props {
		markWithin(within, key)
	}
	components, err := adjusted(form.Components, nil, dropped, props, within)
	form.Components = components

	return form, err
}

// adjusted returns components, at path in the form, without the dropped ones
// and with their props set, going down only into the components that hold
// an adjusted one.
func adjusted(components []schema.Component, path []int, dropped map[string]bool, props map[string]map[string]jsontext.Value, within map[string]bool) ([]schema.Component, error) {
	changed := make([]schema.Component, 0, len(components))
	for i, component := range components {
		at := append(slices.Clone(path), i)
		key := pathKey(at)
		if dropped[key] {
			continue
		}
		if set, ok := props[key]; ok {
			component.Props = maps.Clone(component.Props)
			maps.Copy(component.Props, set)
		}
		if within[key] {
			var children []schema.Component
			if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
				kept, err := adjusted(children, at, dropped, props, within)
				if err != nil {
					return nil, err
				}
				encoded, err := json.Marshal(kept)
				if err != nil {
					return nil, err
				}
				setProp(&component, "children", encoded)
			}
		}
		changed = append(changed, component)
	}

	return changed, nil
}

// markWithin marks each component above the one at key, whose children
// hold an adjusted component.
func markWithin(within map[string]bool, key string) {
	for i := strings.LastIndexByte(key, '/'); i > 0; i = strings.LastIndexByte(key, '/') {
		key = key[:i]
		within[key] = true
	}
}

// pathKey writes path as text, such as /0/3/1.
func pathKey(path []int) string {
	var key strings.Builder
	for _, i := range path {
		key.WriteByte('/')
		key.WriteString(strconv.Itoa(i))
	}

	return key.String()
}

// LockAll makes every field of inputs read-only for the user, as a form
// that its DisabledWhen locks is: the pages show each one read-only, and the
// server neither validates nor writes any of them.
func (a Access) LockAll(inputs []Input) Access {
	readOnly := maps.Clone(a.readOnly)
	if readOnly == nil {
		readOnly = map[string]bool{}
	}
	for _, input := range inputs {
		if !a.hidden[input.Field.Column] {
			readOnly[input.Field.Column] = true
		}
	}
	a.readOnly = readOnly

	return a
}

// AttributeIn returns what the validation messages of the request on ctx
// name the field by: its AttributeFunc's, for a field labelled from a
// catalog, or else its Attribute.
func (i Input) AttributeIn(ctx context.Context) string {
	if i.AttributeFunc != nil {
		return i.AttributeFunc(ctx)
	}

	return i.Attribute
}

// FormDefaults are the settings that a panel's forms give the fields that
// set none of their own, for the request that the panel serves.
type FormDefaults struct {
	// WithoutTrim keeps the whitespace at the ends of a text field's value.
	WithoutTrim bool
	// WithoutSeconds leaves the seconds out of the pickers.
	WithoutSeconds bool
	// LiveValidation validates each field as the user leaves it.
	LiveValidation bool
}

// formDefaultsKey is the context key of a request's FormDefaults.
type formDefaultsKey struct{}

// WithFormDefaults returns a copy of ctx whose forms take defaults.
func WithFormDefaults(ctx context.Context, defaults FormDefaults) context.Context {
	return context.WithValue(ctx, formDefaultsKey{}, defaults)
}

// FormDefaultsOf returns the defaults of the forms of ctx's request, or the
// ones that a panel has unless it sets others, outside a panel's request.
func FormDefaultsOf(ctx context.Context) FormDefaults {
	defaults, _ := ctx.Value(formDefaultsKey{}).(FormDefaults)

	return defaults
}
