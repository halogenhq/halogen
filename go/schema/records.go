package schema

import (
	"context"
	"encoding/json/jsontext"
)

// BulkActionRun is the JSON body of a bulk action's run, `POST {resource}/bulk-actions/{action}`
// and a relation manager's: the records that it runs on, beside the modal's input.
type BulkActionRun struct {
	BulkSelection

	// Input is the modal's input, by field.
	Input map[string]jsontext.Value `json:"input"`
}

// BulkSelection is the records that a bulk action runs on: the selected ones by route key in Keys,
// with their versions for an action that requires them, or with All, every record that the list's
// search, filters and tab match but those in Except, deselected since. The two exclude each other: a
// run refuses a body that sets both.
type BulkSelection struct {
	// All is whether the action runs on every record that the list's query matches.
	All bool `json:"all,omitzero"`
	// Except is the route keys of the records deselected since, with All.
	Except []string `json:"except,omitzero"`
	// Keys is the route keys of the selected records.
	Keys []string `json:"keys,omitzero"`
	// Versions is the selected records' versions as the page showed them, for an action that
	// requires them.
	Versions RecordVersions `json:"versions,omitzero"`
}

// PlannerRow is a row of a planner for the user.
type PlannerRow struct {
	// Label is the title of the related record that the row is of.
	Label *string `json:"label,omitzero"`
	// Unavailable is the time that the row isn't free, which the planner shades and which refuses
	// nothing. Absent when there is none.
	Unavailable []UnavailableTime `json:"unavailable,omitzero"`
	// Value is the key of the related record as text, or none for the row of the records without one.
	Value *string `json:"value"`
}

// UnavailableTime is a stretch of time in a row of a planner, whose moments are as its columns hold
// them: instants in UTC, wall times, or dates.
type UnavailableTime struct {
	// End is when it ends: the moment itself, or the last day for a planner of dates.
	End string `json:"end"`
	// Start is when it starts.
	Start string `json:"start"`
}

// BoardColumnRecords is a column of a board as the list's query fills it.
type BoardColumnRecords struct {
	// Label is the title of the related record that a board by a relation has as the column.
	Label *string `json:"label,omitzero"`
	// Total is how many of the matching records the column holds, of which the page has the first
	// ones.
	Total int64 `json:"total"`
	// Value is the column's value as text, or none for the records without a value.
	Value *string `json:"value"`
}

// BulkActionNames is the names of the bulk actions that each record of the list's page allows, by
// route key. A record without any can't be selected.
type BulkActionNames map[string][]string

// FileURLs is URLs of the files that a record's file fields hold, by field and then by path, which
// preview or download them. A signed URL expires.
type FileURLs map[string]map[string]string

// FileDetails is a stored file as an entry, a column or a file field shows it. The server tells an
// image, a PDF, audio and video by the file's first bytes, never by its name or the type that its
// disk reports, and only such a file has a Viewer: any other one downloads. A file that its disk no
// longer has carries its Name alone.
type FileDetails struct {
	// DownloadURL is the signed URL that downloads the file under its name.
	DownloadURL *string `json:"downloadUrl,omitzero"`
	// ExpiresAt is when URL and DownloadURL expire, in seconds since the Unix epoch.
	ExpiresAt *int64 `json:"expiresAt,omitzero"`
	// Name is the name that the file had on the computer it came from, where the record keeps it, or
	// the last segment of its path.
	Name string `json:"name"`
	// Size is the file's size, in bytes.
	Size *int64 `json:"size,omitzero"`
	// Type is the MIME type that the file's first bytes show, which URL serves it as.
	Type *string `json:"type,omitzero"`
	// URL is the URL that shows the file in the page: signed, for an image, audio and video, or the
	// panel's own for a PDF.
	URL *string `json:"url,omitzero"`
	// Viewer is how a renderer shows the file over the page. Absent for one that it only downloads.
	Viewer FileViewer `json:"viewer,omitzero"`
}

// FileDetailsByPath is the files that a record's `openable` file fields hold, by field and then by
// path, as FileURLs keys its URLs.
type FileDetailsByPath map[string]map[string]FileDetails

// FileViewer is how a renderer shows a file over the page.
type FileViewer string

// The values of FileViewer.
const (
	// The image, which the user zooms.
	FileViewerImage FileViewer = "image"
	// The browser's own PDF viewer.
	FileViewerPDF FileViewer = "pdf"
	// The browser's audio player.
	FileViewerAudio FileViewer = "audio"
	// The browser's video player.
	FileViewerVideo FileViewer = "video"
)

// NamedImage is an image that an image column or an image entry shows by its own name, such as one of a
// record's media.
type NamedImage struct {
	// Caption is the text under the image in an [ImageEntry], such as who took it. A column and a stack
	// draw none.
	Caption *string `json:"caption,omitzero"`
	// Name is the image's text alternative.
	Name string `json:"name"`
	// URL is the URL that shows the image. Absent for a file that has no picture, which shows as an
	// icon.
	URL *string `json:"url,omitzero"`
}

