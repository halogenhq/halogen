package form

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// TagsInput is a field that collects tags, each typed and added on its own,
// into a list column, or into a text column that stores them joined by a
// separator.
type TagsInput struct {
	field[*TagsInput]
	textCleaning[*TagsInput]
	textKeys

	separator              string
	separated              bool
	suggestions            []string
	tagPrefix              string
	tagSuffix              string
	splitKeys              []schema.SplitKey
	color                  schema.Color
	minItems               int
	maxItems               int
	processing             int
	tagRules               []validation.Rule
	reorderable            bool
	reorderableWithButtons bool
}

// NewTagsInput returns an input of the tags that the list column of field
// holds, a pointer to a field of the probe that the resource's form
// function receives, such as a db.JSON[[]string]:
//
//	form.NewTagsInput(&p.Tags).Suggestions("go", "rust")
func NewTagsInput[V any](field *V) *TagsInput {
	t := &TagsInput{processing: maxItemsForProcessing}
	t.field = newField(t, field)
	t.textCleaning = textCleaning[*TagsInput]{self: t}

	return t
}

// NewSeparatedTagsInput returns an input of tags that the text column of
// field stores joined by separator, such as "rust, traits" for ", ", which
// holds more than whitespace:
//
//	form.NewSeparatedTagsInput(&p.Keywords, ",")
func NewSeparatedTagsInput[V any](field *V, separator string) *TagsInput {
	t := NewTagsInput(field)
	t.separator, t.separated = separator, true

	return t
}

// Suggestions offers tags as the user types, who may still add others.
func (t *TagsInput) Suggestions(suggestions ...string) *TagsInput {
	t.suggestions = append(t.suggestions, suggestions...)

	return t
}

// TagPrefix shows text before each tag in its chip, which the value doesn't
// hold.
func (t *TagsInput) TagPrefix[T i18n.Words](prefix T) *TagsInput {
	var key *i18n.Label
	t.tagPrefix, key = i18n.WordsOf(prefix)
	t.set("tagPrefix", key)

	return t
}

// TagSuffix shows text after each tag in its chip, which the value doesn't
// hold.
func (t *TagsInput) TagSuffix[T i18n.Words](suffix T) *TagsInput {
	var key *i18n.Label
	t.tagSuffix, key = i18n.WordsOf(suffix)
	t.set("tagSuffix", key)

	return t
}

// SplitKeys adds the tag typed so far on each of keys, besides Enter.
func (t *TagsInput) SplitKeys(keys ...schema.SplitKey) *TagsInput {
	t.splitKeys = append(t.splitKeys, keys...)

	return t
}

// Color colors the tags' chips in place of the neutral color.
func (t *TagsInput) Color(color schema.Color) *TagsInput {
	t.color = color

	return t
}

// MinItems requires at least count tags, when any is added.
func (t *TagsInput) MinItems(count int) *TagsInput {
	t.minItems = count

	return t
}

// MaxItems lets the user add at most count tags.
func (t *TagsInput) MaxItems(count int) *TagsInput {
	t.maxItems = count

	return t
}

// MaxItemsForProcessing refuses a request of more than count tags before any
// other rule reads them, in place of 500.
func (t *TagsInput) MaxItemsForProcessing(count int) *TagsInput {
	t.processing = count

	return t
}

// WithoutMaxItemsForProcessing reads a request however many tags it holds.
func (t *TagsInput) WithoutMaxItemsForProcessing() *TagsInput {
	t.processing = 0

	return t
}

// TagRules adds Laravel for Go's validation rules, which run on each tag:
//
//	form.NewTagsInput(&p.Tags).TagRules(rule.Max(20))
func (t *TagsInput) TagRules(rules ...validation.Rule) *TagsInput {
	t.tagRules = append(t.tagRules, rules...)

	return t
}

// Reorderable lets the user reorder the tags, by dragging their chips or
// with the keyboard.
func (t *TagsInput) Reorderable() *TagsInput {
	t.reorderable = true

	return t
}

// ReorderableWithButtons also gives each chip buttons that move it back and
// forth.
func (t *TagsInput) ReorderableWithButtons() *TagsInput {
	t.reorderable, t.reorderableWithButtons = true, true

	return t
}

