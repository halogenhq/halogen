// Package widgets holds what a dashboard and a resource's pages show above
// and below their content: stats, charts over typed aggregates, and tables
// of records, each a type that builds its content for the request's user.
//
// The contents and what fills them, by what they are for:
//
//   - Numbers: [NewStatsOverview] of [NewStat].
//   - Charts: [NewLineChart], [NewAreaChart], [NewBarChart], [NewPieChart], [NewDoughnutChart], [NewPolarAreaChart],
//     [NewRadarChart], [NewScatterChart] and [NewBubbleChart], with [NewDataset], [NewPointsDataset] and
//     [NewBubblesDataset].
//   - What a chart or a stat counts: [NewTrend] by date, [NewPartition] by a related record, [NewValuesPartition] by
//     a column's values, and [NewStatAggregate].
//   - Records: [NewTableWidget] and [NewCalendarWidget], and [NewListURL] for the link to their list.
//   - An empty widget's message: [NewEmptyState].
//   - Of the application's own: [NewCustom].
package widgets

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// Content is what a widget shows: a *StatsOverview, a *Chart, a
// *TableWidget[M], a *CalendarWidget[M] or a *Custom[D].
type Content interface {
	component() string
	whenVisible() bool
	model() reflect.Type
	data(ctx context.Context, run bind.WidgetRun) (any, error)
}

// Widget is a widget for the users of type U, which reads the filters F of
// the dashboard that shows it, struct{} for one that reads none or shows on
// a resource's page, and builds its content C for each request. A widget is
// a type, usually an empty struct, named by its type's name in kebab case,
// as PostsPerWeek is posts-per-week:
//
//	type PostsPerWeek struct{}
//
//	func (PostsPerWeek) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.Chart, error)
//
// A widget may also have a Heading(ctx context.Context, c *Context[U, F])
// string method and a Description method of the same shape, its heading and
// the line below it for the request, in its language, as lang.Get gives
// them, and a Name() string method, its name in place of its type's, which
// keeps its prop and its query string when the type is renamed, or tells
// apart two types of one name in other packages.
type Widget[U, F any, C Content] interface {
	Content(ctx context.Context, c *Context[U, F]) (C, error)
}

// Context is what a widget reads of the request that shows it.
type Context[U, F any] struct {
	ctx context.Context
	run bind.WidgetRun
}

// User returns the user that the widget shows to.
func (c *Context[U, F]) User() *U {
	return auth.User[U](c.ctx)
}

// Filters returns the dashboard's filters, validated, or their zero value
// on a resource's page.
func (c *Context[U, F]) Filters() *F {
	if filters, ok := c.run.Filters.(*F); ok && filters != nil {
		return filters
	}

	return new(F)
}

// Page returns the resource's page that shows the widget, and false on a
// dashboard.
func (c *Context[U, F]) Page() (Page, bool) {
	return Page(c.run.Page), c.run.Page != ""
}

// RecordKey returns the route key of the record whose edit or View page
// shows the widget, "" elsewhere.
func (c *Context[U, F]) RecordKey() string {
	return c.run.RecordKey
}

// TableQuery returns the list's query, with its search, filters and tab, on
// the list page, and false elsewhere.
func (c *Context[U, F]) TableQuery() (schema.TableQuery, bool) {
	if c.run.TableQuery == nil {
		return schema.TableQuery{}, false
	}

	return *c.run.TableQuery, true
}

// Scope narrows query to the records that the user may list through its
// model's resource in the panel, its tenant's and those its QueryFunc keeps,
// so that the widget counts only those. On a nested resource's page, it
// keeps the records under the page's parent record, as the page's list
// does. A model without a resource keeps its query.
func (c *Context[U, F]) Scope[M any](query *model.Builder[M]) *model.Builder[M] {
	if c.run.Scope == nil {
		return query
	}

	return rows.Builder[M](c.run.Scope(c.ctx, rows.Of(query)))
}

// ChartFilter returns the option of a chart's filter that the user picked,
// or else the first of options, which is the default.
func (c *Context[U, F]) ChartFilter[V Option[T], T i18n.Words](options ...V) V {
	picked := c.run.Query.Get("filter")
	for _, option := range options {
		if fmt.Sprint(option) == picked {
			return option
		}
	}
	var none V
	if len(options) == 0 {
		return none
	}

	return options[0]
}

// Option is an option of a chart's filter: a constant of an enum type, whose
// text is the value that the query string carries, and its label.
type Option[T i18n.Words] interface {
	comparable
	Label() T
}

