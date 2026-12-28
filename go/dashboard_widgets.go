package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

var pageNames = map[widgets.Page]string{widgets.PageIndex: "list", widgets.PageEdit: "edit page", widgets.PageView: "View page"}

// WidgetItem is a widget as a page places it, such as a *widgets.Item.
type WidgetItem interface {
	widgetBinder
}

// Its own name keeps the binder's type out of the documentation.
type widgetBinder = bind.WidgetItem

type resourceWidgets struct {
	header, footer           []WidgetItem
	boundHeader, boundFooter []bind.Widget
}

// HeaderWidgets places widgets above the resource's list, edit and View
// pages, each on the pages its On names, or on every one.
func (r *Resource[M, U]) HeaderWidgets(widgets ...WidgetItem) *Resource[M, U] {
	r.engine.widgets.header = widgets

	return r
}

// FooterWidgets places widgets below the resource's pages, as HeaderWidgets
// places them above.
func (r *Resource[M, U]) FooterWidgets(widgets ...WidgetItem) *Resource[M, U] {
	r.engine.widgets.footer = widgets

	return r
}

func (r *resource) bootWidgets() []error {
	target := bind.WidgetTarget{User: r.users.Type(), Filters: reflect.TypeFor[struct{}]()}
	var problems []error
	r.widgets.boundHeader, problems = bindWidgets(r.widgets.header, target, "header widget")
	footer, more := bindWidgets(r.widgets.footer, target, "footer widget")
	r.widgets.boundFooter, problems = footer, append(problems, more...)
	problems = append(problems, hiddenByDefaultProblems(slices.Concat(r.widgets.boundHeader, footer), "a dashboard")...)
	for _, above := range r.widgets.boundHeader {
		for _, below := range r.widgets.boundFooter {
			if above.Type != below.Type {
				continue
			}
			for _, page := range []widgets.Page{widgets.PageIndex, widgets.PageEdit, widgets.PageView} {
				if showsOn(above, page) && showsOn(below, page) {
					problems = append(problems, fmt.Errorf("it shows the %s widget in both its header and its footer on its %s: place each on other pages with On", above.Name, pageNames[page]))
					break
				}
			}
		}
	}

	return problems
}

func (r *resource) placedWidgets() (header, footer []bind.Widget) {
	return r.widgets.boundHeader, r.widgets.boundFooter
}

func (r *resource) narrowQuery(ctx context.Context, query rows.Rows) rows.Rows {
	return r.withinParents(ctx, r.untrashed(r.narrow(ctx, query)))
}

// withinParents narrows a nested resource's records, where no URL names their parent, to those of the parents that the
// user's scope reaches. A parent in the trash keeps its records, as its own pages do.
func (r *resource) withinParents(ctx context.Context, query rows.Rows) rows.Rows {
	if r.nested == nil || r.relation != nil {
		return query
	}

	return query.WhereIn(r.nested.foreignKey, r.nested.parent.scope(ctx).Select(r.nested.ownerKey))
}

// Two widgets of one name would share the prop that holds their data.
func bindWidgets[I bind.WidgetItem](items []I, target bind.WidgetTarget, place string) ([]bind.Widget, []error) {
	var bound []bind.Widget
	var problems []error
	for _, item := range items {
		widget, err := item.BindWidget(target)
		if err != nil {
			problems = append(problems, callsite.Within("its "+place, err))
			continue
		}
		for _, page := range widget.Pages {
			if _, ok := pageNames[widgets.Page(page)]; !ok {
				problems = append(problems, widget.Site.At(fmt.Errorf("its %s %s shows on %q, which is no page of a resource: give On widgets.PageIndex, PageEdit or PageView", place, widget.Name, page)))
			}
		}
		if other := slices.IndexFunc(bound, func(other bind.Widget) bool { return other.Name == widget.Name }); other >= 0 {
			if bound[other].Type == widget.Type {
				problems = append(problems, widget.Site.At(fmt.Errorf("its %ss place the %s widget twice: place it once", place, widget.Name)))
			} else {
				problems = append(problems, widget.Site.At(fmt.Errorf("its %ss %s and %s share the name %s: give one of them another with a Name method", place, bound[other].Type, widget.Type, widget.Name)))
			}
			continue
		}
		bound = append(bound, widget)
	}

	return bound, problems
}

