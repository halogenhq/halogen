// Package i18n holds a panel's messages, looked up by key in the catalog of
// the request's locale, and the time zone and the formatting locale that the
// panel shows and reads dates and numbers in.
//
// Every text that Halogen shows, on the server or in the renderer, is a
// message in a catalog: a flat JSON object from keys, such as
// resources.created, to messages, such as "Created.". A message names its
// values as :name, and one that depends on a count has a form for each of
// the locale's CLDR plural categories, under key.one, key.other and so on,
// which the renderer picks with Intl.PluralRules. The server's own counted
// messages have one and other forms alone.
//
// Halogen ships the en catalog, which every other locale falls back to key by
// key. A panel adds a locale, or rewords some of Halogen's messages, with
// Panel.Translations, and the request's locale comes from Panel.Locale or
// Panel.LocaleFunc. Laravel for Go has no translation package, so Halogen
// keeps its own.
package i18n

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"strings"

	"halogenhq.dev/halogen/lang"
)

// English is the locale of the catalog that Halogen ships, which every other
// falls back to.
const English = "en"

var pluralCategories = []string{"zero", "one", "two", "few", "many", "other"}

// Translator is a panel's catalogs, by BCP 47 tag: Halogen's en, and those
// that the panel adds.
type Translator struct {
	catalogs map[string]map[string]string
}

// NewTranslator returns a translator that holds Halogen's en catalog.
func NewTranslator() (*Translator, error) {
	t := &Translator{catalogs: map[string]map[string]string{}}
	if err := t.Add(English, lang.English()); err != nil {
		return nil, err
	}

	return t, nil
}

// Add adds locale's messages, or rewords those of the keys that catalog
// names: a JSON object from the keys of Halogen's en catalog to messages,
// such as {"resources.created": "Đã tạo."}. A key that catalog leaves out
// keeps its en message. It fails when locale isn't a language tag, such as
// vi or pt-BR, when catalog isn't an object of strings, or when it names a
// key that Halogen has no message for, as a misspelt key does.
func (t *Translator) Add(locale string, catalog []byte) error {
	tag := strings.ReplaceAll(locale, "_", "-")
	isTag := tag != "" && !slices.ContainsFunc(strings.Split(tag, "-"), func(part string) bool {
		return part == "" || strings.ContainsFunc(part, func(c rune) bool { return !isAlphanumeric(c) })
	})
	if !isTag {
		return fmt.Errorf("%q isn't a language tag, such as \"vi\" or \"pt-BR\"", locale)
	}
	var messages map[string]string
	if err := json.Unmarshal(catalog, &messages); err != nil {
		return fmt.Errorf("the %s translations aren't a JSON object of messages: %w", tag, err)
	}
	if english, ok := t.catalogs[English]; ok {
		var unknown []string
		for _, key := range slices.Sorted(maps.Keys(messages)) {
			if !isKnown(english, key) {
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

	return nil
}

// isKnown reports whether english has a message for key, or for the plural
// message that key is a form of.
func isKnown(english map[string]string, key string) bool {
	if _, ok := english[key]; ok {
		return true
	}
	base, category, ok := cutLast(key, ".")
	if !ok || !slices.Contains(pluralCategories, category) {
		return false
	}
	_, ok = english[base+".other"]

	return ok
}

func cutLast(text, separator string) (before, after string, found bool) {
	if i := strings.LastIndex(text, separator); i >= 0 {
		return text[:i], text[i+len(separator):], true
	}

	return text, "", false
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
// for, en among them, in order.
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
	for _, locale := range []string{locale, English} {
		if message, ok := t.catalogs[locale][key]; ok {
			return message
		}
	}

	return key
}

// Choice returns the form of the plural message key for count in locale, or
// else in en: key.one for one and key.other for any other count, or
// key.other alone in a catalog that has no one form, as Vietnamese, which has
// no plural. The server knows no other plural rule, so a message that needs
// few or many is the renderer's, which picks with Intl.PluralRules.
func (t *Translator) Choice(locale, key string, count int) string {
	category := "other"
	if count == 1 {
		category = "one"
	}
	for _, form := range []struct{ locale, category string }{{locale, category}, {locale, "other"}, {English, category}} {
		if message, ok := t.catalogs[form.locale][key+"."+form.category]; ok {
			return message
		}
	}

	return key
}

// Catalog returns locale's messages over en's: the catalog that the
// renderer looks its messages up in.
func (t *Translator) Catalog(locale string) map[string]string {
	catalog := maps.Clone(t.catalogs[English])
	maps.Copy(catalog, t.catalogs[locale])

	return catalog
}

// Version returns a hash of locale's catalog, which changes whenever one of
// its messages does, so that a browser that kept the catalog knows when to
// fetch it again.
func (t *Translator) Version(locale string) string {
	encoded, err := json.Marshal(t.Catalog(locale), json.Deterministic(true))
	if err != nil {
		// A map of strings always writes.
		panic(err)
	}
	sum := sha256.Sum256(encoded)

	return hex.EncodeToString(sum[:8])
}

// Replace replaces each :name in message with replace's value of name, in
// one pass, so that a value can't bring in another placeholder. An unknown
// :name stays as it is.
func Replace(message string, replace map[string]string) string {
	if len(replace) == 0 {
		return message
	}
	var text strings.Builder
	rest := message
	for {
		colon := strings.IndexByte(rest, ':')
		if colon < 0 {
			break
		}
		text.WriteString(rest[:colon])
		after := rest[colon+1:]
		length := strings.IndexFunc(after, func(c rune) bool { return !isAlphanumeric(c) && c != '_' })
		if length < 0 {
			length = len(after)
		}
		if value, ok := replace[after[:length]]; ok && length > 0 {
			text.WriteString(value)
			rest = after[length:]
			continue
		}
		text.WriteByte(':')
		rest = after
	}
	text.WriteString(rest)

	return text.String()
}

// isAlphanumeric reports whether c is an ASCII letter or digit.
func isAlphanumeric(c rune) bool {
	return 'a' <= c && c <= 'z' || 'A' <= c && c <= 'Z' || '0' <= c && c <= '9'
}
