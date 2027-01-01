package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/markdown"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// hydrate runs as the record's value becomes the form's state, and dehydrate as the state becomes what the form writes.
type stateHooks struct {
	format    []func(state any) any
	dehydrate []func(state any) any
	hydrated  []typedHook
	mutate    []typedHook
}

type typedHook struct {
	takes   reflect.Type
	setter  string
	hydrate func(stored jsontext.Value) (jsontext.Value, error)
	mutate  func(value reflect.Value)
}

// FormatStateFunc turns the record's value, as JSON decodes it into an any,
// into the state that the edit and View pages show, such as cents into a
// price. Pair it with DehydrateStateFunc, which turns the state back. Each
// call adds a hook after the earlier ones.
func (f *field[Self]) FormatStateFunc(format func(state any) any) Self {
	f.hooks.format = append(f.hooks.format, format)

	return f.self
}

// DehydrateStateFunc turns the submitted state, as JSON decodes it into an
// any, into the value that the field validates and writes, such as a price
// into cents, after the field cleans its text. Each call adds a hook after
// the earlier ones. It takes a field of one value: a field of a list
// changes its valid value with MutateDehydratedStateFunc.
func (f *field[Self]) DehydrateStateFunc(dehydrate func(state any) any) Self {
	f.hooks.dehydrate = append(f.hooks.dehydrate, dehydrate)

	return f.self
}

// AfterStateHydrated changes the record's value before the edit and View
// pages show it, as a value of its column, V, before any FormatStateFunc,
// and a create's default as well:
//
//	form.NewTextInput(&p.Name).AfterStateHydrated(strings.ToUpper)
//
// Each call adds a hook after the earlier ones. A V other than the column's
// type keeps the panel from booting.
func (f *field[Self]) AfterStateHydrated[V any](hook func(value V) V) Self {
	f.hooks.hydrated = append(f.hooks.hydrated, typedHook{
		takes:  reflect.TypeFor[V](),
		setter: "AfterStateHydrated",
		hydrate: func(stored jsontext.Value) (jsontext.Value, error) {
			if len(stored) == 0 {
				stored = jsontext.Value("null")
			}
			var value V
			if err := json.Unmarshal(stored, &value); err != nil {
				return nil, err
			}
			return json.Marshal(hook(value))
		},
	})

	return f.self
}

// MutateDehydratedStateFunc changes the valid value, of the column's type V,
// once the form has validated it and before it writes it:
//
//	form.NewTextInput(&u.Email).MutateDehydratedStateFunc(strings.ToLower)
//
// Each call adds a hook after the earlier ones. A V other than the column's
// type keeps the panel from booting.
func (f *field[Self]) MutateDehydratedStateFunc[V any](hook func(value V) V) Self {
	f.hooks.mutate = append(f.hooks.mutate, typedHook{
		takes:  reflect.TypeFor[V](),
		setter: "MutateDehydratedStateFunc",
		mutate: func(value reflect.Value) { value.Set(reflect.ValueOf(hook(value.Interface().(V)))) },
	})

	return f.self
}

// The field's state hooks run around its type's own.
func (f *field[Self]) finish(component *schema.Component, input *bind.Input, outer visibility) error {
	problems := f.hook(input)
	input.LabelKey = f.shownLabel()
	props, err := f.requestProps(component)
	if err != nil {
		problems = append(problems, fmt.Errorf("the %s field's options: %w", input.Field.Column, err))
	}
	if props != nil {
		outer.adjusting.mark(component, bind.Adjustment{Props: props})
	}
	if slices.ContainsFunc(input.Selects(), func(of bind.Input) bool { return of.Modals.Any() }) {
		outer.adjusting.mark(component, bind.Adjustment{Select: new(*input)})
	}
	switch {
	case f.attribute != nil:
		input.AttributeFunc = f.attribute.Message
	case f.shownLabel() != nil:
		label := *f.shownLabel()
		input.AttributeFunc = func(ctx context.Context) string { return attributeOf(label.Message(ctx)) }
	}

	return errors.Join(problems...)
}

