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
// Halogen ships en and vi. A panel adds a language, or rewords some of
// Halogen's messages, with Panel.Translations. A message that a language
// lacks is looked up by its English text in the application's lang files,
// where halogen:lang writes them, and else reads in English.
//
// The request's language is Laravel's, which Panel.Locale or
// Panel.LocaleFunc sets, so lang.Get, mail and the jobs that the request
// dispatches read in it too. The words that a host gives a builder are
// [Label]s, which each request reads from the lang files, and
// halogen:doctor lists those that one of the panel's languages lacks.
package i18n

// English is the default locale and the fallback for every other locale.
const English = "en"

// Vietnamese is the locale of Halogen's Vietnamese catalog.
const Vietnamese = "vi"
