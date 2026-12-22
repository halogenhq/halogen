package i18n

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/internal/localize"
)

// Catalog is an application's own catalog of messages, whose keys are the
// constants of its key type K, so that its code names a key that the compiler
// checks rather than a string. Each locale's messages are a flat JSON object
// from keys to messages, as Halogen's own catalogs are, and the catalog is
// their namespace, so its keys never meet Halogen's:
//
//	type Forge string
//
//	const (
//		ForgeCalendar Forge = "calendar"
//		ForgeStartsAt Forge = "starts_at"
//	)
//
//	//go:embed lang/forge/en.json
//	var forgeEn []byte
//
//	var forge = i18n.NewCatalog("forge", ForgeCalendar, ForgeStartsAt).Messages("en", forgeEn)
//
// A counted message has a form for each of the locale's CLDR plural
// categories under the key, as meetups.held.one and meetups.held.other,
// which MessageCount picks. Panel.Catalog registers the catalog, so that the
// panel fails to boot when one of its locales lacks a key's message, or a
// counted message its other form.
type Catalog[K ~string] struct {
	name     string
	keys     []K
	messages map[string]map[string]string
	problems []error
}

// AnyCatalog is a catalog of any key type, as a panel registers it.
type AnyCatalog interface {
	// Name returns the catalog's name.
	Name() string
	// Problems returns what keeps a panel whose locales are locales from
	// booting with the catalog, beside the translations that the panel's host
	// gives it by locale.
	Problems(locales []string, translations map[string]map[string]string) []error
}

// NewCatalog returns the catalog named name of keys, which Messages fills
// with each locale's messages.
func NewCatalog[K ~string](name string, keys ...K) *Catalog[K] {
	return &Catalog[K]{name: name, keys: keys, messages: map[string]map[string]string{}}
}

// Messages adds locale's messages, a JSON object from the catalog's keys to
// messages. A locale whose JSON isn't one keeps the panel from booting.
func (c *Catalog[K]) Messages(locale string, catalog []byte) *Catalog[K] {
	var messages map[string]string
	if err := json.Unmarshal(catalog, &messages); err != nil {
		c.problems = append(c.problems, fmt.Errorf("the %s catalog's %s messages aren't a JSON object of messages: %w", c.name, locale, err))
		return c
	}
	tag := strings.ReplaceAll(locale, "_", "-")
	if found, ok := c.find(tag); ok {
		tag = found
	}
	if c.messages[tag] == nil {
		c.messages[tag] = map[string]string{}
	}
	maps.Copy(c.messages[tag], messages)

	return c
}

// Message returns key's message in the locale of ctx, such as a panel
// request's, or else in en, or else the key itself.
func (c *Catalog[K]) Message(ctx context.Context, key K) string {
	for _, locale := range []string{Locale(ctx), English} {
		for _, messages := range c.messagesIn(ctx, locale) {
			if message, ok := messages[string(key)]; ok {
				return message
			}
		}
	}

	return string(key)
}

// The messages of the catalog in locale: those that the panel of ctx gives
// it, then its own.
func (c *Catalog[K]) messagesIn(ctx context.Context, locale string) []map[string]string {
	var messages []map[string]string
	if translated := localize.Translated(ctx, c.name, locale); translated != nil {
		messages = append(messages, translated)
	}
	if tag, ok := c.find(locale); ok {
		messages = append(messages, c.messages[tag])
	}

	return messages
}

// MessageWith returns key's Message with each :name replaced by its value
// in replace, as Halogen's own messages are.
func (c *Catalog[K]) MessageWith(ctx context.Context, key K, replace map[string]string) string {
	return localize.Replace(c.Message(ctx, key), replace)
}

