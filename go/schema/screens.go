package schema

import (
	"encoding/json/jsontext"
	"errors"
	"fmt"
)

// Screen is a screen as the assistant composes it, which is also what a saved one keeps: queries
// and no data (D50).
type Screen struct {
	// Description is a line under the title.
	Description *string `json:"description,omitzero"`
	// Parts is what it shows, in order.
	Parts []ScreenPart `json:"parts"`
	// Title is its title.
	Title string `json:"title"`
}

// ScreenPart is a part of a screen, told apart by its `type`. It holds one of its fields.
type ScreenPart struct {
	Table  *ScreenTable
	Stats  *ScreenStats
	Chart  *ScreenChart
	Record *ScreenRecord
	Widget *ScreenWidget
	Text   *ScreenText
}

// MarshalJSONTo writes the one that it holds, with its "type".
func (s ScreenPart) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case s.Table != nil:
		return encodeTyped(enc, "table", s.Table)
	case s.Stats != nil:
		return encodeTyped(enc, "stats", s.Stats)
	case s.Chart != nil:
		return encodeTyped(enc, "chart", s.Chart)
	case s.Record != nil:
		return encodeTyped(enc, "record", s.Record)
	case s.Widget != nil:
		return encodeTyped(enc, "widget", s.Widget)
	case s.Text != nil:
		return encodeTyped(enc, "text", s.Text)
	}

	return errors.New("schema: a ScreenPart holds nothing")
}

// UnmarshalJSONFrom reads one by its "type".
func (s *ScreenPart) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "type")
	if err != nil {
		return err
	}
	switch name {
	case "table":
		*s = ScreenPart{Table: new(ScreenTable)}
		return decodeTagged(value, s.Table)
	case "stats":
		*s = ScreenPart{Stats: new(ScreenStats)}
		return decodeTagged(value, s.Stats)
	case "chart":
		*s = ScreenPart{Chart: new(ScreenChart)}
		return decodeTagged(value, s.Chart)
	case "record":
		*s = ScreenPart{Record: new(ScreenRecord)}
		return decodeTagged(value, s.Record)
	case "widget":
		*s = ScreenPart{Widget: new(ScreenWidget)}
		return decodeTagged(value, s.Widget)
	case "text":
		*s = ScreenPart{Text: new(ScreenText)}
		return decodeTagged(value, s.Text)
	}

	return fmt.Errorf("schema: no ScreenPart has the type %q", name)
}

