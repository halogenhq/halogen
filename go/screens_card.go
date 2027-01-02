package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"unicode/utf8"

	"go.laravel.com/validation"
	"go.laravel.com/web"
	"golang.org/x/net/html"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// A card in an AI client holds a few parts, each with a few records and short texts, since a client cuts a long answer.
const (
	cardParts       = 3
	cardRows        = 10
	longestCardText = 500
)

// The columns and the entries that a card has the code for. The rest are the host's own, files, images and code.
var (
	cardColumns = []string{"TextColumn", "IconColumn", "ColorColumn", "ToggleColumn", "CheckboxColumn", "SelectColumn", "TextInputColumn", "ProgressColumn", "SparklineColumn"}
	cardEntries = []string{"TextEntry", "IconEntry", "ColorEntry", "KeyValueEntry", "ProgressEntry", "SparklineEntry", "RepeatableEntry"}
)

// resolveCard resolves the parts of a card in an AI client, which reaches no server from there: each part's data is whole
// and holds what the caller, a program, reads.
func (b *toolbox) resolveCard(r *web.Request, screen schema.Screen) ([]resolvedPart, validation.Errors) {
	faults := contractFaults(r, contract.DefinitionScreen, screen, "screen")
	if len(screen.Parts) > cardParts {
		faults.Add("parts", fmt.Sprintf("A card has at most %d parts.", cardParts))
	}
	for i, part := range screen.Parts {
		if part.Table == nil && part.Stats == nil && part.Record == nil {
			faults.Add(fmt.Sprintf("parts[%d].type", i), "A part of a card is a table, stats or a record.")
		}
		if part.Table != nil && part.Table.PerPage != nil && *part.Table.PerPage > cardRows {
			faults.Add(fmt.Sprintf("parts[%d].per_page", i), fmt.Sprintf("A card has at most %d records.", cardRows))
		}
	}
	if len(faults) > 0 {
		return nil, faults
	}

	return resolvedParts(screen, "", func(part schema.ScreenPart) resolvedPart {
		switch {
		case part.Table != nil:
			return b.cardTable(r, *part.Table)
		case part.Record != nil:
			return b.cardRecord(r, *part.Record)
		}
		return b.resolveStats(r, *part.Stats)
	})
}

// represented is the fault of a resource that says itself what a program reads of a record, which has no columns to
// draw.
func represented(e exposed, reads string) validation.Errors {
	var faults validation.Errors
	if e.panel != nil && e.exposure().Represent != nil {
		faults.Add("resource", fmt.Sprintf("No screen shows these records. Read them with %s.", reads))
	}

	return faults
}

func (b *toolbox) cardTable(r *web.Request, part schema.ScreenTable) resolvedPart {
	resolved, asked := b.askedTable(r, part)
	if len(resolved.faults) == 0 {
		resolved.faults = represented(asked.of, listRecords)
	}
	if len(resolved.faults) > 0 {
		return resolved
	}
	if resolved.view.ListURL != nil {
		resolved.view.ListURL = new(originOfURL(b.panel.rootURL(r)) + *resolved.view.ListURL)
	}
	size := cardRows
	if part.PerPage != nil {
		size = *part.PerPage
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		data, err := asked.still(r, part.Columns, size, func(model reflect.Type) (bool, error) { return b.names(r, bind.Input{Related: model}) })
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		return schema.ScreenPartData{Table: &schema.ScreenTableData{Table: data}}, nil
	}

	return resolved
}

// still is the first size records of the list, in the columns named or else every one that a card draws, on a page that
// asks the server nothing more. The caller reads the records of a model that reads reports.
func (a askedTable) still(r *web.Request, names []string, size int, reads func(model reflect.Type) (bool, error)) (schema.TableWidgetData, error) {
	r = a.of.within(r)
	res := a.list.resource
	if err := res.authorizeViewAny(r); err != nil {
		return schema.TableWidgetData{}, err
	}
	declared, err := res.declaredFor(r)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	columns := declared.Table.Columns
	if names != nil {
		columns = keepColumns(columns, names)
	}
	declared = cardResource(declared, columns)
	listing, summaries, err := res.records.widgetRecords(r, res, nil, a.read, size)
	if err != nil {
		return schema.TableWidgetData{}, err
	}
	data, err := a.of.panel.drawnTable(r, res, declared, a.read, listing, summaries, bind.TableDefaults{WithoutPagination: true})
	if err != nil {
		return data, err
	}
	count, err := a.count(r, data.Records)
	if err != nil {
		return data, err
	}
	// A function of the host's, such as a cell's tooltip or a record's URL, may read a column that is kept out.
	whole := a.of.exposure().KeptOut == nil
	chosen := map[string]bool{}
	related, err := res.cellRelationships(r)
	if err != nil {
		return data, err
	}
	for name, column := range related {
		if column.Relationship == nil {
			continue
		}
		if chosen[name], err = reads(column.Relationship.Model); err != nil {
			return data, err
		}
	}
	titled := res.resolved.titleColumn
	if res.titleFunc != nil {
		titled = ""
	}
	rows, err := cardRecords(recordRows(data.Records), res.resolved.routeKey, titled, declared.Table.Columns, chosen, whole)
	if err != nil {
		return data, err
	}
	if !whole {
		data.RecordIconNodes = nil
		if res.resolved.list.RecordURL != nil {
			data.RecordURLs = nil
		}
	}
	data.Can = schema.RecordAbilities{}
	data.Records = cardPage(rows, count, size)

	return data, nil
}