// MessageCount returns key's message for count in the locale of ctx, in the
// form that the locale's CLDR plural rules give count, as the renderer's
// Intl.PluralRules does: key.one, key.few or key.other in the catalog, its
// other form when it has none of the count's, and en's when the locale has
// none, with :count and each :name of replace replaced:
//
//	// "checks.failed.one": ":count check failed.", "checks.failed.other": ":count checks failed."
//	health.MessageCount(ctx, ChecksFailed, 3, nil)
func (c *Catalog[K]) MessageCount(ctx context.Context, key K, count int, replace map[string]string) string {
	values := maps.Clone(replace)
	if values == nil {
		values = map[string]string{}
	}
	values["count"] = strconv.Itoa(count)

	return localize.Replace(c.counted(ctx, key, count), values)
}

func (c *Catalog[K]) counted(ctx context.Context, key K, count int) string {
	for _, locale := range []string{Locale(ctx), English} {
		for _, messages := range c.messagesIn(ctx, locale) {
			if form, ok := localize.Counted(messages, locale, string(key), count); ok {
				return form
			}
		}
	}

	return string(key)
}

// Problems returns what keeps a panel whose locales are locales from booting
// with the catalog, beside translations, the messages that the panel's host
// gives it by locale: a locale's JSON that isn't an object of messages, a
// locale of the panel that neither holds, a key whose message, or a counted
// message's other form, both lack in a locale of the panel or one that the
// catalog holds, and a message whose key the catalog doesn't declare, as a
// misspelt key's.
func (c *Catalog[K]) Problems(locales []string, translations map[string]map[string]string) []error {
	problems := slices.Clone(c.problems)
	translated := func(locale string) (map[string]string, bool) {
		for tag, messages := range translations {
			if strings.EqualFold(tag, locale) {
				return messages, true
			}
		}
		return nil, false
	}
	lack := func(tag string, added map[string]string) {
		var missing []string
		for _, key := range c.keys {
			if !localize.HasMessage(c.messages[tag], string(key)) && !localize.HasMessage(added, string(key)) {
				missing = append(missing, fmt.Sprintf("%q", key))
			}
		}
		if len(missing) > 0 {
			problems = append(problems, fmt.Errorf("the %s catalog's %s messages lack %s", c.name, tag, strings.Join(missing, ", ")))
		}
	}
	checked := map[string]bool{}
	for _, locale := range locales {
		tag, own := c.find(locale)
		added, ok := translated(locale)
		if !own && !ok {
			problems = append(problems, fmt.Errorf("the %s catalog has no %s messages, a locale of the panel: add them with Messages(%q, ...), or with the panel's CatalogTranslations", c.name, locale, locale))
			continue
		}
		if !own {
			tag = locale
		}
		checked[tag] = true
		lack(tag, added)
	}
	// Each locale that the catalog holds covers its keys, whether or not the panel shows it.
	for _, tag := range slices.Sorted(maps.Keys(c.messages)) {
		if !checked[tag] {
			added, _ := translated(tag)
			lack(tag, added)
		}
	}
	declared := func(key string) bool { return slices.Contains(c.keys, K(key)) }
	undeclared := func(what string, messages map[string]string) {
		var unknown []string
		for _, key := range slices.Sorted(maps.Keys(messages)) {
			if !declared(key) && !localize.IsPluralForm(key, declared) {
				unknown = append(unknown, fmt.Sprintf("%q", key))
			}
		}
		if len(unknown) > 0 {
			problems = append(problems, fmt.Errorf("%s name keys that it doesn't declare: %s", what, strings.Join(unknown, ", ")))
		}
	}
	for _, tag := range slices.Sorted(maps.Keys(c.messages)) {
		undeclared(fmt.Sprintf("the %s catalog's %s messages", c.name, tag), c.messages[tag])
	}
	for _, tag := range slices.Sorted(maps.Keys(translations)) {
		undeclared(fmt.Sprintf("the panel's %s translations of the %s catalog", tag, c.name), translations[tag])
	}

	return problems
}

// Name returns the catalog's name, its namespace, which the panel's
// CatalogTranslations name it by.
func (c *Catalog[K]) Name() string {
	return c.name
}

func (c *Catalog[K]) find(locale string) (string, bool) {
	for tag := range c.messages {
		if strings.EqualFold(tag, locale) {
			return tag, true
		}
	}

	return "", false
}

