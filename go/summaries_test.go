package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"testing"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestASourcesRecordsSumUpAsTheDatabaseSumsUpAQuerys(t *testing.T) {
	summaries := map[string][]bind.Summary{
		"views": {
			{Kind: schema.SummaryKindSum, Type: reflect.TypeFor[int64](), Integer: true},
			{Kind: schema.SummaryKindAverage, Type: reflect.TypeFor[int64](), Integer: true},
			{Kind: schema.SummaryKindCount, Type: reflect.TypeFor[int64]()},
		},
		"modified_at": {{Kind: schema.SummaryKindRange, Type: reflect.TypeFor[time.Time]()}},
		"name":        {{Kind: schema.SummaryKindRange, Type: reflect.TypeFor[string]()}},
	}
	rows := []schema.ResourceRecord{
		{"views": jsontext.Value(`"9007199254740993"`), "modified_at": jsontext.Value(`"2026-11-20T18:00:00+07:00"`), "name": jsontext.Value(`"b.jpg"`)},
		{"views": jsontext.Value(`1`), "modified_at": jsontext.Value(`"2026-11-20T12:00:00Z"`), "name": jsontext.Value(`"a.jpg"`)},
		{"views": jsontext.Value(`null`), "modified_at": jsontext.Value(`null`), "name": jsontext.Value(`null`)},
	}
	summed, err := summarizeRecords(summaries, rows)
	if err != nil {
		t.Fatal(err)
	}
	written, err := json.Marshal(summed, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	const want = `{"modified_at":{"range":{"max":"2026-11-20T12:00:00Z","min":"2026-11-20T18:00:00+07:00"}},"name":{"range":{"max":"b.jpg","min":"a.jpg"}},"views":{"average":4503599627370497,"count":2,"sum":"9007199254740994"}}`
	if string(written) != want {
		t.Errorf("the records sum up as %s", written)
	}

	none, err := summarizeRecords(summaries, nil)
	if err != nil {
		t.Fatal(err)
	}
	if written, _ := json.Marshal(none, json.Deterministic(true)); string(written) != `{"modified_at":{"range":{"max":null,"min":null}},"name":{"range":{"max":null,"min":null}},"views":{"average":null,"count":0,"sum":0}}` {
		t.Errorf("no records sum up as %s", written)
	}
}

func TestADecimalsRecordsSumUpExactly(t *testing.T) {
	decimal := reflect.TypeFor[numeric.Decimal]()
	summaries := map[string][]bind.Summary{"total": {
		{Kind: schema.SummaryKindSum, Type: decimal}, {Kind: schema.SummaryKindAverage, Type: decimal}, {Kind: schema.SummaryKindRange, Type: decimal},
	}}
	records := []schema.ResourceRecord{{"total": jsontext.Value(`"10.10"`)}, {"total": jsontext.Value(`"10.15"`)}, {"total": jsontext.Value(`null`)}}
	for want, records := range map[string][]schema.ResourceRecord{
		`{"total":{"average":"10.13","range":{"max":"10.15","min":"10.10"},"sum":"20.25"}}`: records,
		`{"total":{"average":null,"range":{"max":null,"min":null},"sum":"0"}}`:              nil,
	} {
		summed, err := summarizeRecords(summaries, records)
		if err != nil {
			t.Fatal(err)
		}
		if written, _ := json.Marshal(summed, json.Deterministic(true)); string(written) != want {
			t.Errorf("the records sum up as %s, want %s", written, want)
		}
	}
}
