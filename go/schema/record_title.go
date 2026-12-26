package schema

// RecordTitle is the key under which a record carries the title that its
// resource's RecordTitleFunc gives it, beside its attributes, for a resource
// whose title isn't one attribute. No model column can be named so.
const RecordTitle = "$title"

// RecordLocales is the key under which a record, a list's row or an
// infolist's entry states carry the content locale that gave each
// translatable column's or entry's value, by name, where the shown locale had
// none and the translation driver fell back to another.
const RecordLocales = "$locales"

// MaxValues is the key under which a record, a list's row or an infolist's
// entry states carry what fills the bar of each progress column or entry whose
// maximum is the record's own, by name.
const MaxValues = "$maxValues"

// Currencies is the key under which a record or an infolist's entry states
// carry the ISO 4217 code of the currency of each entry whose amount is in the
// record's own, by name.
const Currencies = "$currencies"

// Peeks is the key under which a record or an infolist's entry states carry
// the URL that answers the [RecordPeek] of the related record of each entry
// that peeks at it, by name.
const Peeks = "$peeks"
