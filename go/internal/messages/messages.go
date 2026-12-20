// Package messages looks Halogen's own messages up in a panel's catalogs, by
// the request's locale, and reads the words of the labels that a host gives.
package messages

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/lang"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/schema"
)

// ActivityEvent begins the key of what the activity log calls an event, which
// ends with the event's name.
const ActivityEvent = "activity.event."

// Translator is a panel's catalogs, by BCP 47 tag: Halogen's en and vi, and those
// that the panel adds.
type Translator struct {
	catalogs map[string]map[string]string
	// The same messages, whose labels package i18n alone makes.
	labels *i18n.Catalog[string]
}

// New returns a translator that holds Halogen's English and Vietnamese catalogs.
func New() (*Translator, error) {
	t := &Translator{catalogs: map[string]map[string]string{}, labels: i18n.NewCatalog[string]("halogen")}
	if err := t.Add(i18n.English, lang.English()); err != nil {
		return nil, err
	}
	if err := t.Add(i18n.Vietnamese, lang.Vietnamese()); err != nil {
		return nil, err
	}
	// Vietnamese uses the other form for every count.
	vi := t.catalogs[i18n.Vietnamese]
	for key := range t.catalogs[i18n.English] {
		base, plural := strings.CutSuffix(key, ".one")
		if vi[key] == "" && (!plural || vi[base+".other"] == "") {
			return nil, fmt.Errorf("the vi catalog lacks %q", key)
		}
	}

	return t, nil
}

// Add adds locale's messages, or rewords those of the keys that catalog
// names: a JSON object from the keys of Halogen's en catalog to messages,
// such as {"resources.created": "Đã tạo."}. Omitted keys keep their
// translation or fall back to en. Keys under validation.attributes and
// activity.event may also name the application's own columns and events. It
// fails when locale isn't a language tag, such as vi or pt-BR, when catalog
// isn't an object of strings, or when it names another key that Halogen has no
// message for, as a misspelt key does.
func (t *Translator) Add(locale string, catalog []byte) error {
	tag := strings.ReplaceAll(locale, "_", "-")
	isTag := tag != "" && !slices.ContainsFunc(strings.Split(tag, "-"), func(part string) bool {
		return part == "" || strings.ContainsFunc(part, func(c rune) bool { return !localize.IsAlphanumeric(c) })
	})
	if !isTag {
		return fmt.Errorf("%q isn't a language tag, such as \"vi\" or \"pt-BR\"", locale)
	}
	var messages map[string]string
	if err := json.Unmarshal(catalog, &messages); err != nil {
		return fmt.Errorf("the %s translations aren't a JSON object of messages: %w", tag, err)
	}
	if english, ok := t.catalogs[i18n.English]; ok {
		var unknown []string
		for _, key := range slices.Sorted(maps.Keys(messages)) {
			if !isKnown(english, key) && !isOpen(key) {
				unknown = append(unknown, fmt.Sprintf("%q", key))
			}
		}
		if len(unknown) > 0 {
			return fmt.Errorf("the %s translations name messages that Halogen doesn't have: %s", tag, strings.Join(unknown, ", "))
		}
	}
	if found, ok := t.find(tag); ok {
		tag = found
	}
	if t.catalogs[tag] == nil {
		t.catalogs[tag] = map[string]string{}
	}
	maps.Copy(t.catalogs[tag], messages)
	t.labels.Messages(tag, catalog)

	return nil
}

// Attributes returns the panel's attribute map, which its translations give
// under validation.attributes: what each locale calls each column, by the
// column's name.
func (t *Translator) Attributes() map[string]map[string]string {
	attributes := map[string]map[string]string{}
	for tag, messages := range t.catalogs {
		for key, message := range messages {
			if column, ok := strings.CutPrefix(key, localize.Attributes+"."); ok {
				if attributes[tag] == nil {
					attributes[tag] = map[string]string{}
				}
				attributes[tag][column] = message
			}
		}
	}

	return attributes
}

// The keys that end with a name of the application's own, a column's or an
// event's, which Halogen can't check.
func isOpen(key string) bool {
	return strings.HasPrefix(key, localize.Attributes+".") || strings.HasPrefix(key, ActivityEvent)
}

func isKnown(english map[string]string, key string) bool {
	if _, ok := english[key]; ok {
		return true
	}

	return localize.IsPluralForm(key, func(base string) bool {
		_, ok := english[base+".other"]
		return ok
	})
}

// Negotiate returns the tag of the catalog for requested, such as vi for
// vi-VN: the catalog of the same tag, or else of its language. Tags compare
// case-insensitively, and _ stands for -.
func (t *Translator) Negotiate(requested string) (string, bool) {
	requested = strings.ReplaceAll(strings.TrimSpace(requested), "_", "-")
	if requested == "" {
		return "", false
	}
	if tag, ok := t.find(requested); ok {
		return tag, true
	}
	language, _, _ := strings.Cut(requested, "-")

	return t.find(language)
}

// PanelLocale returns the tag of the catalog for a panel's locale, and fails
// when the locale has no messages, which keeps the panel from booting.
func (t *Translator) PanelLocale(locale string) (string, error) {
	tag, ok := t.Negotiate(locale)
	if !ok {
		return "", fmt.Errorf("the panel's locale %q has no messages: add them with Translations(%q, ...)", locale, locale)
	}

	return tag, nil
}

