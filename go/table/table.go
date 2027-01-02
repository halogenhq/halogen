// Package table builds a resource's list from columns over its model's
// columns. Each column takes a pointer to a field of the probe that the
// resource's table function receives, such as table.NewTextColumn(&p.Name),
// which the panel resolves to the column when it registers.
//
// The columns and what goes with them, by what they are for:
//
//   - Text, numbers and dates: [NewTextColumn], [NewComputedTextColumn] for what no column holds, and
//     [NewLoadedTextColumn] for what another service holds.
//   - Icons, images and colors: [NewIconColumn], [NewImageColumn] and [NewColorColumn].
//   - Progress and trends: [NewProgressColumn] and [NewSparklineColumn].
//   - Editing in the list: [NewTextInputColumn], [NewSelectColumn], [NewToggleColumn] and [NewCheckboxColumn].
//   - Relations: [NewRelationshipTextColumn], [NewCountTextColumn], [NewExistsIconColumn], [NewSumTextColumn],
//     [NewAvgTextColumn], [NewMaxTextColumn], [NewMinTextColumn], [NewCountProgressColumn] and [NewJoinRowTextColumn].
//   - Values that a plugin keeps in rows of its own: [NewRelatedTextColumn], [NewRelatedImageColumn] and
//     [NewRelatedCustomColumn].
//   - Filters: [NewSelectFilter], [NewTernaryFilter], [NewDateFilter], [NewRelationshipSelectFilter],
//     [NewTrashedFilter], [NewUntranslatedFilter], [NewFormQueryFilter] and [NewQueryBuilder], and [NewQueryFilter],
//     [NewQuerySelectFilter], [NewQueryTernaryFilter] and [NewQueryDateFilter] over a query of the application's.
//   - Tabs, sorts and groups of records: [NewTab], [NewNamedSort], [NewGroup] and [NewDateGroup].
//   - Summaries: [NewSum], [NewAverage], [NewCount], [NewRange] and [NewCustomSummary].
//   - Layout: [NewColumnGroup], [NewSplit], [NewStack], [NewPanel], [NewBoard] and [NewCalendar].
//   - Of the application's own: [NewCustomColumn] and [NewCustomFilter].
package table

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/broadcast"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The first is the default.
var defaultPageSizes = []int{10, 25, 50, 100}

const (
	maxSelectableRecords = 1000
	filtersFormColumns   = 4
	cardMeta             = 2
)

// SortDirection is the direction of a table's sort.
type SortDirection int

// The directions of a sort.
const (
	// From the lowest value up.
	SortDirectionAsc SortDirection = iota + 1
	// From the highest value down.
	SortDirectionDesc
)

// Sort is a level of a table's default sort: a column, or a named order of
// the host's, and the direction that it sorts the records in, which
// [Table.DefaultSortBy] takes.
type Sort struct {
	site      callsite.Site
	field     any
	direction SortDirection
	name      string
	order     *bind.NamedSort
	problems  []error
}

// NewSort returns the level of a default sort by the column of field, a
// pointer to a field of the probe, in direction:
//
//	table.NewSort(&p.PublishedAt, table.SortDirectionDesc)
func NewSort[V any](field *V, direction SortDirection) *Sort {
	return &Sort{site: callsite.Here(), field: field, direction: direction}
}

// NewNamedSort returns the level of a default sort by an order that no
// column holds, named name, in direction, which OrderFunc gives the list's
// query. The query string asks for it as it does for a column, ?sort=name
// or ?sort=-name:
//
//	table.NewNamedSort("next_occurrence", table.SortDirectionAsc).
//		OrderFunc(func(query *model.Builder[models.Meetup], direction table.SortDirection) *model.Builder[models.Meetup] {
//			return query.OrderByRaw("coalesce(next_at, starts_at)")
//		})
func NewNamedSort(name string, direction SortDirection) *Sort {
	return &Sort{site: callsite.Here(), name: name, direction: direction}
}

// OrderFunc orders the list's query in a direction for a named sort, which
// the panel fails to boot without. It runs on the server, over the
// resource's model M, which the panel checks at boot.
func (s *Sort) OrderFunc[M any](order func(query *model.Builder[M], direction SortDirection) *model.Builder[M]) *Sort {
	if s.name == "" {
		s.problems = append(s.problems, errors.New("a sort by a column orders by its column: give OrderFunc to a NewNamedSort"))
		return s
	}
	s.order = &bind.NamedSort{
		Callback: bind.Callback{Model: reflect.TypeFor[M]()},
		Order: func(query rows.Rows, descending bool) rows.Rows {
			direction := SortDirectionAsc
			if descending {
				direction = SortDirectionDesc
			}
			return rows.Of(order(rows.Builder[M](query), direction))
		},
	}

	return s
}

