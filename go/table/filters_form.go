package table

import (
	"errors"
	"fmt"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

type filtersForm struct {
	columns   *schema.Responsive[int]
	deferred  *bool
	width     schema.Width
	maxHeight string
	parts     []FiltersFormPart
}

// FiltersFormColumns lays the filters out in columns of equal width, as many
// of columns as fit their container at 14rem each. Without it, they take as
// many of four columns as their container holds.
func (t *Table) FiltersFormColumns(columns int) *Table {
	t.filtersForm.columns = new(grid.Columns(columns))

	return t
}

// ResponsiveFiltersFormColumns lays the filters out in columns of equal
// width, columns of them by their container's size.
func (t *Table) ResponsiveFiltersFormColumns(columns schema.Responsive[int]) *Table {
	t.filtersForm.columns = new(grid.Counts(columns))

	return t
}

// DeferFilters makes the filters of a layout beside the list wait for an
// Apply button, which filters the list once with every change. The filters
// of a popover, a modal and a sheet wait by default.
func (t *Table) DeferFilters() *Table {
	t.filtersForm.deferred = new(true)

	return t
}

// WithoutDeferredFilters applies each filter as it changes, in a popover, a
// modal or a sheet too, without an Apply button.
func (t *Table) WithoutDeferredFilters() *Table {
	t.filtersForm.deferred = new(false)

	return t
}

// FiltersFormWidth sets how wide the filters' popover or modal is. A popover
// is sm wide unless FiltersFormColumns sets columns, and then as wide as its
// most columns need, and a modal is lg wide.
func (t *Table) FiltersFormWidth(width schema.Width) *Table {
	t.filtersForm.width = width

	return t
}

// FiltersFormMaxHeight sets how tall the filters' popover or modal grows
// before it scrolls, a CSS length such as "32rem" or "70vh": a positive
// number of px, rem, em, vh, dvh or svh.
func (t *Table) FiltersFormMaxHeight(height string) *Table {
	if !isCSSLength(height) {
		t.problems = append(t.problems, fmt.Errorf("the table's filters form's max height is a CSS length such as 32rem, not %q", height))
	}
	t.filtersForm.maxHeight = height

	return t
}

// FiltersFormSchema lays the filters form out in grids and sections of the
// filters they name. The filters that no part names follow them, in the
// form's columns. The panel fails to boot when a part names a filter that
// the table hasn't, or one that another part names.
func (t *Table) FiltersFormSchema(parts ...FiltersFormPart) *Table {
	t.filtersForm.parts = parts

	return t
}

// FiltersFormPart is a part of a table's filters form: a [FiltersGrid] or a
// [FiltersSection].
type FiltersFormPart interface {
	filtersFormPart() schema.FiltersFormComponent
	requestTexts() texts
}

// FiltersGrid is a grid of some of a table's filters in its filters form, in
// columns of its own.
type FiltersGrid struct {
	columns schema.Responsive[int]
	filters []string
}

// NewFiltersGrid returns a grid of columns of equal width, as many of them
// as fit its container at 14rem each.
func NewFiltersGrid(columns int) *FiltersGrid {
	return &FiltersGrid{columns: grid.Columns(columns)}
}

// NewResponsiveFiltersGrid returns a grid of columns of equal width, columns
// of them by its container's size.
func NewResponsiveFiltersGrid(columns schema.Responsive[int]) *FiltersGrid {
	return &FiltersGrid{columns: grid.Counts(columns)}
}

// Filters lays out the filters of these names, in order.
func (g *FiltersGrid) Filters(names ...string) *FiltersGrid {
	g.filters = append(g.filters, names...)

	return g
}

func (g *FiltersGrid) filtersFormPart() schema.FiltersFormComponent {
	return schema.FiltersFormComponent{Kind: schema.FiltersFormComponentKindGrid, Columns: &g.columns, Filters: slices.Clone(g.filters)}
}

// FiltersSection is some of a table's filters under a heading in its
// filters form.
type FiltersSection struct {
	heading     string
	description string
	texts       texts
	columns     *schema.Responsive[int]
	collapsible bool
	filters     []string
}

// NewFiltersSection returns a section under heading,, whose filters take one
// column.
func NewFiltersSection[T i18n.Words](heading T) *FiltersSection {
	words, key := messages.WordsOf(heading)
	s := &FiltersSection{heading: words}
	s.texts.set("heading", key)

	return s
}

// Description sets the text under the heading.
func (s *FiltersSection) Description[T i18n.Words](description T) *FiltersSection {
	var key *i18n.Label
	s.description, key = messages.WordsOf(description)
	s.texts.set("description", key)

	return s
}

// Columns lays the section's filters out in columns of equal width, as
// NewFiltersGrid does.
func (s *FiltersSection) Columns(columns int) *FiltersSection {
	s.columns = new(grid.Columns(columns))

	return s
}

// ResponsiveColumns lays the section's filters out in columns by its
// container's size.
func (s *FiltersSection) ResponsiveColumns(columns schema.Responsive[int]) *FiltersSection {
	s.columns = new(grid.Counts(columns))

	return s
}

// Collapsible lets the heading fold the section away.
func (s *FiltersSection) Collapsible() *FiltersSection {
	s.collapsible = true

	return s
}

// Filters lays out the filters of these names, in order.
func (s *FiltersSection) Filters(names ...string) *FiltersSection {
	s.filters = append(s.filters, names...)

	return s
}

func (s *FiltersSection) filtersFormPart() schema.FiltersFormComponent {
	part := schema.FiltersFormComponent{Kind: schema.FiltersFormComponentKindSection, Heading: &s.heading, Columns: s.columns, Filters: slices.Clone(s.filters)}
	if s.description != "" {
		part.Description = &s.description
	}
	if s.collapsible {
		part.Collapsible = new(true)
	}

	return part
}

func (g *FiltersGrid) requestTexts() texts { return nil }

func (s *FiltersSection) requestTexts() texts { return s.texts }

// A list has room for this many beside its search.
const maxPromoted = 3

func promotedProblems(table *schema.Table) []error {
	promoted := 0
	for _, filter := range table.Filters {
		if _, is := filter.Props["promoted"]; is {
			promoted++
		}
	}
	var problems []error
	if promoted > maxPromoted {
		problems = append(problems, fmt.Errorf("the table promotes %d filters: keep Promoted on %d at most", promoted, maxPromoted))
	}
	if promoted > 0 && table.FiltersLayout != schema.FiltersLayoutDropdown && table.FiltersLayout != schema.FiltersLayoutModal {
		problems = append(problems, errors.New("the table promotes a filter that its FiltersLayout shows on the page already: drop Promoted"))
	}

	return problems
}

func (f filtersForm) layOutFilters(bound *bind.Table) error {
	table := &bound.Schema
	layout := table.FiltersLayout
	table.FiltersFormColumns = grid.Columns(filtersFormColumns)
	if f.columns != nil {
		table.FiltersFormColumns = *f.columns
	}
	table.DeferFilters = f.deferred
	switch {
	case f.width != "":
		table.FiltersFormWidth = f.width
	case layout == schema.FiltersLayoutModal:
		table.FiltersFormWidth = schema.WidthLG
	case layout == schema.FiltersLayoutDropdown && f.columns != nil:
		table.FiltersFormWidth = fittingWidth(*f.columns)
	default:
		table.FiltersFormWidth = schema.WidthSM
	}
	if f.maxHeight != "" {
		table.FiltersFormMaxHeight = &f.maxHeight
	}
	problems := promotedProblems(table)
	var named []string
	for _, part := range f.parts {
		component := part.filtersFormPart()
		for _, name := range component.Filters {
			switch {
			case slices.Contains(named, name):
				problems = append(problems, fmt.Errorf("the table's filters form lays the %s filter out twice", name))
			case !slices.ContainsFunc(table.Filters, func(filter schema.Filter) bool { return filter.Name == name }):
				problems = append(problems, fmt.Errorf("the table's filters form lays out a %s filter, which isn't among its table's filters", name))
			}
			named = append(named, name)
		}
		table.FiltersFormSchema = append(table.FiltersFormSchema, component)
		adjust(bound, bind.TableAdjustment{Part: bind.TableFiltersForm, Index: len(table.FiltersFormSchema) - 1, Texts: part.requestTexts().messages()})
	}

	return errors.Join(problems...)
}

var widths = map[schema.ContainerSize]schema.Width{
	schema.ContainerSizeXS: schema.WidthSM, schema.ContainerSizeSM: schema.WidthMD, schema.ContainerSizeMD: schema.WidthLG,
	schema.ContainerSizeLG: schema.WidthXL, schema.ContainerSizeXL: schema.Width2XL, schema.ContainerSize2XL: schema.Width3XL,
	schema.ContainerSize3XL: schema.Width4XL, schema.ContainerSize4XL: schema.Width5XL, schema.ContainerSize5XL: schema.Width6XL,
	schema.ContainerSize6XL: schema.Width7XL, schema.ContainerSize7XL: schema.WidthFull,
}

var containerSizes = []schema.ContainerSize{
	schema.ContainerSizeXS, schema.ContainerSizeSM, schema.ContainerSizeMD, schema.ContainerSizeLG, schema.ContainerSizeXL,
	schema.ContainerSize2XL, schema.ContainerSize3XL, schema.ContainerSize4XL, schema.ContainerSize5XL,
	schema.ContainerSize6XL, schema.ContainerSize7XL,
}

func fittingWidth(columns schema.Responsive[int]) schema.Width {
	most, from := 1, schema.ContainerSize("")
	if columns.Default != nil {
		most = *columns.Default
	}
	for _, size := range containerSizes {
		if count, ok := columns.At[size]; ok && count > most {
			most, from = count, size
		}
	}
	if from == "" {
		return schema.WidthSM
	}

	return widths[from]
}

func isCSSLength(height string) bool {
	for _, unit := range []string{"px", "rem", "em", "dvh", "svh", "vh"} {
		number, ok := strings.CutSuffix(height, unit)
		if !ok {
			continue
		}
		if number == "" || strings.Trim(number, "0123456789.") != "" {
			return false
		}
		parsed, err := strconv.ParseFloat(number, 64)

		return err == nil && parsed > 0
	}

	return false
}
