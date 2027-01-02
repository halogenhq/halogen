package schema

// SavedView is a list's state saved under a name, which its owner applies, renames, updates, shares
// or deletes, and others apply or copy once it is shared.
type SavedView struct {
	// ID is the view's key, a ULID.
	ID string `json:"id"`
	// IsDefault is whether a visit to the list without a query applies the view, for its owner.
	IsDefault bool `json:"isDefault"`
	// IsOwn is whether the view is the user's own, which only they change.
	IsOwn bool `json:"isOwn"`
	// Name is the view's name.
	Name string `json:"name"`
	// Shared is whether the team sees the view.
	Shared bool `json:"shared"`
	// State is what the view applies, through the table's whitelist as it stands.
	State TableState `json:"state"`
}

// SavedViewLink is a view that the command palette opens, of any list that the user may open. `GET
// {panel}/saved-views` answers them all: the user's own, then those that others share, each in name
// order. A list under one record, such as a relation manager's, has none here.
type SavedViewLink struct {
	// ID is the view's key, a ULID.
	ID string `json:"id"`
	// IsOwn is whether the view is the user's own.
	IsOwn bool `json:"isOwn"`
	// ListLabel is what the menu calls the list.
	ListLabel string `json:"listLabel"`
	// ListURL is the path of the list, without a query.
	ListURL string `json:"listUrl"`
	// Name is the view's name.
	Name string `json:"name"`
	// State is what the view applies, through the table's whitelist as it stands.
	State TableState `json:"state"`
}

// SavedViewWrite is the JSON body that saves a list's state as a view, `POST
// {resource}/saved-views`, which needs a Name, or changes one of the user's views, `PATCH
// {resource}/saved-views/{id}`, which keeps what it leaves out.
type SavedViewWrite struct {
	// IsDefault is whether a visit to the list without a query applies the view.
	IsDefault *bool `json:"isDefault,omitzero"`
	// Layout is the layout of the list's columns, or null to leave the viewer's as it is.
	Layout Nullable[TableLayout] `json:"layout,omitzero"`
	// Name is the view's name.
	Name *string `json:"name,omitzero"`
	// Query is the list's query string, without its `?`, or null for the list's defaults.
	Query Nullable[string] `json:"query,omitzero"`
	// Shared is whether the team sees the view.
	Shared *bool `json:"shared,omitzero"`
}

// SavedViews is the views of a list that a user may apply: their own, then those that others share
// with the team, each in name order.
type SavedViews struct {
	// CanShare is whether the resource's policy lets the user share their views with the team.
	CanShare bool `json:"canShare"`
	// Views is the views.
	Views []SavedView `json:"views"`
}

// SortLevel is a level of a table's sort, or its group, and its direction: `name` in the query
// string, or `-name` from the highest value down.
type SortLevel struct {
	// Descending is whether it runs from the highest value down.
	Descending bool `json:"descending"`
	// Name is the column or the group.
	Name string `json:"name"`
}

// ListLayout is a layout of a list's records in place of its rows.
type ListLayout string

// The values of ListLayout.
const (
	// The columns of the table's Board.
	ListLayoutBoard ListLayout = "board"
	// The table's Calendar.
	ListLayoutCalendar ListLayout = "calendar"
	// The table's Planner.
	ListLayoutPlanner ListLayout = "planner"
)

// CalendarView is what a calendar shows around its date.
type CalendarView string

// The values of CalendarView.
const (
	// The date's month, in whole weeks.
	CalendarViewMonth CalendarView = "month"
	// The date's week.
	CalendarViewWeek CalendarView = "week"
	// The date alone.
	CalendarViewDay CalendarView = "day"
	// The date's month as a list, by day.
	CalendarViewAgenda CalendarView = "agenda"
)

// PlannerView is what a planner shows across, around its date.
type PlannerView string

// The values of PlannerView.
const (
	// The hours of the date.
	PlannerViewDay PlannerView = "day"
	// The days of the date's week.
	PlannerViewWeek PlannerView = "week"
	// The days of the date's month.
	PlannerViewMonth PlannerView = "month"
)

