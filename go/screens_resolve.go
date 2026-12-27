package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"github.com/santhosh-tekuri/jsonschema/v6"
	"github.com/santhosh-tekuri/jsonschema/v6/kind"
	"go.laravel.com/validation"
	"go.laravel.com/web"
	"golang.org/x/text/language"
	printing "golang.org/x/text/message"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// The most characters of a saved screen's title, which its contract sets too.
const maxScreenTitle = 120

var screenFunctions = map[schema.ScreenAggregate]rows.Function{
	schema.ScreenAggregateCount: rows.FunctionCount,
	schema.ScreenAggregateSum:   rows.FunctionSum,
	schema.ScreenAggregateAvg:   rows.FunctionAvg,
	schema.ScreenAggregateMin:   rows.FunctionMin,
	schema.ScreenAggregateMax:   rows.FunctionMax,
}

var screenIntervals = map[schema.ScreenInterval]schema.Interval{
	schema.ScreenIntervalDay:   schema.IntervalDay,
	schema.ScreenIntervalWeek:  schema.IntervalWeek,
	schema.ScreenIntervalMonth: schema.IntervalMonth,
	schema.ScreenIntervalYear:  schema.IntervalYear,
}

var screenCharts = map[schema.ScreenChartType]schema.ChartType{
	schema.ScreenChartTypeLine: schema.ChartTypeLine,
	schema.ScreenChartTypeBar:  schema.ChartTypeBar,
	schema.ScreenChartTypeArea: schema.ChartTypeArea,
	schema.ScreenChartTypePie:  schema.ChartTypePie,
}

// resolvedPart is a part of a screen as its viewer sees it, with what reads its data, none for a text, and the faults
// that keep the viewer from it.
type resolvedPart struct {
	view   schema.ScreenPartView
	data   func(r *web.Request) (schema.ScreenPartData, error)
	faults validation.Errors
	// page is the page of a card's record, "" for none.
	page string
}

// screenToolbox is the toolbox through which a screen reads the panel: the assistant's reads, as the user on r.
func (p *panel) screenToolbox(r *web.Request, credential string) *toolbox {
	return &toolbox{panel: p, caller: &caller{user: p.users.Current(r), grant: ai.NewGrant(ai.ScopeRead), credential: credential}}
}

// resolveScreen resolves each part of screen for the user on r, as the toolbox b reaches the panel: the resource that
// the part names, its query and its columns. A part's data answers at base, a slash and the part's index. It answers
// every fault, by its path, in the parts' order, and a screen's own before them.
func (b *toolbox) resolveScreen(r *web.Request, screen schema.Screen, base string) ([]resolvedPart, validation.Errors) {
	// A screen past its contract reads nothing, since a span of millions of days would hold as many buckets.
	faults := contractFaults(r, contract.DefinitionScreen, screen, "screen")
	if len(faults) > 0 {
		return nil, faults
	}

	return resolvedParts(screen, base+"/", func(part schema.ScreenPart) resolvedPart { return b.resolvePart(r, part) })
}

// resolvedParts resolves each part of screen, whose data answers at prefix and the part's index, with every fault by its
// path.
func resolvedParts(screen schema.Screen, prefix string, resolve func(part schema.ScreenPart) resolvedPart) ([]resolvedPart, validation.Errors) {
	var faults validation.Errors
	parts := make([]resolvedPart, len(screen.Parts))
	for i, part := range screen.Parts {
		at := fmt.Sprintf("parts[%d]", i)
		parts[i] = resolve(part)
		if parts[i].data != nil {
			parts[i].view.DataURL = new(prefix + strconv.Itoa(i))
		}
		for _, fault := range parts[i].faults {
			for _, message := range fault.Messages {
				faults.Add(joinPath(at, fault.Field), message)
			}
		}
	}

	return parts, faults
}

// contractFaults are the places where value, a screen or one of its parts, isn't what the contract's definition
// describes, each in the words of its keyword's bound. A part's own place is its type's branch: the others refuse its
// type alone. The value itself is at root.
func contractFaults(r *web.Request, definition string, value any, root string) validation.Errors {
	var faults validation.Errors
	encoded, err := json.Marshal(value)
	var invalid *jsonschema.ValidationError
	if err == nil {
		invalid, err = contract.Check(definition, encoded)
	}
	if err != nil {
		r.Report(err)
		faults.Add(root, "The screen couldn't be checked.")

		return faults
	}
	var collect func(invalid *jsonschema.ValidationError)
	collect = func(invalid *jsonschema.ValidationError) {
		causes := invalid.Causes
		if _, ok := invalid.ErrorKind.(*kind.OneOf); ok {
			causes = slices.DeleteFunc(slices.Clone(causes), refusesType)
			if len(causes) == 0 {
				faults.Add(faultPath(append(slices.Clone(invalid.InstanceLocation), "type"), root), "A part is a table, stats, a chart, a record, a widget or a text.")
				return
			}
		}
		if len(causes) == 0 {
			faults.Add(faultPath(invalid.InstanceLocation, root), faultMessage(invalid.ErrorKind))
		}
		for _, cause := range causes {
			collect(cause)
		}
	}
	if invalid != nil {
		collect(invalid)
	}

	return faults
}

