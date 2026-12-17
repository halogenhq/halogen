package form

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
)

// Secret is text that a form takes and never shows back, such as a payment
// gateway's key.
//
// Every field of a Secret treats it as a password: a page never sends it to
// the browser, a blank input keeps the value that it had, and the activity
// log masks it. A [TextInput] masks it by its type. Printed with %v or %s,
// it is [redacted].
//
// It marshals to JSON as its text, which a page's form and store need. A
// store that keeps it in the database encrypts it there, as the Settings
// plugin does. A model's column that holds a secret is a crypt.Encrypted
// instead, which the database stores encrypted and the log redacts.
type Secret struct {
	text string
}

// NewSecret returns a secret that holds text.
func NewSecret(text string) Secret {
	return Secret{text: text}
}

// Expose returns the text, to hand to whatever needs it, such as a client of
// the gateway.
func (s Secret) Expose() string {
	return s.text
}

// IsZero reports whether the secret holds no text.
func (s Secret) IsZero() bool {
	return s.text == ""
}

// String returns [redacted].
func (s Secret) String() string {
	return "[redacted]"
}

// GoString returns form.Secret([redacted]).
func (s Secret) GoString() string {
	return "form.Secret([redacted])"
}

// MarshalJSONTo writes the text.
func (s Secret) MarshalJSONTo(enc *jsontext.Encoder) error {
	return enc.WriteToken(jsontext.String(s.text))
}

// UnmarshalJSONFrom reads the text.
func (s *Secret) UnmarshalJSONFrom(dec *jsontext.Decoder) error {
	return json.UnmarshalDecode(dec, &s.text)
}

// UnmarshalText reads the text, as a form's request binds it.
func (s *Secret) UnmarshalText(text []byte) error {
	s.text = string(text)

	return nil
}

func isSecret(t reflect.Type) bool {
	return valueType(t) == reflect.TypeFor[Secret]()
}
