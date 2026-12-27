package maps

import (
	"context"
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/table"
)

// Coordinates is a place that two fields of numbers of an M hold, a model or
// the input of a filter or an action.
type Coordinates[M any, V form.Scalar] struct {
	fields   func(record *M) (latitude, longitude *V)
	label    i18n.Label
	center   *place
	zoom     int
	required bool
	disabled bool
	editable func(input *form.TextInput)
	problems []error
}

type place struct {
	Lat float64 `json:"lat"`
	Lng float64 `json:"lng"`
}

// NewCoordinates returns the place in the two fields that fields points to,
// the latitude first. Both have the same type: a float, a numeric.Decimal or
// a pointer to one, which a record without a place needs.
//
//	maps.NewCoordinates(func(v *models.Venue) (latitude, longitude **float64) { return &v.Latitude, &v.Longitude })
func NewCoordinates[M any, V form.Scalar](fields func(record *M) (latitude, longitude *V)) *Coordinates[M, V] {
	return &Coordinates[M, V]{fields: fields, label: i18n.LabelOf("Location"), zoom: 13}
}

// Label names the place, "Location" by default.
func (c *Coordinates[M, V]) Label[T i18n.Words](label T) *Coordinates[M, V] {
	c.label = i18n.LabelOf(label)

	return c
}

// Center sets where the picker's map starts while there is no place, the
// world by default.
func (c *Coordinates[M, V]) Center(latitude, longitude float64) *Coordinates[M, V] {
	center := place{Lat: latitude, Lng: longitude}
	if !center.exists() {
		c.problems = append(c.problems, fmt.Errorf("Center(%v, %v) is no place: a latitude is within 90 degrees and a longitude within 180", latitude, longitude))
	}
	c.center = &center

	return c
}

// Zoom sets how near the maps start, from 0, the world, to 19, a building.
// It is 13 by default, a district.
func (c *Coordinates[M, V]) Zoom(zoom int) *Coordinates[M, V] {
	if zoom < 0 || zoom > 19 {
		c.problems = append(c.problems, fmt.Errorf("Zoom(%d) isn't between 0 and 19", zoom))
	}
	c.zoom = zoom

	return c
}

// Required makes the form need a place.
func (c *Coordinates[M, V]) Required() *Coordinates[M, V] {
	c.required = true

	return c
}

// Disabled shows the place in the form and lets nobody change it there.
func (c *Coordinates[M, V]) Disabled() *Coordinates[M, V] {
	c.disabled = true

	return c
}

// EditableFor lets only the users whom ability allows change the place in the
// form. Any other user sees it.
func (c *Coordinates[M, V]) EditableFor[U any, A ~func() auth.Ability[U]](ability A) *Coordinates[M, V] {
	c.editable = func(input *form.TextInput) { input.EditableFor(ability) }

	return c
}

// Picker returns a map around the inputs of the two fields of probe, which
// the form's function receives. A click on the map fills them.
func (c *Coordinates[M, V]) Picker(probe *M) *form.CustomLayout {
	latitude, longitude := c.fields(probe)
	layout := form.NewCustomLayout(pickerComponent,
		c.input(latitude, longitude, 90).Label("Latitude"),
		c.input(longitude, latitude, 180).Label("Longitude"),
	)
	if len(c.problems) > 0 {
		return layout.Props(refused{errors.Join(c.problems...)})
	}

	names := [...]string{columnOf(probe, latitude), columnOf(probe, longitude)}

	return layout.PropsFunc(func(ctx context.Context) (any, error) {
		labels := mapLabels{
			Failed: i18n.LabelOf("The map can't load. Type the coordinates instead."),
			Pick:   new(i18n.LabelOf("Map: click to place the pin")),
			Keys:   new(i18n.LabelOf("The arrow keys move the map, plus and minus zoom it, and Enter places the pin in the middle.")),
		}
		return pickerProps{
			Label:     c.label,
			Latitude:  names[0],
			Longitude: names[1],
			Map:       c.drawn(settingsOf(ctx), labels),
		}, nil
	})
}

// Entry returns an entry named name, a map of the record's place over a link
// that opens it.
func (c *Coordinates[M, V]) Entry(name string) *entries.CustomEntry {
	entry := entries.NewComputedCustomEntry(name, entryComponent, func(_ context.Context, record *M) *place { return c.placeOf(record) }).
		Label(c.label)
	if len(c.problems) > 0 {
		return entry.Props(refused{errors.Join(c.problems...)})
	}

	return entry.PropsFunc(func(ctx context.Context) (any, error) {
		shown := settingsOf(ctx)
		return entryProps{
			Link: shown.link,
			None: i18n.LabelOf("No location"),
			Map:  c.drawn(shown, mapLabels{Failed: i18n.LabelOf("The map can't load.")}),
		}, nil
	})
}