// refusesType reports whether a branch of a part's union refuses the part's type, which makes it another type's.
func refusesType(branch *jsonschema.ValidationError) bool {
	if _, ok := branch.ErrorKind.(*kind.Const); ok && len(branch.InstanceLocation) > 0 && branch.InstanceLocation[len(branch.InstanceLocation)-1] == "type" {
		return true
	}

	return slices.ContainsFunc(branch.Causes, refusesType)
}

// faultPath writes a place as the faults do, parts[1].stats[0].days, and the value's own as root.
func faultPath(location []string, root string) string {
	var path strings.Builder
	for _, token := range location {
		if _, err := strconv.Atoi(token); err == nil {
			fmt.Fprintf(&path, "[%s]", token)
			continue
		}
		if path.Len() > 0 {
			path.WriteByte('.')
		}
		path.WriteString(token)
	}
	if path.Len() == 0 {
		return root
	}

	return path.String()
}

// faultMessage words a fault by its keyword and its bound, and any other in the validator's words, which name no
// value of the screen's.
func faultMessage(fault jsonschema.ErrorKind) string {
	counted := func(n int, noun string) string {
		if n == 1 {
			return "1 " + noun
		}
		return fmt.Sprintf("%d %ss", n, noun)
	}
	switch fault := fault.(type) {
	case *kind.Maximum:
		return "At most " + fault.Want.RatString() + "."
	case *kind.Minimum:
		return "At least " + fault.Want.RatString() + "."
	case *kind.MaxLength:
		return "At most " + counted(fault.Want, "character") + "."
	case *kind.MinLength:
		return "At least " + counted(fault.Want, "character") + "."
	case *kind.MaxItems:
		return "At most " + counted(fault.Want, "item") + "."
	case *kind.MinItems:
		return "At least " + counted(fault.Want, "item") + "."
	}

	return fault.LocalizedString(printing.NewPrinter(language.English))
}

func joinPath(at, field string) string {
	if field == "" {
		return at
	}
	if field[0] == '[' {
		return at + field
	}

	return at + "." + field
}

// partFault is what a part's fault says of err: a refusal's own words, which the model can act on, or else that the
// part failed, which the log reports, since a host's function or the database may word an error with what nobody
// should read.
func partFault(r *web.Request, err error) string {
	if refusal, ok := toolErrorOf(r, err); ok {
		return refusal.message
	}
	r.Report(err)

	return "This part couldn't be read."
}

// prefixed adds faults under at to invalid.
func prefixed(invalid *validation.Errors, at string, faults validation.Errors) {
	for _, fault := range faults {
		for _, message := range fault.Messages {
			invalid.Add(joinPath(at, fault.Field), message)
		}
	}
}

func (b *toolbox) resolvePart(r *web.Request, part schema.ScreenPart) resolvedPart {
	if faults := contractFaults(r, contract.DefinitionScreenPart, part, ""); len(faults) > 0 {
		return resolvedPart{faults: faults}
	}
	switch {
	case part.Text != nil:
		return resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindText, Text: &part.Text.Text, Width: part.Text.Width}}
	case part.Table != nil:
		return b.resolveTable(r, *part.Table)
	case part.Stats != nil:
		return b.resolveStats(r, *part.Stats)
	case part.Chart != nil:
		return b.resolveChart(r, *part.Chart)
	case part.Record != nil:
		return b.resolveRecord(r, *part.Record)
	case part.Widget != nil:
		return b.resolveWidget(r, *part.Widget)
	}
	var faults validation.Errors
	faults.Add("type", "A part is a table, stats, a chart, a record, a widget or a text.")

	return resolvedPart{faults: faults}
}

// reached is the resource that slug names, as the toolbox reaches it for kind, with the fault that keeps the user from
// it under resource or parent.
func (b *toolbox) reached(r *web.Request, slug string, parent *schema.RecordKey, kind bind.OperationKind) (exposed, validation.Errors) {
	var key *recordKey
	if parent != nil {
		key = new(recordKey(parent.String()))
	}
	e, err := b.target(r, slug, key, kind, "")
	if err == nil {
		return e, nil
	}
	var faults validation.Errors
	if refusal, ok := errors.AsType[*toolError](err); ok && refusal.code == "invalid" {
		faults.Add("parent", refusal.message)
	} else {
		faults.Add("resource", unknownResource(slug).message)
	}

	return e, faults
}