// TableDensity is how much room a table's rows take.
type TableDensity string

// The values of TableDensity.
const (
	// Rows of the panel's row height, which fit the most records in view.
	TableDensityCompact TableDensity = "compact"
	// Taller rows and controls, which read and tap more easily.
	TableDensityComfortable TableDensity = "comfortable"
)

// TableLayout is how a viewer lays a table out: which columns show, in which order, which stay
// pinned at the start while the rest scroll, how wide the columns they resized are, in pixels, and
// how dense the rows are. The browser keeps it per user, panel and resource, and a saved view keeps
// it with its query. It names the table's columns only.
type TableLayout struct {
	// ColumnOrder is the columns in the viewer's order, which the others follow in the table's.
	ColumnOrder []string `json:"columnOrder"`
	// ColumnSizing is the width of each column that the viewer resized, in pixels, by column name.
	ColumnSizing map[string]int64 `json:"columnSizing"`
	// ColumnVisibility is whether each toggleable column shows, by column name.
	ColumnVisibility map[string]bool `json:"columnVisibility"`
	// Density is how much room the rows take.
	Density TableDensity `json:"density"`
	// Pinned is the columns pinned at the start, in order.
	Pinned []string `json:"pinned"`
}

// TableQuery is a table's search, sort, group, filters, tab and page, as its query string sets
// them.
type TableQuery struct {
	// Cursor is the page of a cursor-paginated table, `?cursor=..`.
	Cursor *string `json:"cursor"`
	// Filters is the filters' values, by filter name.
	Filters map[string]FilterValue `json:"filters"`
	// Group is the group that keeps the records together, which orders them before the sort,
	// `?group=stage` or `?group=-stage` for the groups from the highest value down.
	Group *SortLevel `json:"group"`
	// Calendar is what the calendar shows, `?calendar=week`, or else its default view. The other
	// layouts have none.
	Calendar CalendarView `json:"calendar,omitzero"`
	// Date is the date that the calendar or the planner shows, `?date=2026-12-24`, or else today in the
	// panel's time zone. The other layouts have none.
	Date string `json:"date,omitzero"`
	// Layout is the layout in place of the rows, `?layout=board`, `?layout=calendar` or
	// `?layout=planner`, which the table must offer.
	Layout ListLayout `json:"layout,omitzero"`
	// Limits is how many records each column of the board shows, by its value, `?limits[draft]=50`:
	// one page of the table's page size for a column without one. The column of the records without a
	// value has the empty key.
	Limits map[string]int64 `json:"limits,omitempty"`
	// Locale is the content locale that the table's translatable columns show, `?locale=..`: one of
	// the table's `locales`, or else their `active`. A table without translatable columns has none.
	Locale string `json:"locale,omitzero"`
	// Page is the page that the query string asks for, `?page=..`, or nil when it asks for none: the
	// paginator holds the one shown.
	Page *int64 `json:"page"`
	// PerPage is the page size that the query string asks for, `?per_page=..`, or the table's default
	// for one that it doesn't offer; nil when it asks for none.
	PerPage *int64 `json:"perPage"`
	// Planner is what the planner shows, `?planner=week`, or else its default view. The other layouts
	// have none.
	Planner PlannerView `json:"planner,omitzero"`
	// Search is the search, `?search=..`.
	Search *string `json:"search"`
	// SearchColumns is the searches of the columns that search on their own, by column name,
	// `?search_columns[email]=..`.
	SearchColumns map[string]string `json:"searchColumns"`
	// Sort is the columns to sort by, in turn, `?sort=-published_at,title`: each later one orders the
	// records that the ones before it order alike.
	Sort []SortLevel `json:"sort"`
	// Tab is the open tab, `?tab=..`: one of the table's tabs, or else its default tab or its first;
	// nil for a table without tabs.
	Tab *string `json:"tab"`
	// Total is the total that the list counted before, `?total=..`, which a visit to another of its
	// pages carries so that the list doesn't count its records again. The page's props leave it out.
	Total *int64 `json:"-"`
}

