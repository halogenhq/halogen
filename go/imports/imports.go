// Package imports reads a CSV file into a resource's records, or the first
// sheet of an Excel workbook in a panel whose WorkbookImports takes package
// imports/xlsx's reader: each row creates a record, or updates the one that
// its ResolveRecord column finds, through the resource's form, its policy,
// its validation and its hooks, in chunks on a queue. The dialog maps the
// file's columns to the import's.
//
//	resource.Import(func(p *models.Subscriber) *imports.Importer {
//		return imports.New(
//			imports.NewColumn(&p.Email).RequiredMapping().Guess("E-mail"),
//			imports.NewColumn(&p.FirstName).RequiredMapping(),
//		).ResolveRecord(&p.Email)
//	})
package imports

import (
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"golang.org/x/text/encoding"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/dialogoptions"
	"halogenhq.dev/halogen/internal/importrun"
)

// MaxRows is how many rows a file holds at most, unless the import sets its
// own.
const MaxRows = 10_000

// IsRun reports whether the workflow run whose labels are attributes, as
// workflow.Runs and workflow.Find return them, is a panel's import. Its
// retry is the import's "Try again", which checks whose import it is and
// that its files are kept, so a plugin that lists the application's runs
// offers neither a retry nor a cancel of one.
func IsRun(attributes map[string]string) bool {
	return importrun.Is(attributes)
}

// chunkSize is how many rows each queued job of an import writes, unless
// the import sets its own.
const chunkSize = 100

// maxBytes is how large a file the import reads, unless it sets its own.
const maxBytes = 20 << 20

// maxUnpackedRatio is how many times its MaxBytes a workbook's files may
// unpack to.
const maxUnpackedRatio = 10

// maxColumns is how many cells a row of a file holds at most.
const maxColumns = 200

// maxCellBytes is how many bytes a cell of a file holds at most.
const maxCellBytes = 32 << 10

// Importer is a resource's import: the columns that it writes, and how it
// reads a file.
type Importer struct {
	importBinding

	columns      []*Column
	maxRows      int
	maxBytes     int64
	headerOffset int
	csvEncoding  string
	chunkSize    int
	resolve      any
	updateOnly   bool
	fills        []fill
	disk         string
	options      func() (*bind.DialogOptions, error)
}

type fill struct {
	field any
	value any
	// Of a value that reads the options, in place of value.
	ofOptions func(options any) any
	input     reflect.Type
}

// New returns an import that writes columns, in the dialog's order.
func New(columns ...*Column) *Importer {
	i := &Importer{columns: columns, maxRows: MaxRows, maxBytes: maxBytes, chunkSize: chunkSize}
	i.importBinding = bind.Placed(i.bindImport)

	return i
}

// Its own name keeps the binding's type out of the documentation.
type importBinding = bind.ImportBinding

// MaxRows sets how many rows a file holds at most.
func (i *Importer) MaxRows(rows int) *Importer {
	i.maxRows = rows

	return i
}

// MaxBytes sets how large a file the import reads.
func (i *Importer) MaxBytes(bytes int64) *Importer {
	i.maxBytes = bytes

	return i
}

// HeaderOffset skips the rows above the header, such as a sheet's title.
// Blank rows count for nothing.
func (i *Importer) HeaderOffset(rows int) *Importer {
	i.headerOffset = rows

	return i
}

// CSVEncoding sets the encoding of a CSV file that isn't UTF-8 or UTF-16, by
// its name in the WHATWG Encoding Standard, as "windows-1258". By default, such
// a file is in Windows-1252, as Excel saves one on a Western European Windows.
func (i *Importer) CSVEncoding(name string) *Importer {
	i.csvEncoding = strings.ToLower(name)

	return i
}

// ChunkSize sets how many rows each queued job writes.
func (i *Importer) ChunkSize(rows int) *Importer {
	i.chunkSize = rows

	return i
}

// ResolveRecord updates the record whose field, a pointer to the probe's
// field of a column that the import writes, holds a row's value, as the
// form's field writes it, rather than creating one.
func (i *Importer) ResolveRecord[V any](field *V) *Importer {
	i.resolve = field

	return i
}

// UpdateOnly writes only the rows that ResolveRecord finds a record for, and
// counts the others as failed.
func (i *Importer) UpdateOnly() *Importer {
	i.updateOnly = true

	return i
}

// FillOnCreate writes value to field, a pointer to the probe's field of a
// column, when a row creates a record, as "import" to a subscriber's
// source.
func (i *Importer) FillOnCreate[V any](field *V, value V) *Importer {
	i.fills = append(i.fills, fill{field: field, value: value})

	return i
}

// FillOnCreateFunc writes what value returns for the options that the user
// chose in the import's dialog to field when a row creates a record, as
// FillOnCreate does. field may point into the form's extra input too, which
// a resource's ImportWithExtra hands its function.
func (i *Importer) FillOnCreateFunc[V, I any](field *V, value func(options I) V) *Importer {
	i.fills = append(i.fills, fill{
		field:     field,
		ofOptions: func(options any) any { return value(options.(I)) },
		input:     reflect.TypeFor[I](),
	})

	return i
}

