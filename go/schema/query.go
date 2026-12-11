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
	// Filters is the filters' values, by filter name, and the open tab under `tab`.
	Filters map[string]FilterValue `json:"filters"`
	// Group is the group that keeps the records together, which orders them before the sort,
	// `?group=stage` or `?group=-stage` for the groups from the highest value down.
	Group *SortLevel `json:"group"`
	// Page is the page, `?page=..`.
	Page *int64 `json:"page"`
	// PerPage is the page size, `?per_page=..`.
	PerPage *int64 `json:"perPage"`
	// Search is the search, `?search=..`.
	Search *string `json:"search"`
	// SearchColumns is the searches of the columns that search on their own, by column name,
	// `?search_columns[email]=..`.
	SearchColumns map[string]string `json:"searchColumns"`
	// Sort is the columns to sort by, in turn, `?sort=-published_at,title`: each later one orders the
	// records that the ones before it order alike.
	Sort []SortLevel `json:"sort"`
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
