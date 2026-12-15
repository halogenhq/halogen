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

// JavaScript's Number.MAX_SAFE_INTEGER.
const maxSafeInteger = 1<<53 - 1

// A large key must reach the page as the same text that the record's URLs and abilities name (D1).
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

func isUnsafeInteger(literal string) bool {
	if strings.ContainsAny(literal, ".eE") {
		return false
	}
	n, err := strconv.ParseUint(strings.TrimPrefix(literal, "-"), 10, 64)

	// A JSON integer that fails to parse is past even uint64's range.
	return err != nil || n > maxSafeInteger
}
