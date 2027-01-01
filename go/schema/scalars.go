package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"strconv"
)

// 2^53 - 1, past which the contract writes no number.
const maxSafeInteger = 1<<53 - 1

// VersionNumber is the number of the schema's version that this module writes and reads, which
// a renderer's and a plugin's bundles are built for.
const VersionNumber = 1

// Version is the schema's version, which a schema and a resource carry as `"v": 1` in contract v1.
// Its zero value is version 1.
type Version struct{}

// MarshalJSONTo writes 1.
func (Version) MarshalJSONTo(enc *jsontext.Encoder) error {
	return enc.WriteToken(jsontext.Int(1))
}

// UnmarshalJSONFrom reads 1, and refuses any other version.
func (*Version) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	token, err := dec.ReadToken()
	if err != nil {
		return err
	}
	if token.Kind() != jsontext.KindNumber || token.String() != "1" {
		return fmt.Errorf("schema: the version is %s, and contract v1 reads 1", token)
	}

	return nil
}

//go:generate go run gen_icons.go

// Icon is a Lucide icon, by its kebab-case name, such as IconPencil, or a custom one, as
// "custom:<name>" with a kebab-case name, which an icon set draws or the host's asset module
// registers. The contract lists the names of the Lucide release that the panel draws, which icons.go
// holds as constants.
type Icon string

// ValidationErrors is the errors prop of a page after a save that failed validation: the first
// message of each field, by its path, such as "title" or a repeater item's "speakers.0.name".
type ValidationErrors map[string]string

// ResourceRecord is a record's attributes, by column name, as the record's pages and tables receive
// them. The columns are the host's, so the object is open: an extension point. A key past 2^53 - 1
// arrives as a string.
type ResourceRecord map[string]jsontext.Value

// RecordKey is a record's key: an integer within JSON's exact range, -(2^53 - 1) to 2^53 - 1, or a
// string, as a key past that range, a UUID or a ULID always is.
type RecordKey struct {
	intOrString
}

// IntKey returns the key of a record whose key is the integer n, which is written as a string past
// JSON's exact range.
func IntKey(n int64) RecordKey {
	return RecordKey{newInt(n)}
}

// StringKey returns the key of a record whose key is the text s, such as a UUID.
func StringKey(s string) RecordKey {
	return RecordKey{intOrString{text: s, isString: true}}
}

// RecordVersion is the version of a record, or of the page whose own form it is: the strong entity
// tag that the panel's HTTP API sends as its ETag, quotes included. It is opaque, so send it back as
// it came. Where a request names a version, * stands for whichever the record has.
type RecordVersion string

// StoredVersion is the version that a record holds, which its RecordVersion is the tag over, as the
// MCP server's tools and the application's own code carry it: an integer, or a string such as a
// timestamp.
type StoredVersion struct {
	intOrString
}

// IntVersion returns the version that is the integer n, written as a string past JSON's exact
// range.
func IntVersion(n int64) StoredVersion {
	return StoredVersion{newInt(n)}
}

// StringVersion returns the version that is the text s.
func StringVersion(s string) StoredVersion {
	return StoredVersion{intOrString{text: s, isString: true}}
}

type intOrString struct {
	text     string
	isString bool
}

func newInt(n int64) intOrString {
	return intOrString{text: strconv.FormatInt(n, 10), isString: n > maxSafeInteger || n < -maxSafeInteger}
}

// String returns the value as text, as a URL carries it.
func (v intOrString) String() string {
	return v.text
}

// IsString reports whether the JSON writes the value as a string.
func (v intOrString) IsString() bool {
	return v.isString
}

// MarshalJSONTo writes an integer, or a string.
func (v intOrString) MarshalJSONTo(enc *jsontext.Encoder) error {
	if v.isString {
		return enc.WriteToken(jsontext.String(v.text))
	}
	n, err := strconv.ParseInt(v.text, 10, 64)
	if err != nil {
		return fmt.Errorf("schema: %q is no integer: %w", v.text, err)
	}

	return enc.WriteToken(jsontext.Int(n))
}

// UnmarshalJSONFrom reads an integer or a string.
func (v *intOrString) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	token, err := dec.ReadToken()
	if err != nil {
		return err
	}
	switch token.Kind() {
	case jsontext.KindString:
		*v = intOrString{text: token.String(), isString: true}
	case jsontext.KindNumber:
		n, err := token.Int()
		if err != nil {
			return fmt.Errorf("schema: %s is no integer: %w", token, err)
		}
		*v = intOrString{text: strconv.FormatInt(n, 10)}
	default:
		return fmt.Errorf("schema: %s is neither an integer nor a string", token.Kind())
	}

	return nil
}