// Options asks the user for options in the import's dialog, under the file's
// columns: build returns their fields over in, a probe of the input I, as an
// action's modal takes them. FillOnCreateFunc and a column's CastOptionsFunc
// read what the user chose:
//
//	imports.New(imports.NewColumn(&s.Email).RequiredMapping()).
//		Options(func(in *SignUpOptions) []form.Component {
//			return []form.Component{form.NewTextInput(&in.Meetup).Required()}
//		}).
//		FillOnCreateFunc(&s.Source, func(options SignUpOptions) string { return options.Meetup })
//
// The fields upload no file.
func (i *Importer) Options[I any](build func(in *I) []form.Component) *Importer {
	i.options = func() (*bind.DialogOptions, error) { return dialogoptions.Bind("import", "Import", build) }

	return i
}

// FileDisk keeps the file and its failed rows on the disk named disk,
// rather than the panel's files disk.
func (i *Importer) FileDisk(disk string) *Importer {
	i.disk = disk

	return i
}

func (i *Importer) bindImport(probe *bind.Probe) (bind.Importer, error) {
	bound := bind.Importer{
		MaxRows:          i.maxRows,
		ChunkSize:        i.chunkSize,
		MaxBytes:         i.maxBytes,
		MaxUnpackedBytes: unpackedLimit(i.maxBytes),
		HeaderOffset:     i.headerOffset,
		CSVEncoding:      i.csvEncoding,
		UpdateOnly:       i.updateOnly,
		Fill:             map[string]any{},
		FillOptions:      map[string]func(options any) any{},
		Disk:             i.disk,
	}
	var problems []error
	var legacy encoding.Encoding
	if i.csvEncoding != "" {
		var ok bool
		if legacy, ok = legacyEncoding(i.csvEncoding); !ok {
			problems = append(problems, fmt.Errorf("the import reads CSV files in %q, which is no legacy encoding of the WHATWG Encoding Standard: give CSVEncoding a name such as \"windows-1250\" or \"shift_jis\"", i.csvEncoding))
		}
	}
	bound.Read = func(data []byte, workbooks bind.WorkbookReader) ([][]string, error) {
		limits := bind.ImportLimits{Rows: bound.HeaderOffset + 1 + bound.MaxRows, Columns: maxColumns, CellBytes: maxCellBytes, Unpacked: bound.MaxUnpackedBytes}

		return read(data, legacy, bound.HeaderOffset, limits, bound.MaxBytes, workbooks)
	}
	if len(i.columns) == 0 {
		problems = append(problems, errors.New("the import has no columns: give them to imports.New"))
	}
	if i.maxRows < 1 || i.chunkSize < 1 {
		problems = append(problems, fmt.Errorf("the import holds %d rows in chunks of %d: give MaxRows and ChunkSize one row or more", i.maxRows, i.chunkSize))
	}
	if i.options != nil {
		var err error
		if bound.Options, err = i.options(); err != nil {
			problems = append(problems, err)
		}
	}
	reads := func(site callsite.Site, part string, input reflect.Type) {
		if input != nil && (bound.Options != nil || i.options == nil) {
			problems = append(problems, site.At(bound.Options.Problem(part, input)))
		}
	}
	for _, column := range i.columns {
		own, err := column.bind(probe)
		if err != nil {
			problems = append(problems, column.site.At(err))
			continue
		}
		reads(column.site, "the import's "+own.Name+" column", column.castInput)
		if slices.ContainsFunc(bound.Columns, func(other bind.ImportColumn) bool { return other.Name == own.Name }) {
			problems = append(problems, column.site.At(fmt.Errorf("the import has two %s columns: keep one", own.Name)))
			continue
		}
		bound.Columns = append(bound.Columns, own)
	}
	if i.resolve != nil {
		field, err := probe.Resolve(i.resolve)
		switch {
		case err != nil:
			problems = append(problems, fmt.Errorf("the import's ResolveRecord: %w", err))
		case !slices.ContainsFunc(bound.Columns, func(column bind.ImportColumn) bool { return column.Name == field.Column }):
			problems = append(problems, fmt.Errorf("the import resolves records by %s, which it doesn't import: add an imports.NewColumn for it", field.Column))
		default:
			bound.Resolve = field.Column
		}
	} else if i.updateOnly {
		problems = append(problems, errors.New("the import only updates records, which it finds by ResolveRecord: add it"))
	}
	for _, fill := range i.fills {
		field, err := probe.Resolve(fill.field)
		if err != nil {
			problems = append(problems, fmt.Errorf("the import's FillOnCreate: %w", err))
			continue
		}
		if fill.ofOptions != nil {
			reads(callsite.Site{}, "the import's fill of "+field.Column, fill.input)
			bound.FillOptions[field.Column] = fill.ofOptions
			continue
		}
		bound.Fill[field.Column] = fill.value
	}

	return bound, errors.Join(problems...)
}
