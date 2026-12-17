package contract

import (
	"encoding/json/v2"
	"fmt"
)

// Decode reads data as the values that encoding/json gives an any.
func Decode(data []byte) (any, error) {
	var value any
	err := json.Unmarshal(data, &value)

	return value, err
}

// Encode writes value with its keys in order, or as fmt prints it when it
// isn't JSON.
func Encode(value any) string {
	data, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		return fmt.Sprintf("%v", value)
	}

	return string(data)
}