// Table is a resource's list: its columns, which its query string searches
// and sorts, its filters and tabs, and how it pages.
type Table struct {
	tableBinding

	columns               []Column
	filters               []Filter
	filtersLayout         schema.FiltersLayout
	tabs                  []*Tab
	defaultTab            string
	searchable            []any
	defaultSort           []*Sort
	poll                  time.Duration
	pollingToggle         bool
	autoRefresh           bool
	liveEvents            []bind.LiveEvent
	pageSizes             []int
	pages                 paging
	withoutPagination     bool
	searchDebounce        *int64
	allPageOption         bool
	defaultPageSize       int
	extremeLinks          bool
	maxSelectable         int
	selectCurrentPageOnly bool
	withoutCreateAnother  bool
	emptyHeading          string
	searchPlaceholder     string
	emptyDescription      string
	texts                 texts
	emptyIcon             schema.Icon
	presentation
	filtersForm    filtersForm
	groups         []*Group
	defaultGroup   *Group
	problems       []error
	reorder        reorder
	nesting        nesting
	board          *Board
	calendar       *Calendar
	countLimit     int
	searchMode     schema.SearchMode
	searchLanguage string
	lazyLoaded     bool
	infiniteScroll bool
	wholeSearch    bool
	searchOnBlur   bool
	searchVector   bool
	searchQuery    *bind.ValuedNarrowing[string]
	recordColor    func(record any) schema.Color
	colorModel     reflect.Type
	recordURL      func(ctx context.Context, record any) (string, error)
	urlModel       reflect.Type
	readOnlyFor    *bind.Ability
	emptyActions   []reflect.Type
	emptyState     *schema.EmptyStateComponent
	// The words that a relation manager's table names one record and several with.
	modelLabel, pluralLabel       string
	modelLabelKey, pluralLabelKey *i18n.Label
}

type paging int

const (
	pagingSimple paging = iota + 1
	pagingCursor
)

// Column is a column of a table, such as a [TextColumn].
type Column interface {
	bind(probe *bind.Probe) (bound, error)
	options() columnOptions
	requestTexts() texts
	declaredAt() callsite.Site
}

// New returns a table of columns.
func New(columns ...Column) *Table {
	t := &Table{columns: columns}
	t.tableBinding = bind.PlacedWith(t.bindTable)

	return t
}

// Its own name keeps the binding's type out of the documentation.
type tableBinding = bind.TableBinding

// Columns adds columns after the ones the table already has.
func (t *Table) Columns(columns ...Column) *Table {
	t.columns = append(t.columns, columns...)

	return t
}

// Filters adds filters above the list.
func (t *Table) Filters(filters ...Filter) *Table {
	t.filters = append(t.filters, filters...)

	return t
}

// Tabs adds tabs above the list, the first of which it opens on.
func (t *Table) Tabs(tabs ...*Tab) *Table {
	t.tabs = append(t.tabs, tabs...)

	return t
}

// DefaultTab opens the tab named name until the user opens another, rather
// than the first. A name that none of the table's tabs has keeps the panel
// from booting.
func (t *Table) DefaultTab(name string) *Table {
	t.defaultTab = name

	return t
}

// Searchable makes the table's search, ?search=, look in the columns of
// fields, pointers to fields of the probe, besides its searchable columns.
// A column need not show to be searched, nor need a related record's, as in
// Searchable(&o.Number, &o.Customer.Email). A [NewRelatedSearch] looks in the
// records of a relationship to several.
func (t *Table) Searchable(fields ...any) *Table {
	t.searchable = append(t.searchable, fields...)

	return t
}

// DefaultSort sorts the list by the column of field, a pointer to a field of
// the probe, in direction, while the query string sorts it by none.
func (t *Table) DefaultSort[V any](field *V, direction SortDirection) *Table {
	t.defaultSort = []*Sort{{field: field, direction: direction}}

	return t
}

// DefaultSortBy sorts the list by levels in turn while the query string
// sorts it by none, each of which orders the records that the ones before it
// order alike, as the posts by their stage, then the newest published:
//
//	t.DefaultSortBy(
//		table.NewSort(&p.Stage, table.SortDirectionAsc),
//		table.NewSort(&p.PublishedAt, table.SortDirectionDesc),
//	)
func (t *Table) DefaultSortBy(levels ...*Sort) *Table {
	t.defaultSort = levels

	return t
}

// Poll reloads the list's records every interval, of a second at least.
func (t *Table) Poll(interval time.Duration) *Table {
	if interval < time.Second {
		t.problems = append(t.problems, fmt.Errorf("the table polls every %s, more often than once a second: choose a longer interval", interval))
	}
	t.poll = interval

	return t
}

// PollingToggle lets each viewer pause the polling and resume it, from a
// switch above the list, which the browser keeps per user: a moderator who
// reads a long comment stops the queue from moving under them. A table
// that doesn't Poll shows no switch.
func (t *Table) PollingToggle() *Table {
	t.pollingToggle = true

	return t
}

// AutoRefresh refreshes the list at once when its records change in another
// browser, rather than offering a "N updated, Refresh" pill, as a
// moderation queue does whose moderators work it together. The panel fails to
// boot without Broadcasting.
func (t *Table) AutoRefresh() *Table {
	t.autoRefresh = true

	return t
}

