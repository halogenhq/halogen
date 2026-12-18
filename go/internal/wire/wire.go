// Package wire writes a record's values as JSON for the browser, whose
// numbers are exact to 2^53 - 1: an integer past that range travels as its
// text. A map's keys come in sorted order, as a field that lists them, such
// as a key-value field, shows its rows.
package wire

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"io"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/schema"
)

// JavaScript's Number.MAX_SAFE_INTEGER, and how many digits it has.
const (
	maxSafeInteger = 1<<53 - 1
	safeDigits     = 16
)

// Record returns every attribute of record's JSON. A large key is the same
// text that the record's URLs and abilities name (D1).
func Record(record any) (schema.ResourceRecord, error) {
	encoded, err := json.Marshal(record, json.Deterministic(true))
	if err != nil {
		return nil, err
	}
	var attributes schema.ResourceRecord
	if err := json.Unmarshal(encoded, &attributes); err != nil {
		return nil, err
	}
	for column, value := range attributes {
		if attributes[column], err = Value(value); err != nil {
			return nil, err
		}
	}

	return attributes, nil
}

// Value returns value, as the json package wrote it, with each object's
// members in order and each integer past JavaScript's exact ones as its text.
func Value(value jsontext.Value) (jsontext.Value, error) {
	value, err := ordered(value)
	if err != nil || !hasLongNumber(value) {
		return value, err
	}
	decoder := jsontext.NewDecoder(bytes.NewReader(value))
	var out bytes.Buffer
	encoder := jsontext.NewEncoder(&out)
	for {
		token, err := decoder.ReadToken()
		if errors.Is(err, io.EOF) {
			break
		}
		if err != nil {
			return nil, err
		}
		if token.Kind() == '0' && isUnsafeInteger(token.String()) {
			token = jsontext.String(token.String())
		}
		if err := encoder.WriteToken(token); err != nil {
			return nil, err
		}
	}

	return jsontext.Value(bytes.TrimSpace(out.Bytes())), nil
}

// Deterministic reaches only the maps that the encoder writes itself, so a map
// that a type's own MarshalJSON writes, as db.JSON's does, comes in no order.
func ordered(value jsontext.Value) (jsontext.Value, error) {
	if kind := value.Kind(); kind != '{' && kind != '[' {
		return value, nil
	}
	value = value.Clone()
	err := value.Format(jsontext.ReorderRawObjects(true))

	return value, err
}

// Every integer of fewer digits is exact, so most values need no second reading.
func hasLongNumber(value jsontext.Value) bool {
	digits := 0
	for _, char := range value {
		if char < '0' || char > '9' {
			digits = 0
			continue
		}
		if digits++; digits == safeDigits {
			return true
		}
	}

	return false
}

func isUnsafeInteger(literal string) bool {
	if strings.ContainsAny(literal, ".eE") {
		return false
	}
	n, err := strconv.ParseUint(strings.TrimPrefix(literal, "-"), 10, 64)

	// A JSON integer that fails to parse is past even uint64's range.
	return err != nil || n > maxSafeInteger
}
