// Package export writes a resource's list to a file: the columns that its
// table shows the user, and the columns that the export adds, as a CSV file
// that streams to the browser, or past the export's row cap, one that a
// queue writes and the user downloads from a notification.
//
//	resource.Export(func(p *models.Post) *export.Exporter {
//		return export.New(
//			export.NewColumn(&p.CanonicalURL).Label("Original URL"),
//			export.NewColumn(&p.Category.Name).Label("Category"),
//		)
//	})
package export

import (
	"context"
	"errors"
	"fmt"
	"io"
	"iter"
	"reflect"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/dialogoptions"
	"halogenhq.dev/halogen/internal/rows"
)

// MaxRows is how many records an export streams at most, unless it sets
// its own: a list that matches more runs over a queue.
const MaxRows = 50_000

// Timeout is how long a streamed export may read records for, unless it
// sets its own.
const Timeout = 5 * time.Minute

// Format is a kind of file that an export writes. CSV is the one that
// Halogen ships.
type Format interface {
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
	Write(w io.Writer, headers []string, protected []bool, rows iter.Seq2[[]Cell, error]) error
}

// Cell is a cell of a row that a Format writes.
type Cell = struct {
	// Text is the cell's text, as the table shows it.
	Text string
	// IsNumber is whether Text is the text of a number, which a workbook
	// keeps as one.
	IsNumber bool
}

// Exporter is a resource's export: the columns that it adds to its table's,
// or changes, and the files that it writes.
type Exporter struct {
	exportBinding

	columns    []*Column
	formats    []Format
	maxRows    int
	timeout    time.Duration
	queued     bool
	unselected bool
	disk       string
	options    func() (*bind.DialogOptions, error)
}

// New returns an export of the columns that the table shows the user and
// columns, which add to them or change the table's column of their name,
// as a CSV file.
func New(columns ...*Column) *Exporter {
	e := &Exporter{columns: columns, formats: []Format{CSV{}}, maxRows: MaxRows, timeout: Timeout}
	e.exportBinding = bind.Placed(e.bindExport)

	return e
}

// Its own name keeps the binding's type out of the documentation.
type exportBinding = bind.ExportBinding

// Formats sets the kinds of file that the dialog offers, the first chosen
// until the user picks another.
func (e *Exporter) Formats(formats ...Format) *Exporter {
	e.formats = formats

	return e
}

// MaxRows sets how many records the export streams at most: a list that
// matches more runs over a queue.
func (e *Exporter) MaxRows(rows int) *Exporter {
	e.maxRows = rows

	return e
}

// Timeout sets how long a streamed export may read records for.
func (e *Exporter) Timeout(timeout time.Duration) *Exporter {
	e.timeout = timeout

	return e
}

// Queued runs every export over a queue, whose file the user downloads from
// a notification.
func (e *Exporter) Queued() *Exporter {
	e.queued = true

	return e
}

// WithoutDefaultSelection starts the dialog with no column checked.
func (e *Exporter) WithoutDefaultSelection() *Exporter {
	e.unselected = true

	return e
}

// FileDisk keeps a queued export's file on the disk named disk, rather than
// the panel's files disk.
func (e *Exporter) FileDisk(disk string) *Exporter {
	e.disk = disk

	return e
}

// Options asks the user for options in the export's dialog, under the columns
// and the kinds of file: build returns their fields over in, a probe of the
// input I, as an action's modal takes them. A column's StateOptionsFunc and
// FormatOptionsFunc read what the user chose:
//
//	export.New(
//		export.NewColumn(&p.Email).StateOptionsFunc(func(_ context.Context, reader *models.Subscriber, options ReportOptions) any {
//			return reader.Address(options.Masked)
//		}),
//	).Options(func(in *ReportOptions) []form.Component {
//		return []form.Component{form.NewToggle(&in.Masked).Label("Mask the addresses")}
//	})
//
// The fields upload no file.
func (e *Exporter) Options[I any](build func(in *I) []form.Component) *Exporter {
	e.options = func() (*bind.DialogOptions, error) { return dialogoptions.Bind("export", "Export", build) }

	return e
}

func (e *Exporter) bindExport(probe *bind.Probe) (bind.Exporter, error) {
	bound := bind.Exporter{
		MaxRows:    e.maxRows,
		Timeout:    e.timeout,
		Queued:     e.queued,
		Unselected: e.unselected,
		Disk:       e.disk,
	}
	var problems []error
	if len(e.formats) == 0 {
		problems = append(problems, errors.New("the export offers no kind of file: give it one with Formats, such as export.CSV{}"))
	}
	if e.maxRows < 1 {
		problems = append(problems, fmt.Errorf("the export's row cap is %d: give MaxRows one row or more", e.maxRows))
	}
	ids := map[string]bool{}
	for _, format := range e.formats {
		if ids[format.ID()] {
			problems = append(problems, fmt.Errorf("the export offers the %s kind of file twice: list each once", format.ID()))
		}
		ids[format.ID()] = true
		bound.Formats = append(bound.Formats, format)
	}
	if e.options != nil {
		var err error
		if bound.Options, err = e.options(); err != nil {
			problems = append(problems, err)
		}
	}
	names := map[string]bool{}
	for _, column := range e.columns {
		own, err := column.bind(probe, &bound)
		if err != nil {
			problems = append(problems, column.site.At(err))
			continue
		}
		for _, input := range []reflect.Type{column.stateInput, column.formatInput} {
			if input != nil && (bound.Options != nil || e.options == nil) {
				problems = append(problems, column.site.At(bound.Options.Problem("the export's "+own.Name+" column", input)))
			}
		}
		if names[own.Name] {
			problems = append(problems, column.site.At(fmt.Errorf("the export has two %s columns: keep one", own.Name)))
			continue
		}
		names[own.Name] = true
	}

	return bound, errors.Join(problems...)
}