// ColumnSpan is how many grid columns a component spans: a number, or every column.
type ColumnSpan struct {
	columns int
	full    bool
}

// ColumnSpanFull spans every column of the grid.
var ColumnSpanFull = ColumnSpan{full: true}

// NewColumnSpan returns the span of that many of the grid's columns, from 1 to 255.
func NewColumnSpan(columns int) ColumnSpan {
	return ColumnSpan{columns: min(255, max(1, columns))}
}

// Columns returns how many columns the span takes, and false when it takes every one.
func (s ColumnSpan) Columns() (int, bool) {
	if s.full {
		return 0, false
	}
	return max(1, s.columns), true
}

// MarshalJSONTo writes the number of columns, or "full".
func (s ColumnSpan) MarshalJSONTo(enc *jsontext.Encoder) error {
	if s.full {
		return enc.WriteToken(jsontext.String("full"))
	}

	return enc.WriteToken(jsontext.Int(int64(max(1, s.columns))))
}

// UnmarshalJSONFrom reads a number of columns, or "full".
func (s *ColumnSpan) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	n, word, err := readIntOrWord(dec)
	if err != nil {
		return err
	}
	if word == "full" {
		*s = ColumnSpanFull
		return nil
	}
	if word != "" {
		return fmt.Errorf(`schema: a column span is a number or "full", not %q`, word)
	}
	if n < 1 || n > 255 {
		return fmt.Errorf("schema: a column span must be from 1 to 255, got %d", n)
	}
	*s = NewColumnSpan(int(n))

	return nil
}

// NotificationDuration is how long a toast shows: a number of milliseconds, or until the user
// dismisses it.
type NotificationDuration struct {
	milliseconds int64
	persistent   bool
}

// NotificationDurationPersistent shows the toast until the user dismisses it.
var NotificationDurationPersistent = NotificationDuration{persistent: true}

// NewNotificationDuration returns the duration of that many milliseconds.
func NewNotificationDuration(milliseconds int64) NotificationDuration {
	return NotificationDuration{milliseconds: milliseconds}
}

// Milliseconds returns how many milliseconds the toast shows, and false when it persists.
func (d NotificationDuration) Milliseconds() (int64, bool) {
	return d.milliseconds, !d.persistent
}

// MarshalJSONTo writes the milliseconds, or "persistent".
func (d NotificationDuration) MarshalJSONTo(enc *jsontext.Encoder) error {
	if d.persistent {
		return enc.WriteToken(jsontext.String("persistent"))
	}

	return enc.WriteToken(jsontext.Int(d.milliseconds))
}

// UnmarshalJSONFrom reads milliseconds, or "persistent".
func (d *NotificationDuration) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	n, word, err := readIntOrWord(dec)
	if err != nil {
		return err
	}
	if word == "persistent" {
		*d = NotificationDurationPersistent
		return nil
	}
	if word != "" {
		return fmt.Errorf(`schema: a toast's duration is milliseconds or "persistent", not %q`, word)
	}
	*d = NewNotificationDuration(n)

	return nil
}

func readIntOrWord(dec *jsontext.Decoder) (int64, string, error) {
	token, err := dec.ReadToken()
	if err != nil {
		return 0, "", err
	}
	switch token.Kind() {
	case jsontext.KindString:
		return 0, token.String(), nil
	case jsontext.KindNumber:
		n, err := token.Int()
		return n, "", err
	default:
		return 0, "", fmt.Errorf("schema: %s is neither a number nor a string", token.Kind())
	}
}

// Responsive is a value that follows the width of the component's container: Default holds below
// the first size that sets one, and each value of At holds from its size up, until a wider size sets
// another. {Default: new(1), At: {ContainerSizeMD: 2}} holds 1 in a container narrower than 28rem
// and 2 from there up.
type Responsive[T any] struct {
	// Default is the value below the first size that sets one, and at every size when none does.
	Default *T `json:"default,omitzero"`
	// At is the value from each container size up.
	At map[ContainerSize]T `json:",embed"`
}

// Derive is how a field's value follows another's, in the browser: a transform of the other's value,
// or a template of the form's values.
type Derive struct {
	// Transform is how the other field's value becomes this one's, unless Template is set.
	Transform DeriveTransform
	// Template is the template's text, in which each {name} is replaced by the value of the field
	// name, an empty text for null, with {{ and }} written as { and }, as in "{first_name}
	// {last_name}".
	Template string
}

// DeriveTransform is how a [Derive] turns another field's value into this one's.
type DeriveTransform string

