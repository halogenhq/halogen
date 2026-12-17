package i18n

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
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
// Panel.Catalog registers it, so that the panel fails to boot when one of its
// locales lacks a key's message.
type Catalog[K ~string] struct {
	name     string
	keys     []K
	messages map[string]map[string]string
	problems []error
}

// AnyCatalog is a catalog of any key type, as a panel registers it.
type AnyCatalog interface {
	// Problems returns what keeps a panel whose locales are locales from
	// booting with the catalog.
	Problems(locales []string) []error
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
		if tag, ok := c.find(locale); ok {
			if message, ok := c.messages[tag][string(key)]; ok {
				return message
			}
		}
	}

	return string(key)
}

// MessageWith returns key's Message with each :name replaced by its value
// in replace, as Halogen's own messages are.
func (c *Catalog[K]) MessageWith(ctx context.Context, key K, replace map[string]string) string {
	return localize.Replace(c.Message(ctx, key), replace)
}

// Problems returns what keeps a panel whose locales are locales from booting
// with the catalog: a locale's JSON that isn't an object of messages, a
// locale of the panel that has no messages in the catalog or lacks the
// message of a key, and a message whose key the catalog doesn't declare, as
// a misspelt key's.
func (c *Catalog[K]) Problems(locales []string) []error {
	problems := slices.Clone(c.problems)
	for _, locale := range locales {
		tag, ok := c.find(locale)
		if !ok {
			problems = append(problems, fmt.Errorf("the %s catalog has no %s messages, a locale of the panel: add them with Messages(%q, ...)", c.name, locale, locale))
			continue
		}
		var missing []string
		for _, key := range c.keys {
			if _, ok := c.messages[tag][string(key)]; !ok {
				missing = append(missing, fmt.Sprintf("%q", key))
			}
		}
		if len(missing) > 0 {
			problems = append(problems, fmt.Errorf("the %s catalog's %s messages lack %s", c.name, tag, strings.Join(missing, ", ")))
		}
	}
	for _, tag := range slices.Sorted(maps.Keys(c.messages)) {
		var unknown []string
		for _, key := range slices.Sorted(maps.Keys(c.messages[tag])) {
			if !slices.Contains(c.keys, K(key)) {
				unknown = append(unknown, fmt.Sprintf("%q", key))
			}
		}
		if len(unknown) > 0 {
			problems = append(problems, fmt.Errorf("the %s catalog's %s messages name keys that it doesn't declare: %s", c.name, tag, strings.Join(unknown, ", ")))
		}
	}

	return problems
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

// ValueLabel is what shows in place of a value, such as the cells of a
// column that hold it, as table.ValueLabel gives it: words, or a catalog's
// label, which reads in the request's locale.
type ValueLabel struct {
	// Value is the value, as the record carries it.
	Value jsontext.Value
	// Label is what shows for the value.
	Label Label
}