// ScreenTable is a table of a resource's records.
type ScreenTable struct {
	// Columns is the columns that it shows, the list's own unless set.
	Columns []string `json:"columns,omitzero"`
	// Filters is values by filter name.
	Filters map[string]jsontext.Value `json:"filters,omitzero"`
	// Group is a group of the list, after a `-` for a descending order.
	Group *string `json:"group,omitzero"`
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// Lens is one of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
	Lens *string `json:"lens,omitzero"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// PerPage is how many records a page has.
	PerPage *int `json:"per_page,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Search is words that each record matches.
	Search *string `json:"search,omitzero"`
	// Sort is columns apart by commas, each after a `-` for a descending order.
	Sort *string `json:"sort,omitzero"`
	// Tab is one of the list's tabs, by name. Never with `lens`.
	Tab *string `json:"tab,omitzero"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenPartWidth is how much of a screen's width a part takes, where the screen is wide enough.
type ScreenPartWidth string

// The values of ScreenPartWidth.
const (
	// All of it.
	ScreenPartWidthFull ScreenPartWidth = "full"
	// Half of it.
	ScreenPartWidthHalf ScreenPartWidth = "half"
	// A third of it.
	ScreenPartWidthThird ScreenPartWidth = "third"
)

// ScreenStats is a row of figures, side by side.
type ScreenStats struct {
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// Stats is the figures.
	Stats []ScreenStat `json:"stats"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenStat is a figure over a resource's records.
type ScreenStat struct {
	// Aggregate is what it computes.
	Aggregate ScreenAggregate `json:"aggregate"`
	// Column is the column that it computes over, for any aggregate but `count`.
	Column *string `json:"column,omitzero"`
	// Date is a date column.
	Date *string `json:"date,omitzero"`
	// Days is how many days of `date` it covers, beside the same number before them.
	Days *int `json:"days,omitzero"`
	// Filters is values by filter name.
	Filters map[string]jsontext.Value `json:"filters,omitzero"`
	// Label is what it counts.
	Label string `json:"label"`
	// Lens is one of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
	Lens *string `json:"lens,omitzero"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Search is words that each record matches.
	Search *string `json:"search,omitzero"`
	// Tab is one of the list's tabs, by name. Never with `lens`.
	Tab *string `json:"tab,omitzero"`
}

// ScreenAggregate is what a figure computes over the records that its query matches.
type ScreenAggregate string

// The values of ScreenAggregate.
const (
	// How many there are.
	ScreenAggregateCount ScreenAggregate = "count"
	// The sum of a column.
	ScreenAggregateSum ScreenAggregate = "sum"
	// Its average.
	ScreenAggregateAvg ScreenAggregate = "avg"
	// Its least value.
	ScreenAggregateMin ScreenAggregate = "min"
	// Its greatest value.
	ScreenAggregateMax ScreenAggregate = "max"
)

// ScreenChart is a chart of a resource's records, over time or by a column.
type ScreenChart struct {
	// Aggregate is what it computes.
	Aggregate ScreenAggregate `json:"aggregate"`
	// By is the column that it groups by, in place of `date`.
	By *string `json:"by,omitzero"`
	// Chart is how it draws.
	Chart ScreenChartType `json:"chart"`
	// Column is the column that it computes over, for any aggregate but `count`.
	Column *string `json:"column,omitzero"`
	// Date is a date column.
	Date *string `json:"date,omitzero"`
	// Filters is values by filter name.
	Filters map[string]jsontext.Value `json:"filters,omitzero"`
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// Interval is the span of each bucket of `date`.
	Interval ScreenInterval `json:"interval,omitzero"`
	// Last is how many buckets it covers, up to today's.
	Last *int `json:"last,omitzero"`
	// Lens is one of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
	Lens *string `json:"lens,omitzero"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Search is words that each record matches.
	Search *string `json:"search,omitzero"`
	// Tab is one of the list's tabs, by name. Never with `lens`.
	Tab *string `json:"tab,omitzero"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenChartType is the drawing of a chart.
type ScreenChartType string

// The values of ScreenChartType.
const (
	// A line.
	ScreenChartTypeLine ScreenChartType = "line"
	// Bars.
	ScreenChartTypeBar ScreenChartType = "bar"
	// A filled line.
	ScreenChartTypeArea ScreenChartType = "area"
	// A pie.
	ScreenChartTypePie ScreenChartType = "pie"
)

// ScreenInterval is the span of a bucket of time.
type ScreenInterval string

// The values of ScreenInterval.
const (
	// A day.
	ScreenIntervalDay ScreenInterval = "day"
	// A week.
	ScreenIntervalWeek ScreenInterval = "week"
	// A month.
	ScreenIntervalMonth ScreenInterval = "month"
	// A year.
	ScreenIntervalYear ScreenInterval = "year"
)

// ScreenRecord is a record's view.
type ScreenRecord struct {
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// Key is the record's route key.
	Key RecordKey `json:"key"`
	// Parent is the key of the parent's record, for a nested resource.
	Parent *RecordKey `json:"parent,omitzero"`
	// Resource is the resource's slug.
	Resource string `json:"resource"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenWidget is a widget that the host offers to the assistant.
type ScreenWidget struct {
	// Filters is the values of its filters, by name.
	Filters map[string]jsontext.Value `json:"filters,omitzero"`
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// Widget is the widget's name.
	Widget string `json:"widget"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenText is a text between the other parts, as Markdown.
type ScreenText struct {
	// Text is the text.
	Text string `json:"text"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenView is a screen as a viewer sees it, resolved for them. The data of each part loads apart
// from it.
type ScreenView struct {
	// Description is the line under the title.
	Description *string `json:"description,omitzero"`
	// Parts is its parts, in order.
	Parts []ScreenPartView `json:"parts"`
	// Title is its title.
	Title string `json:"title"`
	// URL is the screen as a page.
	URL *string `json:"url,omitzero"`
}

// ScreenPartView is a part of a screen as a viewer sees it.
type ScreenPartView struct {
	// Component is the component that draws a host's widget.
	Component *string `json:"component,omitzero"`
	// DataURL is where its data answers, a `ScreenPartData`. Text and a notice have none.
	DataURL *string `json:"dataUrl,omitzero"`
	// Heading is the heading over it.
	Heading *string `json:"heading,omitzero"`
	// ListURL is the resource's list with the table's query, which **Open the list** leads to.
	ListURL *string `json:"listUrl,omitzero"`
	// Text is the Markdown of a text, or a notice's words.
	Text *string `json:"text,omitzero"`
	// Type is what it shows.
	Type ScreenPartKind `json:"type"`
	// Width is how much of the screen's width it takes, all of it unless set.
	Width ScreenPartWidth `json:"width,omitzero"`
}

// ScreenPartKind is the kind of a part as its viewer sees it.
type ScreenPartKind string

// The values of ScreenPartKind.
const (
	// A table.
	ScreenPartKindTable ScreenPartKind = "table"
	// Figures.
	ScreenPartKindStats ScreenPartKind = "stats"
	// A chart.
	ScreenPartKindChart ScreenPartKind = "chart"
	// A record.
	ScreenPartKindRecord ScreenPartKind = "record"
	// A widget of the host.
	ScreenPartKindWidget ScreenPartKind = "widget"
	// Text.
	ScreenPartKindText ScreenPartKind = "text"
	// Why a part can't show, such as a resource that the viewer may not open.
	ScreenPartKindNotice ScreenPartKind = "notice"
)

// ScreenPartData is the data of a part, under the part's own query string, told apart by its
// `type`. It holds one of its fields.
type ScreenPartData struct {
	Table  *ScreenTableData
	Stats  *ScreenStatsData
	Chart  *ScreenChartData
	Record *ScreenRecordData
	Widget *ScreenWidgetData
}

// MarshalJSONTo writes the one that it holds, with its "type".
func (s ScreenPartData) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case s.Table != nil:
		return encodeTyped(enc, "table", s.Table)
	case s.Stats != nil:
		return encodeTyped(enc, "stats", s.Stats)
	case s.Chart != nil:
		return encodeTyped(enc, "chart", s.Chart)
	case s.Record != nil:
		return encodeTyped(enc, "record", s.Record)
	case s.Widget != nil:
		return encodeTyped(enc, "widget", s.Widget)
	}

	return errors.New("schema: a ScreenPartData holds nothing")
}

// UnmarshalJSONFrom reads one by its "type".
func (s *ScreenPartData) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	name, value, err := readTagged(dec, "type")
	if err != nil {
		return err
	}
	switch name {
	case "table":
		*s = ScreenPartData{Table: new(ScreenTableData)}
		return decodeTagged(value, s.Table)
	case "stats":
		*s = ScreenPartData{Stats: new(ScreenStatsData)}
		return decodeTagged(value, s.Stats)
	case "chart":
		*s = ScreenPartData{Chart: new(ScreenChartData)}
		return decodeTagged(value, s.Chart)
	case "record":
		*s = ScreenPartData{Record: new(ScreenRecordData)}
		return decodeTagged(value, s.Record)
	case "widget":
		*s = ScreenPartData{Widget: new(ScreenWidgetData)}
		return decodeTagged(value, s.Widget)
	}

	return fmt.Errorf("schema: no ScreenPartData has the type %q", name)
}

