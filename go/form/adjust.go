package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"slices"
	"strconv"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// adjustProp is the prop that marks a component with what it changes for
// each request while its form binds, which no prop of the contract starts
// with a hyphen to clash with.
const adjustProp = "-adjust"

// adjusting gathers what a form's components change for each request while
// the form binds, each marked on its component until the form knows where
// the component sits.
type adjusting struct {
	adjustments []bind.Adjustment
}

// mark registers adjustment for component, adding to the one that it holds
// already.
func (a *adjusting) mark(component *schema.Component, adjustment bind.Adjustment) {
	if value, ok := component.Props[adjustProp]; ok {
		if i, err := strconv.Atoi(string(value)); err == nil {
			a.adjustments[i] = joinAdjustments(a.adjustments[i], adjustment)
			return
		}
	}
	component.Props = maps.Clone(component.Props)
	component.Props[adjustProp] = jsontext.Value(strconv.Itoa(len(a.adjustments)))
	a.adjustments = append(a.adjustments, adjustment)
}

// placed returns the adjustments of components, each at the place of the
// component that it marks, and components without their marks.
func (a *adjusting) placed(components []schema.Component) ([]bind.Adjustment, []schema.Component, error) {
	if len(a.adjustments) == 0 {
		return nil, components, nil
	}
	var adjustments []bind.Adjustment
	unmarked, _, err := a.unmark(components, nil, &adjustments)

	return adjustments, unmarked, err
}

// unmark returns components, at path in the form, without their marks, and
// whether any held one, adding the adjustment of each marked one to placed.
func (a *adjusting) unmark(components []schema.Component, path []int, placed *[]bind.Adjustment) ([]schema.Component, bool, error) {
	unmarked := slices.Clone(components)
	marked := false
	for i, component := range components {
		at := append(slices.Clone(path), i)
		if value, ok := component.Props[adjustProp]; ok {
			index, err := strconv.Atoi(string(value))
			if err != nil {
				return nil, false, err
			}
			adjustment := a.adjustments[index]
			adjustment.Path = at
			*placed = append(*placed, adjustment)
			component.Props = maps.Clone(component.Props)
			delete(component.Props, adjustProp)
			marked = true
		}
		var children []schema.Component
		if value, ok := component.Props["children"]; ok && json.Unmarshal(value, &children) == nil {
			kept, changed, err := a.unmark(children, at, placed)
			if err != nil {
				return nil, false, err
			}
			if changed {
				encoded, err := json.Marshal(kept)
				if err != nil {
					return nil, false, err
				}
				component.Props = maps.Clone(component.Props)
				component.Props["children"] = encoded
				marked = true
			}
		}
		unmarked[i] = component
	}

	return unmarked, marked, nil
}

// joinAdjustments returns one adjustment that does what a and b do: shows
// the component when both allow it, with the props of both.
func joinAdjustments(a, b bind.Adjustment) bind.Adjustment {
	joined := bind.Adjustment{VisibleFor: allowedBy(a.VisibleFor, b.VisibleFor), VisibleOn: shownOn(a.VisibleOn, b.VisibleOn), Header: append(slices.Clone(a.Header), b.Header...)}
	switch {
	case a.Props == nil:
		joined.Props = b.Props
	case b.Props == nil:
		joined.Props = a.Props
	default:
		joined.Props = func(ctx context.Context) (map[string]any, error) {
			props, err := a.Props(ctx)
			if err != nil {
				return nil, err
			}
			more, err := b.Props(ctx)
			if err != nil {
				return nil, err
			}
			merged := maps.Clone(props)
			if merged == nil {
				merged = map[string]any{}
			}
			maps.Copy(merged, more)
			return merged, nil
		}
	}

	return joined
}

// shownOn returns a check of a record that passes what each of checks
// passes, or nil without any.
func shownOn(checks ...func(record any) bool) func(record any) bool {
	checks = slices.DeleteFunc(slices.Clone(checks), func(check func(record any) bool) bool { return check == nil })
	switch len(checks) {
	case 0:
		return nil
	case 1:
		return checks[0]
	}

	return func(record any) bool {
		for _, check := range checks {
			if !check(record) {
				return false
			}
		}
		return true
	}
}

// allowedBy returns a check that allows what each of checks allows, or nil
// without any.
func allowedBy(checks ...func(ctx context.Context) (bool, error)) func(ctx context.Context) (bool, error) {
	checks = slices.DeleteFunc(slices.Clone(checks), func(check func(ctx context.Context) (bool, error)) bool { return check == nil })
	switch len(checks) {
	case 0:
		return nil
	case 1:
		return checks[0]
	}

	return func(ctx context.Context) (bool, error) {
		for _, check := range checks {
			if allowed, err := check(ctx); err != nil || !allowed {
				return false, err
			}
		}
		return true, nil
	}
}
