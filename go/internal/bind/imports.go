package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"slices"
	"strings"
	"time"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// Importer is a resource's import once its columns are resolved.
type Importer struct {
	Columns   []ImportColumn
	MaxRows   int
	ChunkSize int
	MaxBytes  int64
	// MaxUnpackedBytes is how many bytes a workbook's files may unpack to.
	MaxUnpackedBytes int64
	HeaderOffset     int
	// CSVEncoding is the encoding of a CSV file that isn't UTF-8 or UTF-16, or
	// "" for Windows-1252.
	CSVEncoding string
	// Resolve is the column whose value finds the record that a row
	// updates, or "" for an import that creates every row.
	Resolve    string
	UpdateOnly bool
	// Fill is the values that a row writes to columns when it creates a
	// record, by column.
	Fill map[string]any
	// FillOptions is such values as they read the options that the user
	// chose, which With gives them.
	FillOptions map[string]func(options any) any
	// Options are those that the dialog asks for, or nil.
	Options *DialogOptions
	Disk    string
	// Read reads a file into its rows, the header's first, past the
	// import's header offset and without its blank rows, or refuses it
	// with an *ImportRefusal. A workbook takes the panel's reader, and is
	// unreadable without one.
	Read func(data []byte, workbooks WorkbookReader) ([][]string, error)
}

// ImportLimits are what a file that an import reads holds at most: its
// rows, a row's cells and a cell's bytes, and the bytes that a workbook's
// files unpack to.
type ImportLimits struct {
	Rows, Columns, CellBytes int
	Unpacked                 int64
}

// WorkbookReader reads the first sheet of an Excel workbook into its rows of
// text, without its blank rows, or refuses it with an *ImportRefusal at the
// first of limits that it breaks. Package imports/xlsx supplies one.
type WorkbookReader interface {
	ReadWorkbook(data []byte, limits ImportLimits) ([][]string, error)
}

// With returns the import that reads options, the input that its dialog
// asked for.
func (i *Importer) With(options any) *Importer {
	with := *i
	with.Columns = slices.Clone(i.Columns)
	for at, column := range with.Columns {
		if cast := column.CastOptions; cast != nil {
			with.Columns[at].Cast = func(text string) string { return cast(text, options) }
		}
	}
	with.Fill = maps.Clone(i.Fill)
	for column, value := range i.FillOptions {
		with.Fill[column] = value(options)
	}

	return &with
}

// ImportColumn is a column that an import writes.
type ImportColumn struct {
	Name     string
	Label    i18n.Label
	Required bool
	Guesses  []string
	Example  *string
	Cast     func(text string) string
	// CastOptions is Cast with the options that the user chose, which With
	// gives it.
	CastOptions func(text string, options any) string
	Separator   *string
	IgnoreBlank bool
	Sensitive   bool
	Fallback    *string
	// Type is the type of the model's field that the column writes.
	Type reflect.Type
	// Related finds, of a relationship's column, the key of the related
	// record whose title the cell holds.
	Related *RelatedTitle
	// Translatable is whether the column writes a translatable field, whose
	// file has a column for each content locale, as InLocales gives them.
	Translatable bool
	// Field and Locale are, of a translatable column in one content locale,
	// the field's column and the locale whose value the cell holds.
	Field  string
	Locale *schema.ContentLocale
}

// InLocales returns the import with each translatable column as a column for
// each of locales, the panel's content locales: named after the field and the
// locale, as summary_vi, labelled with the locale, and required in the first
// alone, which the field requires.
func (i *Importer) InLocales(locales []schema.ContentLocale) *Importer {
	if !slices.ContainsFunc(i.Columns, func(column ImportColumn) bool { return column.Translatable }) {
		return i
	}
	in := *i
	in.Columns = nil
	for _, column := range i.Columns {
		if !column.Translatable {
			in.Columns = append(in.Columns, column)
			continue
		}
		for at, locale := range locales {
			shown := column
			shown.Name, shown.Field, shown.Locale = column.Name+"_"+locale.Code, column.Name, &locale
			shown.Required, shown.Guesses = column.Required && at == 0, nil
			if at > 0 {
				shown.Example = nil
			}
			in.Columns = append(in.Columns, shown)
		}
	}

	return &in
}

// RelatedTitle is the related model of a relationship's import column: its
// table, its key's column and the column of its records' titles.
type RelatedTitle struct {
	Model             reflect.Type
	Table, Key, Title string
	// Several is whether the cell holds the titles of several records, which
	// the column links.
	Several bool
}

// ImportRefusal is why an import refuses a file: unreadable, too_large,
// too_large_unpacked, empty, too_many_rows, too_many_columns or
// cell_too_long, with the row of a cell too long.
type ImportRefusal struct {
	Reason string
	Row    int
}

func (r *ImportRefusal) Error() string { return "halogen: the import refuses the file: " + r.Reason }

// Labels returns the labels of the import's columns in the locale of ctx.
func (i *Importer) Labels(ctx context.Context) []string {
	labels := make([]string, len(i.Columns))
	for at, column := range i.Columns {
		labels[at] = column.Message(ctx)
	}

	return labels
}

// Message returns the column's label in the locale of ctx, followed by its
// content locale's.
func (c ImportColumn) Message(ctx context.Context) string {
	if c.Locale != nil {
		return c.Label.Message(ctx) + " (" + c.Locale.Label + ")"
	}

	return c.Label.Message(ctx)
}