// Default sets the tags the create page starts with, which a create also
// writes when the request leaves the field out.
func (t *TagsInput) Default(tags ...string) *TagsInput {
	t.setDefault(tags)

	return t
}

func (t *TagsInput) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(t.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	text := valueType(column.Type).Kind() == reflect.String
	switch {
	case t.separated && !text:
		problems = append(problems, fmt.Errorf("the %s tags input joins its tags with a separator, which takes a text column, not one of type %s: use NewTagsInput", column.Column, column.Type))
	case t.separated && strings.TrimSpace(t.separator) == "":
		problems = append(problems, fmt.Errorf("the separator of the %s tags input must hold more than whitespace", column.Column))
	case !t.separated && !bind.IsList(column.Type):
		problems = append(problems, fmt.Errorf("the %s tags input collects a list, which its column, of type %s, can't hold: use a list column, such as a db.JSON[[]string], or NewSeparatedTagsInput", column.Column, column.Type))
	}
	var own []validation.Rule
	if t.processing > 0 {
		own = append(own, itemsCap{max: t.processing})
	}
	own = append(own, rule.List)
	if t.minItems > 0 {
		own = append(own, rule.Min(t.minItems))
	}
	if t.maxItems > 0 {
		own = append(own, rule.Max(t.maxItems))
	}
	if len(t.tagRules) > 0 {
		own = append(own, rule.Each(t.tagRules...))
	}
	if t.separated {
		t.defaultWire = reflect.TypeFor[[]string]()
	}
	if !t.separated && bind.IsList(column.Type) {
		t.defaultUnlessSet([]string{})
	}
	resolved, err := t.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	tags := &schema.TagsInput{
		FieldBase:   resolved.base,
		Color:       t.color,
		SplitKeys:   t.splitKeys,
		Suggestions: t.suggestions,
	}
	for value, text := range map[**string]string{&tags.Separator: t.separator, &tags.TagPrefix: t.tagPrefix, &tags.TagSuffix: t.tagSuffix} {
		if text != "" {
			*value = new(text)
		}
	}
	if t.minItems > 0 {
		tags.MinItems = new(t.minItems)
	}
	if t.maxItems > 0 {
		tags.MaxItems = new(t.maxItems)
	}
	setFlags(map[**bool]bool{&tags.Reorderable: t.reorderable, &tags.ReorderableWithButtons: t.reorderableWithButtons})
	input := resolved.input
	input.Wire = reflect.TypeFor[[]string]()
	input.Clean = t.cleaner(false, false)
	input.Dehydrate = t.dehydrate
	if t.separated {
		input.Format = t.format
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TagsInput: tags})

	return component, []bind.Input{input}, err
}

// dehydrate writes the tags, which each tag's cleaning trimmed unless the
// field keeps their whitespace, without the empty ones, to column: as the
// list, or joined by the separator, null for none in a nullable text
// column.
func (t *TagsInput) dehydrate(wire, column reflect.Value) error {
	var tags []string
	for _, tag := range wire.Interface().([]string) {
		if tag != "" {
			tags = append(tags, tag)
		}
	}
	if !t.separated {
		if tags == nil {
			tags = []string{}
		}
		data, err := json.Marshal(tags)
		if err != nil {
			return err
		}
		return json.Unmarshal(data, column.Addr().Interface())
	}
	if column.Kind() == reflect.Pointer {
		if len(tags) == 0 {
			column.SetZero()
			return nil
		}
		column.Set(reflect.New(column.Type().Elem()))
		column = column.Elem()
	}
	column.SetString(strings.Join(tags, t.separator))

	return nil
}

// format splits the text that the column stores into its tags.
func (t *TagsInput) format(stored jsontext.Value) (jsontext.Value, error) {
	var text *string
	if len(stored) > 0 {
		if err := json.Unmarshal(stored, &text); err != nil {
			return nil, err
		}
	}
	tags := []string{}
	if text != nil {
		for tag := range strings.SplitSeq(*text, t.separator) {
			if tag = strings.TrimSpace(tag); tag != "" {
				tags = append(tags, tag)
			}
		}
	}

	return json.Marshal(tags)
}
