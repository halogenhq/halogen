package imports

import (
	"encoding/hex"
	"encoding/json/v2"
	"errors"
	"os"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/csvfile"
)

var unlimited = bind.ImportLimits{Rows: 100, Columns: 10, CellBytes: 64}

func rows(t *testing.T, data string, offset int) [][]string {
	t.Helper()
	read, err := read([]byte(data), nil, offset, unlimited, maxBytes, nil)
	if err != nil {
		t.Fatal(err)
	}

	return read
}

func refusal(t *testing.T, data string, limits bind.ImportLimits) *bind.ImportRefusal {
	t.Helper()
	_, err := read([]byte(data), nil, 0, limits, maxBytes, nil)
	refused, ok := errors.AsType[*bind.ImportRefusal](err)
	if !ok {
		t.Fatalf("read(%q) = %v, want a refusal", data, err)
	}

	return refused
}

func TestAFileReadsAsEveryLanguageReadsIt(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/csv-files.json")
	if err != nil {
		t.Fatal(err)
	}
	var files struct {
		Cases []struct {
			Name         string     `json:"name"`
			Text         string     `json:"text"`
			HeaderOffset int        `json:"headerOffset"`
			Rows         [][]string `json:"rows"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &files); err != nil {
		t.Fatal(err)
	}
	if len(files.Cases) == 0 {
		t.Fatal("csv-files.json has no cases")
	}
	for _, c := range files.Cases {
		t.Run(c.Name, func(t *testing.T) {
			got, err := readCSV([]byte(c.Text), nil, c.HeaderOffset, unlimited)
			if c.Rows == nil {
				if refused, ok := errors.AsType[*bind.ImportRefusal](err); !ok || refused.Reason != "unreadable" {
					t.Fatalf("rows = %q, error = %v, want it refused as unreadable", got, err)
				}

				return
			}
			if err != nil || !slices.EqualFunc(got, c.Rows, slices.Equal) {
				t.Errorf("rows = %q, error = %v, want %q", got, err, c.Rows)
			}
		})
	}
}

func TestACellThatAnExportWroteReadsAsItsText(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/csv-cells.json")
	if err != nil {
		t.Fatal(err)
	}
	var cells struct {
		Cases []struct {
			Text    string `json:"text"`
			Written string `json:"written"`
		} `json:"cases"`
	}
	if err := json.Unmarshal(file, &cells); err != nil {
		t.Fatal(err)
	}
	if len(cells.Cases) == 0 {
		t.Fatal("csv-cells.json has no cases")
	}
	for _, c := range cells.Cases {
		if got := csvfile.Protect(c.Text); got != c.Written {
			t.Errorf("Protect(%q) = %q, want %q", c.Text, got, c.Written)
		}
		data := "Cell,Note\r\n" + csvfile.Line([]string{c.Text, "note"}, []bool{true, true})
		if got, err := readCSV([]byte(data), nil, 0, unlimited); err != nil || !slices.Equal(got[1], []string{c.Text, "note"}) {
			t.Errorf("%q reads as %q, %v, want %q", data, got, err, c.Text)
		}
	}
}

func TestAQuotedCellHoldsAnyNumberOfSeparators(t *testing.T) {
	commas := strings.Repeat(",", 17_000)
	got, err := readCSV([]byte("Item,Notes\n\""+commas+"\",\""+commas+"\"\n"), nil, 0, bind.ImportLimits{Rows: MaxRows, Columns: maxColumns, CellBytes: maxCellBytes})
	if err != nil {
		t.Fatal(err)
	}
	want := [][]string{{"Item", "Notes"}, {commas, commas}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("the file reads as %d rows, not its header and a row of two cells of commas", len(got))
	}
}

func TestAFileDecodesAsEveryLanguageDecodesIt(t *testing.T) {
	file, err := os.ReadFile("../../conformance/vectors/csv-encodings.json")
	if err != nil {
		t.Fatal(err)
	}
	type decoded struct {
		Name        string  `json:"name"`
		CSVEncoding string  `json:"csvEncoding"`
		Bytes       string  `json:"bytes"`
		Text        *string `json:"text"`
	}
	var cases struct {
		Encodings []decoded `json:"encodings"`
		Refused   []string  `json:"refused"`
		Files     []decoded `json:"files"`
	}
	if err := json.Unmarshal(file, &cases); err != nil {
		t.Fatal(err)
	}
	if len(cases.Encodings) == 0 || len(cases.Refused) == 0 || len(cases.Files) == 0 {
		t.Fatal("csv-encodings.json lacks cases")
	}
	for i := range cases.Encodings {
		cases.Encodings[i].CSVEncoding = cases.Encodings[i].Name
	}
	for _, c := range append(cases.Encodings, cases.Files...) {
		t.Run(c.Name, func(t *testing.T) {
			data, err := hex.DecodeString(c.Bytes)
			if err != nil {
				t.Fatal(err)
			}
			legacy, known := legacyEncoding(c.CSVEncoding)
			if !known && c.CSVEncoding != "" {
				t.Fatalf("no encoding is named %q", c.CSVEncoding)
			}
			got, ok := decode(data, legacy)
			switch {
			case c.Text == nil && ok:
				t.Errorf("the file reads as %q, want it refused", got)
			case c.Text != nil && (!ok || got != *c.Text):
				t.Errorf("the file reads as %q, %t, want %q", got, ok, *c.Text)
			}
		})
	}
	for _, name := range cases.Refused {
		if _, ok := legacyEncoding(name); ok {
			t.Errorf("%q is taken for an encoding", name)
		}
	}
}

func TestAFileThatBreaksACapIsRefused(t *testing.T) {
	for _, refused := range []struct {
		data   string
		limits bind.ImportLimits
		reason string
	}{
		{"Email\n", unlimited, "empty"},
		{"Email\na\nb\nc\n", bind.ImportLimits{Rows: 3, Columns: 10, CellBytes: 64}, "too_many_rows"},
		{"a,b,c\n1,2,3\n", bind.ImportLimits{Rows: 10, Columns: 2, CellBytes: 64}, "too_many_columns"},
		{"a,b\n\"1,2\",\"3,4\",\"5\"\n", bind.ImportLimits{Rows: 10, Columns: 2, CellBytes: 64}, "too_many_columns"},
		{"Email\nshort\nmuch too long\n", bind.ImportLimits{Rows: 10, Columns: 10, CellBytes: 8}, "cell_too_long"},
	} {
		if got := refusal(t, refused.data, refused.limits); got.Reason != refused.reason {
			t.Errorf("read(%q) refuses it as %s, want %s", refused.data, got.Reason, refused.reason)
		}
	}
	for _, wide := range []string{strings.Repeat(",", 16<<20), `5" pipe` + strings.Repeat(",", 16<<20), strings.Repeat("\"\n\",", 4<<20)} {
		_, err := readCSV([]byte(wide), nil, 0, bind.ImportLimits{Rows: MaxRows, Columns: maxColumns, CellBytes: maxCellBytes})
		if refused, ok := errors.AsType[*bind.ImportRefusal](err); !ok || refused.Reason != "too_many_columns" {
			t.Errorf("a row of %d commas answers %v, want too_many_columns", strings.Count(wide, ","), err)
		}
	}
	if got := refusal(t, "Email\nshort\nmuch too long\n", bind.ImportLimits{Rows: 10, Columns: 10, CellBytes: 8}); got.Row != 3 {
		t.Errorf("the long cell is in row %d, want 3", got.Row)
	}
}
