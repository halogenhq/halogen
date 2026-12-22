package bind

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// AddIcons adds each of added to icons, in place of an earlier icon of its
// value.
func AddIcons(icons, added []schema.ValueIcon) []schema.ValueIcon {
	return byValue(icons, added, func(icon schema.ValueIcon) jsontext.Value { return icon.Value })
}

// AddColors adds each of added to colors, in place of an earlier color of
// its value.
func AddColors(colors, added []schema.ValueColor) []schema.ValueColor {
	return byValue(colors, added, func(color schema.ValueColor) jsontext.Value { return color.Value })
}

// AddLabels adds each of added to labels, in place of an earlier label of
// its value, in its words as they read at boot, and keeps a catalog's label
// in keys, by its value's JSON, for each request to read in its locale.
func AddLabels(labels []schema.ValueLabel, keys *messages.Labels, added []i18n.ValueLabel) []schema.ValueLabel {
	for _, label := range added {
		words := keys.Add(string(label.Value), label.Label)
		labels = byValue(labels, []schema.ValueLabel{{Value: label.Value, Label: words}}, func(label schema.ValueLabel) jsontext.Value { return label.Value })
	}

	return labels
}

// EnumLabels returns the label of each of values.
func EnumLabels[E i18n.Labeled[T], T i18n.Words](values []E) []i18n.ValueLabel {
	return pairs(values, func(value E, encoded jsontext.Value) i18n.ValueLabel {
		return i18n.ValueLabel{Value: encoded, Label: i18n.LabelOf(value.Label())}
	})
}

// EnumColors returns the color of each of values.
func EnumColors[E schema.Colored](values []E) []schema.ValueColor {
	return pairs(values, func(value E, encoded jsontext.Value) schema.ValueColor {
		return schema.ValueColor{Value: encoded, Color: value.Color()}
	})
}

// EnumIcons returns the icon of each of values.
func EnumIcons[E schema.Iconed](values []E) []schema.ValueIcon {
	return pairs(values, func(value E, encoded jsontext.Value) schema.ValueIcon {
		return schema.ValueIcon{Value: encoded, Icon: value.Icon()}
	})
}

// A value that JSON can't hold keeps no JSON, which the check at boot reports.
func pairs[E, P any](values []E, pair func(value E, encoded jsontext.Value) P) []P {
	all := make([]P, len(values))
	for i, value := range values {
		encoded, _ := json.Marshal(value)
		all[i] = pair(value, encoded)
	}

	return all
}

// LabelValues returns labels with the words that words give their values,
// by the values' JSON, in place of their own.
func LabelValues(labels []schema.ValueLabel, words map[string]string) []schema.ValueLabel {
	labels = slices.Clone(labels)
	for i, label := range labels {
		if text, ok := words[string(label.Value)]; ok {
			labels[i].Label = text
		}
	}

	return labels
}

// LabelOptions returns options with the words that words give their values
// in place of their labels.
func LabelOptions(options []schema.SelectOption, words map[string]string) []schema.SelectOption {
	options = slices.Clone(options)
	for i, option := range options {
		if text, ok := words[option.Value]; ok {
			options[i].Label = text
		}
	}

	return options
}

// The renderer shows a value by the first pair it finds, so an earlier pair of the value goes.
func byValue[P any](pairs, added []P, value func(P) jsontext.Value) []P {
	for _, pair := range added {
		pairs = slices.DeleteFunc(pairs, func(earlier P) bool { return bytes.Equal(value(earlier), value(pair)) })
		pairs = append(pairs, pair)
	}

	return pairs
}
