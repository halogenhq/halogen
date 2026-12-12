package bind

import (
	"bytes"
	"encoding/json/jsontext"
	"slices"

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
// its value.
func AddLabels(labels, added []schema.ValueLabel) []schema.ValueLabel {
	return byValue(labels, added, func(label schema.ValueLabel) jsontext.Value { return label.Value })
}

// byValue adds each of added to pairs after removing the earlier pair of
// its value, since the renderer shows a value by the first pair it finds.
func byValue[P any](pairs, added []P, value func(P) jsontext.Value) []P {
	for _, pair := range added {
		pairs = slices.DeleteFunc(pairs, func(earlier P) bool { return bytes.Equal(value(earlier), value(pair)) })
		pairs = append(pairs, pair)
	}

	return pairs
}
