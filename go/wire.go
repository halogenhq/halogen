package halogen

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

// maxSafeInteger is JavaScript's Number.MAX_SAFE_INTEGER, the largest
// integer that a JavaScript number holds exactly.
const maxSafeInteger = 1<<53 - 1

// wireRecord returns record's attributes as the browser receives them, by
// their columns: an integer that a JavaScript number can't hold exactly
// becomes its text (D1), so that a large key reaches the page as the same
// route key that the record's URLs and its abilities name.
func wireRecord(record any) (schema.ResourceRecord, error) {
	encoded, err := json.Marshal(record)
	if err != nil {
		return nil, err
	}
	var attributes schema.ResourceRecord
	if err := json.Unmarshal(encoded, &attributes); err != nil {
		return nil, err
	}

	return attributes, toWire(attributes)
}

// toWire converts each of record's values as the browser receives it.
func toWire(record schema.ResourceRecord) error {
	for column, value := range record {
		converted, err := wireValue(value)
		if err != nil {
			return err
		}
		record[column] = converted
	}

	return nil
}

// wireValue returns value with every integer past Number.MAX_SAFE_INTEGER,
// either way, written as its text, in arrays and objects too. Every other
// value stays as it is.
func wireValue(value jsontext.Value) (jsontext.Value, error) {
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

// isUnsafeInteger reports whether the JSON number literal is an integer that
// a JavaScript number can't hold exactly.
func isUnsafeInteger(literal string) bool {
	if strings.ContainsAny(literal, ".eE") {
		return false
	}
	n, err := strconv.ParseUint(strings.TrimPrefix(literal, "-"), 10, 64)

	// A JSON integer that fails to parse is past even uint64's range.
	return err != nil || n > maxSafeInteger
}