// The values of DeriveTransform.
const (
	// The value as a URL slug: "Hello, World!" is hello-world.
	DeriveTransformSlug DeriveTransform = "slug"
	// The value as it is.
	DeriveTransformCopy DeriveTransform = "copy"
	// The value in lowercase.
	DeriveTransformLowercase DeriveTransform = "lowercase"
	// The value in uppercase.
	DeriveTransformUppercase DeriveTransform = "uppercase"
	// The value without the whitespace at its start and end.
	DeriveTransformTrim DeriveTransform = "trim"
)

type deriveTemplate struct {
	Template string `json:"template"`
}

// MarshalJSONTo writes the transform's name, or the template.
func (d Derive) MarshalJSONTo(enc *jsontext.Encoder) error {
	if d.Transform != "" {
		return enc.WriteToken(jsontext.String(string(d.Transform)))
	}

	return json.MarshalEncode(enc, deriveTemplate{d.Template})
}

// UnmarshalJSONFrom reads a transform's name, or a template.
func (d *Derive) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindString {
		token, err := dec.ReadToken()
		if err != nil {
			return err
		}
		*d = Derive{Transform: DeriveTransform(token.String())}

		return nil
	}
	var template deriveTemplate
	if err := json.UnmarshalDecode(dec, &template); err != nil {
		return err
	}
	*d = Derive{Template: template.Template}

	return nil
}

// OptionLabel is what a relationship field has chosen: a record's label, or as options, a
// belongs-to-many field's records, or the records that a select in a list's items chose across the
// items, those of a polymorphic relationship with their type as Parent. An icon picker's is the
// drawing of its icon. IconNodes wins when it isn't nil, then Options.
type OptionLabel struct {
	// Label is the chosen record's label.
	Label string
	// Options is the chosen records, as options.
	Options []SelectOption
	// IconNodes is the drawings of the icons that an icon picker holds.
	IconNodes IconNodes
}

// MarshalJSONTo writes the drawings, the options, or the label.
func (l OptionLabel) MarshalJSONTo(enc *jsontext.Encoder) error {
	if l.IconNodes != nil {
		return json.MarshalEncode(enc, l.IconNodes)
	}
	if l.Options != nil {
		return json.MarshalEncode(enc, l.Options)
	}

	return enc.WriteToken(jsontext.String(l.Label))
}

// UnmarshalJSONFrom reads a label, options or drawings.
func (l *OptionLabel) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindBeginObject {
		nodes := IconNodes{}
		if err := json.UnmarshalDecode(dec, &nodes); err != nil {
			return err
		}
		*l = OptionLabel{IconNodes: nodes}

		return nil
	}
	if dec.PeekKind() == jsontext.KindBeginArray {
		options := []SelectOption{}
		if err := json.UnmarshalDecode(dec, &options); err != nil {
			return err
		}
		*l = OptionLabel{Options: options}

		return nil
	}
	var label string
	if err := json.UnmarshalDecode(dec, &label); err != nil {
		return err
	}
	*l = OptionLabel{Label: label}

	return nil
}

// FilterValue is a filter's value in the query string: one for filter[name], a list for a repeated
// filter[name][], or the values of a filter's fields, keyed, for filter[name][field], as a custom
// filter's form and a query builder's rules send them. Fields wins when it isn't nil, then Values.
type FilterValue struct {
	// Value is one value.
	Value string
	// Values is a list of values.
	Values []string
	// Fields is the values of the filter's fields, by key.
	Fields map[string]FilterValue
}

// MarshalJSONTo writes the fields, the list or the value.
func (v FilterValue) MarshalJSONTo(enc *jsontext.Encoder) error {
	switch {
	case v.Fields != nil:
		return json.MarshalEncode(enc, v.Fields, json.Deterministic(true))
	case v.Values != nil:
		return json.MarshalEncode(enc, v.Values)
	default:
		return enc.WriteToken(jsontext.String(v.Value))
	}
}

// UnmarshalJSONFrom reads a value, a list or fields.
func (v *FilterValue) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	switch dec.PeekKind() {
	case jsontext.KindBeginObject:
		fields := map[string]FilterValue{}
		if err := json.UnmarshalDecode(dec, &fields); err != nil {
			return err
		}
		*v = FilterValue{Fields: fields}
	case jsontext.KindBeginArray:
		values := []string{}
		if err := json.UnmarshalDecode(dec, &values); err != nil {
			return err
		}
		*v = FilterValue{Values: values}
	default:
		var value string
		if err := json.UnmarshalDecode(dec, &value); err != nil {
			return err
		}
		*v = FilterValue{Value: value}
	}

	return nil
}

var errEmptyUnion = errors.New("schema: the union holds none of its branches")