// LiveOnChannel refreshes the list on the host's broadcast event E too,
// which the host broadcasts on the private channel channel for a write
// outside the panel, such as a reader's comment that the website saves:
// LiveOnChannel[events.CommentPosted]("comments.{tenant}"). The list takes it
// as it takes its records' writes in the panel, behind the refresh pill
// unless it refreshes at once (AutoRefresh), and so do the resource's
// navigation badge and the widgets that follow its records. It listens under
// broadcast.EventName's name for E. The panel fails to boot without
// Broadcasting.
//
// In a panel with tenants, the channel's {tenant} segment is the list's
// tenant's, as the panel's URLs name it, so that a tenant's lists hear their
// own tenant's events alone. The panel's broadcasting endpoint lets a user
// subscribe to the channel when the policy of a resource whose list follows
// it lets them list its records, so the event carries IDs alone. The panel
// fails to register when the channel is one of its own (halogen. and
// halogen-), isn't a channel's name or holds another segment in braces, and
// in a panel with tenants when it lacks {tenant}.
func (t *Table) LiveOnChannel[E broadcast.Event](channel string) *Table {
	var event E
	t.liveEvents = append(t.liveEvents, bind.LiveEvent{Channel: channel, Event: event})

	return t
}

// Paginated sets the page sizes that ?per_page= may ask for, in place of
// 10, 25, 50 and 100, the first being the default unless
// DefaultPaginationPageOption names another.
func (t *Table) Paginated(sizes ...int) *Table {
	if len(sizes) == 0 {
		t.problems = append(t.problems, errors.New("the table pages by no size: give Paginated one at least"))
	}
	t.pageSizes = nil
	for _, size := range sizes {
		if !slices.Contains(t.pageSizes, size) {
			t.pageSizes = append(t.pageSizes, size)
		}
	}

	return t
}

// AllPaginationPageOption offers "All" after the page sizes: a page of as
// many records as a selection may hold, MaxSelectableRecords, rather than
// of every record, which keeps the page bounded. Past that many records,
// the pages go on.
func (t *Table) AllPaginationPageOption() *Table {
	t.allPageOption = true

	return t
}

// DefaultPaginationPageOption sets the page size of a request that asks for
// none, or for one that the table doesn't offer. It joins the Paginated
// sizes.
func (t *Table) DefaultPaginationPageOption(size int) *Table {
	t.defaultPageSize = size

	return t
}

// ExtremePaginationLinks adds links to the first and the last page beside
// the numbered ones, for a list that runs to many pages. A list that pages
// without a total has no last page, and links to the first one alone.
func (t *Table) ExtremePaginationLinks() *Table {
	t.extremeLinks = true

	return t
}

// MaxSelectableRecords sets the most records that a bulk action runs on,
// 1000 unless set. The list offers to select every matching record only
// when they are no more, and no page is larger.
func (t *Table) MaxSelectableRecords(count int) *Table {
	if count < 1 {
		t.problems = append(t.problems, fmt.Errorf("a selection holds %d records at most: it holds one at least", count))
	}
	t.maxSelectable = count

	return t
}

// SelectCurrentPageOnly leaves out the offer to select every matching
// record, so that a selection holds the rows of the pages the user selected.
func (t *Table) SelectCurrentPageOnly() *Table {
	t.selectCurrentPageOnly = true

	return t
}

// SimplePaginate pages the list by number without counting its records,
// which a large table reads faster: the pager offers the previous and the
// next page, without the last.
func (t *Table) SimplePaginate() *Table {
	t.pages = pagingSimple

	return t
}

// CursorPaginate pages the list by cursor, ?cursor=, which reads a large
// table's later pages as fast as its first, without a total count.
func (t *Table) CursorPaginate() *Table {
	t.pages = pagingCursor

	return t
}

// FiltersLayout sets where the filters show, in place of a popover behind a
// Filters button, such as schema.FiltersLayoutAboveContent.
func (t *Table) FiltersLayout(layout schema.FiltersLayout) *Table {
	t.filtersLayout = layout

	return t
}

// WithoutCreateAnother leaves the "Create and add another" button off the
// create page and the create modal.
func (t *Table) WithoutCreateAnother() *Table {
	t.withoutCreateAnother = true

	return t
}

// WithoutPagination shows up to MaxSelectableRecords at once, with no page size menu.
func (t *Table) WithoutPagination() *Table {
	t.withoutPagination = true
	t.pages = pagingSimple
	return t
}

// SearchDebounce sets how long to wait after typing before searching.
func (t *Table) SearchDebounce(delay time.Duration) *Table {
	if delay < 0 {
		t.problems = append(t.problems, errors.New("the search delay cannot be negative"))
	}
	t.searchDebounce = new(delay.Milliseconds())
	return t
}

// ModelLabel names one record in a relation manager's table, in place of
// the related resource's model label, as the modal's heading and the Create
// action's label read it. The plural derives from it, unless set. A
// resource's own table takes the resource's ModelLabel.
func (t *Table) ModelLabel[T i18n.Words](label T) *Table {
	t.modelLabel, t.modelLabelKey = messages.WordsOf(label)

	return t
}