// relatedResource is the resource of the related model's records as get-record reaches it, whose records that the user may see
// name a chart's groups by a relation.
func (b *toolbox) relatedResource(r *web.Request, model reflect.Type) (exposed, error) {
	res, ok := b.panel.resourceOf(model)
	if !ok || res.parent() != nil {
		return exposed{}, newToolError("invalid", "These records relate none that you may read.")
	}

	return b.target(r, res.labels.Slug, nil, bind.OperationRead, "")
}

// screenQuery is a part's query as list-records takes it.
func screenQuery(tab, lens, search *string, filters map[string]jsontext.Value, sort, group *string, perPage *int) url.Values {
	return listArguments{Tab: tab, Lens: lens, Search: search, Filters: filters, Sort: sort, Group: group, PerPage: perPage}.query()
}

func (b *toolbox) resolveTable(r *web.Request, part schema.ScreenTable) resolvedPart {
	resolved, asked := b.askedTable(r, part)
	if len(resolved.faults) > 0 {
		return resolved
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		data, err := b.panel.tableOf(partRequest(asked.of.within(r), asked.query), asked.list.resource, bind.TableDefaults{Columns: part.Columns})
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		return schema.ScreenPartData{Table: &schema.ScreenTableData{Table: data}}, nil
	}

	return resolved
}

// askedTable is what a table part asks for: the resource of, its list or the one of a lens, and the part's query, as the
// pages take it and as the list reads it.
type askedTable struct {
	of    exposed
	list  exposed
	query url.Values
	read  schema.TableQuery
}

func (b *toolbox) askedTable(r *web.Request, part schema.ScreenTable) (resolvedPart, askedTable) {
	resolved := resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindTable, Heading: part.Heading, Width: part.Width}}
	e, faults := b.reached(r, part.Resource, part.Parent, bind.OperationList)
	if len(faults) > 0 {
		resolved.faults = faults
		return resolved, askedTable{}
	}
	asked := screenQuery(part.Tab, part.Lens, part.Search, part.Filters, part.Sort, part.Group, part.PerPage)
	list, query := e.listFor(asked)
	seen, err := list.resource.tableFor(e.within(r))
	if err != nil {
		resolved.faults.Add("resource", unknownResource(part.Resource).message)
		return resolved, askedTable{}
	}
	read, _, err := list.clientQuery(e.within(r), seen.list, query)
	if err != nil {
		if input, ok := errors.AsType[*web.InputError](err); ok {
			resolved.faults = append(resolved.faults, input.Fields...)
		} else {
			resolved.faults.Add("resource", partFault(r, err))
		}
	}
	if part.PerPage != nil {
		// A size that the list doesn't offer comes as the largest that it offers below it, as a program's read does.
		query.Set("per_page", strconv.Itoa(exposedPageSize(seen.list.PageSizes, strconv.Itoa(*part.PerPage))))
	}
	for j, name := range part.Columns {
		if !shows(seen.settings.Columns, name) {
			resolved.faults.Add(fmt.Sprintf("columns[%d]", j), unreadColumn(name))
		}
	}
	if len(resolved.faults) > 0 {
		return resolved, askedTable{}
	}
	if list.resource.nested == nil {
		shown := url.Values{}
		for key, values := range query {
			if key != "per_page" && len(values) > 0 && values[0] != "" {
				shown[key] = values
			}
		}
		resolved.view.ListURL = new(b.panel.base(r) + "/" + list.resource.listPath() + encodedQuery(shown))
	}

	return resolved, askedTable{e, list, query, read}
}

func encodedQuery(query url.Values) string {
	if len(query) == 0 {
		return ""
	}

	return "?" + query.Encode()
}

// shows reports whether columns, a table's as its viewer sees it, hold one named name, which no field of the model may
// hold.
func shows(columns []schema.Column, name string) bool {
	return slices.ContainsFunc(columns, func(column schema.Column) bool {
		var named string
		return json.Unmarshal(column.Props["name"], &named) == nil && named == name
	})
}

