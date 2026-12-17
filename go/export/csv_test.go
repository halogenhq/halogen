package export

import (
	"bytes"
	"errors"
	"io"
	"testing"
)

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