// PluralModelLabel names several records in a relation manager's table, in
// place of the related resource's plural model label.
func (t *Table) PluralModelLabel[T i18n.Words](label T) *Table {
	t.pluralLabel, t.pluralLabelKey = messages.WordsOf(label)

	return t
}

// SearchPlaceholder sets the search input's placeholder, in place of the one
// that names the searched columns, as in "Search title or slug".
func (t *Table) SearchPlaceholder[T i18n.Words](placeholder T) *Table {
	var key *i18n.Label
	t.searchPlaceholder, key = messages.WordsOf(placeholder)
	t.texts.set("searchPlaceholder", key)

	return t
}

// EmptyStateHeading sets the heading that an empty list shows.
func (t *Table) EmptyStateHeading[T i18n.Words](heading T) *Table {
	var key *i18n.Label
	t.emptyHeading, key = messages.WordsOf(heading)
	t.texts.set("emptyStateHeading", key)

	return t
}

// EmptyStateDescription sets the text under an empty list's heading.
func (t *Table) EmptyStateDescription[T i18n.Words](description T) *Table {
	var key *i18n.Label
	t.emptyDescription, key = messages.WordsOf(description)
	t.texts.set("emptyStateDescription", key)

	return t
}

// EmptyStateIcon sets the icon above an empty list's heading.
func (t *Table) EmptyStateIcon(icon schema.Icon) *Table {
	t.emptyIcon = icon

	return t
}

// EmptyStateAction offers the list page's header action A, such as an
// import, in the empty state of a list without records, where the user may
// run it. A is one of the resource's IndexHeaderActions, which the panel
// checks as it boots.
func (t *Table) EmptyStateAction[A any]() *Table {
	t.emptyActions = append(t.emptyActions, bind.TypeOf(new(A)))

	return t
}

// EmptyState shows the host's component in the place of the empty state,
// by the name that the asset module registers it under, with props, as a
// render hook's component. Props that don't encode as JSON keep the panel
// from booting.
func (t *Table) EmptyState(component string, props any) *Table {
	encoded, err := json.Marshal(props)
	switch {
	case component == "":
		t.problems = append(t.problems, errors.New("the table's empty state names no component: name the one that the asset module registers"))
	case err != nil:
		t.problems = append(t.problems, fmt.Errorf("the props of the table's empty state, %s, don't encode as JSON: %w", component, err))
	}
	t.emptyState = &schema.EmptyStateComponent{Component: component, Props: encoded}

	return t
}

// RecordColorFunc tints the row of each record in the color that color
// returns for it, or leaves it as it is for "", as spam comments show in
// danger. The color is one of the design system's, so that the tint holds
// its contrast in both themes. The list runs it on the server, for each
// row.
func (t *Table) RecordColorFunc[M any](color func(record *M) schema.Color) *Table {
	t.colorModel = reflect.TypeFor[M]()
	t.recordColor = func(record any) schema.Color { return color(rows.As[M](record)) }

	return t
}

// RecordURLFunc links the row of each record to the URL that url returns for
// it, rather than to the record's edit or View page, such as a published
// post to its page on the website. A row whose URL is "", or neither
// relative nor http, https, mailto or tel, isn't a link: a javascript: URL
// could run script in the panel. The list runs it on the server, for each
// row, and an error fails the list.
func (t *Table) RecordURLFunc[M any](url func(ctx context.Context, record *M) (string, error)) *Table {
	t.urlModel = reflect.TypeFor[M]()
	t.recordURL = urlOver(url)

	return t
}

// WithoutRecordURL leaves the rows unlinked. Their actions still lead to the
// record's pages.
func (t *Table) WithoutRecordURL() *Table {
	t.urlModel, t.recordURL = nil, func(context.Context, any) (string, error) { return "", nil }

	return t
}

// ReadOnlyFor makes the table read-only for the users whom ability allows,
// a policy's function without a record, as policies.ReadPostsOnly: it
// offers them no record or toolbar action, no column action and no
// selection, and the panel refuses their run of one of its actions with a
// 403, unless the record's View or edit page offers that action too. It is
// checked on each request, by the function alone, even when package ability
// declares its name: the panel's AuthorizeFunc hooks don't answer it and
// Abilities doesn't list it, since a hook that denies what a role lacks
// would lift the restriction.
func (t *Table) ReadOnlyFor[U any, A ~func() auth.Ability[U]](ability A) *Table {
	t.readOnlyFor = bind.RestrictionOf(ability)

	return t
}