// Schema returns the import as its dialog offers it under labels, its
// columns' as Labels returns them.
func (i *Importer) Schema(labels []string) schema.Importer {
	importer := schema.Importer{Columns: make([]schema.ImportColumn, 0, len(i.Columns)), MaxRows: int64(i.MaxRows)}
	for at, column := range i.Columns {
		shown := schema.ImportColumn{Name: column.Name, Label: labels[at], Example: column.Example, Guesses: column.Guesses}
		if column.Required {
			shown.RequiredMapping = new(true)
		}
		importer.Columns = append(importer.Columns, shown)
	}
	if i.CSVEncoding != "" {
		importer.CSVEncoding = &i.CSVEncoding
	}
	if i.HeaderOffset > 0 {
		importer.HeaderOffset = new(int64(i.HeaderOffset))
	}

	return importer
}

// Unmapped is a column that keeps an import from starting: a required one
// that reads none of the file's columns, or one whose header, Repeated, the
// file has twice.
type Unmapped struct {
	ImportColumn
	Repeated string
}

// Map returns the position in header of the file's column that each column
// of the import reads, by name: the header that mapping names for it,
// exactly once trimmed, none when mapping names it null or blank, and else
// the first whose text is the column's name, one of its guesses or its
// label in the locale of ctx, ignoring case. It returns the columns that
// keep the import from starting too.
func (i *Importer) Map(ctx context.Context, header []string, mapping map[string]*string) (map[string]int, []Unmapped) {
	positions := map[string]int{}
	var unmapped []Unmapped
	isTwice := func(title string) bool {
		found := 0
		for _, cell := range header {
			if strings.TrimSpace(cell) == title {
				found++
			}
		}
		return found > 1
	}
	for _, column := range i.Columns {
		at := -1
		if chosen, ok := mapping[column.Name]; ok {
			if chosen != nil && strings.TrimSpace(*chosen) != "" {
				at = slices.IndexFunc(header, func(cell string) bool { return strings.TrimSpace(cell) == strings.TrimSpace(*chosen) })
			}
		} else {
			names := append([]string{column.Name, column.Message(ctx)}, column.Guesses...)
			at = slices.IndexFunc(header, func(cell string) bool {
				return slices.ContainsFunc(names, func(name string) bool { return strings.EqualFold(strings.TrimSpace(cell), name) })
			})
		}
		switch {
		case at >= 0 && isTwice(strings.TrimSpace(header[at])):
			unmapped = append(unmapped, Unmapped{ImportColumn: column, Repeated: strings.TrimSpace(header[at])})
		case at >= 0:
			positions[column.Name] = at
		case column.Required:
			unmapped = append(unmapped, Unmapped{ImportColumn: column})
		}
	}

	return positions, unmapped
}

// Value returns what the column writes of text, a cell of the file: the
// cast text, trimmed, as CellText reads it in field, the column's in the
// form, and zone, and as the JSON of the field's type, a list's items split by
// its separator, a content locale's text as it is, and null for a blank cell,
// or no titles for one of several records.
// It reports false for a blank cell of a column that ignores blanks, and fails
// with a *CellRefusal.
func (c ImportColumn) Value(text string, field schema.Component, zone *time.Location) (jsontext.Value, bool, error) {
	if c.Cast != nil {
		text = c.Cast(text)
	}
	text = strings.TrimSpace(text)
	if c.Related != nil && c.Related.Several {
		encoded, _ := json.Marshal(SplitList(text, c.separator()))
		return encoded, text != "" || !c.IgnoreBlank, nil
	}
	if text == "" {
		return jsontext.Value("null"), !c.IgnoreBlank, nil
	}
	if c.Related != nil || c.Locale != nil {
		encoded, _ := json.Marshal(text)
		return encoded, true, nil
	}
	column := heldType(c.Type)
	// A key-value field's pairs are one JSON value, in their order too.
	if isList(column) && field.Component != "KeyValue" {
		items := []jsontext.Value{}
		for _, item := range SplitList(text, c.separator()) {
			read, err := CellText(field, item, zone)
			if err != nil {
				return nil, false, err
			}
			items = append(items, TextJSON(column.Elem(), read))
		}
		encoded, _ := json.Marshal(items)
		return encoded, true, nil
	}
	read, err := CellText(field, text, zone)
	if column != nil && column.Kind() == reflect.Bool {
		read = booleanText(read)
	}

	return TextJSON(column, read), true, err
}

func (c ImportColumn) separator() string {
	if c.Separator != nil {
		return *c.Separator
	}

	return ","
}

func heldType(column reflect.Type) reflect.Type {
	for column != nil && column.Kind() == reflect.Pointer {
		column = column.Elem()
	}
	// Laravel Go's db.JSON holds its value in V.
	if column != nil && column.Kind() == reflect.Struct && column.PkgPath() == "go.laravel.com/db" && strings.HasPrefix(column.Name(), "JSON[") {
		if value, ok := column.FieldByName("V"); ok {
			return value.Type
		}
	}

	return column
}

func isList(column reflect.Type) bool {
	return column != nil && column.Kind() == reflect.Slice && column.Elem().Kind() != reflect.Uint8
}

// TextJSON returns the JSON of text, a file's cell or a query string's value,
// for a field of type t: as it is when it reads as a t, such as a number, and
// else as a string. A text field takes it as a string whatever it reads as,
// and no field takes the word null for a missing value.
func TextJSON(t reflect.Type, text string) jsontext.Value {
	for t != nil && t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if t != nil && t.Kind() != reflect.String && text != "null" && json.Unmarshal([]byte(text), reflect.New(t).Interface()) == nil {
		return jsontext.Value(text)
	}
	quoted, _ := json.Marshal(text)

	return quoted
}
