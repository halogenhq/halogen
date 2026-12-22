package i18n

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"strconv"

	"halogenhq.dev/halogen/internal/localize"
)

// Label is what a builder shows, such as a field's label, a heading or a
// button: its English text, which each request reads in its language from the
// application's lang files, as lang.Get does. A builder takes a plain string
// as well, which reads the same way:
//
//	// lang/vi.json: {"Starts": "Bắt đầu", "Comment by :author": "Bình luận của :author"}
//	table.NewDateColumn(&m.StartsAt).Label("Starts")
//	action.NewStep(i18n.LabelWith("Comment by :author", "author", comment.AuthorName))
//
// Text without a translation reads as written.
type Label struct {
	text     string
	singular string
	count    int
	counted  bool
	values   map[string]string
	// What Halogen itself says in the locale of ctx, or "" for text.
	own func(ctx context.Context) string
}

// Words is what a builder shows as a label or a placeholder: text in English,
// or a Label.
type Words interface {
	string | Label
}

// LabelOf returns words as a Label: a label as it is, and text as the label
// that reads it.
func LabelOf[T Words](words T) Label {
	if label, ok := any(words).(Label); ok {
		return label
	}

	return Label{text: any(words).(string)}
}

// Labeled is a value with a label, such as a constant of an enum type, which
// EnumOptions offers and EnumLabels shows:
//
//	func (k Kind) Label() string {
//		return map[Kind]string{KindImage: "Image", KindVideo: "Video"}[k]
//	}
type Labeled[T Words] interface {
	comparable
	Label() T
}

// LabelWith returns text with the value of each of its :name placeholders,
// given as pairs of a name and a value, as lang.Get takes them:
//
//	i18n.LabelWith("Comment by :author", "author", comment.AuthorName)
//
// It panics when pairs isn't made of names and values.
func LabelWith(text string, pairs ...any) Label {
	return Label{text: text, values: valuesOf("LabelWith", pairs)}
}

// LabelCount returns the text that count words, as lang.Choice takes it: the
// English singular and the English plural, which is the key of the
// translation, with :count and each :name of pairs replaced:
//
//	form.NewSection("Checks").Description(i18n.LabelCount(failed, ":count check failed", ":count checks failed"))
//
// It panics when pairs isn't made of names and values.
func LabelCount(count int, singular, plural string, pairs ...any) Label {
	values := valuesOf("LabelCount", pairs)
	if _, ok := values["count"]; !ok {
		values["count"] = strconv.Itoa(count)
	}

	return Label{text: plural, singular: singular, count: count, counted: true, values: values}
}

func valuesOf(function string, pairs []any) map[string]string {
	if len(pairs)%2 != 0 {
		panic("i18n." + function + ": the values are pairs of a name and a value")
	}
	values := make(map[string]string, len(pairs)/2+1)
	for i := 0; i < len(pairs); i += 2 {
		name, ok := pairs[i].(string)
		if !ok {
			panic(fmt.Sprintf("i18n.%s: %v isn't the name of a value", function, pairs[i]))
		}
		values[name] = fmt.Sprint(pairs[i+1])
	}

	return values
}

// Message returns the label's text in the language of ctx, or as written
// without a translation. It keeps each :name that has no value.
func (l Label) Message(ctx context.Context) string {
	if l.own != nil {
		if message := l.own(ctx); message != "" {
			return message
		}
	}
	text := localize.Translate(ctx, l.text)
	if l.counted {
		text = localize.TranslateCount(ctx, l.count, l.singular, l.text)
	}
	if text == l.text || l.counted && text == l.singular {
		localize.Missed(ctx, l.text)
	}

	return localize.Replace(text, l.values)
}

// English returns the label's text as written, before any translation, which
// names what it labels in every language.
func (l Label) English() string {
	if l.counted && l.count == 1 {
		return localize.Replace(l.singular, l.values)
	}

	return localize.Replace(l.text, l.values)
}

// AttributeLabel returns the label of a field, a column, an entry or a filter
// over column that sets none: what the panel's translations call column under
// validation.attributes, with its first letter in upper case, or else the
// column's name in words, as first_name reads "First name", which the
// application's lang files may translate.
func AttributeLabel(column string) Label {
	return Label{text: localize.ColumnWords(column), own: func(ctx context.Context) string {
		return localize.Attribute(ctx, Locale(ctx), column)
	}}
}

// HalogenLabel returns the label whose text a panel gives itself with
// message, such as the login page's, and reads as text outside the panel.
func HalogenLabel(text string, message func(ctx context.Context) string) Label {
	return Label{text: text, own: message}
}

// ValueLabel is what shows in place of a value, such as the cells of a
// column that hold it, as table.ValueLabel gives it.
type ValueLabel struct {
	// Value is the value, as the record carries it.
	Value jsontext.Value
	// Label is what shows for the value.
	Label Label
}