// Item is a widget as a page places it: where it shows, who sees it, how it
// loads and how much of the grid it takes.
type Item struct {
	widgetBinding

	bound    bind.Widget
	user     reflect.Type
	filters  reflect.Type
	problems []error
}

// Its own name keeps the binding's type out of the documentation.
type widgetBinding = bind.WidgetBinding

// New returns w as a page places it, which its setters configure:
//
//	widgets.New(PostsPerWeek{}).On(widgets.PageIndex).ColumnSpanFull()
func New[U, F any, C Content](w Widget[U, F, C]) *Item {
	var content C
	t := reflect.TypeOf(w)
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	item := &Item{
		user:    reflect.TypeFor[U](),
		filters: reflect.TypeFor[F](),
		bound: bind.Widget{
			Site:        callsite.Here(),
			Name:        names.Kebab(bind.TypeName(t)),
			Filters:     reflect.TypeFor[F](),
			Type:        t,
			Component:   content.component(),
			WhenVisible: content.whenVisible(),
			Model:       content.model(),
		},
	}
	item.widgetBinding = bind.Placed(item.bindWidget)
	if named, ok := w.(interface{ Name() string }); ok {
		item.bound.Name = named.Name()
		if !names.IsKebab(item.bound.Name) {
			item.problems = append(item.problems, fmt.Errorf("the %s widget's name %q isn't in kebab case: give its Name lowercase words and digits between single dashes, such as %q", t.Name(), item.bound.Name, names.Kebab(item.bound.Name)))
		}
	}
	if spanned, ok := any(content).(interface {
		columnSpan() schema.Responsive[schema.ColumnSpan]
	}); ok {
		item.bound.ColumnSpan = new(spanned.columnSpan())
	}
	if custom, ok := any(content).(interface{ mismatch() string }); ok {
		item.refuses(custom.mismatch())
	}
	item.bound.Heading = func(context.Context, bind.WidgetRun) string { return "" }
	if headed, ok := w.(interface {
		Heading(ctx context.Context, c *Context[U, F]) string
	}); ok {
		item.bound.Heading = func(ctx context.Context, run bind.WidgetRun) string {
			return headed.Heading(ctx, &Context[U, F]{ctx: ctx, run: run})
		}
	} else {
		item.refuses(signature.Mismatch[interface {
			Heading(ctx context.Context, c *Context[U, F]) string
		}](w, item.words("Heading")))
	}
	item.bound.Description = func(context.Context, bind.WidgetRun) string { return "" }
	if described, ok := w.(interface {
		Description(ctx context.Context, c *Context[U, F]) string
	}); ok {
		item.bound.Description = func(ctx context.Context, run bind.WidgetRun) string {
			return described.Description(ctx, &Context[U, F]{ctx: ctx, run: run})
		}
	} else {
		item.refuses(signature.Mismatch[interface {
			Description(ctx context.Context, c *Context[U, F]) string
		}](w, item.words("Description")))
	}
	item.bound.Content = func(ctx context.Context, run bind.WidgetRun) (any, error) {
		content, err := w.Content(ctx, &Context[U, F]{ctx: ctx, run: run})
		if err != nil {
			return nil, err
		}
		if reflect.ValueOf(content).IsNil() {
			return nil, fmt.Errorf("the %s widget's Content returned no %s", item.bound.Name, item.bound.Component)
		}
		return content.data(ctx, run)
	}

	return item
}

func (i *Item) words(method string) string {
	return fmt.Sprintf("%s(ctx context.Context, c *widgets.Context[%s, %s]) string", method, i.user, i.filters)
}

func (i *Item) refuses(mismatch string) {
	if mismatch != "" {
		i.problems = append(i.problems, fmt.Errorf("the %s widget has %s", i.bound.Name, mismatch))
	}
}

// Page is a resource's page that shows a header or footer widget.
type Page string

// The resource's pages that show widgets.
const (
	PageIndex Page = "index"
	PageEdit  Page = "edit"
	PageView  Page = "view"
)

// On shows a resource's header or footer widget on pages alone, every page
// of the resource unless set. A dashboard shows each of its widgets.
func (i *Item) On(pages ...Page) *Item {
	for _, page := range pages {
		i.bound.Pages = append(i.bound.Pages, string(page))
	}

	return i
}

// VisibleFrom shows the widget only once its page's container reaches size.
func (i *Item) VisibleFrom(size schema.ContainerSize) *Item {
	i.bound.VisibleFrom = size

	return i
}

// PlaceholderHeight sets the height, in pixels, of what the widget shows
// while it loads.
func (i *Item) PlaceholderHeight(pixels int) *Item {
	i.bound.PlaceholderHeight = new(int64(pixels))

	return i
}

