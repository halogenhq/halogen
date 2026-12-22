package table

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// IconColumn shows a column's value as an icon: a check or a cross for a
// bool column, the icon that Icons gives the value, or without Icons the icon
// that the value names, as an icon picker stores it.
type IconColumn struct {
	column[*IconColumn]

	boolean    bool
	trueIcon   schema.Icon
	falseIcon  schema.Icon
	trueColor  schema.Color
	falseColor schema.Color
	icons      []schema.ValueIcon
	colors     []schema.ValueColor
	labels     []schema.ValueLabel
	labelKeys  messages.Labels
	iconOnly   bool
	size       schema.IconSize
	summaries  []summary
	wrap       bool
	newTab     bool
	cells      cells
}

// NewIconColumn returns a column that shows the column of field, a pointer
// to a field of the probe that the resource's table function receives, as
// an icon:
//
//	table.NewIconColumn(&p.Published).Boolean()
func NewIconColumn[V any](field *V) *IconColumn {
	c := &IconColumn{}
	c.column = newColumn(c, field)

	return c
}

// NewExistsIconColumn returns a column that shows whether relation, a
// pointer to the probe's field of a relationship, relates any record to
// each record, as a check or a cross. The column is named after the
// relationship and _exists, author_exists, which the model holds in its
// field tagged model:"exists=author":
//
//	AuthorExists *bool `json:"author_exists,omitzero" model:"exists=author"`
func NewExistsIconColumn[R any](relation *R) *IconColumn {
	c := &IconColumn{boolean: true}
	c.column = newColumn(c, relation)
	c.kind = kindExists

	return c
}

// NewJoinRowIconColumn returns a column of a relation manager's table that
// shows the column of the join row that links each record to the owner as
// an icon, as [NewJoinRowTextColumn] shows it as text:
//
//	table.NewJoinRowIconColumn(func(s *models.Supply) *bool { return &s.Preferred }).Boolean()
func NewJoinRowIconColumn[J, V any](field func(row *J) *V) *IconColumn {
	c := &IconColumn{}
	c.column = newColumn(c, nil)
	c.ofJoinRow(reflect.TypeFor[J](), func() (any, any) {
		row := new(J)
		return row, field(row)
	})

	return c
}

// Boolean shows a bool column's value as a check in the success color, or a
// gray cross.
func (c *IconColumn) Boolean() *IconColumn {
	c.boolean = true

	return c
}

// TrueIcon sets the icon of a true value in place of the check.
func (c *IconColumn) TrueIcon(icon schema.Icon) *IconColumn {
	c.boolean, c.trueIcon = true, icon

	return c
}

// FalseIcon sets the icon of a false value in place of the cross.
func (c *IconColumn) FalseIcon(icon schema.Icon) *IconColumn {
	c.boolean, c.falseIcon = true, icon

	return c
}

// TrueColor sets the color of a true value's icon.
func (c *IconColumn) TrueColor(color schema.Color) *IconColumn {
	c.boolean, c.trueColor = true, color

	return c
}

// FalseColor sets the color of a false value's icon.
func (c *IconColumn) FalseColor(color schema.Color) *IconColumn {
	c.boolean, c.falseColor = true, color

	return c
}

// Icons shows an icon by value, as table.ValueIcon("draft", schema.IconPencil) gives
// it. A later icon of a value replaces the earlier one.
func (c *IconColumn) Icons(icons ...schema.ValueIcon) *IconColumn {
	c.icons = bind.AddIcons(c.icons, icons)

	return c
}

// EnumIcons shows the icon of each of values, such as each constant of an
// enum type, from their Icon method.
func (c *IconColumn) EnumIcons[E schema.Iconed](values ...E) *IconColumn {
	return c.Icons(bind.EnumIcons(values)...)
}

// Colors colors the icons by value, as table.ValueColor("published",
// schema.ColorSuccess) gives it. A later color of a value replaces the
// earlier one.
func (c *IconColumn) Colors(colors ...schema.ValueColor) *IconColumn {
	c.colors = bind.AddColors(c.colors, colors)

	return c
}

// EnumColors colors the icon of each of values, such as each constant of an enum
// type, by their Color method.
func (c *IconColumn) EnumColors[E schema.Colored](values ...E) *IconColumn {
	return c.Colors(bind.EnumColors(values)...)
}

// Labels sets the words of the values, as table.ValueLabel(true, "Live")
// gives them, which show beside their icons, or with IconOnly, on hover and
// focus of them, and name the icons to assistive technology. A catalog's
// label reads in the request's locale. A later label of a value replaces
// the earlier one.
func (c *IconColumn) Labels(labels ...i18n.ValueLabel) *IconColumn {
	c.labels = bind.AddLabels(c.labels, &c.labelKeys, labels)

	return c
}

// EnumLabels shows the label of each of values in place of it, such as each
// constant of an enum type, from their Label method.
func (c *IconColumn) EnumLabels[E i18n.Labeled[T], T i18n.Words](values ...E) *IconColumn {
	return c.Labels(bind.EnumLabels(values)...)
}

// IconOnly shows each icon alone, with its value's label on hover and
// focus of it.
func (c *IconColumn) IconOnly() *IconColumn {
	c.iconOnly = true

	return c
}