func (t *Table) bindTable(probe *bind.Probe, title string) (bind.Table, error) {
	t = t.inOrder()
	maxSelectable := cmp.Or(t.maxSelectable, maxSelectableRecords)
	pageSizes := cmpOr(t.pageSizes, defaultPageSizes)
	if t.defaultPageSize != 0 {
		pageSizes = bind.JoinSize(pageSizes, t.defaultPageSize)
	}
	cursor := t.pages == pagingCursor
	table := bind.Table{WholeSearch: t.wholeSearch, Model: probe.Type(), Cursor: cursor, Simple: t.pages == pagingSimple}
	table.Nullable, table.Text, table.Enums = bind.Columns(probe.Type())
	problems := slices.Clone(t.problems)
	labels, err := t.labels()
	problems = append(problems, err, t.readOnlyFor.Problem("the table's ReadOnlyFor"))
	table.Labels = labels
	var columns []bound
	var hidden []string
	names := map[Column]string{}
	for _, declared := range t.columns {
		column, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, declared.declaredAt().At(err))
			continue
		}
		column.texts = declared.requestTexts()
		options := declared.options()
		if options.hidden {
			hidden = append(hidden, column.base.Name)
			continue
		}
		if slices.ContainsFunc(columns, func(other bound) bool { return other.base.Name == column.base.Name }) {
			problems = append(problems, declared.declaredAt().At(fmt.Errorf("the table has two columns of %s's %s column: keep one", probe.Model(), column.base.Name)))
			continue
		}
		names[declared] = column.base.Name
		problems = append(problems, declared.declaredAt().At(errors.Join(matching(&table, column, options), list(&table, column))))
		if column.storage != nil {
			table.Images = append(table.Images, bind.ImageColumn{Name: column.base.Name, Storage: *column.storage, Openable: column.opensImages})
		}
		if column.translatable {
			table.Translatable = append(table.Translatable, column.base.Name)
		}
		if options.visibleFor != nil {
			if table.VisibleFor == nil {
				table.VisibleFor = map[string]*bind.Ability{}
			}
			table.VisibleFor[column.base.Name] = options.visibleFor
		}
		if column.render != nil {
			if table.Render == nil {
				table.Render = map[string]func(string) string{}
			}
			table.Render[column.base.Name] = column.render
		}
		if column.cell != nil {
			table.Cells = append(table.Cells, bind.Cell{Name: column.base.Name, State: column.cell, HasIcon: column.cellIcon})
		}
		if column.currency != nil {
			if table.Currencies == nil {
				table.Currencies = map[string]func(any) string{}
			}
			table.Currencies[column.base.Name] = column.currency
		}
		if column.maximum != nil {
			table.Maximums = append(table.Maximums, column.maximum)
		}
		if column.link != nil {
			table.RelatedLinks = append(table.RelatedLinks, *column.link)
		}
		if column.peek != nil {
			table.RelatedPeeks = append(table.RelatedPeeks, *column.peek)
		}
		if column.action != nil {
			table.ClickActions = append(table.ClickActions, bind.ClickAction{Column: column.base.Name, Type: column.action})
		}
		if len(column.summaries) > 0 {
			if table.Summaries == nil {
				table.Summaries = map[string][]bind.Summary{}
			}
			table.Summaries[column.base.Name] = column.summaries
		}
		if column.editable != nil {
			if table.Editable == nil {
				table.Editable = map[string]bind.Editable{}
			}
			editable := *column.editable
			editable.Label, editable.Message = column.base.Label, bind.MessageOf(column.label)
			table.Editable[column.base.Name] = editable
		}
		columns = append(columns, column)
	}
	table.SearchQuery = t.searchQuery
	named := slices.Collect(maps.Values(names))
	table.HideMaximums(func(name string) bool { return slices.Contains(hidden, name) && !slices.Contains(named, name) })
	var unshown []string
	for _, ptr := range t.searchable {
		column, isRelated, err := relatedSearch(probe, ptr)
		if err != nil {
			problems = append(problems, callsite.Within("the table's search", err))
			continue
		}
		if isRelated {
			if !slices.Contains(table.SearchRelated, column) {
				table.SearchRelated = append(table.SearchRelated, column)
			}
			if name := column.Relation + "__" + column.Column; !slices.Contains(named, name) {
				unshown = append(unshown, name)
			}
			continue
		}
		field, err := probe.Resolve(ptr)
		if err != nil {
			problems = append(problems, callsite.Within("the table's search", err))
			continue
		}
		if slices.Contains(hidden, field.Column) {
			continue
		}
		table.SearchIn(field.Column, "")
		if !slices.Contains(named, field.Column) {
			unshown = append(unshown, field.Column)
		}
	}
	placeOnCards(columns, title)

	options := slices.Clone(pageSizes)
	if t.allPageOption && !slices.Contains(options, maxSelectable) {
		options = append(options, maxSelectable)
	}
	defaultSize := pageSizes[0]
	if t.defaultPageSize != 0 {
		defaultSize = t.defaultPageSize
	}
	table.PageSizes = append([]int{defaultSize}, slices.DeleteFunc(slices.Clone(options), func(size int) bool { return size == defaultSize })...)
	if t.withoutPagination {
		if cursor {
			problems = append(problems, errors.New("a table without pagination cannot use CursorPaginate: keep one of the two"))
		}
		table.PageSizes = []int{maxSelectable}
	}
	table.Schema = schema.Table{
		Columns:                     []schema.Column{},
		Filters:                     []schema.Filter{},
		HeaderActions:               []schema.ActionItem{},
		RecordActions:               []schema.ActionItem{},
		ToolbarActions:              []schema.ActionItem{},
		PaginationPageOptions:       wideInts(options),
		DefaultPaginationPageOption: int64(defaultSize),
		MaxSelectableRecords:        int64(maxSelectable),
		FiltersLayout:               cmp.Or(t.filtersLayout, schema.FiltersLayoutDropdown),
	}
	for flag, set := range map[**bool]bool{
		&table.Schema.CreateAnother:           !t.withoutCreateAnother,
		&table.Schema.Searchable:              len(table.Searchable)+len(table.SearchRelated) > 0 || t.searchQuery != nil,
		&table.Schema.SearchOnBlur:            t.searchOnBlur,
		&table.Schema.AllPaginationPageOption: t.allPageOption,
		&table.Schema.ExtremePaginationLinks:  t.extremeLinks,
		&table.Schema.SelectCurrentPageOnly:   t.selectCurrentPageOnly,
		&table.Schema.WithoutPagination:       t.withoutPagination,
		&table.Schema.InfiniteScroll:          t.infiniteScroll,
		&table.Schema.LazyLoaded:              t.lazyLoaded && !t.infiniteScroll,
	} {
		if set {
			*flag = new(true)
		}
	}
	// A search through a function names no column, and each request names the columns that its user sees.
	if t.searchQuery != nil {
		table.Schema.SearchLabels = []string{}
	} else {
		table.UnshownSearch = unshown
	}
	for _, size := range pageSizes {
		switch {
		case size < 1:
			problems = append(problems, fmt.Errorf("the table offers a page of %d records: a page holds one at least", size))
		case size > maxSelectable:
			problems = append(problems, fmt.Errorf("the table can't show %d records a page: no page may hold more than the %d that a selection may, so lower the page size or raise MaxSelectableRecords", size, maxSelectable))
		}
	}
	for _, level := range t.defaultSort {
		problems = append(problems, level.site.At(errors.Join(level.problems...)))
		column := level.name
		switch {
		case level.name != "" && level.order == nil:
			problems = append(problems, level.site.At(fmt.Errorf("the table's default sort orders by %s, which has no function: give it one with OrderFunc", level.name)))
			continue
		case level.name != "":
			if cursor {
				problems = append(problems, level.site.At(fmt.Errorf("the table pages by cursor, which can't sort by %s, an order that no column holds: page by number", level.name)))
			}
			if table.NamedSorts == nil {
				table.NamedSorts = map[string]bind.NamedSort{}
			}
			table.NamedSorts[level.name] = *level.order
			table.Sortable = append(table.Sortable, level.name)
		default:
			field, err := probe.Resolve(level.field)
			if err != nil {
				problems = append(problems, level.site.At(callsite.Within("the table's default sort", err)))
				continue
			}
			column = field.Column
		}
		sort := schema.DefaultSort{Column: column, Descending: level.direction == SortDirectionDesc}
		if table.Schema.DefaultSort == nil {
			table.Schema.DefaultSort = &sort
		} else {
			table.Schema.DefaultSortThen = append(table.Schema.DefaultSortThen, sort)
		}
	}
	if t.poll > 0 {
		table.Schema.PollingInterval = new(t.poll.Milliseconds())
	}
	if t.pollingToggle && t.poll > 0 {
		table.Schema.PollingToggle = new(true)
	}
	if t.autoRefresh {
		table.Schema.Live = &schema.Live{Auto: new(true)}
	}
	table.LiveEvents = t.liveEvents
	table.Schema.SearchDebounce = t.searchDebounce
	if t.searchPlaceholder != "" {
		table.Schema.SearchPlaceholder = new(t.searchPlaceholder)
	}
	if t.countLimit > 0 {
		table.CountLimit, table.Schema.CountLimit = t.countLimit, new(int64(t.countLimit))
	}
	if t.emptyHeading != "" {
		table.Schema.EmptyStateHeading = new(t.emptyHeading)
	}
	if t.emptyDescription != "" {
		table.Schema.EmptyStateDescription = new(t.emptyDescription)
	}
	table.Schema.EmptyStateIcon = t.emptyIcon
	table.Schema.EmptyStateComponent = t.emptyState
	table.EmptyStateActions = t.emptyActions
	table.ReadOnlyFor = t.readOnlyFor
	if t.recordColor != nil {
		if t.colorModel != probe.Type() {
			problems = append(problems, fmt.Errorf("the table's RecordColorFunc reads a *%s, but the table lists %s: write it over *%s", t.colorModel.Name(), probe.Model(), probe.Model()))
		}
		table.RecordColor, table.RecordColorModel = t.recordColor, t.colorModel
	}
	if t.urlModel != nil && t.urlModel != probe.Type() {
		problems = append(problems, fmt.Errorf("the table's RecordURLFunc reads a *%s, but the table lists %s: write it over *%s", t.urlModel.Name(), probe.Model(), probe.Model()))
	}
	table.RecordURL = t.recordURL
	for _, declared := range t.tabs {
		tab, bound, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, declared.declaredAt().At(err))
			continue
		}
		bound.Site = declared.declaredAt()
		if slices.ContainsFunc(table.Tabs, func(other bind.Tab) bool { return other.Name == bound.Name }) {
			problems = append(problems, declared.declaredAt().At(fmt.Errorf("the table has two tabs named %s: keep one", bound.Name)))
			continue
		}
		table.Schema.Tabs = append(table.Schema.Tabs, tab)
		table.Tabs = append(table.Tabs, bound)
		adjust(&table, bind.TableAdjustment{Part: bind.TableTab, Index: len(table.Schema.Tabs) - 1, Label: bind.MessageOf(declared.labelKey)})
	}
	if t.defaultTab != "" {
		if !slices.ContainsFunc(table.Tabs, func(tab bind.Tab) bool { return tab.Name == t.defaultTab }) {
			problems = append(problems, fmt.Errorf("the table's DefaultTab names %s, which isn't one of its tabs: name one of them", t.defaultTab))
		}
		table.Schema.DefaultTab = new(t.defaultTab)
	}
	for _, declared := range t.filters {
		filter, bound, err := declared.bind(probe)
		if err != nil {
			problems = append(problems, declared.declaredAt().At(err))
			continue
		}
		bound.Site, bound.VisibleFor = declared.declaredAt(), declared.ability()
		isHidden := func(name string) bool { return slices.Contains(hidden, name) }
		if isHidden(bound.Column) || slices.ContainsFunc(bound.Tells, isHidden) {
			continue
		}
		if len(hidden) > 0 && bound.WithoutColumns != nil {
			problems = append(problems, declared.declaredAt().At(bound.WithoutColumns(&bound, hidden)))
			filter.Props["constraints"] = bound.Constraints
		}
		if key := declared.key(); key != "" {
			filter.Name, bound.Name = key, key
		}
		if err := bound.VisibleFor.Problem("the " + bound.Name + " filter's VisibleFor"); err != nil {
			problems = append(problems, bound.Site.At(err))
		}
		if slices.ContainsFunc(table.Filters, func(other bind.Filter) bool { return other.Name == bound.Name }) {
			problems = append(problems, declared.declaredAt().At(fmt.Errorf("the table has two filters named %s: keep one", bound.Name)))
			continue
		}
		table.Schema.Filters = append(table.Schema.Filters, filter)
		table.Filters = append(table.Filters, bound)
		adjustment := declared.adjustment()
		adjustment.Index = len(table.Schema.Filters) - 1
		adjust(&table, adjustment)
	}
	problems = append(problems, t.filtersForm.layOutFilters(&table), t.bindGroups(probe, &table, hidden), t.bindExpansion(probe, &table))
	adjust(&table, bind.TableAdjustment{Part: bind.TableSelf, Texts: t.texts.messages()})
	problems = append(problems, t.clientSideProblems(&table, maxSelectable, names)...)
	t.present(&table.Schema, names)
	for i, group := range t.columnGroups {
		adjust(&table, bind.TableAdjustment{Part: bind.TableColumnGroup, Index: i, Label: bind.MessageOf(group.labelKey)})
	}
	for _, column := range columns {
		label, own, props := column.label, column.texts.messages(), column.hostProps
		var disabled func(ctx context.Context) []string
		if column.editable != nil {
			disabled = column.editable.DisabledOptions
		}
		options, labels := column.options.Messages(), column.labels.Messages()
		summaries := slices.DeleteFunc(slices.Clone(column.summaries), func(summary bind.Summary) bool { return summary.Label == nil })
		column, err := column.schema()
		if err != nil {
			problems = append(problems, err)
			continue
		}
		table.Schema.Columns = append(table.Schema.Columns, column)
		adjust(&table, bind.TableAdjustment{
			Part: bind.TableColumn, Index: len(table.Schema.Columns) - 1, Label: bind.MessageOf(label), Texts: own,
			Options: options, DisabledOptions: disabled, Labels: labels, Summaries: summaries, HostProps: props,
		})
	}
	problems = append(problems, t.reorder.bind(probe, &table, t.defaultSort), t.bindBoard(probe, &table), t.nesting.bind(probe, &table), t.bindCalendar(probe, &table), settled(&table), t.searchProblem(), t.cursorProblem(&table))
	problems = append(problems, t.searching(&table, slices.DeleteFunc(hidden, func(name string) bool { return slices.Contains(named, name) })))

	return table, errors.Join(problems...)
}