// The label that the request words: the field's own label, or the
// one that its column's name gives.
func (f *field[Self]) shownLabel() *i18n.Label {
	if f.labelKey != nil {
		return f.labelKey
	}

	return f.attributeLabel
}

func (f *field[Self]) hook(input *bind.Input) []error {
	var problems []error
	column := input.Field
	for _, hook := range append(f.hooks.hydrated, f.hooks.mutate...) {
		if hook.takes != column.Type {
			problems = append(problems, fmt.Errorf("the %s field's %s takes the type %s, which isn't its column's type, %s", column.Column, hook.setter, hook.takes, column.Type))
		}
	}
	if len(problems) > 0 {
		return problems
	}
	if len(f.hooks.dehydrate) > 0 {
		if kind := input.WireType().Kind(); kind == reflect.Slice || kind == reflect.Array || kind == reflect.Map {
			problems = append(problems, fmt.Errorf("the %s field's DehydrateStateFunc can't change its list of values before they are validated: change the valid value with MutateDehydratedStateFunc", column.Column))
		}
		if input.Link != nil {
			problems = append(problems, fmt.Errorf("the %s field writes a relationship's records, which DehydrateStateFunc can't change", column.Column))
		}
		clean, hooks := input.Clean, f.hooks.dehydrate
		input.Clean = func(ctx context.Context, value any) any {
			if clean != nil {
				value = clean(ctx, value)
			}
			for _, hook := range hooks {
				value = hook(value)
			}
			return value
		}
	}
	if len(f.hooks.mutate) > 0 {
		if input.Link != nil || input.Children != nil {
			problems = append(problems, fmt.Errorf("the %s field writes a relationship's records, which MutateDehydratedStateFunc can't change", column.Column))
		}
		dehydrate, hooks := input.Dehydrate, f.hooks.mutate
		input.Dehydrate = func(wire, value reflect.Value) error {
			if dehydrate != nil {
				if err := dehydrate(wire, value); err != nil {
					return err
				}
			} else {
				value.Set(wire)
			}
			for _, hook := range hooks {
				hook.mutate(value)
			}
			return nil
		}
	}
	if len(f.hooks.hydrated) > 0 || len(f.hooks.format) > 0 {
		format, hydrated, formats := input.Format, f.hooks.hydrated, f.hooks.format
		input.Format = func(stored jsontext.Value) (jsontext.Value, error) {
			stored, err := hydrate(hydrated, stored)
			if err != nil {
				return nil, err
			}
			if format != nil {
				if stored, err = format(stored); err != nil || stored == nil {
					return stored, err
				}
			}
			if len(formats) == 0 {
				return stored, nil
			}
			var state any
			if len(stored) > 0 {
				if err := json.Unmarshal(stored, &state); err != nil {
					return nil, err
				}
			}
			for _, format := range formats {
				state = format(state)
			}
			return json.Marshal(state)
		}
	}
	// A create's default is a value of the column, which the hydrated hooks
	// change as they change the record's.
	if len(f.hooks.hydrated) > 0 && input.Wire == nil {
		if input.Default != nil {
			value, err := hydrate(f.hooks.hydrated, input.Default)
			if err != nil {
				problems = append(problems, fmt.Errorf("the %s field's default: %w", column.Column, err))
			}
			input.Default = value
		}
		if defaultFunc, hydrated := input.DefaultFunc, f.hooks.hydrated; defaultFunc != nil {
			input.DefaultFunc = func(ctx context.Context) (jsontext.Value, error) {
				value, err := defaultFunc(ctx)
				if err != nil {
					return nil, err
				}
				return hydrate(hydrated, value)
			}
		}
	}

	return problems
}

func hydrate(hooks []typedHook, stored jsontext.Value) (jsontext.Value, error) {
	for _, hook := range hooks {
		var err error
		if stored, err = hook.hydrate(stored); err != nil {
			return nil, err
		}
	}

	return stored, nil
}

