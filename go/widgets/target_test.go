package widgets

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestAStatFillsABarTowardItsTarget(t *testing.T) {
	tests := map[string]struct {
		stat *Stat
		want string
	}{
		"a number":                    {NewStat("Seats", 52).Target(80), `{"maxValue":80}`},
		"the text of an exact number": {NewStat("Sales", "9007199254740993").Target("9007199254740995"), `{"maxValue":"9007199254740995"}`},
		"worse the closer":            {NewStat("Storage", 52).Target(80).LowerIsBetter(), `{"maxValue":80,"thresholds":[{"color":"warning","from":75},{"color":"danger","from":100}]}`},
		"its own colors": {
			NewStat("Seats", 52).Target(80).Thresholds(schema.ProgressThreshold{From: 100, Color: schema.ColorInfo}),
			`{"maxValue":80,"thresholds":[{"color":"info","from":100}]}`,
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			shown := NewStatsOverview(test.stat).Schema(t.Context()).Stats[0]
			encoded, err := json.Marshal(shown.Progress, json.Deterministic(true))
			if err != nil {
				t.Fatal(err)
			}
			if string(encoded) != test.want {
				t.Errorf("the progress is %s, want %s", encoded, test.want)
			}
		})
	}
}