// VisibleFor shows the widget only to the users whom ability allows, which
// the panel checks before it sends the widget's schema and on every reload
// of its data.
func (i *Item) VisibleFor[U any, A ~func() auth.Ability[U]](ability A) *Item {
	if reflect.TypeFor[U]() != i.user {
		i.problems = append(i.problems, fmt.Errorf("the %s widget is for %s users, but its VisibleFor ability is for %s users", i.bound.Name, i.user.Name(), reflect.TypeFor[U]().Name()))
		return i
	}
	i.bound.Visible = users.NamedOf(ability)

	return i
}

// HiddenByDefault leaves the widget out of a dashboard until the user adds
// it, in a panel with DashboardLayouts.
func (i *Item) HiddenByDefault() *Item {
	i.bound.HiddenByDefault = true

	return i
}

// Poll reloads the widget's data every interval while its page is open.
func (i *Item) Poll(interval time.Duration) *Item {
	i.bound.Poll = interval

	return i
}

// Live reloads the widget's data whenever another browser writes a record
// of M's resource, in a panel that broadcasts, such as a stat that counts the
// comments waiting for a moderator: widgets.New(PendingComments{}).Live[models.Comment]().
// The reload is a partial reload of the widget's prop alone, throttled,
// which runs its content for the user again, in place of Poll's interval. A
// table widget reloads on its own resource's writes without it, and Poll
// stays for data that comes from no resource.
func (i *Item) Live[M any]() *Item {
	if model := reflect.TypeFor[M](); !slices.Contains(i.bound.Live, model) {
		i.bound.Live = append(i.bound.Live, model)
	}

	return i
}

// Eager loads the widget's data with its page, rather than after it.
func (i *Item) Eager() *Item {
	i.bound.Eager = true

	return i
}

// Cache keeps the widget's data for each user, filters, page, tenant,
// locale and time zone: fresh for fresh, then until stale still served
// while it is computed again in the background.
func (i *Item) Cache(fresh, stale time.Duration) *Item {
	i.bound.Fresh, i.bound.Stale = fresh, stale

	return i
}

// ColumnSpan sets how many of the grid's columns the widget takes: one, or
// every one for a stats overview or a table, unless set.
func (i *Item) ColumnSpan(columns int) *Item {
	return i.ResponsiveColumnSpan(schema.Responsive[schema.ColumnSpan]{Default: new(schema.NewColumnSpan(columns))})
}

// ColumnSpanFull makes the widget take the grid's whole width.
func (i *Item) ColumnSpanFull() *Item {
	return i.ResponsiveColumnSpan(schema.Responsive[schema.ColumnSpan]{Default: new(schema.ColumnSpanFull)})
}

// ResponsiveColumnSpan sets how many of the grid's columns the widget takes
// by the container's size, as ColumnSpan does at every size:
//
//	widgets.New(PostsPerWeek{}).ResponsiveColumnSpan(schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeXL, schema.NewColumnSpan(2)))
func (i *Item) ResponsiveColumnSpan(span schema.Responsive[schema.ColumnSpan]) *Item {
	i.bound.ColumnSpan = &span

	return i
}

func (i *Item) bindWidget(target bind.WidgetTarget) (bind.Widget, error) {
	problems := append(slices.Clone(i.problems), i.bound.Visible.Problem("the "+i.bound.Name+" widget's VisibleFor"))
	if target.User != nil && target.User != i.user {
		problems = append(problems, fmt.Errorf("the %s widget is for %s users, but its page is for %s users", i.bound.Name, i.user.Name(), target.User.Name()))
	}
	if !target.OwnFilters && i.filters != target.Filters && i.filters != reflect.TypeFor[struct{}]() {
		problems = append(problems, fmt.Errorf("the %s widget reads %s filters, which its page doesn't have: a dashboard's widgets read its filters, and a resource's page has none", i.bound.Name, nameOf(i.filters)))
	}
	if i.bound.Fresh < 0 || i.bound.Stale < i.bound.Fresh {
		problems = append(problems, fmt.Errorf("the %s widget's cache turns stale before it is fresh: give Cache a fresh duration and a longer stale one", i.bound.Name))
	}
	if i.bound.Poll < 0 {
		problems = append(problems, fmt.Errorf("the %s widget polls every %s: give Poll a positive duration", i.bound.Name, i.bound.Poll))
	}

	return i.bound, errors.Join(problems...)
}

// A type without a name, such as a func's, reads as what it is.
func nameOf(t reflect.Type) string {
	if t == nil {
		return "no"
	}
	if t.Name() == "" {
		return t.String()
	}

	return t.Name()
}