func showsOn(widget bind.Widget, page widgets.Page) bool {
	return len(widget.Pages) == 0 || slices.Contains(widget.Pages, string(page))
}

func (pg *resourcePages) widgets(r *web.Request, page widgets.Page, query *schema.TableQuery) ([]schema.Widget, []schema.Widget, inertia.Props, error) {
	props := inertia.Props{}
	header, footer := pg.resource.placedWidgets()
	run := bind.WidgetRun{Page: string(page), TableQuery: query, Scope: pg.scopeWidgetQuery}
	if page != widgets.PageIndex {
		run.RecordKey = r.PathValue("record")
	}
	shown := func(widgets []bind.Widget) []bind.Widget {
		return slices.DeleteFunc(slices.Clone(widgets), func(widget bind.Widget) bool { return !showsOn(widget, page) })
	}
	above, err := pg.panel.widgetProps(r, shown(header), run, props)
	if err != nil {
		return nil, nil, nil, err
	}
	below, err := pg.panel.widgetProps(r, shown(footer), run, props)

	return above, below, props, err
}

// A nested resource's page counts the records under its parent record alone.
func (pg *resourcePages) scopeWidgetQuery(ctx context.Context, query rows.Rows) rows.Rows {
	if r := pg.resource; r.relation != nil && r.modelType() == query.Model() {
		return r.narrowQuery(ctx, query).WhereIn(r.resolved.keyColumn, r.relation.related().Select(r.resolved.keyColumn))
	}

	return pg.panel.scopeWidgetQuery(ctx, query)
}

// A widget whose data fails is left out of the page, which says so, rather than failing it.
func (p *panel) widgetProps(r *web.Request, widgets []bind.Widget, run bind.WidgetRun, props inertia.Props) ([]schema.Widget, error) {
	schemas := []schema.Widget{}
	run.Path, run.CanList = r.URL.Path, p.canLists
	if run.Scope == nil {
		run.Scope = p.scopeWidgetQuery
	}
	for _, widget := range widgets {
		visible, err := p.canViewWidget(r, widget)
		if err != nil {
			return nil, err
		}
		if !visible {
			continue
		}
		run := run
		run.Query = scopedQuery(r.URL.RawQuery, widget.Name)
		run.Table = func(ctx context.Context, model reflect.Type, defaults bind.TableDefaults) (any, error) {
			return p.widgetTable(namespaced(r.WithContext(ctx), widget.Name), model, defaults)
		}
		listeners, err := p.widgetListeners(r, widget)
		if err != nil {
			return nil, err
		}
		shown := widgetSchema(r, widget, run)
		if len(listeners) > 0 {
			// A live widget reloads on the writes that it follows rather than on an interval.
			shown.PollingInterval = nil
		}
		schemas = append(schemas, shown)
		data := func(ctx context.Context) (jsontext.Value, error) { return p.widgetData(ctx, widget, run) }
		var prop *inertia.Prop
		switch {
		case widget.Eager:
			prop = inertia.Lazy(data)
		case widget.WhenVisible:
			prop = inertia.Optional(data)
		default:
			prop = inertia.Defer(data, widget.Name)
		}
		if len(listeners) > 0 {
			prop = live(prop, listeners)
		}
		props[widgetProp(widget.Name)] = prop.Rescue()
	}

	return schemas, nil
}

func widgetProp(name string) string {
	return "widget:" + name
}

func (p *panel) canViewWidget(ctx context.Context, widget bind.Widget) (bool, error) {
	if widget.Visible != nil {
		if visible, err := widget.Visible.Allows(ctx); !visible || err != nil {
			return false, err
		}
	}
	if widget.Model == nil {
		return true, nil
	}
	for _, resource := range p.resources {
		if resource.modelType() == widget.Model {
			return isAllowed(resource.authorizeViewAny(ctx))
		}
	}

	return false, nil
}

