package schema

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
)

// Nullable is a field that the contract allows to be absent, null or a value, and whose three states
// mean different things: absent means the visit left the prop out (a deferred, optional or once
// prop, or a partial reload), null that the server sent nothing for it, and a value is the value. A
// pointer with omitzero can't keep them apart when it decodes, since absent and null both leave it
// nil.
//
// Its zero value is absent, which the field's omitzero option leaves out:
//
//	type Panel struct {
//		HomeURL Nullable[string] `json:"homeUrl,omitzero"`
//	}
//
//	Panel{}                              // {}
//	Panel{HomeURL: Null[string]()}       // {"homeUrl":null}
//	Panel{HomeURL: NewNullable("/home")} // {"homeUrl":"/home"}
type Nullable[T any] struct {
	value T
	state presence
}

type presence uint8

const (
	absent presence = iota
	null
	present
)

// NewNullable returns the value state of a Nullable, which holds value.
func NewNullable[T any](value T) Nullable[T] {
	return Nullable[T]{value: value, state: present}
}

// Null returns the null state of a Nullable.
func Null[T any]() Nullable[T] {
	return Nullable[T]{state: null}
}

// IsZero reports whether n is absent, which omitzero reads to leave the field out.
func (n Nullable[T]) IsZero() bool {
	return n.state == absent
}

// IsNull reports whether n is null.
func (n Nullable[T]) IsNull() bool {
	return n.state == null
}

// Value returns the value that n holds, and whether it holds one: false when it is absent or null.
func (n Nullable[T]) Value() (T, bool) {
	return n.value, n.state == present
}

// MarshalJSONTo writes n's value, or null. An absent Nullable writes null too, so a field that may be
// absent carries omitzero.
func (n Nullable[T]) MarshalJSONTo(enc *jsontext.Encoder) error {
	if n.state != present {
		return enc.WriteToken(jsontext.Null)
	}

	return json.MarshalEncode(enc, n.value)
}

// UnmarshalJSONFrom reads null or a value. A field that the JSON leaves out keeps its zero value,
// absent.
func (n *Nullable[T]) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	if dec.PeekKind() == jsontext.KindNull {
		if _, err := dec.ReadToken(); err != nil {
			return err
		}
		*n = Null[T]()

		return nil
	}
	var value T
	if err := json.UnmarshalDecode(dec, &value); err != nil {
		return err
	}
	*n = NewNullable(value)

	return nil
}