func adjust(table *bind.Table, adjustment bind.TableAdjustment) {
	if adjustment.Label != nil || len(adjustment.Form) > 0 || len(adjustment.Fields) > 0 || len(adjustment.Texts) > 0 || len(adjustment.Constraints) > 0 ||
		len(adjustment.ConstraintOptions) > 0 || len(adjustment.Options) > 0 || adjustment.DisabledOptions != nil || len(adjustment.Labels) > 0 ||
		len(adjustment.Summaries) > 0 || adjustment.HostProps != nil {
		table.Adjustments = append(table.Adjustments, adjustment)
	}
}

type texts map[string]*i18n.Label

func (t *texts) set(prop string, label *i18n.Label) {
	if *t == nil {
		*t = texts{}
	}
	(*t)[prop] = label
}

func (t texts) messages() map[string]func(ctx context.Context) string {
	var messages map[string]func(ctx context.Context) string
	for prop, label := range t {
		if label == nil {
			continue
		}
		if messages == nil {
			messages = map[string]func(ctx context.Context) string{}
		}
		messages[prop] = label.Message
	}

	return messages
}

func (t *Table) labels() (*bind.TableLabels, error) {
	if t.modelLabel == "" && t.pluralLabel == "" {
		return nil, nil
	}
	labels := &bind.TableLabels{Model: t.modelLabel, ModelKey: t.modelLabelKey, Plural: t.pluralLabel, PluralKey: t.pluralLabelKey}
	if labels.Plural == "" {
		labels.Plural = names.Plural(labels.Model)
	}

	return labels, nil
}

