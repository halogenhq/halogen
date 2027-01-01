package imports

import (
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
)

// Column is a column that an import writes, which the dialog maps to a
// column of the file.
type Column struct {
	site callsite.Site
	ptr  any
	// Of the records that the relationship at ptr links, or nil.
	titles      *bind.RelatedColumns
	label       i18n.Label
	required    bool
	cast        func(text string) string
	castOptions func(text string, options any) string
	// The type of the options that castOptions reads.
	castInput   reflect.Type
	separator   *string
	ignoreBlank bool
	guesses     []string
	sensitive   bool
	fallback    *string
	example     *string
}

// NewColumn returns a column that writes field, a pointer to the probe's
// field of a column that the form writes, through the form's field. A list
// field reads a cell's items separated by commas, unless Separator says
// otherwise. field may also be the probe's field of a plugin's related field,
// which no column holds, whose value reads the cell itself through
// form.RelatedImporter.
//
// A pointer into the record of a belongs-to relationship, as in
// imports.NewColumn(&p.Category.Name), writes the key of the related record
// that holds a cell's text in that column. The import's column is named after
// the relationship's foreign key, category_id, which a field of the form
// writes.
func NewColumn[V any](field *V) *Column {
	return &Column{site: callsite.Here(), ptr: field}
}

// NewBelongsToManyColumn returns a column that links the records of the
// belongs-to-many relationship of relation, a pointer to the probe's field of
// it, whose column that title returns holds the cell's texts:
//
//	imports.NewBelongsToManyColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name })
//
// Commas separate the texts, unless Separator says otherwise. The form has a
// field of the relationship, such as form.NewBelongsToManySelect, which checks
// and links the records. A record that the import updates keeps no other link,
// and a blank cell leaves it none, unless the column has IgnoreBlankState.
func NewBelongsToManyColumn[R, V any](relation *[]R, title func(record *R) *V) *Column {
	return &Column{site: callsite.Here(), ptr: relation, titles: new(bind.RelatedBy(title))}
}

// Label sets the column's label, which the dialog matches the file's headers
// with, rather than its form field's.
func (c *Column) Label[T i18n.Words](label T) *Column {
	c.label = i18n.LabelOf(label)

	return c
}

// RequiredMapping needs a column of the file for the column.
func (c *Column) RequiredMapping() *Column {
	c.required = true

	return c
}

// CastFunc reads each cell through cast before the form's field takes it,
// as a date written day first.
func (c *Column) CastFunc(cast func(text string) string) *Column {
	c.cast = cast
	c.castInput, c.castOptions = nil, nil

	return c
}

// CastOptionsFunc reads each cell through cast, as CastFunc does, with the
// options that the user chose in the import's dialog, which its Options ask
// for, such as the order that a partner writes its dates in.
func (c *Column) CastOptionsFunc[I any](cast func(text string, options I) string) *Column {
	c.castInput = reflect.TypeFor[I]()
	c.castOptions = func(text string, options any) string { return cast(text, options.(I)) }
	c.cast = nil

	return c
}

// Separator splits a list's cell at separator, rather than at commas. An item
// that holds the separator goes in quotes.
func (c *Column) Separator(separator string) *Column {
	c.separator = &separator

	return c
}

// IgnoreBlankState keeps the record's value when a row's cell is blank,
// rather than writing none.
func (c *Column) IgnoreBlankState() *Column {
	c.ignoreBlank = true

	return c
}

// Guess maps the column to a file's column whose header is one of headers,
// ignoring case, beside its label and its name.
func (c *Column) Guess(headers ...string) *Column {
	c.guesses = append(c.guesses, headers...)

	return c
}

// Sensitive leaves the column out of the file of the rows that failed.
func (c *Column) Sensitive() *Column {
	c.sensitive = true

	return c
}

// Fallback relates the record whose title is title when no record's title
// is a row's cell.
func (c *Column) Fallback(title string) *Column {
	c.fallback = &title

	return c
}

// Example sets the value that the example CSV file shows for the column.
func (c *Column) Example(example string) *Column {
	c.example = &example

	return c
}

func (c *Column) bind(probe *bind.Probe) (bind.ImportColumn, error) {
	column := bind.ImportColumn{
		Label:       c.label,
		Required:    c.required,
		Guesses:     c.guesses,
		Example:     c.example,
		Cast:        c.cast,
		CastOptions: c.castOptions,
		Separator:   c.separator,
		IgnoreBlank: c.ignoreBlank,
		Sensitive:   c.sensitive,
		Fallback:    c.fallback,
	}
	if c.titles != nil {
		return c.linked(probe, column)
	}
	related, titled, err := probe.Related(c.ptr)
	if err != nil {
		return column, fmt.Errorf("an import column: %w", err)
	}
	if related == nil {
		field, err := probe.Resolve(c.ptr)
		if err != nil {
			// The resource's form says whether a plugin's related value, which no column holds, reads the cell.
			plugged, unrelated := probe.ResolveRelated(c.ptr)
			if unrelated != nil {
				return column, fmt.Errorf("an import column: %w", err)
			}
			field = plugged
		}
		if c.fallback != nil {
			return column, fmt.Errorf("the import column %s has a fallback, which only a relationship's column takes", field.Column)
		}
		if field.Extra {
			return column, fmt.Errorf("the import column %s is a field of the form's extra input, which no file holds: fill it with FillOnCreateFunc", field.Column)
		}
		column.Name, column.Type = field.Column, field.Type
		return column, nil
	}
	relation, err := probe.Relation(related)
	if err != nil {
		return column, fmt.Errorf("an import column: %w", err)
	}
	if relation.Kind != "belongs_to" {
		return column, fmt.Errorf("the import's %s column relates records through a %s: import a belongs_to relationship, whose key the record holds", relation.Name, relation.Kind)
	}
	title, err := bind.ColumnOf(relation.Related, titled)
	if err != nil {
		return column, fmt.Errorf("the import's %s column: %w", relation.Name, err)
	}
	key := relation.OwnerKey
	column.Name = relation.ForeignKey
	column.Related = &bind.RelatedTitle{Model: relation.Related, Table: bind.TableOf(relation.Related), Key: key, Title: title.Column}

	return column, nil
}

// SplitList returns the items of cell, which stand between separators, without
// the blank ones. An item that holds the separator goes in quotes, as an export
// writes it. A [form.RelatedImporter] of a list reads its cell with it.
func SplitList(cell, separator string) []string {
	return bind.SplitList(cell, separator)
}

func (c *Column) linked(probe *bind.Probe, column bind.ImportColumn) (bind.ImportColumn, error) {
	relation, err := probe.Relation(c.ptr)
	if err != nil {
		return column, fmt.Errorf("an import column: %w", err)
	}
	if relation.Kind != "belongs_to_many" {
		return column, fmt.Errorf("the import's %s column relates records through a %s: NewBelongsToManyColumn takes a belongs_to_many", relation.Name, relation.Kind)
	}
	if err := c.titles.Check(relation.Related); err != nil {
		return column, fmt.Errorf("the import's %s column: %w", relation.Name, err)
	}
	title, err := bind.ColumnOf(relation.Related, c.titles.Name())
	if err != nil {
		return column, fmt.Errorf("the import's %s column: %w", relation.Name, err)
	}
	key, err := bind.KeyColumn(relation.Related)
	if err != nil {
		return column, fmt.Errorf("the import's %s column: %w", relation.Name, err)
	}
	column.Name = relation.Name
	column.Related = &bind.RelatedTitle{Model: relation.Related, Table: bind.TableOf(relation.Related), Key: key, Title: title.Column, Several: true}

	return column, nil
}
