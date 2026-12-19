// Package i18n holds a panel's messages, looked up by key in the catalog of
// the request's locale, and the time zone and the formatting locale that the
// panel shows and reads dates and numbers in.
//
// Every text that Halogen shows, on the server or in the renderer, is a
// message in a catalog: a flat JSON object from keys, such as
// resources.created, to messages, such as "Created.". A message names its
// values as :name, and one that depends on a count has a form for each of
// the locale's CLDR plural categories, under key.one, key.other and so on,
// which the renderer picks with Intl.PluralRules and the server with the
// same rules, and which falls back to its other form.
//
// Halogen ships en and vi. Every locale falls back to en key by key.
// A panel adds a locale, or rewords some of Halogen's messages, with
// Panel.Translations, and the request's locale comes from Panel.Locale or
// Panel.LocaleFunc. Laravel for Go has no translation package, so Halogen
// keeps its own.
package i18n

// English is the default locale and the fallback for every other locale.
const English = "en"

// Vietnamese is the locale of Halogen's Vietnamese catalog.
const Vietnamese = "vi"
