package table_test

import (
	"encoding/json/v2"
	"strings"
	"testing"

	"halogenhq.dev/halogen/table"
)

type ledger struct {
	ID       int64    `json:"id"`
	Title    string   `json:"title"`
	Fee      *int64   `json:"fee"`
	Rating   float64  `json:"rating"`
	Approved bool     `json:"approved"`
	Tags     []string `json:"tags"`
}

func TestAColumnCarriesItsSummariesIntoTheSchema(t *testing.T) {
	probe, l := bindProbe[ledger]()
	bound, err := table.New(
		table.NewTextColumn(&l.Fee).Summarize(table.NewSum().Label("Total fees").Locale("vi-VN"), table.NewAverage()),
		table.NewTextColumn(&l.Title).Summarize(table.NewRange(), table.NewCount()),
	).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`"summarizers":[{"kind":"sum","label":"Total fees","locale":"vi-VN"},{"kind":"average"}]`,
		`"summarizers":[{"kind":"range"},{"kind":"count"}]`,
	} {
		if !strings.Contains(string(encoded), want) {
			t.Errorf("the columns %s hold no %s", encoded, want)
		}
	}
	if fee := bound.Summaries["fee"]; len(fee) != 2 || !fee[0].Integer {
		t.Errorf("the list sums the fees as %+v", fee)
	}
}

func TestASummaryTakesOnlyTheValuesItComputes(t *testing.T) {
	for want, build := range map[string]func(l *ledger) *table.TextColumn{
		"holds no number, which its sum summary needs": func(l *ledger) *table.TextColumn { return table.NewTextColumn(&l.Title).Summarize(table.NewSum()) },
		"holds no number, which its average summary needs": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Approved).Summarize(table.NewAverage())
		},
		"holds no number, text or moment, which its range summary needs": func(l *ledger) *table.TextColumn { return table.NewTextColumn(&l.Tags).Summarize(table.NewRange()) },
		"with two sum summaries: keep one": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Rating).Summarize(table.NewSum(), table.NewSum())
		},
		"the locale of the count summary": func(l *ledger) *table.TextColumn {
			return table.NewTextColumn(&l.Rating).Summarize(table.NewCount().Locale("vi_VN"))
		},
	} {
		probe, l := bindProbe[ledger]()
		if _, err := table.New(build(l)).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the table binds with %v, not a problem that says %q", err, want)
		}
	}
}