// count is how many records match, as list-records answers it, nil for a store that doesn't say.
func (a askedTable) count(r *web.Request, page schema.Records) (*int64, error) {
	if a.list.resource.isStored() {
		if page.Paginator == nil {
			return nil, nil
		}
		return &page.Paginator.Total, nil
	}
	count, _, err := a.list.resource.countMatching(r, a.read)

	return count, err
}

func cardPage(rows []schema.ResourceRecord, count *int64, size int) schema.Records {
	var from, to *int64
	if len(rows) > 0 {
		from, to = new(int64(1)), new(int64(len(rows)))
	}
	if count == nil {
		return schema.Records{Simple: &schema.SimplePaginator{CurrentPage: 1, Data: rows, From: from, To: to, PerPage: int64(size)}}
	}

	return schema.Records{Paginator: &schema.Paginator{CurrentPage: 1, Data: rows, From: from, To: to, PerPage: int64(size), LastPage: 1, Links: []schema.PaginatorLink{}, Total: *count}}
}

// cardResource is what a card reads of the resource to draw columns, without what asks the server for more.
func cardResource(declared schema.Resource, columns []schema.Column) schema.Resource {
	table := declared.Table
	still := schema.Table{
		Columns: []schema.Column{}, ColumnsLayout: table.ColumnsLayout, ColumnGroups: table.ColumnGroups, ColumnBorders: table.ColumnBorders,
		ContentGrid: table.ContentGrid, Density: table.Density, Striped: table.Striped, Locales: table.Locales,
		WithoutStackedOnMobile: table.WithoutStackedOnMobile, WithoutPagination: new(true),
		DefaultPaginationPageOption: cardRows, PaginationPageOptions: []int64{}, MaxSelectableRecords: table.MaxSelectableRecords,
		Filters: []schema.Filter{}, FiltersFormColumns: table.FiltersFormColumns, FiltersLayout: table.FiltersLayout,
		HeaderActions: []schema.ActionItem{}, RecordActions: []schema.ActionItem{}, ToolbarActions: []schema.ActionItem{},
	}
	for _, column := range columns {
		if !slices.Contains(cardColumns, column.Component) {
			continue
		}
		props := maps.Clone(column.Props)
		props["sortable"] = jsontext.Value("false")
		still.Columns = append(still.Columns, schema.Column{Component: column.Component, Props: props})
	}

	return schema.Resource{
		Slug: declared.Slug, ModelLabel: declared.ModelLabel, PluralModelLabel: declared.PluralModelLabel, NavigationLabel: declared.NavigationLabel,
		RecordRouteKeyName: declared.RecordRouteKeyName, RecordTitleAttribute: declared.RecordTitleAttribute, V: declared.V,
		Form: schema.Form{Columns: grid.Columns(1), Components: []schema.Component{}}, Table: unsearched(still),
	}
}

// cardRecords are rows with the values of columns alone, and what a function of the host's gives them when whole. The
// cells of the columns in chosen have the titles of the records that they choose without that too.
// titled is the column that a row's $title comes from, or "" for a title of the resource's own.
func cardRecords(rows []schema.ResourceRecord, routeKey, titled string, columns []schema.Column, chosen map[string]bool, whole bool) ([]schema.ResourceRecord, error) {
	markup := map[string]bool{}
	for _, column := range columns {
		name, isHTML, err := namedProps(column.Props)
		if err != nil {
			return nil, err
		}
		markup[name] = isHTML
	}
	kept := func(name string) bool { _, ok := markup[name]; return ok }
	cards := make([]schema.ResourceRecord, len(rows))
	for i, row := range rows {
		cards[i] = schema.ResourceRecord{}
		for name, value := range row {
			var err error
			switch {
			case name == routeKey:
				cards[i][name] = value
			case kept(name):
				cards[i][name], err = shortOf(value, markup[name])
			case name == schema.RecordTitle && (whole || kept(titled)):
				cards[i][name], err = shortOf(value, false)
			case name == schema.RecordColor && whole:
				cards[i][name] = value
			case strings.HasPrefix(name, "$") && name != schema.RecordTitle && name != schema.RecordColor && name != schema.LayoutColor && (whole || name == schema.RecordLocales):
				cards[i][name], err = membersOf(value, kept)
			case name == schema.CellStates:
				var named jsontext.Value
				if named, err = titlesOf(value, func(name string) bool { return kept(name) && chosen[name] }); named != nil {
					cards[i][name] = named
				}
			}
			if err != nil {
				return nil, err
			}
		}
	}

	return cards, nil
}

