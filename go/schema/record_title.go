package schema

// RecordTitle is the key under which a record carries its title beside its
// attributes, where its title attribute doesn't hold it: what its resource's
// RecordTitleFunc gives it, or the value of a translated attribute in the
// shown content locale. No model column can be named so.
const RecordTitle = "$title"

// RecordLocales is the key under which a record, a list's row or an
// infolist's entry states carry the content locale that gave each
// translatable column's or entry's value, by name, where the shown locale had
// none and the translation driver fell back to another.
const RecordLocales = "$locales"

// RecordHTML is the key under which a record of a create or edit page carries
// the HTML of each text entry beside a field of its name, by name. The record
// holds the field's own value under the name.
const RecordHTML = "$html"

// RecordVersionKey is the key under which a record carries its [RecordVersion],
// where its resource checks versions.
const RecordVersionKey = "$version"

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

// EntryStatesKey is the key under which a record or an infolist's entry states
// carry the [EntryState] of each entry whose functions give the record one, by
// name.
const EntryStatesKey = "$entries"
