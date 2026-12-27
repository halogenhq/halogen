package table

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// CustomColumn is a column whose cells a component of the host's asset
// module draws, registered under its component's name, with the host's own
// props, which the component's <name>.schema.json describes and
// halogentest.AssertCustomProps checks. Each cell receives the record's
// value of the column, or of the related value that the column loads, as it
// encodes to JSON.
type CustomColumn struct {
	column[*CustomColumn]

	component     string
	hostProps     any
	hostPropsFunc func(ctx context.Context) (any, error)
	tooltip       string
	description   any
	cells         cells
}

// NewCustomColumn returns a column of field's column, a pointer to a field
// of the probe, whose cells the component registered as component draws:
//
//	table.NewCustomColumn(&p.Location, "LocationColumn").Props(LocationProps{Zoom: 15})
func NewCustomColumn[V any](field *V, component string) *CustomColumn {
	c := &CustomColumn{component: component}
	c.column = newColumn(c, field)

	return c
}

// NewComputedCustomColumn returns a column named name of what state computes
// from each record for the request on ctx, whose cells the component
// registered as component draws. The list sorts by the columns that
// SortableBy names and searches through those that SearchableBy names:
//
//	table.NewComputedCustomColumn("place", "MapPreview", func(_ context.Context, v *models.Venue) place { return placeOf(v) })
func NewComputedCustomColumn[M, V any](name, component string, state func(ctx context.Context, record *M) V) *CustomColumn {
	c := &CustomColumn{component: component}
	c.column = newColumn(c, nil)
	c.kind, c.name, c.model, c.computed = kindComputed, name, reflect.TypeFor[M](), reflect.TypeFor[V]()
	c.state = func(ctx context.Context, record any) any { return state(ctx, rows.As[M](record)) }

	return c
}

// NewRelatedCustomColumn returns a column of what value, a plugin's
// form.RelatedValue, loads for the records of a page, under name, whose
// cells the component registered as component draws, such as a media
// collection's thumbnails or a type of tags that the plugin keeps in rows of
// its own:
//
//	table.NewRelatedCustomColumn[models.Meetup, []string]("photos", "MediaThumbnails", photos)
//
// The column is lazy, as [NewRelatedTextColumn]'s is: the cell shows a
// placeholder until the table shows and asks for its page's values, which
// one Load reads. A relation manager's and a table widget's rows, which
// carry their lazy values with them, show none. Sortable or Searchable on
// it keeps the panel from booting. The column loads the values itself, so
// give it the field's VisibleFor.
func NewRelatedCustomColumn[M, V any](name, component string, value RelatedLoader[M, V]) *CustomColumn {
	c := &CustomColumn{component: component}
	c.column = newColumn(c, nil)
	c.kind, c.name, c.model, c.computed = kindComputed, name, reflect.TypeFor[M](), reflect.TypeFor[V]()
	c.state = func(context.Context, any) any { return nil }
	c.load = loadRelated(value)

	return c
}

// Props sets the host's own props, which the component receives as they
// encode to JSON, each time the panel builds a request's schema: an
// i18n.Label in them encodes as its message in the request's locale, with
// its :name placeholders for the component to fill.
func (c *CustomColumn) Props(props any) *CustomColumn {
	c.hostProps = props

	return c
}

// PropsFunc computes the host's own props for the request on ctx, in place of
// Props, such as from what [halogenhq.dev/halogen.PluginOf] gives. Its error
// fails the request.
func (c *CustomColumn) PropsFunc(props func(ctx context.Context) (any, error)) *CustomColumn {
	c.hostPropsFunc = props

	return c
}

// Tooltip shows tooltip on hover or focus of each cell, around the component.
func (c *CustomColumn) Tooltip[T i18n.Words](tooltip T) *CustomColumn {
	var key *i18n.Label
	c.tooltip, key = messages.WordsOf(tooltip)
	c.texts.set("tooltip", key)

	return c
}