// partRequest is r with the part's own query over what the browser asks for: the browser pages, sorts and searches
// within the part's tab and filters, which hold.
func partRequest(r *web.Request, own url.Values) *web.Request {
	asked := r.URL.Query()
	merged := url.Values{}
	for _, key := range []string{"page", "per_page", "sort", "search"} {
		if value := asked.Get(key); value != "" {
			merged.Set(key, value)
		}
	}
	for key, values := range own {
		if !merged.Has(key) || key == "search" || strings.HasPrefix(key, "filter[") {
			merged[key] = values
		}
	}

	return listRequest(r, merged)
}

func (b *toolbox) resolveStats(r *web.Request, part schema.ScreenStats) resolvedPart {
	resolved := resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindStats, Heading: part.Heading, Width: part.Width}}
	figures := make([]func(r *web.Request) (schema.Stat, error), len(part.Stats))
	for j, stat := range part.Stats {
		at := fmt.Sprintf("stats[%d]", j)
		e, faults := b.reached(r, stat.Resource, stat.Parent, bind.OperationList)
		if len(faults) > 0 {
			prefixed(&resolved.faults, at, faults)
			continue
		}
		asked := aggregation{function: screenFunctions[stat.Aggregate], column: text(stat.Column), date: text(stat.Date)}
		if stat.Days != nil {
			asked.days = *stat.Days
			if asked.date == "" {
				resolved.faults.Add(at+".date", "`days` counts back from a date column: name it in `date`.")
			}
		}
		compute, faults, err := e.aggregating(r, screenQuery(stat.Tab, stat.Lens, stat.Search, stat.Filters, nil, nil, nil), asked, b.relatedResource)
		if err != nil {
			resolved.faults.Add(at+".resource", partFault(r, err))
			continue
		}
		if len(faults) > 0 {
			prefixed(&resolved.faults, at, faults)
			continue
		}
		label := stat.Label
		figures[j] = func(r *web.Request) (schema.Stat, error) {
			computed, err := compute(r)
			return schema.Stat{Label: label, Value: computed.value, Comparison: computed.comparison, Numeric: computed.format}, err
		}
	}
	if len(resolved.faults) > 0 {
		return resolved
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		stats := make([]schema.Stat, len(figures))
		for j, figure := range figures {
			var err error
			if stats[j], err = figure(r); err != nil {
				return schema.ScreenPartData{}, err
			}
		}
		return schema.ScreenPartData{Stats: &schema.ScreenStatsData{Stats: schema.StatsOverview{Stats: stats}}}, nil
	}

	return resolved
}

func text(value *string) string {
	if value == nil {
		return ""
	}

	return *value
}

func (b *toolbox) resolveChart(r *web.Request, part schema.ScreenChart) resolvedPart {
	resolved := resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindChart, Heading: part.Heading, Width: part.Width}}
	e, faults := b.reached(r, part.Resource, part.Parent, bind.OperationList)
	if len(faults) > 0 {
		resolved.faults = faults
		return resolved
	}
	asked := aggregation{function: screenFunctions[part.Aggregate], column: text(part.Column), date: text(part.Date), by: text(part.By)}
	switch {
	case asked.date != "" && asked.by != "":
		resolved.faults.Add("by", "A chart goes over a date or by a column's values: name one of `date` and `by`.")
	case asked.date == "" && asked.by == "":
		resolved.faults.Add("date", "A chart goes over a date or by a column's values: name one of `date` and `by`.")
	case asked.date != "":
		interval, ok := screenIntervals[part.Interval]
		if !ok {
			resolved.faults.Add("interval", "A chart over a date takes an `interval`: day, week, month or year.")
		}
		if part.Last == nil {
			resolved.faults.Add("last", "A chart over a date takes `last`: how many buckets it covers, up to today's.")
		} else {
			asked.last = *part.Last
		}
		asked.interval = interval
	}
	compute, faults, err := e.aggregating(r, screenQuery(part.Tab, part.Lens, part.Search, part.Filters, nil, nil, nil), asked, b.relatedResource)
	if err != nil {
		resolved.faults.Add("resource", partFault(r, err))
	}
	resolved.faults = append(resolved.faults, faults...)
	if len(resolved.faults) > 0 {
		return resolved
	}
	label := e.resource.labels.NavigationLabel
	if part.Heading != nil {
		label = *part.Heading
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		computed, err := compute(r)
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		chart := schema.Chart{Type: screenCharts[part.Chart], Labels: []string{}, Datasets: []schema.ChartDataset{{Label: label}}, YAxis: computed.format}
		for _, point := range computed.points {
			chart.Labels = append(chart.Labels, widgets.TrendValue{Start: point.Start, Interval: asked.interval}.Label())
			chart.Datasets[0].Data = append(chart.Datasets[0].Data, point.Aggregate)
			if point.Partial {
				chart.Partial = new(true)
			}
		}
		if len(computed.points) > 0 {
			chart.Interval = asked.interval
		}
		for _, group := range computed.groups {
			chart.Labels = append(chart.Labels, group.Label)
			chart.Datasets[0].Data = append(chart.Datasets[0].Data, group.Aggregate)
		}
		return schema.ScreenPartData{Chart: &schema.ScreenChartData{Chart: chart}}, nil
	}

	return resolved
}

