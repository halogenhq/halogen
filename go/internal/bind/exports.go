package bind

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"io"
	"iter"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"
	"unicode/utf8"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// ExportSeparator is what a cell writes between a list's items unless its
// column sets its own.
const ExportSeparator = ", "

// ExportFormat is a kind of file that an export writes, such as a CSV file.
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

// ExportCell is a cell of an exported row: its text, and whether it is the text
// of a number, which a workbook keeps as one.
type ExportCell struct {
	Text     string
	IsNumber bool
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
}

// ExportColumn is a column that an export adds to its table's, or changes.
type ExportColumn struct {
	Name string
	// Label is the column's header, "" for the table's column's own.
	Label       i18n.Label
	Unprotected bool
	State       func(record any) any
	Format      func(value any) string
	Prefix      string
	Suffix      string
	Limit       int
	Separator   *string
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
}

// Sheet is the columns that an export may write for a user, in order.
type Sheet []SheetColumn

// NewSheet returns the columns of a table that the user sees, as columns
// holds them, but its image columns, which have no text, with the export's
// own columns, each changing the table's column of its name or added after
// them, but those of the withheld columns. Selected says whether the dialog
// starts with the columns checked: a column that the table hides until the
// user shows it starts unchecked either way. The labels read in the locale
// of ctx.
func NewSheet(ctx context.Context, columns []schema.Column, own []ExportColumn, selected bool, withheld []string) Sheet {
	var sheet Sheet
	for _, column := range columns {
		var builtin schema.BuiltinColumn
		encoded, err := json.Marshal(column)
		if err == nil {
			err = json.Unmarshal(encoded, &builtin)
		}
		shown := SheetColumn{Protected: true}
		switch {
		case err == nil && builtin.ImageColumn != nil:
			continue
		case err == nil && builtin.TextColumn != nil:
			shown.Name, shown.Label, shown.text = builtin.TextColumn.Name, builtin.TextColumn.Label, builtin.TextColumn
			shown.Selected = selected && !isTrue(builtin.TextColumn.ToggledHiddenByDefault)
			if numeric := builtin.TextColumn.Numeric; numeric != nil && numeric.Currency != nil {
				shown.Label += " (" + *numeric.Currency + ")"
			}
		default:
			var base schema.ColumnBase
			if json.Unmarshal(encoded, &base) != nil {
				continue
			}
			shown.Name, shown.Label = base.Name, base.Label
			shown.Selected = selected && !isTrue(base.ToggledHiddenByDefault)
		}
		sheet = append(sheet, shown)
	}
	for i := range own {
		column := &own[i]
		at := slices.IndexFunc(sheet, func(shown SheetColumn) bool { return shown.Name == column.Name })
		if at < 0 {
			if slices.Contains(withheld, column.Name) {
				continue
			}
			sheet = append(sheet, SheetColumn{Name: column.Name, Label: Field{Column: column.Name}.Label(), Selected: selected})
			at = len(sheet) - 1
		}
		if label := column.Label.Message(ctx); label != "" {
			sheet[at].Label = label
		}
		sheet[at].Protected, sheet[at].own = !column.Unprotected, column
	}

	return sheet
}

func isTrue(flag *bool) bool { return flag != nil && *flag }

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

// Cells returns the cells of record's row, whose values by column are row,
// with its instants in zone: a number that its column writes as it is stays
// a number, and any other cell is its text.
func (s Sheet) Cells(record any, row map[string]jsontext.Value, zone *time.Location) []ExportCell {
	cells := make([]ExportCell, len(s))
	for i, column := range s {
		value := row[column.Name]
		if column.own != nil && column.own.State != nil {
			if encoded, err := json.Marshal(column.own.State(record)); err == nil {
				value = encoded
			}
		}
		if len(value) == 0 {
			value = jsontext.Value("null")
		}
		text := column.cellText(value, zone)
		cells[i] = ExportCell{Text: text, IsNumber: value.Kind() == '0' && text == string(value)}
	}

	return cells
}

// cellText returns the cell's text of value: as the column's FormatFunc
// gives it, or else as the table shows it, cut to the column's limit,
// between its prefix and suffix.
func (c SheetColumn) cellText(value jsontext.Value, zone *time.Location) string {
	separator := ExportSeparator
	if c.own != nil && c.own.Separator != nil {
		separator = *c.own.Separator
	}
	var text string
	switch {
	case c.own != nil && c.own.Format != nil:
		var decoded any
		_ = json.Unmarshal(value, &decoded)
		text = c.own.Format(decoded)
	case c.text != nil:
		text = textColumnText(c.text, value, zone, separator)
	default:
		text = rawText(value, separator)
	}
	if text == "" || c.own == nil {
		return text
	}
	if c.own.Limit > 0 && utf8.RuneCountInString(text) > c.own.Limit {
		text = string([]rune(text)[:c.own.Limit]) + "..."
	}

	return c.own.Prefix + text + c.own.Suffix
}