func (p *panel) scopeWidgetQuery(ctx context.Context, query rows.Rows) rows.Rows {
	for _, resource := range p.resources {
		if resource.modelType() == query.Model() {
			return resource.narrowQuery(ctx, query)
		}
	}

	return query
}

func widgetSchema(ctx context.Context, widget bind.Widget, run bind.WidgetRun) schema.Widget {
	shown := schema.Widget{
		Name:              widget.Name,
		Component:         widget.Component,
		ColumnSpan:        widget.ColumnSpan,
		VisibleFrom:       widget.VisibleFrom,
		PlaceholderHeight: widget.PlaceholderHeight,
	}
	if heading := widget.Heading(ctx, run); heading != "" {
		shown.Heading = &heading
	}
	if description := widget.Description(ctx, run); description != "" {
		shown.Description = &description
	}
	if widget.Poll > 0 {
		shown.PollingInterval = new(widget.Poll.Milliseconds())
	}
	if widget.Eager {
		shown.Eager = new(true)
	}
	if widget.WhenVisible && !widget.Eager {
		shown.WhenVisible = new(true)
	}

	return shown
}

// The cache keeps data per user, filters, page, the widget's query, the list's query, tenant, locale and time zone. The
// page's path tells its record and its parent record too.
func (p *panel) widgetData(ctx context.Context, widget bind.Widget, run bind.WidgetRun) (jsontext.Value, error) {
	resolve := func(ctx context.Context) (jsontext.Value, error) {
		data, err := widget.Content(p.languages.carry(ctx), run)
		if err != nil {
			return nil, err
		}
		return json.Marshal(data)
	}
	if widget.Fresh <= 0 {
		return resolve(ctx)
	}
	filters, err := json.Marshal(run.Filters)
	if err != nil {
		return nil, err
	}
	list, err := json.Marshal(run.TableQuery)
	if err != nil {
		return nil, err
	}
	tenant := ""
	if current, ok := tenantOf(ctx); ok {
		tenant = fmt.Sprint(current.Key)
	}
	key := names.CacheKey("halogen:widget", widget.Type.PkgPath()+"."+widget.Type.Name(), string(filters), auth.ID(ctx), run.Path, run.Query.Encode(), string(list), tenant, p.id, i18n.Locale(ctx), i18n.Timezone(ctx).String())

	return cache.Flexible(ctx, key, widget.Fresh, widget.Stale, resolve)
}

func scopedQuery(rawQuery, name string) url.Values {
	values, err := url.ParseQuery(rawQuery)
	scoped := url.Values{}
	if err != nil {
		return scoped
	}
	for key, texts := range values {
		rest, ok := strings.CutPrefix(key, name+"[")
		if !ok {
			continue
		}
		inner, after, ok := strings.Cut(rest, "]")
		if !ok {
			continue
		}
		scoped[inner+after] = texts
	}

	return scoped
}

// WithoutPanelWidgets leaves out the widgets named names that the panel
// adds after the home dashboard's own with its Widgets, such as a plugin's
// that the host doesn't want there. Only the home dashboard shows the
// panel's widgets, so the panel fails to boot when another dashboard leaves
// one out, or when the panel adds no widget of a name.
func (d *Dashboard[U, F]) WithoutPanelWidgets(names ...string) *Dashboard[U, F] {
	d.engine.without = append(d.engine.without, names...)

	return d
}

func (p *panel) leftOutProblems() []error {
	var problems []error
	for _, dashboard := range p.dashboards {
		for _, name := range dashboard.without {
			switch {
			case !dashboard.isHome():
				problems = append(problems, fmt.Errorf("halogen: the %s panel's dashboard at %q leaves out the panel's widget %s, which only the home dashboard shows: drop its WithoutPanelWidgets", p.id, dashboard.path(), name))
			case !slices.ContainsFunc(p.boundWidgets, func(widget bind.Widget) bool { return widget.Name == name }):
				problems = append(problems, fmt.Errorf("halogen: the %s panel's home dashboard leaves out the widget %s, which the panel's Widgets don't add", p.id, name))
			}
		}
	}

	return problems
}
