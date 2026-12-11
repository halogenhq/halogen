package schema

import "encoding/json/jsontext"

// BulkActionNames is the names of the bulk actions that each record of the list's page allows, by
// route key. A record without any can't be selected.
type BulkActionNames map[string][]string

// FileURLs is the URLs of the files that a record's file fields hold, by field and then by path,
// which the edit and View pages preview them with. A private file's URL is signed, and expires.
type FileURLs map[string]map[string]string

// RecordAbilities is what the user may do to each record of a table's page, by route key.
type RecordAbilities map[string][]RecordAbility

// RecordAbility is what the user may do to a record, as the `can` props name it.
type RecordAbility string

// The values of RecordAbility.
const (
	// Open the record's View page.
	RecordAbilityView RecordAbility = "view"
	// Edit the record.
	RecordAbilityUpdate RecordAbility = "update"
	// Delete the record.
	RecordAbilityDelete RecordAbility = "delete"
)

// RecordGroup is the records of one group on a page of a grouped list: they follow each other from
// `start`, and a group goes on to the next page when the page ends inside it.
type RecordGroup struct {
	// Count is how many of the page's records the group holds.
	Count int64 `json:"count"`
	// Key is the group's value as text, which tells the groups apart, or none for the records without
	// a value.
	Key *string `json:"key"`
	// Start is the index on the page of the group's first record.
	Start int64 `json:"start"`
	// Summaries is the group's summaries, by column name, which the columns' summarizers fill.
	Summaries map[string]jsontext.Value `json:"summaries,omitzero"`
	// Title is what the group's row says: the value's label, a related record's title or a day in ISO
	// 8601, or none for the records without a value.
	Title *string `json:"title"`
}

// RecordURLs is the URLs that a table's `record_url` gives its rows, by route key: nil, which the
// wire sends as null, for a row that isn't a link. A row the table gives no URL links to its
// record's page.
type RecordURLs map[string]*string

// RecordVersions is the version token (D24) of each record of a table's page that a bulk action
// requiring versions may select, by route key, which the action's run sends back for the selected
// records.
type RecordVersions map[string]RecordVersion
