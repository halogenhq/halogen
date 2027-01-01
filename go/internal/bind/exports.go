package bind

import (
	"bytes"
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io"
	"iter"
	"math"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/codes"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// ExportSeparator is what a cell writes between a list's items unless its
// column sets its own.
const ExportSeparator = ", "

// ExportFormat is an export.Format.
type ExportFormat interface {
	// ID is the format's ID on the wire, in kebab case, such as csv.
	ID() string
	// Label is the format's name in the dialog, or "" for csv and xlsx,
	// which the renderer names.
	Label() string
	// Extension is the file's extension, without its dot.
	Extension() string
	// ContentType is the file's media type.
	ContentType() string
	// IsStreamed reports whether the file streams to the browser while the
	// request reads the records, rather than being written by a queue.
	IsStreamed() bool
	// Write writes the file of the columns whose headers are headers, each
	// kept from running as a formula when protected says so, and of rows.
	Write(w io.Writer, headers []string, protected []bool, rows iter.Seq2[[]ExportCell, error]) error
}

// ExportCell is an export.Cell, the same type, so that a row crosses as it is.
type ExportCell = struct {
	Text     string
	IsNumber bool
}

// WriteCells writes a row's cells as a JSON array of their texts, a number's as the number.
func WriteCells(to *jsontext.Encoder, cells []ExportCell) error {
	if err := to.WriteToken(jsontext.BeginArray); err != nil {
		return err
	}
	for _, cell := range cells {
		var err error
		if cell.IsNumber {
			err = to.WriteValue(jsontext.Value(cell.Text))
		} else {
			err = to.WriteToken(jsontext.String(cell.Text))
		}
		if err != nil {
			return err
		}
	}

	return to.WriteToken(jsontext.EndArray)
}

// ReadCells reads the next row of columns cells that WriteCells wrote, and
// io.EOF after the last.
func ReadCells(from *jsontext.Decoder, columns int) ([]ExportCell, error) {
	if _, err := from.ReadToken(); err != nil {
		return nil, err
	}
	cells := make([]ExportCell, 0, columns)
	for from.PeekKind() != ']' {
		cell, err := from.ReadToken()
		if err != nil {
			return nil, err
		}
		cells = append(cells, ExportCell{Text: cell.String(), IsNumber: cell.Kind() == '0'})
	}
	_, err := from.ReadToken()

	return cells, err
}

// Exporter is a resource's export once its columns are resolved.
type Exporter struct {
	Columns    []ExportColumn
	Formats    []ExportFormat
	MaxRows    int
	Timeout    time.Duration
	Queued     bool
	Unselected bool
	Disk       string
	// Relations are the relationships whose records the export's own
	// columns read, which it loads.
	Relations []string
	// Aggregates are the calculations requested by the export.
	Aggregates []Aggregate
	// Options are those that the dialog asks for, or nil.
	Options *DialogOptions
}

// With returns the export whose columns read options, the input that its
// dialog asked for.
func (e *Exporter) With(options any) *Exporter {
	with := *e
	with.Columns = slices.Clone(e.Columns)
	for i, column := range with.Columns {
		if state := column.StateOptions; state != nil {
			with.Columns[i].State = func(ctx context.Context, record any) any { return state(ctx, record, options) }
		}
		if format := column.FormatOptions; format != nil {
			with.Columns[i].Format = func(ctx context.Context, value any) string { return format(ctx, value, options) }
		}
	}

	return &with
}

// ExportColumn is a column that an export adds to its table's, or changes.
type ExportColumn struct {
	Name string
	// Label is the column's header, "" for the table's column's own.
	Label       i18n.Label
	Unprotected bool
	State       func(ctx context.Context, record any) any
	Format      func(ctx context.Context, value any) string
	// StateOptions and FormatOptions are State and Format with the options
	// that the user chose, which With gives them.
	StateOptions  func(ctx context.Context, record, options any) any
	FormatOptions func(ctx context.Context, value, options any) string
	// Prefix and Suffix read in the export's locale.
	Prefix, Suffix i18n.Label
	Limit          int
	Separator      *string
	// Relation and Column are, of a column that writes a relationship's
	// records, the relationship and the column of its records.
	Relation, Column string
}

// Format returns the format whose ID is id, or the first that the export
// offers when id is empty.
func (e *Exporter) Format(id string) (ExportFormat, bool) {
	if id == "" && len(e.Formats) > 0 {
		return e.Formats[0], true
	}
	for _, format := range e.Formats {
		if format.ID() == id {
			return format, true
		}
	}

	return nil, false
}

// CanQueue reports whether the export may run over a queue: it is always
// queued, or offers a format that doesn't stream.
func (e *Exporter) CanQueue() bool {
	return e.Queued || slices.ContainsFunc(e.Formats, func(format ExportFormat) bool { return !format.IsStreamed() })
}

// Schema returns the export as the dialog of a user whose sheet is sheet
// offers it.
func (e *Exporter) Schema(sheet Sheet) schema.Exporter {
	exporter := schema.Exporter{Columns: make([]schema.ExportColumn, 0, len(sheet))}
	for _, column := range sheet {
		shown := schema.ExportColumn{Name: column.Name, Label: column.Label}
		if column.Selected {
			shown.Selected = new(true)
		}
		exporter.Columns = append(exporter.Columns, shown)
	}
	for _, format := range e.Formats {
		exporter.Formats = append(exporter.Formats, schema.ExportFormat(format.ID()))
		if label := format.Label(); label != "" {
			if exporter.FormatLabels == nil {
				exporter.FormatLabels = map[string]string{}
			}
			exporter.FormatLabels[format.ID()] = label
		}
	}

	return exporter
}

// SheetColumn is a column that an export may write for a user.
type SheetColumn struct {
	Name, Label string
	Protected   bool
	Selected    bool
	text        *schema.TextColumn
	own         *ExportColumn
	// A translatable column's in one content locale: the column, and the
	// locale whose value the cells hold.
	column, locale string
}

// InLocales returns the sheet with each of translatable's columns, the
// table's translatable columns, as a column for each of locales, the panel's
// content locales: named after the column and the locale, as summary_vi,
// labelled with the locale, its cells the locale's values.
func (s Sheet) InLocales(translatable []string, locales []schema.ContentLocale) Sheet {
	var sheet Sheet
	for _, column := range s {
		if !slices.Contains(translatable, column.Name) {
			sheet = append(sheet, column)
			continue
		}
		for _, locale := range locales {
			shown := column
			shown.Name, shown.Label = column.Name+"_"+locale.Code, column.Label+" ("+locale.Label+")"
			shown.column, shown.locale = column.Name, locale.Code
			sheet = append(sheet, shown)
		}
	}

	return sheet
}

// Sheet is the columns that an export may write for a user, in order.
type Sheet []SheetColumn

// Labels returns the headers of the export's own columns in the locale of
// ctx: what the export calls each, or else what the panel's
// attribute map calls its column, which a column of the table's name keeps
// the table's header over.
func (e *Exporter) Labels(ctx context.Context) []string {
	labels := make([]string, len(e.Columns))
	for i, column := range e.Columns {
		labels[i] = column.Label.Message(ctx)
		if column.Label.English() == "" {
			labels[i] = i18n.AttributeLabel(column.Name).Message(ctx)
		}
	}

	return labels
}

// Sheet returns the columns of a table that the user sees, as columns holds
// them, but its image and its sparkline columns, which have no text, with the
// export's own columns, each changing the table's column of its name or added after them,
// but those of the withheld columns. The dialog starts with the columns
// checked unless the export is Unselected, but for a column that the table
// hides until the user shows it. Labels are the export's own, as Labels
// returns them.
func (e *Exporter) Sheet(columns []schema.Column, labels, withheld []string) Sheet {
	selected := !e.Unselected
	var sheet Sheet
	for _, column := range columns {
		var builtin schema.BuiltinColumn
		encoded, err := json.Marshal(column)
		if err == nil {
			err = json.Unmarshal(encoded, &builtin)
		}
		shown := SheetColumn{Protected: true}
		switch {
		case err == nil && (builtin.ImageColumn != nil || builtin.SparklineColumn != nil):
			continue
		case err == nil && builtin.TextColumn != nil:
			shown.Name, shown.Label, shown.text = builtin.TextColumn.Name, builtin.TextColumn.Label, builtin.TextColumn
			shown.Selected = selected && !optional.Value(builtin.TextColumn.ToggledHiddenByDefault)
			if numeric := builtin.TextColumn.Numeric; numeric != nil && numeric.Currency != nil {
				shown.Label += " (" + *numeric.Currency + ")"
			}
		default:
			var base schema.ColumnBase
			if json.Unmarshal(encoded, &base) != nil {
				continue
			}
			shown.Name, shown.Label = base.Name, base.Label
			shown.Selected = selected && !optional.Value(base.ToggledHiddenByDefault)
		}
		sheet = append(sheet, shown)
	}
	for i := range e.Columns {
		column := &e.Columns[i]
		at := slices.IndexFunc(sheet, func(shown SheetColumn) bool { return shown.Name == column.Name })
		if at < 0 {
			if slices.Contains(withheld, column.Name) {
				continue
			}
			sheet = append(sheet, SheetColumn{Name: column.Name, Label: cmp.Or(labels[i], Field{Column: column.Name}.Label()), Selected: selected})
			at = len(sheet) - 1
		}
		if column.Label.English() != "" && labels[i] != "" {
			sheet[at].Label = labels[i]
		}
		sheet[at].Protected, sheet[at].own = !column.Unprotected, column
	}

	return sheet
}

// Select returns the sheet of the columns that names choose, in the sheet's
// order, or of those that the dialog starts with checked when names is nil.
// It fails with the first name that is no column of the sheet, or with ""
// when the choice holds no column at all.
func (s Sheet) Select(names []string) (Sheet, string, bool) {
	var chosen Sheet
	for _, name := range names {
		if !slices.ContainsFunc(s, func(column SheetColumn) bool { return column.Name == name }) {
			return nil, name, false
		}
	}
	for _, column := range s {
		if (names == nil && column.Selected) || (names != nil && slices.Contains(names, column.Name)) {
			chosen = append(chosen, column)
		}
	}

	return chosen, "", len(chosen) > 0
}

// Frozen returns the sheet's columns that names hold, the names of a choice
// that Select resolved before, and false unless the sheet has each of them
// still, and no more of them, in the same order: rows written under that
// choice can't take another choice's header.
func (s Sheet) Frozen(names []string) (Sheet, bool) {
	chosen, _, ok := s.Select(names)

	return chosen, ok && slices.Equal(chosen.Names(), names)
}

// Names returns the names of the sheet's columns, in order.
func (s Sheet) Names() []string {
	names := make([]string, len(s))
	for i, column := range s {
		names[i] = column.Name
	}

	return names
}

// Headers returns the columns' headers, and whether each is kept from
// running as a formula.
func (s Sheet) Headers() ([]string, []bool) {
	headers, protected := make([]string, len(s)), make([]bool, len(s))
	for i, column := range s {
		headers[i], protected[i] = column.Label, column.Protected
	}

	return headers, protected
}

// SheetReader reads the cells that a sheet writes of each record.
type SheetReader struct {
	columns []cellReader
	writer  *wire.Writer
	zone    *time.Location
}

type cellReader struct {
	SheetColumn
	read     func(writer *wire.Writer, record any) (jsontext.Value, error)
	labels   []cellLabel
	currency func(record any) string
}

type cellLabel struct {
	value any
	text  string
}

// Reader returns the reader of the sheet's cells from the records of table,
// each loaded with aggregates, with their instants in zone, for the request
// on ctx. It isn't safe for concurrent use.
func (s Sheet) Reader(ctx context.Context, table *Table, aggregates []Aggregate, zone *time.Location) *SheetReader {
	reader := &SheetReader{columns: make([]cellReader, len(s)), writer: wire.NewNumberWriter(), zone: zone}
	for i, column := range s {
		cells := cellReader{SheetColumn: column, read: column.source(ctx, table, aggregates)}
		if column.text != nil {
			cells.currency = table.Currencies[column.Name]
			for _, label := range column.text.Labels {
				cells.labels = append(cells.labels, cellLabel{decoded(label.Value), label.Label})
			}
		}
		reader.columns[i] = cells
	}

	return reader
}

// Where a column's values come from: a function of the export's or the table's, a relationship, or the record's own
// column.
func (c SheetColumn) source(ctx context.Context, table *Table, aggregates []Aggregate) func(*wire.Writer, any) (jsontext.Value, error) {
	stateOf := func(state func(ctx context.Context, record any) any) func(*wire.Writer, any) (jsontext.Value, error) {
		return func(_ *wire.Writer, record any) (jsontext.Value, error) { return encodedState(state(ctx, record)), nil }
	}
	relatedOf := func(related RelatedColumn) func(*wire.Writer, any) (jsontext.Value, error) {
		return func(writer *wire.Writer, record any) (jsontext.Value, error) {
			return related.read(ctx, writer, record)
		}
	}
	if c.own != nil && c.own.State != nil {
		return stateOf(c.own.State)
	}
	if c.own != nil && c.own.Relation != "" {
		related := RelatedColumn{Relation: c.own.Relation, Column: c.own.Column}
		if relation, err := RelationNamed(table.Model, related.Relation); err == nil {
			related.Translated = translatesColumn(ctx, relation.Related, related.Column)
		}
		return relatedOf(related)
	}
	for _, computed := range table.Computed {
		if computed.Name == c.Name {
			return stateOf(computed.State)
		}
	}
	for _, aggregate := range aggregates {
		if aggregate.Field.Column == c.Name {
			return aggregate.read
		}
	}
	if related, ok := table.Related[c.Name]; ok {
		return relatedOf(related)
	}
	if c.locale != "" {
		translations, _ := TranslationsOf(ctx)
		return func(_ *wire.Writer, record any) (jsontext.Value, error) {
			if translations == nil {
				return nil, nil
			}
			value, _, found, err := translations.GetTranslation(ctx, record, c.column, c.locale, false)
			if err != nil || !found {
				return nil, err
			}

			return json.Marshal(value)
		}
	}

	return func(writer *wire.Writer, record any) (jsontext.Value, error) { return writer.Attribute(record, c.Name) }
}

// Key returns the text of record's value in column.
func (r *SheetReader) Key(record any, column string) (string, error) {
	key, err := r.writer.Attribute(record, column)

	return rawText(key, ""), err
}

// Cells returns the cells of record: a number that its column writes as a
// number, such as one of its decimals, stays one, and any other cell is its
// text.
func (r *SheetReader) Cells(ctx context.Context, record any) ([]ExportCell, error) {
	cells := make([]ExportCell, len(r.columns))
	for i := range r.columns {
		column := &r.columns[i]
		value, err := column.read(r.writer, record)
		if err != nil {
			return nil, err
		}
		if len(value) == 0 {
			value = jsontext.Value("null")
		}
		currency := ""
		if column.currency != nil {
			currency = column.currency(record)
		}
		text := column.cellText(ctx, value, r.zone, currency)
		if value.Kind() == 'n' && column.text != nil {
			value = column.text.Default
		}
		// A decimal's JSON is a string.
		isAmount := value.Kind() == '0' || value.Kind() == '"' && column.text != nil && column.text.Numeric != nil
		number := jsontext.Value(text)
		cells[i] = ExportCell{Text: text, IsNumber: isAmount && number.Kind() == '0' && number.IsValid()}
	}

	return cells, nil
}

func (c *cellReader) cellText(ctx context.Context, value jsontext.Value, zone *time.Location, currency string) string {
	separator := ExportSeparator
	if c.own != nil && c.own.Separator != nil {
		separator = *c.own.Separator
	}
	var text string
	switch {
	case c.own != nil && c.own.Format != nil:
		text = c.own.Format(ctx, decoded(value))
	case c.text != nil:
		text = c.formatted(value, zone, separator, currency)
	default:
		text = rawText(value, separator)
	}
	if text == "" || c.own == nil {
		return text
	}
	if c.own.Limit > 0 && utf8.RuneCountInString(text) > c.own.Limit {
		text = string([]rune(text)[:c.own.Limit]) + "..."
	}

	return c.own.Prefix.Message(ctx) + text + c.own.Suffix.Message(ctx)
}

// A date is in ISO 8601 and an instant in zone, with its offset, without what only a screen shows.
func (c *cellReader) formatted(value jsontext.Value, zone *time.Location, separator, currency string) string {
	if value.Kind() == 'n' && len(c.text.Default) > 0 {
		value = c.text.Default
	}
	switch value.Kind() {
	case 'n':
		return ""
	case '[':
		var items []jsontext.Value
		_ = json.Unmarshal(value, &items)
		if isNested(items) {
			break
		}
		texts := make([]string, len(items))
		for i, item := range items {
			texts[i] = c.item(item, zone, separator, currency)
		}
		return joinList(texts, separator)
	}

	return c.item(value, zone, separator, currency)
}

func (c *cellReader) item(value jsontext.Value, zone *time.Location, separator, currency string) string {
	numeric := c.text.Numeric
	divisor, places := scaleOf(numeric, currency)
	if divisor != 0 {
		if amount, ok := numberOf(value); ok {
			value = jsontext.Value(strconv.FormatFloat(amount/divisor, 'f', -1, 64))
		}
	}
	text, labelled := c.label(value)
	switch {
	case labelled:
	case value.Kind() == '0' && places != nil:
		text = fixed(value, *places)
	default:
		text = rawText(value, separator)
		if value.Kind() == '"' && c.text.Format != "" {
			if at, err := time.Parse(time.RFC3339Nano, text); err == nil {
				text = at.In(zone).Format(time.RFC3339Nano)
			}
		}
	}

	// The header names the one currency of a column, and a cell the record's own.
	if currency != "" && !labelled {
		text += " " + currency
	}

	return optional.Value(c.text.Prefix) + text + optional.Value(c.text.Suffix)
}

// scaleOf returns what divides an amount of currency, the record's own or "" for the format's, and the digits it shows
// with, 0 and nil for none.
func scaleOf(numeric *schema.NumberFormat, currency string) (float64, *int) {
	if numeric == nil {
		return 0, nil
	}
	if currency == "" {
		currency = optional.Value(numeric.Currency)
	}
	if optional.Value(numeric.MinorUnits) && currency != "" {
		digits := codes.MinorUnits(currency)
		return math.Pow10(digits), cmp.Or(numeric.DecimalPlaces, &digits)
	}

	return float64(optional.Value(numeric.DivideBy)), numeric.DecimalPlaces
}

func (c *cellReader) label(value jsontext.Value) (string, bool) {
	if len(c.labels) == 0 {
		return "", false
	}
	labelled := decoded(value)
	for _, label := range c.labels {
		if reflect.DeepEqual(label.value, labelled) {
			return label.text, true
		}
	}

	return "", false
}

func decoded(value jsontext.Value) any {
	var read any
	_ = json.Unmarshal(value, &read)

	return read
}

func rawText(value jsontext.Value, separator string) string {
	switch value.Kind() {
	case 'n':
		return ""
	case '"':
		text, _ := jsontext.AppendUnquote(nil, value)
		return string(text)
	case '[':
		var items []jsontext.Value
		_ = json.Unmarshal(value, &items)
		if isNested(items) {
			return compacted(value)
		}
		texts := make([]string, len(items))
		for i, item := range items {
			texts[i] = rawText(item, separator)
		}
		return joinList(texts, separator)
	case '{':
		return compacted(value)
	}

	return string(value)
}

func compacted(value jsontext.Value) string {
	compact := jsontext.Value(bytes.Clone(value))
	if compact.Compact() != nil {
		return string(value)
	}

	return string(compact)
}

func numberOf(value jsontext.Value) (float64, bool) {
	if kind := value.Kind(); kind != '"' && kind != '0' {
		return 0, false
	}
	amount, err := strconv.ParseFloat(rawText(value, ""), 64)

	return amount, err == nil
}

// No locale's separators, so that a spreadsheet reads it as a number; a whole number keeps every digit.
func fixed(number jsontext.Value, places int) string {
	text := string(number)
	if whole, err := strconv.ParseInt(text, 10, 64); err == nil {
		if places == 0 {
			return strconv.FormatInt(whole, 10)
		}
		return strconv.FormatInt(whole, 10) + "." + strings.Repeat("0", places)
	}
	if amount, err := strconv.ParseFloat(text, 64); err == nil {
		return strconv.FormatFloat(amount, 'f', places, 64)
	}

	return text
}

// SameJSON reports whether a and b are JSON of the same value.
func SameJSON(a, b jsontext.Value) bool {
	var left, right any
	if json.Unmarshal(a, &left) != nil || json.Unmarshal(b, &right) != nil {
		return false
	}

	return reflect.DeepEqual(left, right)
}

// ValueText returns the text of a value, which a record carries as JSON: a
// string's own, and any other's JSON, as a number's.
func ValueText(value jsontext.Value) string {
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text
	}

	return string(value)
}