// NamedImage returns the image itself, a [Pictured].
func (i NamedImage) NamedImage(context.Context) NamedImage { return i }

// Pictured is an item of a plugin's value that an image column or an image entry shows, such as a media
// of a collection. Its name and its caption read in the language of ctx.
type Pictured interface {
	NamedImage(ctx context.Context) NamedImage
}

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

// RecordNavigation is the neighbours of a record page's record in the list that the page's `list` query
// holds: the nearest before and after it in the list's order whose same page the user may open, and its
// place among the records that the list matches.
type RecordNavigation struct {
	// Next is the route key of the record after it, or none for the last.
	Next *string `json:"next"`
	// Position is the record's place in the list, from 1, or none for a record that the list doesn't
	// match and one past the records that the backend counts.
	Position *int64 `json:"position"`
	// Previous is the route key of the record before it, or none for the first.
	Previous *string `json:"previous"`
	// Total is how many records the list matches, or none for more than the backend counts: the table's
	// count limit, and 10,000 at most.
	Total *int64 `json:"total"`
}

// RecordParents is the route key of each record's parent in a list that shows as a tree, by the
// record's own route key. A record without a parent isn't here. One whose parent the list doesn't
// hold, such as one in the trash, is nil, which the wire sends as null.
type RecordParents map[string]*string

// RecordURLs is the URLs that a table's `record_url` gives its rows, by route key: nil, which the
// wire sends as null, for a row that isn't a link. A row the table gives no URL links to its
// record's page.
type RecordURLs map[string]*string

// RecordVersions is the version token (D24) of each record of a table's page that a bulk action
// requiring versions may select, by route key, which the action's run sends back for the selected
// records.
type RecordVersions map[string]RecordVersion

// ColumnSummaries is the values of a table's summaries, by column name.
type ColumnSummaries map[string]ColumnSummary

// ColumnSummary is the values of one column's summaries, by the summarizer's kind: a sum, an
// average or a count as a number, or as text for a Decimal or a whole number past what a JavaScript
// number holds, and a range as its Min and Max. A summary of no values is null.
type ColumnSummary struct {
	// Average is the average of the values that aren't empty.
	Average Nullable[jsontext.Value] `json:"average,omitzero"`
	// Count is how many records have a value.
	Count *int64 `json:"count,omitzero"`
	// Custom is the values of the column's `custom` summaries, by their names: a number, as text for
	// a `Decimal` or a whole number past what a JavaScript number holds, a moment or text, and `null`
	// for an aggregate of no values.
	Custom map[string]jsontext.Value `json:"custom,omitzero"`
	// Icons is, for a count of its icons, how many records have each value that the column draws an
	// icon for, in the column's order: `true` then `false` for a `boolean` column, else its `icons`'
	// values.
	Icons []SummaryIcon `json:"icons,omitzero"`
	// Range is the smallest and the largest value, as the records carry them.
	Range *SummaryRange `json:"range,omitzero"`
	// Sum is the sum of the values.
	Sum Nullable[jsontext.Value] `json:"sum,omitzero"`
}

// SummaryIcon is how many records have Value, a value that an IconColumn draws an icon for.
type SummaryIcon struct {
	Count int64          `json:"count"`
	Value jsontext.Value `json:"value"`
}

// SummaryRange is the smallest and the largest of a column's values, each a number, text or null.
type SummaryRange struct {
	Max jsontext.Value `json:"max"`
	Min jsontext.Value `json:"min"`
}

// TableSummaries is the summaries of a list's columns: over the records of the page, when they
// aren't all the matching records, and over all the records that the query matches.
type TableSummaries struct {
	// All is the summaries of all the records that the list's search, filters and tab match: null for
	// a table over a source whose page holds only some of them.
	All Nullable[ColumnSummaries] `json:"all"`
	// Page is the summaries of the page's records, which a list with one page, or one that scrolls on
	// without pages, has none of.
	Page ColumnSummaries `json:"page,omitzero"`
}

// RecordOutcome is how a bulk action's run went on one selected record.
type RecordOutcome struct {
	// Key is the record's route key, as the selection sent it.
	Key string `json:"key"`
	// Outcome is what the run did with the record.
	Outcome Outcome `json:"outcome"`
	// Reason is why the run rejected the record, failed on it or didn't attempt it, when it says.
	Reason *string `json:"reason,omitzero"`
	// Title is the record's title, when the run found the record.
	Title *string `json:"title,omitzero"`
}

// Outcome is what a bulk action's run did with one selected record.
type Outcome string

// The outcomes of a bulk action's run on a record.
const (
	// OutcomeSucceeded is a run on the record whose writes stay.
	OutcomeSucceeded Outcome = "succeeded"
	// OutcomeRejected is a record that the run didn't run on: out of the user's reach, refused by
	// the action, changed since the user selected it, or skipped.
	OutcomeRejected Outcome = "rejected"
	// OutcomeFailed is a run that failed on the record, whose writes rolled back.
	OutcomeFailed Outcome = "failed"
	// OutcomeNotAttempted is a record that the run stopped before.
	OutcomeNotAttempted Outcome = "notAttempted"
)
