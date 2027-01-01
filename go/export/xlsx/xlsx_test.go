package xlsx

import (
	"bytes"
	"iter"
	"reflect"
	"strings"
	"testing"

	"github.com/xuri/excelize/v2"

	"halogenhq.dev/halogen/export"
)

func rowsOf(rows ...[]export.Cell) iter.Seq2[[]export.Cell, error] {
	return func(yield func([]export.Cell, error) bool) {
		for _, row := range rows {
			if !yield(row, nil) {
				return
			}
		}
	}
}

func TestAWorkbookHoldsTheHeaderAndTheRowsWithTheirNumbers(t *testing.T) {
	var file bytes.Buffer
	rows := rowsOf(
		[]export.Cell{{Text: "Ann"}, {Text: "42", IsNumber: true}, {Text: "=1+1"}},
		[]export.Cell{{Text: "Lee"}, {Text: "9007199254740993", IsNumber: true}, {Text: "1234567890.123456789", IsNumber: true}},
		[]export.Cell{{Text: "Mai"}, {Text: "1.50", IsNumber: true}, {Text: strings.Repeat("a", excelize.TotalCellChars+5)}},
	)
	if err := write(&file, []string{"Name", "Count", "Note"}, rows, 2); err != nil {
		t.Fatal(err)
	}
	workbook, err := excelize.OpenReader(&file)
	if err != nil {
		t.Fatal(err)
	}
	if sheets := workbook.GetSheetList(); !reflect.DeepEqual(sheets, []string{"Sheet1", "Sheet2"}) {
		t.Fatalf("the sheets are %v", sheets)
	}
	first, _ := workbook.GetRows("Sheet1")
	if want := [][]string{{"Name", "Count", "Note"}, {"Ann", "42", "=1+1"}, {"Lee", "9007199254740993", "1234567890.123456789"}}; !reflect.DeepEqual(first, want) {
		t.Errorf("the first sheet holds %q, want %q", first, want)
	}
	// A cell without a type holds a number.
	if kind, _ := workbook.GetCellType("Sheet1", "B2"); kind != excelize.CellTypeUnset && kind != excelize.CellTypeNumber {
		t.Errorf("an exact number is a cell of type %v", kind)
	}
	for _, cell := range []string{"B3", "C3"} {
		if kind, _ := workbook.GetCellType("Sheet1", cell); kind != excelize.CellTypeInlineString && kind != excelize.CellTypeSharedString {
			t.Errorf("a number past what Excel holds exactly is a cell of type %v", kind)
		}
	}
	if formula, _ := workbook.GetCellFormula("Sheet1", "C2"); formula != "" {
		t.Errorf("a cell holds the formula %q", formula)
	}
	if amount, _ := workbook.GetCellValue("Sheet2", "B2"); amount != "1.5" {
		t.Errorf("an amount with its decimals is %q, not the number", amount)
	}
	second, _ := workbook.GetRows("Sheet2")
	if len(second) != 2 || second[0][0] != "Name" || len(second[1][2]) != excelize.TotalCellChars {
		t.Errorf("the second sheet holds %d rows, its last cell %d characters", len(second), len(second[1][2]))
	}
}
