package export

import (
	"bytes"
	"errors"
	"io"
	"testing"
)

func TestACellThatASpreadsheetWouldRunStartsWithAQuote(t *testing.T) {
	for _, cell := range []string{`=HYPERLINK("http://evil.example","x")`, "+cmd", "-2+3", "@SUM(A1)", "\tx", "\rx", "-inf", "+NaN", "-"} {
		if got := Protect(cell); got != "'"+cell {
			t.Errorf("Protect(%q) = %q, want it after a quote", cell, got)
		}
	}
}

func TestTextAndNumbersStayAsTheyAre(t *testing.T) {
	for _, cell := range []string{"", "Hello", "a=b", "-5", "+42", "-4.2", "+.5", "-1e3", "-2E-7", "42", " =x"} {
		if got := Protect(cell); got != cell {
			t.Errorf("Protect(%q) = %q, want it as it is", cell, got)
		}
	}
}

func TestALineQuotesTheCellsThatNeedIt(t *testing.T) {
	for _, line := range []struct {
		cells []string
		want  string
	}{
		{[]string{"plain", "a, b", `say "hi"`, ""}, "plain,\"a, b\",\"say \"\"hi\"\"\",\r\n"},
		{[]string{"two\nlines", "two\r\nlines", "lone\rreturn"}, "\"two\nlines\",\"two\r\nlines\",\"lone\rreturn\"\r\n"},
		{[]string{" leading", "\ttab", "trailing ", `\.`}, "\" leading\",\"\ttab\",trailing ,\"\\.\"\r\n"},
		{[]string{""}, "\r\n"},
	} {
		if got := Line(line.cells, nil); got != line.want {
			t.Errorf("Line(%q) = %q, want %q", line.cells, got, line.want)
		}
	}
}

func TestALineLeavesItsCellsAsTheyWere(t *testing.T) {
	cells := []string{"=1+1"}
	Line(cells, []bool{true})
	if cells[0] != "=1+1" {
		t.Errorf("the cell is %q after its line, want it as it was", cells[0])
	}
}

func TestAFileStartsWithItsMarkAndItsHeaders(t *testing.T) {
	var file bytes.Buffer
	rows := func(yield func([]Cell, error) bool) {
		_ = yield([]Cell{{Text: "Mai, Lee"}, {Text: "=1+1"}}, nil) && yield([]Cell{{Text: "Ann"}, {Text: "-5"}}, nil)
	}
	if err := (CSV{}).Write(&file, []string{"Name", "Balance"}, []bool{false, true}, rows); err != nil {
		t.Fatal(err)
	}
	if want := "\ufeffName,Balance\r\n\"Mai, Lee\",'=1+1\r\nAnn,-5\r\n"; file.String() != want {
		t.Errorf("the file is %q, want %q", file.String(), want)
	}
}

func TestAFileStopsAtTheErrorOfARow(t *testing.T) {
	failure := errors.New("the connection is lost")
	rows := func(yield func([]Cell, error) bool) { yield(nil, failure) }
	if err := (CSV{}).Write(io.Discard, []string{"Name"}, nil, rows); !errors.Is(err, failure) {
		t.Errorf("Write = %v, want %v", err, failure)
	}
}

func TestEachColumnSaysWhetherItIsProtected(t *testing.T) {
	if got, want := Line([]string{"=1+1", "=1+1"}, []bool{true, false}), "'=1+1,=1+1\r\n"; got != want {
		t.Errorf("Line = %q, want %q", got, want)
	}
}