type columnKind int

const (
	kindField columnKind = iota
	kindRelated
	kindCount
	kindSum
	kindAvg
	kindMax
	kindMin
)

// Column is a column of an export's file: one that the table doesn't show,
// or one of the table's that the file writes otherwise.
type Column struct {
	site      callsite.Site
	ptr       any
	kind      columnKind
	related   string
	relatedBy bind.RelatedColumns
	label     i18n.Label
	model     reflect.Type
	state     func(ctx context.Context, record any) any
	format    func(ctx context.Context, value any) string
	// The types of the options that the two below read.
	stateInput, formatInput reflect.Type
	stateOptions            func(ctx context.Context, record, options any) any
	formatOptions           func(ctx context.Context, value, options any) string

	prefix      i18n.Label
	suffix      i18n.Label
	limit       int
	separator   *string
	unprotected bool
}

// NewColumn returns a column that writes field, a pointer to the probe's
// field of a column, or changes how the file writes the table's column of
// it. field may point into the record of a relationship to one, as in
// export.NewColumn(&o.Customer.Email), which names the column after both,
// customer__email.
func NewColumn[V any](field *V) *Column {
	return &Column{site: callsite.Here(), ptr: field}
}

// NewRelationshipColumn returns a column that writes column of the records
// that relation, a pointer to the probe's field of a relationship to
// several, relates to each record: a list of them, separated by ", " unless
// Separator says otherwise. It is named after the relationship and the
// column, tags__name.
func NewRelationshipColumn[R, V any](relation *[]R, column func(record *R) *V) *Column {
	return ofRelated(kindRelated, relation, bind.RelatedBy(column))
}

func ofRelated(kind columnKind, relation any, column bind.RelatedColumns) *Column {
	return &Column{site: callsite.Here(), ptr: relation, kind: kind, related: column.Name(), relatedBy: column}
}

// NewCountColumn returns a column that writes how many records relation
// relates to each record, which the model holds in its field tagged
// model:"count", as a table's count column reads it.
func NewCountColumn[V any](relation *V) *Column {
	return &Column{site: callsite.Here(), ptr: relation, kind: kindCount}
}

// NewSumColumn returns a column that writes the sum of column of the
// records that relation relates to each record, which the model holds in
// its field tagged model:"sum=relation.column".
func NewSumColumn[T, R, V any](relation *T, column func(record *R) *V) *Column {
	return ofRelated(kindSum, relation, bind.RelatedBy(column))
}

// NewAvgColumn returns a column that writes the average of column of the
// records that relation relates to each record, which the model holds in
// its field tagged model:"avg=relation.column".
func NewAvgColumn[T, R, V any](relation *T, column func(record *R) *V) *Column {
	return ofRelated(kindAvg, relation, bind.RelatedBy(column))
}

// NewMaxColumn returns a column that writes the largest value of column of
// the records that relation relates to each record, which the model holds in
// its field tagged model:"max=relation.column".
func NewMaxColumn[T, R, V any](relation *T, column func(record *R) *V) *Column {
	return ofRelated(kindMax, relation, bind.RelatedBy(column))
}

// NewMinColumn returns a column that writes the smallest value of column of
// the records that relation relates to each record, which the model holds in
// its field tagged model:"min=relation.column".
func NewMinColumn[T, R, V any](relation *T, column func(record *R) *V) *Column {
	return ofRelated(kindMin, relation, bind.RelatedBy(column))
}

// Label sets the column's header in the dialog and in the file, which reads in
// the locale of the user who exports.
func (c *Column) Label[T i18n.Words](label T) *Column {
	c.label = i18n.LabelOf(label)

	return c
}

// StateFunc writes what state returns for each record, a *M of the
// resource's model, in place of the column's value.
func (c *Column) StateFunc[M any](state func(ctx context.Context, record *M) any) *Column {
	c.model = reflect.TypeFor[M]()
	c.state = func(ctx context.Context, record any) any { return state(ctx, rows.As[M](record)) }
	c.stateInput, c.stateOptions = nil, nil

	return c
}

