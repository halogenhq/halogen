package wire_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/internal/wire"
)

type stage string

// A grade writes itself as a letter, on its value.
type grade int

func (g grade) MarshalJSON() ([]byte, error) { return json.Marshal(string(rune('A' + int(g)))) }

// A route writes itself on its pointer.
type route struct{ from, to string }

func (r *route) MarshalText() ([]byte, error) { return []byte(r.from + "-" + r.to), nil }

// A secret refuses to be written, so that a test fails if a page reads it.
type secret string

func (secret) MarshalJSON() ([]byte, error) { return nil, errors.New("a hidden column was read") }

type stamps struct {
	CreatedAt time.Time `json:"created_at"`
	Note      string    `json:"note"`
}

type carrier struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

// An insurer writes its own JSON, whose members no field holds.
type insurer struct{ Name string }

func (i insurer) MarshalJSON() ([]byte, error) {
	return json.Marshal(struct {
		Name   string `json:"name"`
		Policy int64  `json:"policy"`
	}{strings.ToUpper(i.Name), 9007199254740993})
}

type parcel struct {
	stamps
	ID        int64          `json:"id"`
	Code      string         `json:"code"`
	Stage     stage          `json:"stage"`
	Grade     grade          `json:"grade"`
	Route     route          `json:"route"`
	Note      *string        `json:"note"`
	Batch     *int64         `json:"batch"`
	Serial    uint64         `json:"serial"`
	Weight    float64        `json:"weight"`
	Fragile   bool           `json:"fragile"`
	SentAt    *time.Time     `json:"sent_at"`
	Meta      map[string]any `json:"meta"`
	Count     *int64         `json:"count,omitzero"`
	Tag       string         `json:"tag,omitempty"`
	Reference int64          `json:"reference,string"`
	DueAt     time.Time      `json:"due_at,omitzero"`
	Pin       string         `json:"-"`
	Carrier   *carrier       `json:"carrier,omitzero"`
	Insurer   *insurer       `json:"insurer,omitzero"`
	Stops     []carrier      `json:"stops,omitzero"`
	Agents    []*carrier     `json:"agents,omitempty"`
}

func delivered() *parcel {
	note, batch := "Keep \"dry\" <b>&", int64(-9007199254740993)
	sent := time.Date(2026, 12, 16, 8, 30, 0, 120_000_000, time.UTC)

	return &parcel{
		stamps: stamps{CreatedAt: sent, Note: "hidden by the parcel's"},
		ID:     9007199254740993, Code: "P-1", Stage: "sent", Grade: 1, Route: route{"HAN", "SGN"},
		Note: &note, Batch: &batch, Serial: 18446744073709551615, Weight: 1.5, Fragile: true, SentAt: &sent,
		Meta: map[string]any{"scan": int64(9007199254740993)}, Count: new(int64(3)), Tag: "gift", Reference: 12, DueAt: sent,
		Pin:     "1234",
		Carrier: &carrier{ID: 9007199254740992, Name: "Swift"}, Insurer: &insurer{Name: "Shield"},
		Stops: []carrier{{ID: 1, Name: "Hue"}, {ID: 2, Name: "Vinh"}}, Agents: []*carrier{{Name: "An"}, nil},
	}
}

func TestAnAttributeIsWhatTheRecordsOwnJSONHolds(t *testing.T) {
	names := []string{
		"id", "code", "stage", "grade", "route", "note", "batch", "serial", "weight", "fragile", "sent_at", "meta", "count",
		"tag", "reference", "due_at", "created_at", "carrier", "insurer", "stops", "agents", "Pin", "pin", "missing",
	}
	for state, record := range map[string]*parcel{"a filled record": delivered(), "a zero record": {Weight: 1e17}} {
		got, err := wire.NewWriter(reflect.TypeFor[parcel]()).Attributes(record, names)
		if err != nil {
			t.Fatalf("%s: %v", state, err)
		}
		whole, err := wire.Record(record)
		if err != nil {
			t.Fatalf("%s: %v", state, err)
		}
		if !reflect.DeepEqual(got, whole) {
			t.Errorf("%s has the attributes\n%v\nnot\n%v", state, got, whole)
		}
	}
}

func TestAWriterWritesEachKindOfValueForTheBrowser(t *testing.T) {
	writer := wire.NewWriter(reflect.TypeFor[parcel]())
	for _, read := range []struct {
		record *parcel
		want   map[string]string
	}{
		{delivered(), map[string]string{
			"id": `"9007199254740993"`, "batch": `"-9007199254740993"`, "serial": `"18446744073709551615"`, "weight": `1.5`,
			"stage": `"sent"`, "grade": `"B"`, "route": `"HAN-SGN"`, "note": `"Keep \"dry\" <b>&"`, "fragile": `true`,
			"sent_at": `"2026-12-16T08:30:00.12Z"`, "meta": `{"scan":"9007199254740993"}`, "count": `3`, "reference": `"12"`,
		}},
		{&parcel{ID: 9007199254740991, Weight: 1e17}, map[string]string{
			"id": `9007199254740991`, "weight": `"100000000000000000"`, "note": `null`, "batch": `null`, "sent_at": `null`,
			"count": ``, "tag": ``, "due_at": ``, "fragile": `false`,
		}},
	} {
		for name, want := range read.want {
			got, err := writer.Attribute(read.record, name)
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if string(got) != want {
				t.Errorf("%s reaches the browser as %s, not %s", name, got, want)
			}
		}
	}
}