// membersOf is value, an object by the names of columns or of entries, with those that kept keeps.
func membersOf(value jsontext.Value, kept func(name string) bool) (jsontext.Value, error) {
	var members map[string]jsontext.Value
	if err := json.Unmarshal(value, &members); err != nil {
		return nil, err
	}
	maps.DeleteFunc(members, func(name string, _ jsontext.Value) bool { return !kept(name) })

	return json.Marshal(members, json.Deterministic(true))
}

// titlesOf is value, the states of cells by column, with the labels of those that kept keeps, nil without one.
func titlesOf(value jsontext.Value, kept func(name string) bool) (jsontext.Value, error) {
	var cells map[string]schema.CellState
	if err := json.Unmarshal(value, &cells); err != nil {
		return nil, err
	}
	titles := map[string]schema.CellState{}
	for name, cell := range cells {
		if cell.Label != nil && kept(name) {
			titles[name] = schema.CellState{Label: cell.Label}
		}
	}
	if len(titles) == 0 {
		return nil, nil
	}

	return json.Marshal(titles, json.Deterministic(true))
}

func namedProps(props map[string]jsontext.Value) (name string, isHTML bool, err error) {
	if err := json.Unmarshal(props["name"], &name); err != nil {
		return "", false, err
	}

	return name, string(props["html"]) == "true", nil
}

func (b *toolbox) cardRecord(r *web.Request, part schema.ScreenRecord) resolvedPart {
	resolved, e, read := b.askedRecord(r, part)
	if len(resolved.faults) == 0 {
		resolved.faults = represented(e, getRecord)
	}
	if len(resolved.faults) > 0 {
		return resolved
	}
	if location, err := e.pageOf(e.within(r), read.record); err != nil {
		resolved.faults.Add("key", partFault(r, err))
		return resolved
	} else if location != nil {
		resolved.page = *location
	}
	resolved.data = func(r *web.Request) (schema.ScreenPartData, error) {
		view, err := e.cardView(r, read, func(input bind.Input) (bool, error) { return b.names(r, input) })
		if err != nil {
			return schema.ScreenPartData{}, err
		}
		return schema.ScreenPartData{Record: &schema.ScreenRecordData{Record: view}}, nil
	}

	return resolved
}

// names reports whether the caller reads the records that input chooses, by whose titles a card shows them, and nothing of
// theirs is kept out. A polymorphic choice has none.
func (b *toolbox) names(r *web.Request, input bind.Input) (bool, error) {
	if input.Related == nil {
		return input.Morph == nil, nil
	}
	related, ok := b.panel.resourceOf(input.Related)
	if !ok || !slices.Contains(b.panel.reachable(r), related) {
		return false, nil
	}
	if opened := related.exposure(b.panel, bind.InterfaceAI); opened.KeptOut != nil || opened.Represent != nil {
		return false, nil
	}

	return b.can(r, related, bind.OperationRead, "")
}

// cardView is the record that read holds as its infolist shows it, or its form where it has none, without what the card
// has no code for and the entries that the program doesn't read.
func (e exposed) cardView(r *web.Request, read exposedRecord, names func(input bind.Input) (bool, error)) (schema.RecordView, error) {
	view := schema.RecordView{Record: schema.ResourceRecord{}, EntryURLs: map[string]string{}}
	var peek schema.RecordPeek
	var err error
	if e.resource.resolved.entries.infolist != nil {
		peek, err = e.cardEntries(e.within(r), read)
	} else {
		peek, err = e.cardFields(read, names)
	}
	if err != nil {
		return view, err
	}
	key, err := json.Marshal(read.key)
	if err != nil {
		return view, err
	}
	title, err := e.title(r, read.record)
	if err != nil {
		return view, err
	}
	if view.Record[schema.RecordTitle], err = json.Marshal(title); err != nil {
		return view, err
	}
	whole := e.exposure().KeptOut == nil
	maps.Copy(view.Record, peek.States.Values)
	if whole {
		view.EntryURLs = peek.States.URLs
	} else {
		maps.DeleteFunc(view.Record, func(name string, _ jsontext.Value) bool {
			return strings.HasPrefix(name, "$") && name != schema.RecordTitle && name != schema.RecordLocales
		})
	}
	view.Record[read.shown.RecordRouteKeyName] = key
	view.Resource = cardResource(read.shown, nil)
	view.Resource.Infolist = &peek.Infolist
	view.Resource.IconNodes = icons.Merge(peek.States.IconNodes, icons.Of(peek.Infolist))

	return view, nil
}