func (b *toolbox) resolveRecord(r *web.Request, part schema.ScreenRecord) resolvedPart {
	resolved, e, _ := b.askedRecord(r, part)
	if len(resolved.faults) > 0 {
		return resolved
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		r = e.within(r)
		record, err := e.resource.find(r, part.Key.String())
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		if err := e.authorizeView(r, record); err != nil {
			return schema.ScreenPartData{}, err
		}
		view, err := e.pages().recordViewOf(r, record)
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		return schema.ScreenPartData{Record: &schema.ScreenRecordData{Record: view}}, nil
	}

	return resolved
}

// askedRecord is the record that a record part names, as get-record reads it.
func (b *toolbox) askedRecord(r *web.Request, part schema.ScreenRecord) (resolvedPart, exposed, exposedRecord) {
	resolved := resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindRecord, Heading: part.Heading, Width: part.Width}}
	e, faults := b.reached(r, part.Resource, part.Parent, bind.OperationRead)
	if len(faults) > 0 {
		resolved.faults = faults
		return resolved, e, exposedRecord{}
	}
	read, err := e.read(r, part.Key.String())
	if err != nil {
		if status := web.StatusOf(err); status != http.StatusNotFound && status != http.StatusForbidden {
			resolved.faults.Add("key", partFault(r, err))
		} else {
			resolved.faults.Add("key", fmt.Sprintf("No record `%s` that you may read.", part.Key))
		}
		return resolved, e, exposedRecord{}
	}

	return resolved, e, read
}

// resolveWidget is a widget that the assistant offers, which the user sees, with the values of its own filters.
func (b *toolbox) resolveWidget(r *web.Request, part schema.ScreenWidget) resolvedPart {
	p := b.panel
	resolved := resolvedPart{view: schema.ScreenPartView{Type: schema.ScreenPartKindWidget, Heading: part.Heading, Width: part.Width}}
	index := slices.IndexFunc(p.ai.widgets, func(widget bind.Widget) bool { return widget.Name == part.Widget })
	visible := false
	if index >= 0 {
		var err error
		if visible, err = p.canViewWidget(r, p.ai.widgets[index]); err != nil && web.StatusOf(err) >= http.StatusInternalServerError {
			r.Report(err)
		}
	}
	if !visible {
		resolved.faults.Add("widget", fmt.Sprintf("No widget `%s` is offered to you.", part.Widget))
		return resolved
	}
	widget := p.ai.widgets[index]
	filters, fault := widgetFilters(widget, part.Filters)
	if fault != "" {
		resolved.faults.Add("filters", fault)
		return resolved
	}
	run := bind.WidgetRun{Filters: filters, Path: r.URL.Path, Query: url.Values{}, Scope: p.scopeWidgetQuery}
	resolved.view.Component = new(widget.Component)
	if resolved.view.Heading == nil {
		if heading := widget.Heading(r, run); heading != "" {
			resolved.view.Heading = &heading
		}
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		run := run
		run.Table = func(ctx context.Context, model reflect.Type, defaults bind.TableDefaults) (any, error) {
			return p.tableData(r.WithContext(ctx), model, defaults)
		}
		data, err := p.widgetData(r, widget, run)
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		return schema.ScreenPartData{Widget: &schema.ScreenWidgetData{Data: data}}, nil
	}

	return resolved
}

// widgetFilters are filters as the widget reads them, a pointer to its own type, or nil for a widget that reads none,
// or the fault that keeps it from them.
func widgetFilters(widget bind.Widget, filters map[string]jsontext.Value) (any, string) {
	if widget.Filters == nil || widget.Filters == reflect.TypeFor[struct{}]() {
		if len(filters) > 0 {
			return nil, fmt.Sprintf("The widget `%s` takes no filters.", widget.Name)
		}
		return nil, ""
	}
	read := reflect.New(widget.Filters)
	if len(filters) > 0 {
		encoded, err := json.Marshal(filters)
		if err == nil {
			err = json.Unmarshal(encoded, read.Interface(), json.RejectUnknownMembers(true))
		}
		if err != nil {
			return nil, fmt.Sprintf("The widget `%s` reads none of these filters, or not of these values.", widget.Name)
		}
	}

	return read.Interface(), ""
}