func list(table *bind.Table, column bound) error {
	name, shown := column.base.Name, column.source
	if column.base.Sortable {
		table.Sortable = append(table.Sortable, name)
	}
	if column.base.Searchable && shown.related == nil && shown.computed == nil {
		table.SearchIn(name, name)
	}
	if individually := column.base.SearchableIndividually; individually != nil && *individually {
		if table.Individual == nil {
			table.Individual = map[string]bind.Searched{}
		}
		switch {
		case shown.related != nil:
			table.Individual[name] = bind.Searched{Related: []bind.RelatedColumn{*shown.related}}
		case shown.computed != nil:
			table.Individual[name] = bind.Searched{Columns: shown.searchBy}
		default:
			table.Individual[name] = bind.Searched{Columns: []string{name}}
		}
	}
	switch {
	case shown.related != nil:
		if column.base.Sortable && table.Cursor && (shown.related.Nullable || bind.IsLocaleMap(shown.field.Type)) {
			return fmt.Errorf("the table pages by cursor, which can't sort by the %s column, which may hold NULL: leave it unsortable, or page by number", name)
		}
		if table.Related == nil {
			table.Related, table.RelatedTypes = map[string]bind.RelatedColumn{}, map[string]reflect.Type{}
		}
		table.Related[name], table.RelatedTypes[name] = *shown.related, shown.field.Type
		if column.base.Searchable {
			table.SearchRelated = append(table.SearchRelated, *shown.related)
		}
	case shown.aggregate != nil:
		if column.base.Sortable && table.Cursor {
			return fmt.Errorf("the table pages by cursor, which can't sort by the %s column, a total of related records: leave it unsortable, or page by number", name)
		}
		if shown.aggregate.Fn == "count" {
			if table.Counts == nil {
				table.Counts = map[string]string{}
			}
			table.Counts[name] = shown.aggregate.Relation.Name
		}
		table.Aggregates = append(table.Aggregates, *shown.aggregate)
	case shown.trend != nil:
		table.Trends = append(table.Trends, *shown.trend)
	case shown.joinRow != nil:
		table.JoinRows = append(table.JoinRows, *shown.joinRow)
	case shown.computed != nil:
		table.Computed = append(table.Computed, *shown.computed)
		if len(shown.sortBy) > 0 {
			if table.SortBy == nil {
				table.SortBy = map[string][]string{}
			}
			table.SortBy[name] = shown.sortBy
		}
		for _, searched := range shown.searchBy {
			table.SearchIn(searched, name)
		}
	}

	return nil
}

