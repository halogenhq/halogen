package form

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// TagsInput is a field that collects tags, each typed and added on its own,
// into a list column, into a text column that stores them joined by a
// separator, or into the rows of its own that a related value keeps.
type TagsInput struct {
	field[*TagsInput]
	textCleaning[*TagsInput]
	textKeys

	separator                string
	separated                bool
	related                  bind.RelatedValue
	relatedProblems          func() []string
	search                   RelatedSearcher
	searchDebounce           time.Duration
	suggestions              []string
	withoutNewTags           bool
	newTagsFor               *bind.Ability
	emptyMessage             string
	tagPrefix                string
	tagSuffix                string
	splitKeys                []schema.SplitKey
	color                    schema.Color
	minItems                 *int
	maxItems                 *int
	processing               int
	tagRules                 []validation.Rule
	reorderable              bool
	withoutReorderingButtons bool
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

// NewRelatedTagsInput returns an input of the tags that value, a
// [RelatedValue] over records of the model M, keeps in rows of its own, over
// field, a pointer to a list of strings of the probe that no column holds,
// tagged db:"-", such as a plugin's table of tags:
//
//	form.NewRelatedTagsInput[models.Meetup](&m.Topics, topics)
//
// The value loads, checks and saves the field as for [NewRelatedCustomField],
// in the save's transaction. A value that is a [RelatedSearcher] also
// suggests tags as the user types. The Value of each option that it finds is
// a tag, and its Label isn't shown.
func NewRelatedTagsInput[M any](field *[]string, value RelatedValue[M, []string]) *TagsInput {
	t := NewTagsInput(field)
	t.column = func(probe *bind.Probe) (bind.Field, error) { return probe.ResolveRelated(field) }
	t.related = relatedOf[M, []string]{value}
	t.search, _ = value.(RelatedSearcher)
	if checked, ok := value.(interface{ Problems() []string }); ok {
		t.relatedProblems = checked.Problems
	}

	return t
}

// Suggestions offers tags as the user types, who may still add others,
// unless WithoutNewTags.
func (t *TagsInput) Suggestions(suggestions ...string) *TagsInput {
	t.suggestions = append(t.suggestions, suggestions...)

	return t
}

// WithoutNewTags takes only the tags that the input suggests, and those that
// the record holds already. The input says so while the user types, and the
// panel refuses any other tag. An input that suggests none fails to boot.
func (t *TagsInput) WithoutNewTags() *TagsInput {
	t.withoutNewTags, t.newTagsFor = true, nil

	return t
}

// NewTagsFor lets only the users whom ability allows, a policy's function
// without a record, add a tag that the input doesn't suggest. For any other
// user, the input is one WithoutNewTags:
//
//	form.NewTagsInput(&p.Tags).Suggestions("go", "rust").NewTagsFor(policies.CreateTags)
func (t *TagsInput) NewTagsFor[U any, A ~func() auth.Ability[U]](ability A) *TagsInput {
	t.withoutNewTags, t.newTagsFor = false, bind.AbilityOf(ability)

	return t
}

// EmptyMessage replaces the text shown when no suggested tag matches what
// the user typed, who may add no other.
func (t *TagsInput) EmptyMessage[T i18n.Words](message T) *TagsInput {
	var key *i18n.Label
	t.emptyMessage, key = messages.WordsOf(message)
	t.set("emptyMessage", key)

	return t
}

// SearchDebounce waits for the user to stop typing for wait before a search
// asks the server, in place of the renderer's wait.
func (t *TagsInput) SearchDebounce(wait time.Duration) *TagsInput {
	t.searchDebounce = wait

	return t
}

func (t *TagsInput) suggested() *bind.Tags {
	return &bind.Tags{Suggested: t.suggestions, WithoutNew: t.withoutNewTags, NewFor: t.newTagsFor}
}

func (t *TagsInput) requestOwnProps() func(ctx context.Context) (map[string]any, error) {
	if t.newTagsFor == nil {
		return nil
	}

	return func(ctx context.Context) (map[string]any, error) {
		takesNew, err := t.suggested().TakesNew(ctx)
		if err != nil || takesNew {
			return nil, err
		}

		return map[string]any{"withoutNewTags": true}, nil
	}
}

// TagPrefix shows text before each tag in its chip, which the value doesn't
// hold.
func (t *TagsInput) TagPrefix[T i18n.Words](prefix T) *TagsInput {
	var key *i18n.Label
	t.tagPrefix, key = messages.WordsOf(prefix)
	t.set("tagPrefix", key)

	return t
}

// TagSuffix shows text after each tag in its chip, which the value doesn't
// hold.
func (t *TagsInput) TagSuffix[T i18n.Words](suffix T) *TagsInput {
	var key *i18n.Label
	t.tagSuffix, key = messages.WordsOf(suffix)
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

// MinItems requires at least count tags.
func (t *TagsInput) MinItems(count int) *TagsInput {
	t.minItems = new(count)

	return t
}

// MaxItems lets the user add at most count tags.
func (t *TagsInput) MaxItems(count int) *TagsInput {
	t.maxItems = new(count)

	return t
}

// MaxItemsForProcessing refuses a request of more than count tags before any
// other rule reads them, in place of 500.
func (t *TagsInput) MaxItemsForProcessing(count int) *TagsInput {
	t.processing = count

	return t
}

// TagRules adds Laravel Go's validation rules, which run on each tag:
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

// WithoutReorderingButtons leaves out the buttons that move each chip of a
// Reorderable input back and forth, so that its handle
// alone moves it.
func (t *TagsInput) WithoutReorderingButtons() *TagsInput {
	t.withoutReorderingButtons = true

	return t
}

// Default sets the tags the create page starts with, which a create also
// writes when the request leaves the field out.
func (t *TagsInput) Default(tags ...string) *TagsInput {
	t.setDefault(tags)

	return t
}

func (t *TagsInput) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := t.columnOf(probe)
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
	if t.relatedProblems != nil {
		for _, problem := range t.relatedProblems() {
			problems = append(problems, fmt.Errorf("the %s field: %s", column.Column, problem))
		}
	}
	if (t.withoutNewTags || t.newTagsFor != nil) && len(t.suggestions) == 0 && t.search == nil {
		problems = append(problems, fmt.Errorf("the %s tags input takes only the tags that it suggests, and suggests none: call Suggestions, or keep its tags in a related value that is a form.RelatedSearcher", column.Column))
	}
	problems = append(problems, t.newTagsFor.Problem("the "+column.Column+" field's NewTagsFor"))
	var own []validation.Rule
	own = append(own, itemsCap{max: t.processing})
	own = append(own, rule.List)
	if t.minItems != nil {
		own = append(own, rule.Min(*t.minItems))
	}
	if t.maxItems != nil {
		own = append(own, rule.Max(*t.maxItems))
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
	for value, text := range map[**string]string{&tags.Separator: t.separator, &tags.TagPrefix: t.tagPrefix, &tags.TagSuffix: t.tagSuffix, &tags.EmptyMessage: t.emptyMessage} {
		if text != "" {
			*value = new(text)
		}
	}
	tags.MinItems = t.minItems
	tags.MaxItems = t.maxItems
	setFlags(map[**bool]bool{
		&tags.Reorderable:              t.reorderable,
		&tags.WithoutReorderingButtons: t.withoutReorderingButtons,
		&tags.SearchResults:            t.search != nil,
		&tags.WithoutNewTags:           t.withoutNewTags,
	})
	if t.searchDebounce > 0 {
		tags.SearchDebounce = new(t.searchDebounce.Milliseconds())
	}
	input := resolved.input
	input.Tags = t.suggested()
	input.RelatedValue = t.related
	if t.search != nil {
		input.Options, input.OptionLabels = searchedBy(t.search)
	}
	input.Wire = reflect.TypeFor[[]string]()
	input.Clean = t.cleaner(false, false)
	input.Dehydrate = t.dehydrate
	if t.separated {
		input.Format = t.format
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TagsInput: tags})

	return component, []bind.Input{input}, err
}

// A nullable text column without tags is null.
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
