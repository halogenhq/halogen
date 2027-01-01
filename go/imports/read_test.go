package imports

import (
	"errors"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
)

// sheet stands in for the panel's workbook reader with the rows of a sheet.
type sheet struct {
	rows  [][]string
	asked *bind.ImportLimits
}

func (s sheet) ReadWorkbook(_ []byte, limits bind.ImportLimits) ([][]string, error) {
	*s.asked = limits

	return s.rows, nil
}

func TestAWorkbookIsReadByThePanelsReaderPastItsHeaderOffsetWithinTheImportsBytes(t *testing.T) {
	data := append(slices.Clone(workbookSignature), "the rest of the archive"...)
	limits := bind.ImportLimits{Rows: 10, Columns: 5, CellBytes: 64, Unpacked: 1 << 20}
	var asked bind.ImportLimits
	reader := sheet{rows: [][]string{{"Meetup sign-ups"}, {"Email"}, {"mai@example.com"}}, asked: &asked}

	got, err := read(data, nil, 1, limits, maxBytes, reader)
	if want := [][]string{{"Email"}, {"mai@example.com"}}; err != nil || !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, %v, want %q", got, err, want)
	}
	if asked != limits {
		t.Errorf("the reader is asked for %+v, want %+v", asked, limits)
	}
	_, err = read(data, nil, 0, limits, int64(len(data)-1), reader)
	if refused, ok := errors.AsType[*bind.ImportRefusal](err); !ok || refused.Reason != "too_large" {
		t.Errorf("a workbook past the import's bytes is refused with %v", err)
	}
}

func TestAWorkbookIsUnreadableInAPanelWithoutAReader(t *testing.T) {
	data := append(slices.Clone(workbookSignature), "the rest of the archive"...)
	_, err := read(data, nil, 0, unlimited, maxBytes, nil)
	if refused, ok := errors.AsType[*bind.ImportRefusal](err); !ok || refused.Reason != "unreadable" {
		t.Errorf("a workbook without a reader is refused with %v", err)
	}
}
