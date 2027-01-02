package bind

import (
	"context"
	"net/url"
	"reflect"
	"time"

	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// WidgetTarget is what a page binds its widgets over: the types of its
// user and of its filters' input, which a widget that names other types is
// refused for at boot.
type WidgetTarget struct {
	User    reflect.Type
	Filters reflect.Type
	// OwnFilters gives each widget the filters that it reads, as a screen
	// does, in place of the page's Filters.
	OwnFilters bool
}

// WidgetItem is a widget that a place lists, which binds to it.
type WidgetItem interface {
	BindWidget(target WidgetTarget) (Widget, error)
}

// Widget is a widget bound to its page: what its schema says, and what the
// panel reads of it for each request.
type Widget struct {
	// Site is where the host declares the widget.
	Site callsite.Site
	// Name is the widget's name, which its prop is named by.
	Name string
	// Filters is the type of the filters that the widget reads.
	Filters reflect.Type
	// Type is the widget's own type, which names it in a problem.
	Type      reflect.Type
	Component string
	// Pages are the resource's pages that a header or footer widget shows
	// on, "index", "edit" or "view", every one when empty.
	Pages []string
	// WhenVisible is whether the widget loads once it scrolls into view,
	// as a chart does, rather than in the page's deferred group.
	WhenVisible bool
	Eager       bool
	// Poll is how often the browser reloads the widget, 0 for never.
	Poll              time.Duration
	ColumnSpan        *schema.Responsive[schema.ColumnSpan]
	VisibleFrom       schema.ContainerSize
	PlaceholderHeight *int64
	// Visible, when set, is the ability that lets the user on ctx see the
	// widget.
	Visible *users.Named
	// HiddenByDefault leaves the widget out of a dashboard until the user
	// adds it.
	HiddenByDefault bool
	// Model is the model whose records a table widget lists, whose resource
	// in the panel must let the user list them, nil for any other widget.
	Model reflect.Type
	// Live are the models whose resources' writes reload the widget's data
	// in a panel that broadcasts.
	Live []reflect.Type
	// Fresh and Stale are how long the widget's data stays in the cache:
	// fresh, then until stale served while it refreshes, 0 for no cache.
	Fresh, Stale time.Duration
	// Heading returns the widget's heading for a run, "" for none.
	Heading func(ctx context.Context, run WidgetRun) string
	// Description returns the widget's description for a run, "" for none.
	Description func(ctx context.Context, run WidgetRun) string
	// Content returns the widget's data for a run, as JSON.
	Content func(ctx context.Context, run WidgetRun) (any, error)
}

// WidgetRun is what a widget reads of the request that shows it.
type WidgetRun struct {
	// Filters is the dashboard's validated filters, a pointer to its input,
	// or nil on a resource's page.
	Filters any
	// Path is the URL path of the page that shows the widget, which the
	// links of a table's pages lead back to.
	Path string
	// Page is the resource's page that shows the widget, "" on a dashboard.
	Page string
	// RecordKey is the route key of the record of an edit or View page.
	RecordKey string
	// TableQuery is the list's query on the list page, nil elsewhere.
	TableQuery *schema.TableQuery
	// Query is the widget's own part of the query string, under its name.
	Query url.Values
	// Scope narrows query to the records that the user may reach through its
	// model's resource in the panel, and keeps it when the panel has none.
	Scope func(ctx context.Context, query rows.Rows) rows.Rows
	// CanList reports, for each of resources, which the host names, whether
	// the user may open its list in the panel.
	CanList func(ctx context.Context, resources []any) ([]bool, error)
	// Table returns a table widget's data, a schema.TableWidgetData: a page
	// of the records of model's resource in the panel, which the widget's
	// own query string asks for, from defaults where it asks for nothing.
	Table func(ctx context.Context, model reflect.Type, defaults TableDefaults) (any, error)
}

// TableDefaults is what a table of a resource's records reads where its
// query string sets nothing, and what it keeps of the resource's table.
type TableDefaults struct {
	// Columns are the table's columns that it shows, in order, every one
	// when nil.
	Columns []string
	// Scope narrows the resource's query to the records that the table
	// lists, nil for all.
	Scope *Narrowing
	// Sort is the sort unless the query string asks for one, nil for the
	// table's own.
	Sort *schema.SortLevel
	// PerPage is the page size unless the query string asks for one, 0 for
	// the table's own.
	PerPage int
	// Limit is how many records an unpaginated table shows, 0 for a page of
	// its size.
	Limit int
	// WithoutPagination shows the first page alone, without a pager.
	WithoutPagination bool
	// WithoutSearch leaves out the table's search and those of its columns.
	WithoutSearch bool
	// RecordActions offers the table's record actions on each row.
	RecordActions bool
	// Filters are the table's filters' values, by name, unless the query
	// string sets them.
	Filters map[string]schema.FilterValue
	// Tab is the table's tab that the table opens, unless the query string
	// names one, "" for its default tab.
	Tab string
	// Layout shows the records on the table's calendar or its planner, on View
	// unless the query string names one, or the layout's own when "".
	Layout schema.ListLayout
	View   string
}