// Locales returns the tags of the locales that the translator has messages
// for, including en and vi, in order.
func (t *Translator) Locales() []string {
	return slices.Sorted(maps.Keys(t.catalogs))
}

func (t *Translator) find(tag string) (string, bool) {
	for _, locale := range t.Locales() {
		if strings.EqualFold(locale, tag) {
			return locale, true
		}
	}

	return "", false
}

// Message returns the message of key in locale, or else in en, or else the
// key itself.
func (t *Translator) Message(locale, key string) string {
	if message, ok := t.Lookup(locale, key); ok {
		return message
	}

	return key
}

// Lookup returns the message of key in locale, or else in en, and whether
// either has one.
func (t *Translator) Lookup(locale, key string) (string, bool) {
	for _, locale := range []string{locale, i18n.English} {
		if message, ok := t.catalogs[locale][key]; ok {
			return message, true
		}
	}

	return "", false
}

// Label returns the message of key as words that a builder shows, as a
// [i18n.Catalog]'s Label does its own: they read in the locale of each request
// that shows them.
func (t *Translator) Label(key string) i18n.Label {
	return t.labels.Label(key)
}

// Choice returns the form of the plural message key for count in locale, or
// else in en: the form of the category that the locale's CLDR plural rules
// give count, as Intl.PluralRules does in the renderer, or else its other
// form, as Vietnamese, which has no plural, has alone.
func (t *Translator) Choice(locale, key string, count int) string {
	for _, locale := range []string{locale, i18n.English} {
		if message, ok := localize.Counted(t.catalogs[locale], locale, key, count); ok {
			return message
		}
	}

	return key
}

// Catalog returns locale's messages over en's: the catalog that the
// renderer looks its messages up in.
func (t *Translator) Catalog(locale string) map[string]string {
	catalog := maps.Clone(t.catalogs[i18n.English])
	maps.Copy(catalog, t.catalogs[locale])

	return catalog
}

// WordsOf returns words as they read at boot, in en for a catalog's label,
// with that label, which a request reads in its own locale, or nil for plain
// words.
func WordsOf[T i18n.Words](words T) (string, *i18n.Label) {
	if label, ok := any(words).(i18n.Label); ok {
		return label.Message(context.Background()), &label
	}

	return any(words).(string), nil
}

// IsWords reports whether label is words, the same in every locale, rather
// than a catalog's label.
func IsWords(label i18n.Label) bool {
	return label.Equal(i18n.LabelOf(label.Key()))
}

// Labels are the catalog's labels among those of a list of options or
// values, by the text of each value, which a request reads in its own locale.
type Labels map[string]i18n.Label

// Add keeps label as the label of value, in place of an earlier one, when a
// catalog gives it, and returns its words as they read at boot.
func (l *Labels) Add(value string, label i18n.Label) string {
	if IsWords(label) {
		delete(*l, value)
		return label.Key()
	}
	if *l == nil {
		*l = Labels{}
	}
	(*l)[value] = label

	return label.Message(context.Background())
}

// Option returns the option that writes value and shows label as it reads
// at boot, and keeps label when a catalog gives it.
func (l *Labels) Option(value string, label i18n.Label) schema.SelectOption {
	return schema.SelectOption{Value: value, Label: l.Add(value, label)}
}

// Messages returns the function that reads each label in a request's
// locale, by its value, or nil for none.
func (l Labels) Messages() map[string]func(ctx context.Context) string {
	if len(l) == 0 {
		return nil
	}
	messages := make(map[string]func(ctx context.Context) string, len(l))
	for value, label := range l {
		messages[value] = label.Message
	}

	return messages
}

// In returns each label's words in the locale of ctx, by its value.
func (l Labels) In(ctx context.Context) map[string]string {
	words := make(map[string]string, len(l))
	for value, label := range l {
		words[value] = label.Message(ctx)
	}

	return words
}

// Props encodes a host component's props, nil as an empty object, as they
// read at boot: each i18n.Label in them as its message in en, with its
// :name placeholders for the component to fill. When they hold a label, it
// also returns the function that encodes them in the locale of a request.
func Props(props any) (jsontext.Value, func(ctx context.Context) (jsontext.Value, error), error) {
	if props == nil {
		props = map[string]any{}
	}
	labelled := false
	encoded, err := encodeProps(context.Background(), props, &labelled)
	if err != nil || !labelled {
		return encoded, nil, err
	}

	return encoded, func(ctx context.Context) (jsontext.Value, error) { return encodeProps(ctx, props, nil) }, nil
}

// PropsIn encodes props as they read in the locale of ctx, each i18n.Label
// in them as its message there, with its :name placeholders for the
// component to fill.
func PropsIn(ctx context.Context, props any) (jsontext.Value, error) {
	return encodeProps(ctx, props, nil)
}

// Sorted, since the request's props are part of what its schema's key hashes.
func encodeProps(ctx context.Context, props any, labelled *bool) (jsontext.Value, error) {
	return json.Marshal(props, json.Deterministic(true), json.WithMarshalers(json.MarshalToFunc(func(encoder *jsontext.Encoder, label i18n.Label) error {
		if labelled != nil {
			*labelled = true
		}
		return encoder.WriteToken(jsontext.String(label.Message(ctx)))
	})))
}
