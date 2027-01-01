// Package messages looks Halogen's own messages up in a panel's catalogs, by
// the request's locale, and reads the words of the labels that a host gives.
package messages

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"regexp"
	"slices"
	"strings"

	"go.laravel.com/lang"

	"halogenhq.dev/halogen/i18n"
	shipped "halogenhq.dev/halogen/internal/lang"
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
}

// New returns a translator that holds Halogen's English and Vietnamese catalogs.
func New() (*Translator, error) {
	t := &Translator{catalogs: map[string]map[string]string{}}
	if err := t.Add(i18n.English, shipped.English()); err != nil {
		return nil, err
	}
	if err := t.Add(i18n.Vietnamese, shipped.Vietnamese()); err != nil {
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
// such as {"resources.created": "Đã tạo"}. Omitted keys keep their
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
			return fmt.Errorf("the %s translations name messages that Halogen doesn't have, so correct or remove them: %s", tag, strings.Join(unknown, ", "))
		}
	}
	if found, ok := t.find(tag); ok {
		tag = found
	}
	if t.catalogs[tag] == nil {
		t.catalogs[tag] = map[string]string{}
	}
	maps.Copy(t.catalogs[tag], messages)

	return nil
}

// Declare lets the panel show the locale tag when no catalog holds it or its
// language, whose messages the application's lang files may have.
func (t *Translator) Declare(tag string) {
	if _, ok := t.Negotiate(tag); !ok {
		t.catalogs[tag] = map[string]string{}
	}
}

// HasMessages reports whether locale has any message, from its catalog or
// from the lang files of the application of ctx.
func (t *Translator) HasMessages(ctx context.Context, locale string) bool {
	tag, ok := t.Negotiate(locale)
	if !ok {
		return false
	}
	if len(t.catalogs[tag]) > 0 {
		return true
	}
	ctx = lang.WithLocale(ctx, tag)
	for text, counted := range t.English() {
		if counted && localize.TranslateCount(ctx, 2, text, text) != text || !counted && localize.Translate(ctx, text) != text {
			return true
		}
	}

	return false
}

// Misfilled returns a sentence for each translation of Halogen's messages that
// lost a placeholder of the English, whose value the user then doesn't see.
func (t *Translator) Misfilled(ctx context.Context) []string {
	english := t.catalogs[i18n.English]
	var found []string
	for _, locale := range t.Locales() {
		if locale == i18n.English {
			continue
		}
		for key, message := range t.Catalog(lang.WithLocale(ctx, locale)) {
			base, form := countedForm(english, key)
			text := cmp.Or(english[key], english[base+".other"])
			if message == text {
				continue
			}
			// A validation message may begin with its :Attribute, as Laravel's do.
			named := message
			if strings.HasPrefix(key, "validation.") {
				named = strings.ToLower(message)
			}
			kept := placeholder.FindAllString(named, -1)
			var lost []string
			for _, name := range placeholder.FindAllString(text, -1) {
				// "One reply" says its count.
				spellsCount := name == ":count" && slices.Contains([]string{"zero", "one", "two"}, form)
				if !spellsCount && !slices.Contains(kept, name) && !slices.Contains(lost, "`"+name+"`") {
					lost = append(lost, "`"+name+"`")
				}
			}
			if len(lost) > 0 {
				found = append(found, fmt.Sprintf("The `%s` translation of \"%s\" lacks %s: \"%s\".", locale, text, strings.Join(lost, ", "), message))
			}
		}
	}
	slices.Sort(found)

	return slices.Compact(found)
}

var placeholder = regexp.MustCompile(`:\w+`)

// English returns Halogen's messages in English, as the lang files key them,
// each with whether it depends on a count.
func (t *Translator) English() map[string]bool {
	texts := map[string]bool{}
	for key, text := range t.catalogs[i18n.English] {
		switch base, form := countedForm(t.catalogs[i18n.English], key); {
		case base == "" && !isOpen(key):
			// A text may be one message with a count and another without.
			if _, ok := texts[text]; !ok {
				texts[text] = false
			}
		case form == "other":
			texts[text] = true
		}
	}

	return texts
}

// The counted message whose form key names, with the form, or "" for none.
func countedForm(english map[string]string, key string) (base, form string) {
	dot := strings.LastIndexByte(key, '.')
	if dot < 0 || !localize.IsPluralForm(key, func(base string) bool { return english[base+".other"] != "" }) {
		return "", ""
	}

	return key[:dot], key[dot+1:]
}