func TestARecordsOtherColumnsAreNeverRead(t *testing.T) {
	type member struct {
		Name  string `json:"name"`
		Token secret `json:"token"`
	}
	type team struct {
		Name   string   `json:"name"`
		Token  secret   `json:"token"`
		Lead   *member  `json:"lead,omitzero"`
		Others []member `json:"others,omitzero"`
	}
	writer := wire.NewWriter(reflect.TypeFor[team]())
	record := &team{Name: "Desk", Lead: &member{Name: "An"}, Others: []member{{Name: "Bo"}}}
	row, err := writer.Attributes(record, []string{"name"})
	if err != nil || len(row) != 1 || string(row["name"]) != `"Desk"` {
		t.Errorf("the row is %v, %v", row, err)
	}
	for relation, want := range map[string]string{"lead": `"An"`, "others": `["Bo"]`} {
		if got, err := writer.Related(record, relation, "name"); err != nil || string(got) != want {
			t.Errorf("the name of %s is %s, %v", relation, got, err)
		}
	}
	if _, err := wire.NewWriter(reflect.TypeFor[team]()).Attributes(record, []string{"token"}); err == nil {
		t.Error("the column that refuses to be written is read without its error")
	}
}

func TestARelatedRecordGivesItsColumnAlone(t *testing.T) {
	writer := wire.NewWriter(reflect.TypeFor[parcel]())
	for _, read := range []struct {
		record                 *parcel
		relation, column, want string
	}{
		{delivered(), "carrier", "name", `"Swift"`},
		{delivered(), "carrier", "id", `"9007199254740992"`},
		{delivered(), "carrier", "phone", `null`},
		{delivered(), "insurer", "name", `"SHIELD"`},
		{delivered(), "insurer", "policy", `"9007199254740993"`},
		{delivered(), "stops", "name", `["Hue","Vinh"]`},
		{delivered(), "agents", "name", `["An"]`},
		{delivered(), "missing", "name", `null`},
		{&parcel{}, "carrier", "name", `null`},
		{&parcel{}, "stops", "name", `null`},
		{&parcel{Stops: []carrier{}}, "stops", "name", `[]`},
	} {
		got, err := writer.Related(read.record, read.relation, read.column)
		if err != nil {
			t.Fatalf("%s.%s: %v", read.relation, read.column, err)
		}
		if string(got) != read.want {
			t.Errorf("%s.%s is %s, not %s", read.relation, read.column, got, read.want)
		}
	}
}

func TestATypeThatWritesItsOwnJSONIsReadFromIt(t *testing.T) {
	writer := wire.NewWriter(reflect.TypeFor[insurer]())
	row, err := writer.Attributes(&insurer{Name: "Shield"}, []string{"name", "policy", "Name"})
	if err != nil {
		t.Fatal(err)
	}
	if len(row) != 2 || string(row["name"]) != `"SHIELD"` || string(row["policy"]) != `"9007199254740993"` {
		t.Errorf("the row is %v", row)
	}
	if other, err := writer.Attribute(&insurer{Name: "Aegis"}, "name"); err != nil || string(other) != `"AEGIS"` {
		t.Errorf("the next record's name is %s, %v", other, err)
	}
}

func TestANumberWriterKeepsItsIntegersNumbers(t *testing.T) {
	row, err := wire.NewNumberWriter(reflect.TypeFor[parcel]()).Attributes(delivered(), []string{"id", "serial", "meta"})
	if err != nil {
		t.Fatal(err)
	}
	for name, want := range map[string]string{"id": `9007199254740993`, "serial": `18446744073709551615`, "meta": `{"scan":9007199254740993}`} {
		if string(row[name]) != want {
			t.Errorf("%s is %s, not %s", name, row[name], want)
		}
	}
}

func TestAWrittenValueStaysAsMoreAreWritten(t *testing.T) {
	writer := wire.NewWriter(reflect.TypeFor[parcel]())
	var written []jsontext.Value
	for n := range 400 {
		value, err := writer.Attribute(&parcel{Code: strings.Repeat("x", n)}, "code")
		if err != nil {
			t.Fatal(err)
		}
		written = append(written, value)
	}
	if at := slices.IndexFunc(written, func(value jsontext.Value) bool { return !value.IsValid() }); at >= 0 {
		t.Fatalf("value %d is %s", at, written[at])
	}
	for n, value := range written {
		if string(value) != `"`+strings.Repeat("x", n)+`"` {
			t.Errorf("value %d is %s", n, value)
		}
	}
}
