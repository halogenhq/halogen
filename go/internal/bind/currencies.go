package bind

import (
	"encoding/json/jsontext"
	"encoding/json/v2"

	"halogenhq.dev/halogen/schema"
)

// WriteEntryCurrencies writes to states, those of entries on record, the
// currencies of its amounts under schema.Currencies.
func WriteEntryCurrencies(states map[string]jsontext.Value, entries []Entry, record any) error {
	currencies := map[string]string{}
	for _, entry := range entries {
		if entry.Currency == nil {
			continue
		}
		if currency := entry.Currency(record); currency != "" {
			currencies[entry.Name] = currency
		}
	}
	if len(currencies) == 0 {
		return nil
	}
	encoded, err := json.Marshal(currencies, json.Deterministic(true))
	states[schema.Currencies] = encoded

	return err
}