// A card shows the record where the table's container is too narrow for its rows.
func placeOnCards(columns []bound, title string) {
	if len(columns) == 0 || slices.ContainsFunc(columns, func(column bound) bool { return column.base.Card != "" }) {
		return
	}
	titled := slices.IndexFunc(columns, func(column bound) bool { return title != "" && column.base.Name == title })
	if titled < 0 {
		titled = slices.IndexFunc(columns, func(column bound) bool { return column.text && !column.badge })
	}
	if titled >= 0 {
		columns[titled].base.Card = schema.CardRoleTitle
	}
	if first := slices.IndexFunc(columns, func(column bound) bool { return column.base.Card == "" && column.badge }); first >= 0 {
		columns[first].base.Card = schema.CardRoleBadge
	}
	if first := slices.IndexFunc(columns, func(column bound) bool {
		hidden := column.base.ToggledHiddenByDefault != nil && *column.base.ToggledHiddenByDefault
		return column.base.Card == "" && column.image && !hidden
	}); first >= 0 {
		columns[first].base.Card = schema.CardRoleImage
	}
	// The columns that follow the title say most about it; a key or a date
	// before it, the least.
	placed := 0
	for i := range columns {
		next := columns[(titled+1+i)%len(columns)]
		column := next.base
		hidden := column.ToggledHiddenByDefault != nil && *column.ToggledHiddenByDefault
		if placed == cardMeta || column.Card != "" || hidden || next.image {
			continue
		}
		column.Card = schema.CardRoleMeta
		placed++
	}
}

func cmpOr(sizes, fallback []int) []int {
	if len(sizes) == 0 {
		return fallback
	}

	return sizes
}

func wideInts(sizes []int) []int64 {
	wide := make([]int64, 0, len(sizes))
	for _, size := range sizes {
		wide = append(wide, int64(size))
	}

	return wide
}