func (f *field[Self]) requestProps(component *schema.Component) (func(ctx context.Context) (map[string]any, error), error) {
	options, err := requestOptions(f.self, component)
	if err != nil {
		return nil, err
	}
	texts := map[string]i18n.Label{}
	labels := map[string]*i18n.Label{
		"label":           f.shownLabel(),
		"placeholder":     f.placeholderKey,
		"helperText":      f.helperTextKey,
		"hint":            f.hintKey,
		"hintIconTooltip": f.hintIconTooltipKey,
	}
	if own, ok := any(f.self).(interface{ requestTexts() map[string]*i18n.Label }); ok {
		maps.Copy(labels, own.requestTexts())
	}
	for prop, label := range labels {
		if label != nil {
			texts[prop] = *label
		}
	}
	markdowns := map[string]i18n.Label{}
	for prop, label := range map[string]*i18n.Label{"helperTextHtml": f.helperTextHTMLKey, "hintHtml": f.hintHTMLKey} {
		if label != nil {
			markdowns[prop] = *label
		}
	}
	var ownProps func(ctx context.Context) (map[string]any, error)
	if own, ok := any(f.self).(interface {
		requestOwnProps() func(ctx context.Context) (map[string]any, error)
	}); ok {
		ownProps = own.requestOwnProps()
	}
	slots := f.presentation.requestSlots()
	actions, err := f.actions.props(component)
	if err != nil {
		return nil, err
	}
	liveByDefault := f.presentation.liveValidation == nil
	seconds, followsSeconds := any(f.self).(interface{ followsSeconds() bool })
	secondsByDefault := followsSeconds && seconds.followsSeconds()
	if len(texts) == 0 && len(markdowns) == 0 && ownProps == nil && options == nil && slots == nil && actions == nil && !liveByDefault && !secondsByDefault {
		return nil, nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		props := map[string]any{}
		if ownProps != nil {
			own, err := ownProps(ctx)
			if err != nil {
				return nil, err
			}
			maps.Copy(props, own)
		}
		if options != nil {
			props["options"] = options(ctx)
		}
		if slots != nil {
			maps.Copy(props, slots(ctx))
		}
		if actions != nil {
			worded, err := actions(ctx)
			if err != nil {
				return nil, err
			}
			maps.Copy(props, worded)
		}
		for prop, label := range texts {
			props[prop] = label.Message(ctx)
		}
		for prop, label := range markdowns {
			props[prop] = markdown.HTML(label.Message(ctx))
		}
		defaults := bind.FormDefaultsOf(ctx)
		if liveByDefault && defaults.LiveValidation {
			props["liveValidation"] = true
		}
		if secondsByDefault && defaults.WithoutSeconds {
			props["withoutSeconds"] = true
		}
		return props, nil
	}, nil
}

// requestOptions returns the bound options of a field whose EnumOptions take
// the labels, in the locale of a request, or nil for none.
func requestOptions(self any, component *schema.Component) (func(ctx context.Context) []schema.SelectOption, error) {
	var keys, descriptions messages.Labels
	if own, ok := self.(interface{ optionLabels() messages.Labels }); ok {
		keys = own.optionLabels()
	}
	if own, ok := self.(interface{ optionDescriptions() messages.Labels }); ok {
		descriptions = own.optionDescriptions()
	}
	// A select whose options are all in groups relabels them with its groups.
	if len(keys) == 0 && len(descriptions) == 0 || len(component.Props["options"]) == 0 {
		return nil, nil
	}
	var options []schema.SelectOption
	if err := json.Unmarshal(component.Props["options"], &options); err != nil {
		return nil, err
	}

	return func(ctx context.Context) []schema.SelectOption {
		worded := bind.LabelOptions(options, keys.In(ctx))
		described := descriptions.In(ctx)
		for i, option := range worded {
			if text, ok := described[option.Value]; ok {
				worded[i].Description = new(text)
			}
		}
		return worded
	}, nil
}
