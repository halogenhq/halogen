package wire

import (
	"encoding"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"sync"
	"time"
)

// An encoder holds how a struct type's JSON writes each of its members, as
// the json package resolves them, so that a writer reads one field without
// the others. It is compiled once for each type.
type encoder struct {
	// whole is whether only the type's whole JSON holds its members: it
	// writes its own, or its fields share a name.
	whole  bool
	fields map[string]field
}

type field struct {
	index []int
	// omitZero is whether the field's zero value has no member.
	omitZero bool
	// write writes the field's value, and is nil for a field whose tag's
	// options alone applies.
	write func(w *Writer, value reflect.Value) error
	// token is whether write writes a single token, a long integer as its
	// text, so that Value has nothing to change.
	token bool
	// related is whether the field holds a record, or a list of them, whose
	// type has an encoder of its own.
	related bool
	// alone is a struct of the field alone, whose JSON the json package
	// writes with the field's tag.
	alone reflect.Type
}

var encoders sync.Map

func encoderOf(t reflect.Type) *encoder {
	if found, ok := encoders.Load(t); ok {
		return found.(*encoder)
	}
	compiled, _ := encoders.LoadOrStore(t, compile(t))

	return compiled.(*encoder)
}

// Breadth first, as the json package does, so that a field hides a deeper one of its name.
func compile(t reflect.Type) *encoder {
	whole := &encoder{whole: true}
	if t.Kind() != reflect.Struct || writesItself(t) {
		return whole
	}
	type level struct {
		t     reflect.Type
		index []int
	}
	fields := map[string]field{}
	seen := map[reflect.Type]bool{t: true}
	for queue := []level{{t: t}}; len(queue) > 0; queue = queue[1:] {
		parent := queue[0]
		for member := range parent.t.Fields() {
			tag := member.Tag.Get("json")
			if tag == "-" || !member.IsExported() && !member.Anonymous {
				continue
			}
			name, rest, _ := strings.Cut(tag, ",")
			var options []string
			if rest != "" {
				options = strings.Split(rest, ",")
			}
			index := append(slices.Clone(parent.index), member.Index...)
			if member.Anonymous && name == "" || slices.Contains(options, "embed") {
				embedded := indirect(member.Type)
				if embedded.Kind() != reflect.Struct || seen[embedded] || writesItself(embedded) {
					return whole
				}
				seen[embedded] = true
				queue = append(queue, level{embedded, index})
				continue
			}
			if !member.IsExported() || strings.ContainsAny(tag, "'\"\\`") {
				return whole
			}
			if name == "" {
				name = member.Name
			}
			if hiding, ok := fields[name]; ok {
				if len(hiding.index) == len(index) {
					return whole
				}
				continue
			}
			fields[name] = fieldOf(member, index, options)
		}
	}

	return &encoder{fields: fields}
}

func fieldOf(member reflect.StructField, index []int, options []string) field {
	compiled := field{index: index}
	switch {
	case len(options) == 0:
	case len(options) == 1 && options[0] == "omitzero" && !knowsItsZero(member.Type):
		compiled.omitZero = true
	default:
		compiled.alone = reflect.StructOf([]reflect.StructField{{Name: member.Name, Type: member.Type, Tag: member.Tag}})
		return compiled
	}
	if compiled.write = scalar(member.Type); compiled.write != nil {
		compiled.token = true
		return compiled
	}
	compiled.related = holdsRecords(member.Type)
	compiled.write = func(w *Writer, value reflect.Value) error {
		return json.MarshalEncode(w.json, value.Addr().Interface())
	}

	return compiled
}

func holdsRecords(t reflect.Type) bool {
	if t = indirect(t); t.Kind() == reflect.Slice && !writesItself(t) {
		t = indirect(t.Elem())
	}

	return t.Kind() == reflect.Struct
}

func indirect(t reflect.Type) reflect.Type {
	if t.Kind() == reflect.Pointer {
		return t.Elem()
	}

	return t
}

var marshalers = []reflect.Type{
	reflect.TypeFor[json.MarshalerTo](), reflect.TypeFor[json.Marshaler](),
	reflect.TypeFor[encoding.TextAppender](), reflect.TypeFor[encoding.TextMarshaler](),
}

func writesItself(t reflect.Type) bool {
	return slices.ContainsFunc(marshalers, reflect.PointerTo(t).Implements)
}

func knowsItsZero(t reflect.Type) bool {
	zeroer := reflect.TypeFor[interface{ IsZero() bool }]()

	return t.Implements(zeroer) || reflect.PointerTo(t).Implements(zeroer)
}

// scalar returns how to write a value of t, a string, a boolean or an
// integer, or a pointer to one, as a single token, and nil for another type
// or one that writes its own JSON.
func scalar(t reflect.Type) func(w *Writer, value reflect.Value) error {
	if t.Kind() == reflect.Pointer {
		write := scalar(t.Elem())
		if write == nil {
			return nil
		}
		return func(w *Writer, value reflect.Value) error {
			if value.IsNil() {
				return w.json.WriteToken(jsontext.Null)
			}
			return write(w, value.Elem())
		}
	}
	if writesItself(t) || t == reflect.TypeFor[time.Duration]() {
		return nil
	}
	switch t.Kind() {
	case reflect.String:
		return func(w *Writer, value reflect.Value) error { return w.json.WriteToken(jsontext.String(value.String())) }
	case reflect.Bool:
		return func(w *Writer, value reflect.Value) error { return w.json.WriteToken(jsontext.Bool(value.Bool())) }
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return func(w *Writer, value reflect.Value) error {
			n := value.Int()
			if !w.numbers && (n > maxSafeInteger || n < -maxSafeInteger) {
				return w.json.WriteToken(jsontext.String(strconv.FormatInt(n, 10)))
			}
			return w.json.WriteToken(jsontext.Int(n))
		}
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return func(w *Writer, value reflect.Value) error {
			n := value.Uint()
			if !w.numbers && n > maxSafeInteger {
				return w.json.WriteToken(jsontext.String(strconv.FormatUint(n, 10)))
			}
			return w.json.WriteToken(jsontext.Uint(n))
		}
	}

	return nil
}