// TooltipFunc sets each record's tooltip to what tooltip returns for it, or
// none for "", in place of Tooltip's. The list runs it on the server, for
// each row.
func (c *CustomColumn) TooltipFunc[M any](tooltip func(ctx context.Context, record *M) string) *CustomColumn {
	c.cells.over(reflect.TypeFor[M](), "TooltipFunc")
	c.cells.tooltip = func(ctx context.Context, record any) string { return tooltip(ctx, rows.As[M](record)) }

	return c
}

// Description shows the value of the column of field, a pointer to another
// field of the probe, below the component, smaller and muted.
func (c *CustomColumn) Description[V any](field *V) *CustomColumn {
	c.description = field

	return c
}

// DescriptionFunc shows the text that description returns for each record
// below the component, or none for "", in place of Description's column.
// The list runs it on the server, for each row.
func (c *CustomColumn) DescriptionFunc[M any](description func(ctx context.Context, record *M) string) *CustomColumn {
	c.cells.over(reflect.TypeFor[M](), "DescriptionFunc")
	c.cells.description = func(ctx context.Context, record any) string { return description(ctx, rows.As[M](record)) }

	return c
}

// SortableBy lets a computed column's header sort the table by it, which
// orders the records by the model's columns of fields, pointers to fields
// of the probe, in turn.
func (c *CustomColumn) SortableBy(fields ...any) *CustomColumn {
	c.sortableBy(fields)

	return c
}

// SearchableBy makes the table's search look in a computed column through
// the model's columns of fields, pointers to fields of the probe, that it
// is computed from.
func (c *CustomColumn) SearchableBy(fields ...any) *CustomColumn {
	c.searchableBy(fields)

	return c
}

// SearchableIndividually gives the column a search of its own under its
// header, ?search_columns[name]=, beside the table's search. It makes the
// column searchable.
func (c *CustomColumn) SearchableIndividually() *CustomColumn {
	c.searchable, c.individually = true, true

	return c
}

// WithoutGlobalSearch leaves the column out of the table's search, which a
// column searched on its own may not need.
func (c *CustomColumn) WithoutGlobalSearch() *CustomColumn {
	c.withoutGlobalSearch = true

	return c
}

// WithoutSearchFolding searches the column for its exact text, telling case
// and accents apart, as for paths and codes. A column that isn't text keeps
// the panel from booting.
func (c *CustomColumn) WithoutSearchFolding() *CustomColumn {
	c.exact = true

	return c
}

func (c *CustomColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	encoded, requestProps, err := messages.Props(c.hostProps, c.hostPropsFunc)
	if err != nil {
		return bound{}, fmt.Errorf("the %s column's props: %w", shown.field.Column, err)
	}
	custom := &schema.CustomColumn{ColumnBase: base, Component: c.component, Custom: "column", Props: encoded}
	if c.tooltip != "" {
		custom.Tooltip = new(c.tooltip)
	}
	if c.load != nil {
		custom.Lazy = new(true)
		shown.computed.Lazy = true
	}
	var problems []error
	if c.description != nil {
		description, err := probe.Resolve(c.description)
		if err != nil {
			problems = append(problems, fmt.Errorf("the %s column's description: %w", shown.field.Column, err))
		} else {
			custom.Description = new(description.Column)
		}
	}
	cell, err := c.cells.state(probe, shown.field.Column)
	problems = append(problems, err)

	return bound{base: &custom.ColumnBase, label: c.shownLabel(), source: shown, custom: custom, hostProps: requestProps, cell: cell}, errors.Join(problems...)
}

func (b bound) schema() (schema.Column, error) {
	if b.custom == nil {
		return schema.ColumnOf(b.builtin)
	}
	var column schema.Column
	encoded, err := json.Marshal(b.custom)
	if err != nil {
		return column, err
	}

	return column, json.Unmarshal(encoded, &column)
}