// ScreenTableData is a table's page of records.
type ScreenTableData struct {
	// Table is the table, as a table widget's.
	Table TableWidgetData `json:"table"`
}

// ScreenStatsData is the figures.
type ScreenStatsData struct {
	// Stats is the figures, as a stats widget's.
	Stats StatsOverview `json:"stats"`
}

// ScreenChartData is the chart's values.
type ScreenChartData struct {
	// Chart is the chart, as a chart widget's.
	Chart Chart `json:"chart"`
}

// ScreenRecordData is the record.
type ScreenRecordData struct {
	// Record is the record, as its View page shows it in a modal.
	Record RecordView `json:"record"`
}

// ScreenWidgetData is a host's widget's data.
type ScreenWidgetData struct {
	// Data is the data, which its component reads.
	Data jsontext.Value `json:"data"`
}

// SavedScreen is a screen that a user keeps.
type SavedScreen struct {
	// Description is the line under the title.
	Description *string `json:"description,omitzero"`
	// ID is its ID, a ULID.
	ID string `json:"id"`
	// IsOwn is whether the viewer saved it, and so may change it.
	IsOwn bool `json:"isOwn,omitzero"`
	// Owner is who saved it. Absent on the viewer's own, and once their account is gone.
	Owner *DiscussionUser `json:"owner,omitzero"`
	// Pinned is whether the sidebar lists it.
	Pinned bool `json:"pinned,omitzero"`
	// Shared is whether the team sees it.
	Shared bool `json:"shared,omitzero"`
	// Title is its title.
	Title string `json:"title"`
	// UpdatedAt is when it last changed, in RFC 3339.
	UpdatedAt string `json:"updatedAt"`
	// URL is its page.
	URL string `json:"url"`
}