// Attributes returns the panel's attribute map, which its translations give
// under validation.attributes: what each locale calls each column, by the
// column's name.
func (t *Translator) Attributes() localize.Attributes {
	attributes := localize.Attributes{}
	for tag, messages := range t.catalogs {
		for key, message := range messages {
			if column, ok := strings.CutPrefix(key, localize.AttributesPrefix); ok {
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
	return strings.HasPrefix(key, localize.AttributesPrefix) || strings.HasPrefix(key, ActivityEvent)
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

// The catalogs that locale reads its messages from before English: its own,
// then its language's.
func (t *Translator) of(locale string) []string {
	var tags []string
	language, _, _ := strings.Cut(locale, "-")
	for _, requested := range []string{locale, language} {
		if tag, ok := t.find(requested); ok && !slices.Contains(tags, tag) {
			tags = append(tags, tag)
		}
	}

	return tags
}

// Message returns the message of key in the language of ctx, or else the key
// itself.
func (t *Translator) Message(ctx context.Context, key string) string {
	if message, ok := t.Lookup(ctx, key); ok {
		return message
	}

	return key
}

// Lookup returns the message of key in the language of ctx, and whether there
// is one: the catalogs', or else the lang files' of its English text, or else
// that text.
func (t *Translator) Lookup(ctx context.Context, key string) (string, bool) {
	for _, tag := range t.of(i18n.Locale(ctx)) {
		if message, ok := t.catalogs[tag][key]; ok {
			return message, true
		}
	}
	english, ok := t.catalogs[i18n.English][key]
	if !ok {
		return "", false
	}

	return localize.Translate(ctx, english), true
}

// Label returns the message of key as words that a builder shows, which read
// in the language of each request that shows them.
func (t *Translator) Label(key string) i18n.Label {
	return i18n.HalogenLabel(cmp.Or(t.catalogs[i18n.English][key], key), func(ctx context.Context) string { return t.Message(ctx, key) })
}

// Choice returns the form of the counted message key for count in the
// language of ctx, as Lookup finds it: the form of the category that the
// language's CLDR plural rules give count, as Intl.PluralRules does in the
// renderer, or else its other form, as Vietnamese, which has no plural, has
// alone.
func (t *Translator) Choice(ctx context.Context, key string, count int) string {
	for _, tag := range t.of(i18n.Locale(ctx)) {
		if message, ok := localize.Counted(t.catalogs[tag], tag, key, count); ok {
			return message
		}
	}
	english := t.catalogs[i18n.English]
	if other := english[key+".other"]; other != "" {
		return localize.TranslateCount(ctx, count, cmp.Or(english[key+".one"], other), other)
	}

	return cmp.Or(english[key], key)
}

// Catalog returns every message in the language of ctx, those that it lacks in
// English: what the renderer looks its messages up in.
func (t *Translator) Catalog(ctx context.Context) map[string]string {
	english := t.catalogs[i18n.English]
	locale := i18n.Locale(ctx)
	own := map[string]string{}
	for _, tag := range slices.Backward(t.of(locale)) {
		maps.Copy(own, t.catalogs[tag])
	}
	catalog := maps.Clone(english)
	for key, text := range english {
		base, form := countedForm(english, key)
		if base == "" {
			if _, ok := own[key]; !ok {
				catalog[key] = localize.Translate(ctx, text)
			}
			continue
		}
		isOwn := func(known string) bool {
			return localize.IsPluralForm(known, func(of string) bool { return of == base })
		}
		if form != "other" || slices.ContainsFunc(slices.Collect(maps.Keys(own)), isOwn) {
			continue
		}
		for category, translated := range pluralForms(ctx, cmp.Or(english[base+".one"], text), text) {
			catalog[base+"."+category] = translated
		}
	}
	maps.Copy(catalog, own)

	return catalog
}

// The translated form of each plural category of the language of ctx. The lang
// files answer a count, so each category is asked for by the largest count
// that it holds, which no exact form such as =0 covers.
func pluralForms(ctx context.Context, one, other string) map[string]string {
	locale := i18n.Locale(ctx)
	counts := map[string]int{}
	for count := range 201 {
		counts[localize.PluralCategory(locale, count)] = count
	}
	counts[localize.PluralCategory(locale, 1_000_000)] = 1_000_000
	forms := map[string]string{}
	for category, count := range counts {
		if translated := localize.TranslateCount(ctx, count, one, other); translated != one && translated != other {
			forms[category] = translated
		}
	}
	if _, ok := counts["other"]; !ok {
		if translated := localize.TranslateFraction(ctx, one, other); translated != other {
			forms["other"] = translated
		}
	}

	return forms
}

// WordsOf returns the English of words, which a declared schema holds, with
// the label that a request reads in its own language, or nil for no words.
func WordsOf[T i18n.Words](words T) (string, *i18n.Label) {
	label := i18n.LabelOf(words)
	english := label.English()
	if english == "" {
		return "", nil
	}

	return english, &label
}

// Labels are the labels of a list of options or values, by the text of each
// value, which a request reads in its own language.
type Labels map[string]i18n.Label

// Add keeps label as the label of value, in place of an earlier one, and
// returns its English.
func (l *Labels) Add(value string, label i18n.Label) string {
	if *l == nil {
		*l = Labels{}
	}
	(*l)[value] = label

	return label.English()
}

// Option returns the option that writes value and shows label's English, and
// keeps label.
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
// What compute returns, unless it is nil, takes the place of props in a
// request. At boot, computed props without props beside them are null, as a
// render hook's are.
func Props(props any, compute func(ctx context.Context) (any, error)) (jsontext.Value, func(ctx context.Context) (jsontext.Value, error), error) {
	if compute != nil {
		encoded := jsontext.Value("null")
		if props != nil {
			var err error
			if encoded, err = encodeProps(context.Background(), props, nil); err != nil {
				return nil, nil, err
			}
		}

		return encoded, func(ctx context.Context) (jsontext.Value, error) {
			computed, err := compute(ctx)
			if err != nil {
				return nil, err
			}

			return encodeProps(ctx, computed, nil)
		}, nil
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
	if props == nil {
		props = map[string]any{}
	}

	return json.Marshal(props, json.Deterministic(true), json.WithMarshalers(json.MarshalToFunc(func(encoder *jsontext.Encoder, label i18n.Label) error {
		if labelled != nil {
			*labelled = true
		}
		return encoder.WriteToken(jsontext.String(label.Message(ctx)))
	})))
}
