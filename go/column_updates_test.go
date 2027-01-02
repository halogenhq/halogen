package halogen

import (
	"encoding/json/jsontext"
	"testing"
)

func TestACellKeepsTheChoiceThatItsRecordHolds(t *testing.T) {
	type repair struct {
		Stage  string `json:"stage"`
		Bench  int64  `json:"bench"`
		Helper *int64 `json:"helper"`
	}
	record := &repair{Stage: "done", Bench: 3}
	for _, test := range []struct {
		column, value string
		kept          bool
	}{
		{"stage", `"done"`, true},
		{"stage", `"lost"`, false},
		{"stage", `["done"]`, false},
		{"bench", `"3"`, true},
		{"bench", `3`, true},
		{"helper", `null`, false},
	} {
		if kept, err := holds(record, test.column, jsontext.Value(test.value)); err != nil || kept != test.kept {
			t.Errorf("the record holds %s in its %s column: %v, %v", test.value, test.column, kept, err)
		}
	}
}