// SavedScreenWrite is the JSON body that saves a screen, `POST {panel}/screens`, or changes one of
// the user's, `PATCH {panel}/screens/{id}`, which keeps what it leaves out. A new one names a
// call's screen in `source` or a saved screen in `copy`, never both.
type SavedScreenWrite struct {
	// Copy is a saved screen that the viewer may open, whose queries a new one keeps, private to the
	// viewer. Only `POST` takes it.
	Copy *string `json:"copy,omitzero"`
	// Pinned is whether the sidebar lists it.
	Pinned *bool `json:"pinned,omitzero"`
	// Shared is whether the team sees it.
	Shared *bool `json:"shared,omitzero"`
	// Source is the call whose screen to keep. A change replaces its own with it.
	Source *ScreenSource `json:"source,omitzero"`
	// Title is its title, the screen's own unless set.
	Title *string `json:"title,omitzero"`
}

// ScreenSource is the call whose screen a save keeps. The browser never sends a screen of its own.
type ScreenSource struct {
	// ConversationID is the conversation's ID.
	ConversationID string `json:"conversationId"`
	// ToolCallID is the call's ID.
	ToolCallID string `json:"toolCallId"`
}

// McpScreen is a screen in an AI client: what the `show-screen` tool of a panel's MCP server
// answers under `_meta["halogenhq.dev/screen"]`, for the card that the client draws. It holds only
// what its reader may see, though a client keeps it from the model.
type McpScreen struct {
	// Data is the data of each part, by the part's `dataUrl`, so that the card asks the server for
	// nothing.
	Data map[string]ScreenPartData `json:"data"`
	// Panel is the panel that it comes from.
	Panel McpScreenPanel `json:"panel"`
	// ReadAt is when it was read, in RFC 3339.
	ReadAt string `json:"readAt"`
	// Screen is the screen. Its `url` is the page of the panel that shows the same.
	Screen ScreenView `json:"screen"`
	// V is the build of the document that draws it, which the document's `ui://` address names. A
	// card of another build shows only the way to the panel.
	V string `json:"v"`
}

// McpScreenPanel is what a card reads of the panel: its address, and how it writes words, numbers
// and dates for the user.
type McpScreenPanel struct {
	// BrandName is the panel's name.
	BrandName string `json:"brandName"`
	// FormattingLocale is the locale that numbers and dates are written in, as a BCP 47 tag.
	FormattingLocale string `json:"formattingLocale"`
	// Locale is the language of its words, as a BCP 47 tag.
	Locale string `json:"locale"`
	// Timezone is the IANA time zone that dates and times are written in.
	Timezone string `json:"timezone"`
	// URL is the panel's address, with its origin.
	URL string `json:"url"`
}