func cardGrid() schema.Responsive[int] {
	return schema.Responsive[int]{Default: new(1), At: map[schema.ContainerSize]int{"md": 2}}
}

func (e exposed) cardEntries(r *web.Request, read exposedRecord) (schema.RecordPeek, error) {
	entries := map[string]schema.Component{}
	if err := collectEntries(read.shown.Infolist.Components, entries); err != nil {
		return schema.RecordPeek{}, err
	}
	var names []string
	markup := map[string]bool{}
	for _, entry := range e.resource.resolved.entries.infolist.Entries {
		component, shown := entries[entry.Name]
		if _, reads := read.attributes[entry.Name]; !shown || !reads || !e.tells(component) {
			continue
		}
		names = append(names, entry.Name)
		// Whatever other entries show the column.
		markup[entry.Name] = markup[entry.Name] || entry.RendersHTML && !entry.IsHiddenOn(schema.OperationView)
	}
	peek := schema.RecordPeek{Infolist: schema.Infolist{Components: []schema.Component{}}, States: schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}}}
	if len(names) > 0 {
		var err error
		if peek, err = e.resource.peekAt(r, read.record, names); err != nil {
			return peek, err
		}
	}
	peek.Infolist.Columns, peek.Infolist.Locales = cardGrid(), read.shown.Infolist.Locales
	var err error
	peek.States.Values, err = cardValues(peek.States.Values, read.attributes, markup)

	return peek, err
}

// cardValues is states, what the entries of a card show, cut to what it shows, with the record's own values. The HTML of
// a column, whose names markup holds, is what its entry renders of it.
func cardValues(states map[string]jsontext.Value, own schema.ResourceRecord, markup map[string]bool) (map[string]jsontext.Value, error) {
	values := make(map[string]jsontext.Value, len(states))
	for name, value := range states {
		if held, ok := own[name]; ok && !markup[name] {
			value = held
		}
		var err error
		if values[name], err = shortOf(value, markup[name]); err != nil {
			return nil, err
		}
	}

	return values, nil
}

// tells reports whether a card draws component, an entry, and those of its items, which name columns of their own.
func (e exposed) tells(component schema.Component) bool {
	if !slices.Contains(cardEntries, component.Component) {
		return false
	}
	if component.Component != "RepeatableEntry" {
		return true
	}
	items := map[string]schema.Component{}
	var children []schema.Component
	for _, prop := range []string{"schema", "children"} {
		if value, ok := component.Props[prop]; ok && json.Unmarshal(value, &children) == nil {
			if err := collectEntries(children, items); err != nil {
				return false
			}
		}
	}

	return e.exposure().KeptOut == nil && !slices.ContainsFunc(slices.Collect(maps.Values(items)), func(item schema.Component) bool { return !e.tells(item) })
}

// cardFields is the form of a record without an infolist, each value as get-record answers it, or the label of a choice.
func (e exposed) cardFields(read exposedRecord, names func(input bind.Input) (bool, error)) (schema.RecordPeek, error) {
	peek := schema.RecordPeek{
		Infolist: schema.Infolist{Columns: cardGrid(), Components: []schema.Component{}},
		States:   schema.EntryStates{Values: map[string]jsontext.Value{}, URLs: map[string]string{}},
	}
	fields := map[string]schema.Component{}
	if err := collectEntries(read.shown.Form.Components, fields); err != nil {
		return peek, err
	}
	offered, err := labelsIn(read.shown.Form.Components, "options")
	if err != nil {
		return peek, err
	}
	for _, input := range bind.On(e.resource.resolved.inputs, schema.OperationView) {
		name := input.Field.Column
		field, shown := fields[name]
		value, reads := read.attributes[name]
		if !shown || !reads {
			continue
		}
		if named, err := names(input); err != nil {
			return peek, err
		} else if !named {
			continue
		}
		if value, err = offered.chosen(name, value, read.labels[name]); err != nil {
			return peek, err
		}
		component, drawn, err := entryOfField(field, value)
		if err != nil {
			return peek, err
		}
		if !drawn {
			continue
		}
		if field.Component == "RichEditor" && value.Kind() == '"' {
			var written string
			if err := json.Unmarshal(value, &written); err != nil {
				return peek, err
			}
			if value, err = json.Marshal(plainText(written)); err != nil {
				return peek, err
			}
		}
		if peek.States.Values[name], err = shortOf(value, false); err != nil {
			return peek, err
		}
		peek.Infolist.Components = append(peek.Infolist.Components, component)
	}

	return peek, nil
}

