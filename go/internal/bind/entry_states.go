package bind

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"

	"halogenhq.dev/halogen/schema"
)

// WriteEntryStates writes to states, those of entries on record, what the
// functions of each entry give record under schema.EntryStatesKey.
func WriteEntryStates(ctx context.Context, states map[string]jsontext.Value, entries []Entry, record any) error {
	given := map[string]schema.EntryState{}
	for _, entry := range entries {
		if entry.OnRecord == nil {
			continue
		}
		if state := entry.OnRecord(ctx, record); state != (schema.EntryState{}) {
			given[entry.Name] = state
		}
	}
	if len(given) == 0 {
		return nil
	}
	encoded, err := json.Marshal(given, json.Deterministic(true))
	states[schema.EntryStatesKey] = encoded

	return err
}