// Size sets the icons' size.
func (c *IconColumn) Size(size schema.IconSize) *IconColumn {
	c.size = size

	return c
}

// Wrap wraps a list column's icons onto more lines, rather than keeping
// them on one.
func (c *IconColumn) Wrap() *IconColumn {
	c.wrap = true

	return c
}

// TooltipFunc sets each record's tooltip to what tooltip returns for it, or
// none for "". The list runs it on the server, for each row.
func (c *IconColumn) TooltipFunc[M any](tooltip func(ctx context.Context, record *M) string) *IconColumn {
	c.cells.over(reflect.TypeFor[M](), "TooltipFunc")
	c.cells.tooltip = func(ctx context.Context, record any) string { return tooltip(ctx, rows.As[M](record)) }

	return c
}

// ColorFunc colors each record's icon with the color that color returns
// for it, or none for "", in place of Colors and the true and false colors.
func (c *IconColumn) ColorFunc[M any](color func(record *M) schema.Color) *IconColumn {
	c.cells.over(reflect.TypeFor[M](), "ColorFunc")
	c.cells.color = func(record any) schema.Color { return color(rows.As[M](record)) }

	return c
}

// IconFunc shows the icon that icon returns for each record, or none for
// "", in place of Icons and the true and false icons, as a pin for a
// featured post.
func (c *IconColumn) IconFunc[M any](icon func(record *M) schema.Icon) *IconColumn {
	c.cells.over(reflect.TypeFor[M](), "IconFunc")
	c.cells.icon = func(record any) schema.Icon { return icon(rows.As[M](record)) }

	return c
}

// URLFunc links each record's icon to the URL that url returns for it, in
// place of the row's link, or to none for "" or a URL that isn't safe to
// follow. The list runs it on the server, for each row.
func (c *IconColumn) URLFunc[M any](url func(record *M) string) *IconColumn {
	c.cells.over(reflect.TypeFor[M](), "URLFunc")
	c.cells.url = func(record any) string { return url(rows.As[M](record)) }

	return c
}

// OpenURLInNewTab opens the URL of URLFunc in a new tab.
func (c *IconColumn) OpenURLInNewTab() *IconColumn {
	c.newTab = true

	return c
}

func (c *IconColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	field := shown.field
	var problems []error
	isBool := field.Type.Kind() == reflect.Bool || field.Type.Kind() == reflect.Pointer && field.Type.Elem().Kind() == reflect.Bool
	if c.boolean && !isBool {
		problems = append(problems, fmt.Errorf("the %s column, whose type is %s, shows yes or no, which only a bool column holds", field.Column, field.Type))
	}
	if c.boolean && len(c.icons) > 0 {
		problems = append(problems, fmt.Errorf("the %s column shows yes or no and icons by value: keep one", field.Column))
	}
	if !c.boolean && len(c.icons) == 0 && c.cells.icon == nil && !namesIcon(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column, whose type is %s, shows no icon: call Boolean or Icons, or show a text column that holds an icon's name", field.Column, field.Type))
	}
	for _, icon := range c.icons {
		problems = append(problems, checkValues(field.Column, icon.Value))
	}
	for _, color := range c.colors {
		problems = append(problems, checkValues(field.Column, color.Value))
	}
	for _, label := range c.labels {
		problems = append(problems, checkValues(field.Column, label.Value))
	}
	icon := &schema.IconColumn{
		ColumnBase: base,
		TrueIcon:   c.trueIcon,
		FalseIcon:  c.falseIcon,
		TrueColor:  c.trueColor,
		FalseColor: c.falseColor,
		Icons:      c.icons,
		Colors:     c.colors,
		Labels:     c.labels,
		Size:       c.size,
	}
	for value, set := range map[**bool]bool{&icon.Boolean: c.boolean, &icon.IconOnly: c.iconOnly, &icon.OpenURLInNewTab: c.newTab} {
		if set {
			*value = new(true)
		}
	}
	if c.sortable && bind.IsList(field.Type) {
		problems = append(problems, fmt.Errorf("the %s column holds a list, which the table can't sort by: leave Sortable off", field.Column))
	}
	if c.wrap {
		if !bind.IsList(field.Type) {
			problems = append(problems, fmt.Errorf("the %s column holds one value, whose icon Wrap can't wrap", field.Column))
		}
		icon.Wrap = new(true)
	}
	cell, err := c.cells.state(probe, field.Column)
	problems = append(problems, err)
	counted := []jsontext.Value{jsontext.Value("true"), jsontext.Value("false")}
	if !c.boolean {
		counted = counted[:0]
		for _, value := range c.icons {
			counted = append(counted, value.Value)
		}
	}
	summarizers, summaries, err := c.bindSummaries(field, counted)
	problems = append(problems, err)
	icon.Summarizers = summarizers

	return bound{base: &icon.ColumnBase, label: c.shownLabel(), source: shown, builtin: schema.BuiltinColumn{IconColumn: icon}, cell: cell, cellIcon: c.cells.icon != nil, labels: c.labelKeys, summaries: summaries}, errors.Join(problems...)
}

// Whether a column of type t holds an icon's name, or a list of them.
func namesIcon(t reflect.Type) bool {
	t = bind.ValueType(t)
	if t.Kind() == reflect.Slice {
		t = t.Elem()
	}

	return t.Kind() == reflect.String
}