// Label returns key's message as words that a builder shows, such as a
// field's label, which reads in the locale of each request that shows it:
//
//	form.NewTextInput(&p.Title).Label(forge.Label(ForgeTitle))
func (c *Catalog[K]) Label(key K) Label {
	return Label{key: string(key), catalog: c, message: func(ctx context.Context) string { return c.Message(ctx, key) }}
}

// LabelCount returns key's counted message as a Label, as MessageCount words
// it in the locale of each request that shows it:
//
//	form.NewSection("Checks").Description(health.LabelCount(ChecksFailed, failed, nil))
func (c *Catalog[K]) LabelCount(key K, count int, replace map[string]string) Label {
	return Label{key: string(key), catalog: c, message: func(ctx context.Context) string { return c.MessageCount(ctx, key, count, replace) }}
}

// LabelWith returns key's message with the values of its placeholders as a
// Label, as MessageWith words it in the locale of each request that shows it.
func (c *Catalog[K]) LabelWith(key K, replace map[string]string) Label {
	return Label{key: string(key), catalog: c, message: func(ctx context.Context) string { return c.MessageWith(ctx, key, replace) }}
}

// Label is a catalog's message that a builder shows, in the request's
// locale, which a Catalog's Label gives.
type Label struct {
	key string
	// The label's *Catalog[K], or nil for words.
	catalog any
	message func(ctx context.Context) string
}

// Message returns the label's message in the locale of ctx.
func (l Label) Message(ctx context.Context) string {
	if l.message == nil {
		return l.key
	}

	return l.message(ctx)
}

// Key returns what names the label in every locale: a catalog's key, or the
// words of a label that LabelOf made of words.
func (l Label) Key() string {
	return l.key
}

// Equal reports whether other is the same label in every locale: the same
// words, or the same key of the same catalog. Navigation groups are matched by
// it, since two catalogs may share a key, and words may spell one.
func (l Label) Equal(other Label) bool {
	return l.key == other.key && l.catalog == other.catalog
}

// attributes marks a label that a column's name gives, which the panel's
// attribute map may word.
type attributes struct{}

// AttributeLabel returns the label of a field, a column, an entry or a filter
// over column that sets none: what the panel's catalog calls column under
// validation.attributes, as Laravel's attribute map names it, with its first
// letter in upper case, in the request's locale, or else the column's name in
// words, as first_name reads "First name".
func AttributeLabel(column string) Label {
	words := localize.ColumnWords(column)

	return Label{key: words, catalog: attributes{}, message: func(ctx context.Context) string {
		if attribute, ok := localize.Attribute(ctx, Locale(ctx), column); ok {
			return localize.UpperFirst(attribute)
		}
		return words
	}}
}

// Words is what a builder shows as a label or a placeholder: words, the same
// in every locale, or a catalog's Label.
type Words interface {
	string | Label
}

// LabelOf returns words as a Label: a catalog's label as it is, and words as
// a label whose message they are in every locale.
func LabelOf[T Words](words T) Label {
	if label, ok := any(words).(Label); ok {
		return label
	}

	return Label{key: any(words).(string)}
}

// Labeled is a value with a label, such as a constant of an enum type, which
// EnumOptions offers and EnumLabels shows: words, or a catalog's label, which
// reads in the request's locale. An enum's constants may be its catalog's
// keys:
//
//	var kinds = i18n.NewCatalog("kinds", KindImage, KindVideo)
//
//	func (k Kind) Label() i18n.Label {
//		return kinds.Label(k)
//	}
type Labeled[T Words] interface {
	comparable
	Label() T
}

// ValueLabel is what shows in place of a value, such as the cells of a
// column that hold it, as table.ValueLabel gives it: words, or a catalog's
// label, which reads in the request's locale.
type ValueLabel struct {
	// Value is the value, as the record carries it.
	Value jsontext.Value
	// Label is what shows for the value.
	Label Label
}