// Column returns a column named name of each record's coordinates, with a
// link that opens the place.
func (c *Coordinates[M, V]) Column(name string) *table.TextColumn {
	return table.NewComputedTextColumn(name, func(_ context.Context, record *M) *string {
		at := c.placeOf(record)
		if at == nil {
			return nil
		}
		return new(at.in("{lat}, {lng}"))
	}).
		Label(c.label).
		Placeholder("No location").
		URLFunc(func(ctx context.Context, record *M) (string, error) {
			at := c.placeOf(record)
			if at == nil {
				return "", nil
			}
			return at.in(settingsOf(ctx).link), nil
		}).
		OpenURLInNewTab()
}

func (c *Coordinates[M, V]) input(field, other *V, bound float64) *form.TextInput {
	input := form.NewTextInput(field).MinValue(-bound).MaxValue(bound)
	if c.required {
		input.Required()
	} else {
		input.RequiredWith(other).WithoutRequiredMark()
	}
	if c.disabled {
		input.Disabled()
	}
	if c.editable != nil {
		c.editable(input)
	}

	return input
}

func (c *Coordinates[M, V]) drawn(shown settings, labels mapLabels) mapProps {
	labels.Map, labels.ZoomIn, labels.ZoomOut = i18n.LabelOf("Map"), i18n.LabelOf("Zoom in"), i18n.LabelOf("Zoom out")

	return mapProps{Tiles: shown.tiles, Center: c.center, Zoom: c.zoom, Labels: labels}
}

func (c *Coordinates[M, V]) placeOf(record *M) *place {
	latitude, longitude := c.fields(record)
	lat, hasLatitude := degrees(latitude)
	lng, hasLongitude := degrees(longitude)
	if at := (place{Lat: lat, Lng: lng}); hasLatitude && hasLongitude && at.exists() {
		return &at
	}

	return nil
}

// columnOf returns the column that field, a pointer to a field of probe,
// names, or "" where the panel's boot refuses the input over it.
func columnOf[M any, V form.Scalar](probe *M, field *V) string {
	record := reflect.ValueOf(probe).Elem()
	for _, column := range db.Fields(record.Type()) {
		if value, err := record.FieldByIndexErr(column.Index); err == nil && value.Addr().Interface() == any(field) {
			return column.Column
		}
	}

	return ""
}

func degrees(field any) (float64, bool) {
	value := reflect.ValueOf(field)
	for value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return 0, false
		}
		value = value.Elem()
	}
	number, err := strconv.ParseFloat(fmt.Sprint(value.Interface()), 64)

	return number, err == nil
}

func (p place) exists() bool {
	return math.Abs(p.Lat) <= 90 && math.Abs(p.Lng) <= 180
}

func (p place) in(template string) string {
	return strings.NewReplacer("{lat}", decimal(p.Lat), "{lng}", decimal(p.Lng)).Replace(template)
}

func decimal(degrees float64) string {
	return strings.TrimRight(strings.TrimRight(strconv.FormatFloat(degrees, 'f', 7, 64), "0"), ".")
}

type pickerProps struct {
	Label     i18n.Label `json:"label"`
	Latitude  string     `json:"latitude"`
	Longitude string     `json:"longitude"`
	Map       mapProps   `json:"map"`
}

type entryProps struct {
	Link string     `json:"link"`
	None i18n.Label `json:"none"`
	Map  mapProps   `json:"map"`
}

type mapProps struct {
	Tiles  tiles     `json:"tiles"`
	Center *place    `json:"center"`
	Zoom   int       `json:"zoom"`
	Labels mapLabels `json:"labels"`
}

type mapLabels struct {
	Map     i18n.Label  `json:"map"`
	ZoomIn  i18n.Label  `json:"zoomIn"`
	ZoomOut i18n.Label  `json:"zoomOut"`
	Failed  i18n.Label  `json:"failed"`
	Pick    *i18n.Label `json:"pick,omitempty"`
	Keys    *i18n.Label `json:"keys,omitempty"`
}

// refused are props that don't encode, which the panel's boot reports.
type refused struct{ problem error }

func (r refused) MarshalJSON() ([]byte, error) { return nil, r.problem }
