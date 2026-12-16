package halogentest

import (
	"errors"
	"strings"
	"testing"

	"halogenhq.dev/halogen/export"
)

func TestTheFakeExportFormatWritesALineForEachRowAndRecordsTheFile(t *testing.T) {
	var format export.Format = NewFakeExportFormat("json-lines", "jsonl")
	fake := format.(*FakeExportFormat)
	fake.AssertNothingWritten(t)

	var file strings.Builder
	err := format.Write(&file, []string{"Email", "Issues"}, []bool{true, true}, func(yield func([]export.Cell, error) bool) {
		_ = yield([]export.Cell{{Text: "ann@example.com"}, {Text: "3", IsNumber: true}}, nil) &&
			yield([]export.Cell{{Text: "minh@example.com"}, {Text: ""}}, nil)
	})
	if want := "[\"ann@example.com\",\"3\"]\n[\"minh@example.com\",\"\"]\n"; err != nil || file.String() != want {
		t.Errorf("the file is %q, %v, not %q", file.String(), err, want)
	}
	fake.AssertWrote(t, []string{"Email", "Issues"}, 2)
}

func TestTheFakeExportFormatStopsAtARowThatFails(t *testing.T) {
	format, timeout := NewFakeExportFormat("json-lines", "jsonl"), errors.New("timeout")
	err := format.Write(&strings.Builder{}, []string{"Email"}, nil, func(yield func([]export.Cell, error) bool) {
		_ = yield([]export.Cell{{Text: "ann@example.com"}}, nil) && yield(nil, timeout)
	})
	if !errors.Is(err, timeout) {
		t.Errorf("the file ends with %v", err)
	}
	format.AssertWrote(t, []string{"Email"}, 1)
}
