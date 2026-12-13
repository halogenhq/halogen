package halogen

import (
	"context"
	"crypto/sha256"
	"encoding/hex"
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
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// WidgetPage is a resource's page that shows a header or footer widget.
type WidgetPage string

// The resource's pages that show widgets.
const (
	WidgetPageIndex WidgetPage = "index"
	WidgetPageEdit  WidgetPage = "edit"
	WidgetPageView  WidgetPage = "view"
)

// pageNames are the pages' names in a problem.
var pageNames = map[WidgetPage]string{WidgetPageIndex: "list", WidgetPageEdit: "edit page", WidgetPageView: "View page"}

// WidgetItem is a widget as a page places it, such as a *widgets.Item.
type WidgetItem interface {
	BindWidget(target bind.WidgetTarget) (bind.Widget, error)
}

// resourceWidgets are a resource's header and footer widgets, as it places
// them and as they bind.
type resourceWidgets struct {
	header, footer           []WidgetItem
	boundHeader, boundFooter []bind.Widget
}

// HeaderWidgets places widgets above the resource's list, edit and View
// pages, each on the pages its On names, or on every one.
func (r *Resource[M, U]) HeaderWidgets(widgets ...WidgetItem) *Resource[M, U] {
	r.widgets.header = widgets

	return r
}

// FooterWidgets places widgets below the resource's pages, as HeaderWidgets
// places them above.
func (r *Resource[M, U]) FooterWidgets(widgets ...WidgetItem) *Resource[M, U] {
	r.widgets.footer = widgets

	return r
}

// bootWidgets binds the resource's widgets, and refuses one that a page
// shows twice, in its header and its footer.
func (r *Resource[M, U]) bootWidgets() []error {
	target := bind.WidgetTarget{User: reflect.TypeFor[U](), Filters: reflect.TypeFor[struct{}]()}
	var problems []error
	r.widgets.boundHeader, problems = bindWidgets(r.widgets.header, target, "header widget")
	footer, more := bindWidgets(r.widgets.footer, target, "footer widget")
	r.widgets.boundFooter, problems = footer, append(problems, more...)
	for _, above := range r.widgets.boundHeader {
		for _, below := range r.widgets.boundFooter {
			if above.Type != below.Type {
				continue
			}
			for _, page := range []WidgetPage{WidgetPageIndex, WidgetPageEdit, WidgetPageView} {
				if showsOn(above, page) && showsOn(below, page) {
					problems = append(problems, fmt.Errorf("it shows the %s widget in both its header and its footer on its %s: place each on other pages with On", above.Name, pageNames[page]))
					break
				}
			}
		}
	}

	return problems
}

// placedWidgets returns the resource's header and footer widgets, bound.
func (r *Resource[M, U]) placedWidgets() (header, footer []bind.Widget) {
	return r.widgets.boundHeader, r.widgets.boundFooter
}

// narrowQuery returns query, a *model.Builder[M], narrowed to the records
// that the user on ctx may reach through the resource.
func (r *Resource[M, U]) narrowQuery(ctx context.Context, query any) any {
	builder, ok := query.(*model.Builder[M])
	if !ok {
		return query
	}

	return r.untrashed(r.narrow(ctx, builder))
}

// bindWidgets binds items over target, refusing a widget placed twice and
// two of one name, whose data one prop of the page would hold.
func bindWidgets(items []WidgetItem, target bind.WidgetTarget, place string) ([]bind.Widget, []error) {
	var bound []bind.Widget
	var problems []error
	for _, item := range items {
		widget, err := item.BindWidget(target)
		if err != nil {
			problems = append(problems, fmt.Errorf("its %s: %w", place, err))
			continue
		}
		for _, page := range widget.Pages {
			if _, ok := pageNames[WidgetPage(page)]; !ok {
				problems = append(problems, fmt.Errorf("its %s %s shows on %q, which is no page of a resource: give On halogen.WidgetPageIndex, WidgetPageEdit or WidgetPageView", place, widget.Name, page))
			}
		}
		if other := slices.IndexFunc(bound, func(other bind.Widget) bool { return other.Name == widget.Name }); other >= 0 {
			if bound[other].Type == widget.Type {
				problems = append(problems, fmt.Errorf("its %ss place the %s widget twice: place it once", place, widget.Name))
			} else {
				problems = append(problems, fmt.Errorf("its %ss %s and %s share the name %s: give one of them another with a Name method", place, bound[other].Type, widget.Type, widget.Name))
			}
			continue
		}
		bound = append(bound, widget)
	}

	return bound, problems
}

// showsOn reports whether widget shows on a resource's page.
func showsOn(widget bind.Widget, page WidgetPage) bool {
	return len(widget.Pages) == 0 || slices.Contains(widget.Pages, string(page))
}

// placedWidgets is a resource with header and footer widgets.
type placedWidgets interface {
	placedWidgets() (header, footer []bind.Widget)
}

// widgets returns the header and footer widgets that the resource's page
// shows the user, and the props of their data.
func (pg *resourcePages[U]) widgets(r *web.Request, page WidgetPage, query *schema.TableQuery) ([]schema.Widget, []schema.Widget, inertia.Props, error) {
	props := inertia.Props{}
	resource, ok := pg.resource.(placedWidgets)
	if !ok {
		return []schema.Widget{}, []schema.Widget{}, props, nil
	}
	header, footer := resource.placedWidgets()
	run := bind.WidgetRun{Page: string(page), TableQuery: query}
	if page != WidgetPageIndex {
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

// widgetProps returns the schemas of the widgets that the user may see, and
// adds the props of their data to props: loaded with the page for an eager
// widget, on its own reload for one that loads when it scrolls into view,
// and in its own deferred group for any other, each live on the writes that
// it follows in a panel that broadcasts. A widget whose data fails is left
// out of the page, which says so, rather than failing it.
func (p *Panel[U]) widgetProps(r *web.Request, widgets []bind.Widget, run bind.WidgetRun, props inertia.Props) ([]schema.Widget, error) {
	schemas := []schema.Widget{}
	run.Scope = p.scopeWidgetQuery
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
			return p.tableData(namespaced(r.WithContext(ctx), widget.Name), model, defaults)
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

// widgetProp returns the name of the page's prop that holds the data of the
// widget named name.
func widgetProp(name string) string {
	return "widget:" + name
}

// canViewWidget reports whether the user may see widget: its VisibleFor's
// ability allows them, and for a table widget, its model's resource in the
// panel lets them list its records.
func (p *Panel[U]) canViewWidget(ctx context.Context, widget bind.Widget) (bool, error) {
	if widget.Visible != nil {
		if visible, err := widget.Visible(ctx); !visible || err != nil {
			return false, err
		}
	}
	if widget.Model == nil {
		return true, nil
	}
	for _, resource := range p.resources {
		if typed, ok := resource.(interface{ modelType() reflect.Type }); ok && typed.modelType() == widget.Model {
			return isAllowed(resource.AuthorizeViewAny(ctx))
		}
	}

	return false, nil
}

// scopeWidgetQuery narrows query, a *model.Builder of model, to the records
// that the user on ctx may reach through the model's resource in the panel.
func (p *Panel[U]) scopeWidgetQuery(ctx context.Context, model reflect.Type, query any) any {
	for _, resource := range p.resources {
		typed, ok := resource.(interface {
			modelType() reflect.Type
			narrowQuery(ctx context.Context, query any) any
		})
		if ok && typed.modelType() == model {
			return typed.narrowQuery(ctx, query)
		}
	}

	return query
}

// widgetSchema returns widget's schema for run: a widget that reloads on an
// interval says how often, in milliseconds.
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
	if widget.Description != "" {
		shown.Description = &widget.Description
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

// widgetData returns widget's data for run, as JSON, from the cache when
// the widget keeps it there: per user, filters, page, record, the widget's
// own query, the list's query and tenant.
func (p *Panel[U]) widgetData(ctx context.Context, widget bind.Widget, run bind.WidgetRun) (jsontext.Value, error) {
	resolve := func(ctx context.Context) (jsontext.Value, error) {
		data, err := widget.Content(ctx, run)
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
	hash := sha256.Sum256(fmt.Appendf(nil, "%s\x00%s\x00%s\x00%s\x00%s\x00%s\x00%s\x00%s", filters, auth.ID(ctx), run.Page, run.RecordKey, run.Query.Encode(), list, tenant, p.id))
	key := "halogen:widget:" + widget.Type.PkgPath() + "." + widget.Type.Name() + ":" + hex.EncodeToString(hash[:8])

	return cache.Flexible(ctx, key, widget.Fresh, widget.Stale, resolve)
}

// scopedQuery returns the part of rawQuery under the widget named name,
// without the name: posts-per-week[filter]=year reads as filter=year.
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
	d.without = append(d.without, names...)

	return d
}

// leftOut returns the names of the panel's widgets that the dashboard
// leaves out.
func (d *Dashboard[U, F]) leftOut() []string {
	return d.without
}

// leftOutProblems returns the panel's widgets that a dashboard other than
// the home leaves out, and the names that no widget of the panel has.
func (p *Panel[U]) leftOutProblems() []error {
	var problems []error
	for _, dashboard := range p.dashboards {
		for _, name := range dashboard.leftOut() {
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