// chosen is value, one that the field name holds, as the labels of its options, or as it is without one.
func (l valueLabels) chosen(name string, value jsontext.Value, found schema.OptionLabel) (jsontext.Value, error) {
	if found.Label != "" {
		return json.Marshal(found.Label)
	}
	known := maps.Clone(l[name])
	if known == nil {
		known = map[string]string{}
	}
	for _, option := range found.Options {
		known[option.Value] = option.Label
	}
	var held any
	if len(known) == 0 || json.Unmarshal(value, &held) != nil {
		return value, nil
	}
	list, isList := held.([]any)
	if !isList {
		if label, ok := known[versionText(held)]; ok && held != nil {
			return json.Marshal(label)
		}
		return value, nil
	}
	for i, one := range list {
		if label, ok := known[versionText(one)]; ok {
			list[i] = label
		}
	}

	return json.Marshal(list)
}

// entryOfField is the entry that draws value, a field's. An object, or a list of them, has none.
func entryOfField(field schema.Component, value jsontext.Value) (schema.Component, bool, error) {
	var props struct {
		Name        string  `json:"name"`
		Label       string  `json:"label"`
		WithoutTime bool    `json:"withoutTime"`
		Timezone    *string `json:"timezone"`
	}
	encoded, err := json.Marshal(field.Props)
	if err != nil {
		return schema.Component{}, false, err
	}
	if err := json.Unmarshal(encoded, &props); err != nil {
		return schema.Component{}, false, err
	}
	base := schema.EntryBase{Name: props.Name, Label: props.Label}
	var format schema.TextFormat
	switch value.Kind() {
	case 't', 'f':
		component, err := schema.ComponentOf(schema.BuiltinComponent{IconEntry: &schema.IconEntry{EntryBase: base, Boolean: new(true)}})
		return component, true, err
	case '{':
		return schema.Component{}, false, nil
	case '[':
		var items []jsontext.Value
		if err := json.Unmarshal(value, &items); err != nil {
			return schema.Component{}, false, err
		}
		if slices.ContainsFunc(items, func(item jsontext.Value) bool { return item.Kind() == '{' || item.Kind() == '[' || item.Kind() == 'n' }) {
			return schema.Component{}, false, nil
		}
		format.Badge = new(true)
	default:
		if field.Component == "DateTimePicker" {
			format.Format, format.Timezone = schema.DateFormatDateTime, props.Timezone
			if props.WithoutTime {
				// A day is the one that the moment behind it has in UTC, as its picker shows it.
				format.Format, format.Timezone = schema.DateFormatDate, new("UTC")
			}
		}
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{TextEntry: &schema.TextEntry{EntryBase: base, TextFormat: format}})

	return component, true, err
}

// shortOf is value with each text cut to what a card shows. HTML loads nothing there, and one too long to cut is its text.
func shortOf(value jsontext.Value, isHTML bool) (jsontext.Value, error) {
	return withTexts(value, func(text string) (any, bool) {
		if !isHTML {
			cut := cardText(text)
			return cut, cut != text
		}
		still := image.ReplaceAllLiteralString(text, "")
		if utf8.RuneCountInString(still) > longestCardText {
			still = html.EscapeString(cardText(plainText(still)))
		}
		return still, still != text
	})
}

// A renderer's own HTML escapes the > of an attribute.
var image = regexp.MustCompile(`(?i)<img\b[^>]*>`)

func cardText(text string) string {
	runes := 0
	for at := range text {
		if runes == longestCardText {
			return strings.TrimRight(text[:at], " ") + "…"
		}
		runes++
	}

	return text
}

// plainText is the text of markup, on one line.
func plainText(markup string) string {
	var text strings.Builder
	tokens := html.NewTokenizer(strings.NewReader(markup))
	for {
		switch tokens.Next() {
		case html.ErrorToken:
			return strings.Join(strings.Fields(text.String()), " ")
		case html.TextToken:
			text.Write(tokens.Text())
		default:
			text.WriteByte(' ')
		}
	}
}