// textColumnText returns value as a text column writes it, without what
// only a screen shows: its labels, default, prefix, suffix and decimal
// places, a date in ISO 8601 and an instant in zone, with its offset.
func textColumnText(column *schema.TextColumn, value jsontext.Value, zone *time.Location, separator string) string {
	if value.Kind() == 'n' && len(column.Default) > 0 {
		value = column.Default
	}
	switch value.Kind() {
	case 'n':
		return ""
	case '[':
		var items []jsontext.Value
		_ = json.Unmarshal(value, &items)
		texts := make([]string, len(items))
		for i, item := range items {
			texts[i] = textColumnItem(column, item, zone, separator)
		}
		return strings.Join(texts, separator)
	}

	return textColumnItem(column, value, zone, separator)
}

func textColumnItem(column *schema.TextColumn, value jsontext.Value, zone *time.Location, separator string) string {
	numeric := column.Numeric
	if numeric != nil && numeric.DivideBy != nil && *numeric.DivideBy != 0 {
		if amount, ok := numberOf(value); ok {
			value = jsontext.Value(strconv.FormatFloat(amount/float64(*numeric.DivideBy), 'f', -1, 64))
		}
	}
	text, labelled := "", false
	for _, label := range column.Labels {
		if sameJSON(label.Value, value) {
			text, labelled = label.Label, true
			break
		}
	}
	if !labelled {
		switch {
		case value.Kind() == '0' && numeric != nil && numeric.DecimalPlaces != nil:
			text = fixed(value, *numeric.DecimalPlaces)
		case value.Kind() == '"' && column.Format != "":
			var stamp string
			_ = json.Unmarshal(value, &stamp)
			if at, err := time.Parse(time.RFC3339Nano, stamp); err == nil {
				text = at.In(zone).Format(time.RFC3339Nano)
				break
			}
			text = stamp
		default:
			text = rawText(value, separator)
		}
	}

	return deref(column.Prefix) + text + deref(column.Suffix)
}

func deref(text *string) string {
	if text == nil {
		return ""
	}

	return *text
}

// rawText returns value as text: a string as it is, a list's items
// separated by separator, and anything else as JSON.
func rawText(value jsontext.Value, separator string) string {
	switch value.Kind() {
	case 'n':
		return ""
	case '"':
		var text string
		_ = json.Unmarshal(value, &text)
		return text
	case '[':
		var items []jsontext.Value
		_ = json.Unmarshal(value, &items)
		texts := make([]string, len(items))
		for i, item := range items {
			texts[i] = rawText(item, separator)
		}
		return strings.Join(texts, separator)
	}
	compact := bytes.Clone(value)
	if err := (*jsontext.Value)(&compact).Compact(); err != nil {
		return string(value)
	}

	return string(compact)
}

// numberOf returns value's amount: a number's, or a numeric string's.
func numberOf(value jsontext.Value) (float64, bool) {
	text := string(value)
	if value.Kind() == '"' {
		_ = json.Unmarshal(value, &text)
	} else if value.Kind() != '0' {
		return 0, false
	}
	amount, err := strconv.ParseFloat(text, 64)

	return amount, err == nil
}

// fixed returns number with places digits after the decimal point, without
// a locale's separators, so that a spreadsheet reads it as a number. A whole
// number keeps every digit.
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

// sameJSON reports whether a and b hold the same JSON value.
func sameJSON(a, b jsontext.Value) bool {
	var left, right any
	if json.Unmarshal(a, &left) != nil || json.Unmarshal(b, &right) != nil {
		return false
	}

	return reflect.DeepEqual(left, right)
}

// RelatedValues returns, of attributes, a record's JSON with its loaded
// relationships, the values of column of the records that relation relates
// to it: a list for a relationship to many, and null when it relates none.
func RelatedValues(attributes map[string]jsontext.Value, relation, column string) jsontext.Value {
	related, ok := attributes[relation]
	if !ok {
		return jsontext.Value("null")
	}
	switch related.Kind() {
	case '{':
		var record map[string]jsontext.Value
		if json.Unmarshal(related, &record) == nil && record[column] != nil {
			return record[column]
		}
	case '[':
		var records []map[string]jsontext.Value
		if json.Unmarshal(related, &records) != nil {
			break
		}
		values := make([]jsontext.Value, 0, len(records))
		for _, record := range records {
			if value, ok := record[column]; ok {
				values = append(values, value)
			}
		}
		if encoded, err := json.Marshal(values); err == nil {
			return encoded
		}
	}

	return jsontext.Value("null")
}