// TableState is the state of a list that a saved view keeps: its query and the layout of its
// columns.
type TableState struct {
	// Layout is how the view lays the table's columns out, or none to leave the viewer's layout as it
	// is.
	Layout *TableLayout `json:"layout"`
	// Query is the list's query string without its `?`, as its URL holds it: the search, the filters,
	// the sort, the group, the tab and the page size, without the page.
	Query string `json:"query"`
}

// QueryBuilderProps is the props of a QueryBuilder filter: what its rules may constrain, and how many
// rules its tree holds and how deep it nests.
type QueryBuilderProps struct {
	// Constraints is what the rules may constrain, in the order the builder offers them.
	Constraints []QueryConstraint `json:"constraints"`
	// MaxDepth is how deep the tree nests: the builder's own rules are at depth 1, and each "or"
	// block's groups one deeper.
	MaxDepth int `json:"maxDepth"`
	// MaxRules is the most rules that the tree holds, counting each constraint's rule but not the
	// blocks.
	MaxRules int `json:"maxRules"`
}

// QueryConstraint is what a query builder's rule may constrain: a column, or a relation.
type QueryConstraint struct {
	// Kind is what kind of value the constraint compares, which picks its input.
	Kind QueryConstraintKind `json:"kind"`
	// Label is what the builder calls it.
	Label string `json:"label"`
	// Name is the constraint's name in a rule's `constraint`.
	Name string `json:"name"`
	// Operators is the operators that a rule may apply, in the order the builder offers them.
	Operators []QueryOperator `json:"operators"`
	// Options is the choices of a select constraint, in order.
	Options []SelectOption `json:"options,omitzero"`
}

// QueryConstraintKind is what kind of value a query builder's constraint compares.
type QueryConstraintKind string

// The values of QueryConstraintKind.
const (
	// Text, compared ignoring case.
	QueryConstraintKindText QueryConstraintKind = "text"
	// A number.
	QueryConstraintKindNumber QueryConstraintKind = "number"
	// A date, or a date and time, compared by days.
	QueryConstraintKindDate QueryConstraintKind = "date"
	// A boolean.
	QueryConstraintKindBoolean QueryConstraintKind = "boolean"
	// One of a list of choices.
	QueryConstraintKindSelect QueryConstraintKind = "select"
	// The records that a relation relates.
	QueryConstraintKindRelationship QueryConstraintKind = "relationship"
)

// QueryOperator is how a query builder's rule compares its constraint's value. A rule's operator
// followed by `.inverse` keeps the records that the operator doesn't. A record without a value is one of them for the
// inverse of `contains`, `starts_with`, `ends_with`, `equals` and `is`, and not for the others'.
type QueryOperator string

// The values of QueryOperator.
const (
	// The text contains the rule's text.
	QueryOperatorContains QueryOperator = "contains"
	// The text starts with the rule's text.
	QueryOperatorStartsWith QueryOperator = "starts_with"
	// The text ends with the rule's text.
	QueryOperatorEndsWith QueryOperator = "ends_with"
	// The value equals the rule's.
	QueryOperatorEquals QueryOperator = "equals"
	// The number is at least the rule's.
	QueryOperatorIsMin QueryOperator = "is_min"
	// The number is at most the rule's.
	QueryOperatorIsMax QueryOperator = "is_max"
	// The date is after the rule's day.
	QueryOperatorIsAfter QueryOperator = "is_after"
	// The date is before the rule's day.
	QueryOperatorIsBefore QueryOperator = "is_before"
	// The date is on the rule's day.
	QueryOperatorIsDate QueryOperator = "is_date"
	// The date is in the rule's month, `YYYY-MM`.
	QueryOperatorIsMonth QueryOperator = "is_month"
	// The date is in the rule's year.
	QueryOperatorIsYear QueryOperator = "is_year"
	// The date is in the days that the rule's DateRange names.
	QueryOperatorIsRange QueryOperator = "is_range"
	// The boolean is true.
	QueryOperatorIsTrue QueryOperator = "is_true"
	// The value is one of the rule's choices.
	QueryOperatorIs QueryOperator = "is"
	// The column holds a value, or the relation relates a record.
	QueryOperatorIsFilled QueryOperator = "is_filled"
)