// StateOptionsFunc writes what state returns for each record, as StateFunc
// does, with the options that the user chose in the export's dialog, which
// its Options ask for.
func (c *Column) StateOptionsFunc[M, I any](state func(ctx context.Context, record *M, options I) any) *Column {
	c.model, c.stateInput = reflect.TypeFor[M](), reflect.TypeFor[I]()
	c.stateOptions = func(ctx context.Context, record, options any) any {
		return state(ctx, rows.As[M](record), options.(I))
	}
	c.state = nil

	return c
}

// FormatFunc writes what format returns for each record's value, decoded
// from its JSON, in place of the text that the table shows.
func (c *Column) FormatFunc(format func(ctx context.Context, value any) string) *Column {
	c.format = format
	c.formatInput, c.formatOptions = nil, nil

	return c
}

// FormatOptionsFunc writes what format returns for each record's value, as
// FormatFunc does, with the options that the user chose in the export's
// dialog, which its Options ask for.
func (c *Column) FormatOptionsFunc[I any](format func(ctx context.Context, value any, options I) string) *Column {
	c.formatInput = reflect.TypeFor[I]()
	c.formatOptions = func(ctx context.Context, value, options any) string { return format(ctx, value, options.(I)) }
	c.format = nil

	return c
}

// Prefix writes prefix, which reads in the export's locale, before each cell
// that has a value.
func (c *Column) Prefix[T i18n.Words](prefix T) *Column {
	c.prefix = i18n.LabelOf(prefix)

	return c
}

// Suffix writes suffix, which reads in the export's locale, after each cell
// that has a value.
func (c *Column) Suffix[T i18n.Words](suffix T) *Column {
	c.suffix = i18n.LabelOf(suffix)

	return c
}

// Limit cuts each cell to its first characters, followed by "...".
func (c *Column) Limit(characters int) *Column {
	c.limit = characters

	return c
}

// Separator writes separator between a list's items, rather than ", ".
func (c *Column) Separator(separator string) *Column {
	c.separator = &separator

	return c
}

// WithoutFormulaInjectionProtection writes the column's cells as they are,
// even one that a spreadsheet would run as a formula, such as "=1+1". Every
// other cell that starts with =, +, -, @, a tab or a carriage return is
// written after a single quote.
func (c *Column) WithoutFormulaInjectionProtection() *Column {
	c.unprotected = true

	return c
}

func (c *Column) bind(probe *bind.Probe, exporter *bind.Exporter) (bind.ExportColumn, error) {
	column := bind.ExportColumn{
		Label:         c.label,
		Unprotected:   c.unprotected,
		State:         c.state,
		Format:        c.format,
		StateOptions:  c.stateOptions,
		FormatOptions: c.formatOptions,
		Prefix:        c.prefix,
		Suffix:        c.suffix,
		Limit:         c.limit,
		Separator:     c.separator,
	}
	if c.model != nil && c.model != probe.Type() {
		return column, fmt.Errorf("an export column's StateFunc reads a *%s, but the export writes %s: write it over *%s", c.model.Name(), probe.Model(), probe.Model())
	}
	if c.kind == kindField {
		related, name, err := probe.Related(c.ptr)
		if err != nil {
			return column, fmt.Errorf("an export column: %w", err)
		}
		if related != nil {
			c.kind, c.ptr, c.related = kindRelated, related, name
		}
	}
	if c.kind == kindField {
		field, err := probe.Resolve(c.ptr)
		if err != nil {
			return column, fmt.Errorf("an export column: %w", err)
		}
		column.Name = field.Column
		exporter.Columns = append(exporter.Columns, column)
		return column, nil
	}
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return column, fmt.Errorf("an export column: %w", err)
	}
	if err := c.relatedBy.Check(relation.Related); err != nil {
		return column, fmt.Errorf("the export's %s column: %w", relation.Name, err)
	}
	switch c.kind {
	case kindRelated:
		if _, err := bind.ColumnOf(relation.Related, c.related); err != nil {
			return column, fmt.Errorf("the export's %s column: %w", relation.Name, err)
		}
		column.Name, column.Relation, column.Column = relation.Name+"__"+c.related, relation.Name, c.related
		exporter.Relations = append(exporter.Relations, relation.Name)
	case kindCount:
		field, err := probe.Count(relation)
		if err != nil {
			return column, fmt.Errorf("the export's %s column: %w", relation.Name+"_count", err)
		}
		column.Name = field.Column
		exporter.Aggregates = append(exporter.Aggregates, bind.Aggregate{Fn: "count", Relation: relation, Field: field})
	default:
		fn := map[columnKind]string{kindSum: "sum", kindAvg: "avg", kindMax: "max", kindMin: "min"}[c.kind]
		field, err := probe.Aggregate(relation, fn, c.related)
		if err != nil {
			return column, fmt.Errorf("an export column: %w", err)
		}
		column.Name = field.Column
		exporter.Aggregates = append(exporter.Aggregates, bind.Aggregate{Fn: fn, Relation: relation, Field: field, Column: c.related})
	}
	exporter.Columns = append(exporter.Columns, column)

	return column, nil
}
