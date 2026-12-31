package wire_test

import (
	"encoding/json/v2"
	"testing"

	"halogenhq.dev/halogen/internal/wire"
)

type carrier struct {
	ID    int64   `json:"id"`
	Name  string  `json:"name"`
	Phone *string `json:"phone"`
}

type parcel struct {
	ID      int64          `json:"id"`
	Batch   *int64         `json:"batch"`
	Serial  uint64         `json:"serial"`
	Meta    map[string]any `json:"meta"`
	Code    string         `json:"code"`
	Pin     string         `json:"pin"`
	Carrier *carrier       `json:"carrier,omitzero"`
	Stops   []carrier      `json:"stops,omitzero"`
	Agents  []*carrier     `json:"agents,omitempty"`
	Escaped string         `json:"the\tsize,omitzero"`
}

func sent() *parcel {
	return &parcel{
		ID: 9007199254740993, Batch: new(int64(-9007199254740993)), Serial: 18446744073709551615,
		Meta: map[string]any{"scan": int64(9007199254740993)}, Code: "P-1", Pin: "1234",
		Carrier: &carrier{ID: 9007199254740992, Name: "Swift"},
		Stops:   []carrier{{ID: 1, Name: "Hue"}, {ID: 2, Name: "Vinh", Phone: new("0238")}}, Agents: []*carrier{{Name: "An"}, nil},
	}
}

func TestALongIntegerIsItsTextForTheBrowserAndANumberInAFile(t *testing.T) {
	for _, write := range []struct {
		to     string
		writer *wire.Writer
		record *parcel
		want   map[string]string
	}{
		{"the browser", wire.NewWriter(), sent(), map[string]string{
			"id": `"9007199254740993"`, "batch": `"-9007199254740993"`, "serial": `"18446744073709551615"`, "meta": `{"scan":"9007199254740993"}`,
		}},
		{"the browser", wire.NewWriter(), &parcel{ID: 9007199254740991}, map[string]string{"id": `9007199254740991`, "batch": `null`}},
		{"a file", wire.NewNumberWriter(), sent(), map[string]string{
			"id": `9007199254740993`, "batch": `-9007199254740993`, "serial": `18446744073709551615`, "meta": `{"scan":9007199254740993}`,
		}},
	} {
		for name, want := range write.want {
			if got, err := write.writer.Attribute(write.record, name); err != nil || string(got) != want {
				t.Errorf("%s reaches %s as %s, %v, not %s", name, write.to, got, err, want)
			}
		}
	}
}

func TestARecordsOtherColumnsAreLeftOut(t *testing.T) {
	writer := wire.NewWriter()
	if _, err := writer.Attribute(sent(), "pin"); err != nil {
		t.Fatal(err)
	}
	row, err := writer.Attributes(sent(), []string{"code", "missing"})
	if err != nil {
		t.Fatal(err)
	}
	if got, err := json.Marshal(row); err != nil || string(got) != `{"code":"P-1"}` {
		t.Errorf("the row is %s, %v", got, err)
	}
}

func TestARelatedRecordGivesItsColumnAlone(t *testing.T) {
	writer := wire.NewWriter()
	for _, read := range []struct {
		record                 *parcel
		relation, column, want string
	}{
		{sent(), "carrier", "name", `"Swift"`},
		{sent(), "carrier", "id", `"9007199254740992"`},
		{sent(), "carrier", "phone", `null`},
		{sent(), "stops", "name", `["Hue","Vinh"]`},
		{sent(), "stops", "phone", `["0238"]`},
		{sent(), "agents", "name", `["An"]`},
		{sent(), "agents", "phone", `[]`},
		{sent(), "missing", "name", `null`},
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

func TestAWrittenValueStaysAsTheNextRecordIsWritten(t *testing.T) {
	writer := wire.NewWriter()
	first, err := writer.Attribute(&parcel{Code: "first"}, "code")
	if err != nil {
		t.Fatal(err)
	}
	second, err := writer.Attribute(&parcel{Code: "other"}, "code")
	if err != nil {
		t.Fatal(err)
	}
	stops, err := writer.Related(sent(), "stops", "name")
	if err != nil {
		t.Fatal(err)
	}
	if _, err := writer.Related(&parcel{Stops: []carrier{{Name: "Da Lat"}}}, "stops", "name"); err != nil {
		t.Fatal(err)
	}
	if string(first) != `"first"` || string(second) != `"other"` || string(stops) != `["Hue","Vinh"]` {
		t.Errorf("the codes are %s and %s, and the stops %s", first, second, stops)
	}
}

func TestARecordWhoseJSONIsNoObjectIsRefused(t *testing.T) {
	if row, err := wire.NewWriter().Attributes(&[]int{1}, []string{"id"}); err == nil {
		t.Errorf("a list reads as the row %v", row)
	}
}

func TestTheColumnsOfOneRelationshipReadTogetherAndBesideTheWholeOfIt(t *testing.T) {
	writer := wire.NewNumberWriter()
	for range 2 {
		for _, read := range []struct{ relation, column, want string }{
			{"carrier", "id", `9007199254740992`},
			{"carrier", "name", `"Swift"`},
			{"stops", "id", `[1,2]`},
			{"stops", "name", `["Hue","Vinh"]`},
			{"stops", "phone", `["0238"]`},
		} {
			if got, err := writer.Related(sent(), read.relation, read.column); err != nil || string(got) != read.want {
				t.Errorf("%s.%s is %s, %v, not %s", read.relation, read.column, got, err, read.want)
			}
		}
		// The next round reads the columns of relationships that the writer also keeps whole.
		if got, err := writer.Attribute(sent(), "stops"); err != nil || string(got) != `[{"id":1,"name":"Hue","phone":null},{"id":2,"name":"Vinh","phone":"0238"}]` {
			t.Errorf("the stops are %s, %v", got, err)
		}
	}
}

func TestAnAttributeWhoseNameIsEscapedReadsByIt(t *testing.T) {
	if got, err := wire.NewWriter().Attribute(&parcel{Escaped: "S"}, "the\tsize"); err != nil || string(got) != `"S"` {
		t.Errorf("the size is %s, %v", got, err)
	}
}
