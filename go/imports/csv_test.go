package imports

import (
	"errors"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

var unlimited = bind.ImportLimits{Rows: 100, Columns: 10, CellBytes: 64}

func rows(t *testing.T, data string, offset int) [][]string {
	t.Helper()
	read, err := read([]byte(data), offset, unlimited, maxBytes, nil)
	if err != nil {
		t.Fatal(err)
	}

	return read
}

func refusal(t *testing.T, data string, limits bind.ImportLimits) *bind.ImportRefusal {
	t.Helper()
	_, err := read([]byte(data), 0, limits, maxBytes, nil)
	refused, ok := errors.AsType[*bind.ImportRefusal](err)
	if !ok {
		t.Fatalf("read(%q) = %v, want a refusal", data, err)
	}

	return refused
}

func TestAFileReadsItsQuotedCellsAndSkipsBlankRows(t *testing.T) {
	got := rows(t, "\ufeffEmail,Name\r\n\r\nmai@example.com,\"Mai, \"\"Lee\"\"\"\r\nann@example.com,\"two\nlines\"\n", 0)
	want := [][]string{{"Email", "Name"}, {"mai@example.com", `Mai, "Lee"`}, {"ann@example.com", "two\nlines"}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, want %q", got, want)
	}
}

func TestAQuoteWithinACellIsText(t *testing.T) {
	got := rows(t, "Item,Size\npipe,5\"\na\"b\",\"c, \"\"d\"\"\"\n", 0)
	want := [][]string{{"Item", "Size"}, {"pipe", `5"`}, {`a"b"`, `c, "d"`}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, want %q", got, want)
	}
}

func TestAQuotedCellHoldsAnyNumberOfSeparators(t *testing.T) {
	commas := strings.Repeat(",", 17_000)
	got, err := readCSV([]byte("Item,Notes\n\""+commas+"\",\""+commas+"\"\n"), 0, bind.ImportLimits{Rows: MaxRows, Columns: maxColumns, CellBytes: maxCellBytes})
	if err != nil {
		t.Fatal(err)
	}
	want := [][]string{{"Item", "Notes"}, {commas, commas}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("the file reads as %d rows, not its header and a row of two cells of commas", len(got))
	}
}

func TestALineBreakInAQuotedCellReadsAsANewline(t *testing.T) {
	got := rows(t, "Name,Notes\r\nMai,\"two\r\nlines\"\r\n,\r\nAnn,", 0)
	want := [][]string{{"Name", "Notes"}, {"Mai", "two\nlines"}, {"Ann", ""}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, want %q", got, want)
	}
}

func TestTheSeparatorIsTheOneTheHeaderHoldsTheMostOf(t *testing.T) {
	got := rows(t, "Sheet title\nEmail;Name;Note\nmai@example.com;Mai;a, b\n", 1)
	if want := []string{"mai@example.com", "Mai", "a, b"}; !slices.Equal(got[1], want) {
		t.Errorf("row = %q, want %q", got[1], want)
	}
}

func TestAWindowsFileIsReadAsWindows1252(t *testing.T) {
	got := rows(t, "Name\nJos\xe9\n", 0)
	if got[1][0] != "José" {
		t.Errorf("cell = %q, want José", got[1][0])
	}
}

func TestAFileThatBreaksACapIsRefused(t *testing.T) {
	for _, refused := range []struct {
		data   string
		limits bind.ImportLimits
		reason string
	}{
		{"Email\n\"open", unlimited, "unreadable"},
		{"Email\n\"mai\"@example.com\n", unlimited, "unreadable"},
		{"Item,Size\npipe,5\"\nother,\"unfinished", unlimited, "unreadable"},
		{"Item,Size\npipe,5\"\nvalve,\"unfinished\nbolt,3\n", unlimited, "unreadable"},
		{"Item,Size\npipe,5\"\nvalve,\"3\" wide\n", unlimited, "unreadable"},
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
		_, err := readCSV([]byte(wide), 0, bind.ImportLimits{Rows: MaxRows, Columns: maxColumns, CellBytes: maxCellBytes})
		if refused, ok := errors.AsType[*bind.ImportRefusal](err); !ok || refused.Reason != "too_many_columns" {
			t.Errorf("a row of %d commas answers %v, want too_many_columns", strings.Count(wide, ","), err)
		}
	}
	if got := refusal(t, "Email\nshort\nmuch too long\n", bind.ImportLimits{Rows: 10, Columns: 10, CellBytes: 8}); got.Row != 3 {
		t.Errorf("the long cell is in row %d, want 3", got.Row)
	}
}
