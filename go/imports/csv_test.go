package imports

import (
	"errors"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

var unlimited = caps{rows: 100, columns: 10, cellBytes: 64}

func rows(t *testing.T, data string, offset int) [][]string {
	t.Helper()
	read, err := read([]byte(data), offset, unlimited, MaxBytes)
	if err != nil {
		t.Fatal(err)
	}

	return read
}

func refusal(t *testing.T, data string, limits caps) *bind.ImportRefusal {
	t.Helper()
	_, err := read([]byte(data), 0, limits, MaxBytes)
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
		limits caps
		reason string
	}{
		{"Email\n\"open", unlimited, "unreadable"},
		{"Email\n", unlimited, "empty"},
		{"Email\na\nb\nc\n", caps{rows: 3, columns: 10, cellBytes: 64}, "too_many_rows"},
		{"a,b,c\n1,2,3\n", caps{rows: 10, columns: 2, cellBytes: 64}, "too_many_columns"},
		{"Email\nshort\nmuch too long\n", caps{rows: 10, columns: 10, cellBytes: 8}, "cell_too_long"},
	} {
		if got := refusal(t, refused.data, refused.limits); got.Reason != refused.reason {
			t.Errorf("read(%q) refuses it as %s, want %s", refused.data, got.Reason, refused.reason)
		}
	}
	if got := refusal(t, "Email\nshort\nmuch too long\n", caps{rows: 10, columns: 10, cellBytes: 8}); got.Row != 3 {
		t.Errorf("the long cell is in row %d, want 3", got.Row)
	}
}
