package imports

import (
	"errors"
	"math"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/xuri/excelize/v2"

	"halogenhq.dev/halogen/internal/bind"
)

var uncapped = caps{rows: math.MaxInt, columns: math.MaxInt, cellBytes: math.MaxInt}

// workbook returns a workbook whose first sheet write fills, followed by
// another sheet.
func workbook(t *testing.T, write func(file *excelize.File, sheet string)) []byte {
	t.Helper()
	file := excelize.NewFile()
	defer func() {
		if err := file.Close(); err != nil {
			t.Error(err)
		}
	}()
	write(file, "Sheet1")
	if _, err := file.NewSheet("Sheet2"); err != nil {
		t.Fatal(err)
	}
	set(t, file, "Sheet2", "A1", "Another sheet")
	written, err := file.WriteToBuffer()
	if err != nil {
		t.Fatal(err)
	}

	return written.Bytes()
}

func set(t *testing.T, file *excelize.File, sheet, cell string, value any) {
	t.Helper()
	if err := file.SetCellValue(sheet, cell, value); err != nil {
		t.Fatal(err)
	}
}

func refusalOf(t *testing.T, err error) *bind.ImportRefusal {
	t.Helper()
	refused, ok := errors.AsType[*bind.ImportRefusal](err)
	if !ok {
		t.Fatalf("the workbook is read with %v, want a refusal", err)
	}

	return refused
}

func TestTheFirstSheetReadsAsRowsOfText(t *testing.T) {
	data := workbook(t, func(file *excelize.File, sheet string) {
		set(t, file, sheet, "A1", "Email")
		set(t, file, sheet, "C1", "Signed up")
		set(t, file, sheet, "A3", "ann@example.com")
		set(t, file, sheet, "B3", 42)
		set(t, file, sheet, "C3", time.Date(2026, time.December, 7, 0, 0, 0, 0, time.UTC))
		format := "dd/mm/yyyy"
		style, err := file.NewStyle(&excelize.Style{CustomNumFmt: &format})
		if err != nil {
			t.Fatal(err)
		}
		if err := file.SetCellStyle(sheet, "C3", "C3", style); err != nil {
			t.Fatal(err)
		}
		set(t, file, sheet, "B4", 2.5)
		set(t, file, sheet, "D4", true)
	})
	got, err := readWorkbook(data, uncapped, math.MaxInt64)
	if err != nil {
		t.Fatal(err)
	}
	want := [][]string{{"Email", "", "Signed up"}, {"ann@example.com", "42", "2026-12-07"}, {"", "2.5", "", "true"}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, want %q", got, want)
	}
}

func TestASheetIsRefusedAtTheFirstCapThatItReaches(t *testing.T) {
	limits := caps{rows: 1, columns: 2, cellBytes: 4}
	wide := workbook(t, func(file *excelize.File, sheet string) { set(t, file, sheet, "C1", "C") })
	_, err := readWorkbook(wide, limits, math.MaxInt64)
	if got := refusalOf(t, err); got.Reason != "too_many_columns" {
		t.Errorf("a wide sheet is refused as %s", got.Reason)
	}
	long := workbook(t, func(file *excelize.File, sheet string) { set(t, file, sheet, "A1", "Email") })
	_, err = readWorkbook(long, limits, math.MaxInt64)
	if got := refusalOf(t, err); got.Reason != "cell_too_long" || got.Row != 1 {
		t.Errorf("a long cell is refused as %s in row %d", got.Reason, got.Row)
	}
	tall := workbook(t, func(file *excelize.File, sheet string) {
		set(t, file, sheet, "A1", "A")
		set(t, file, sheet, "A2", "B")
	})
	_, err = readWorkbook(tall, limits, math.MaxInt64)
	if got := refusalOf(t, err); got.Reason != "too_many_rows" {
		t.Errorf("a tall sheet is refused as %s", got.Reason)
	}
	_, err = readWorkbook([]byte("not a workbook"), limits, math.MaxInt64)
	if got := refusalOf(t, err); got.Reason != "unreadable" {
		t.Errorf("a file that isn't a workbook is refused as %s", got.Reason)
	}
}

func TestAWorkbookWhoseSharedStringsUnpackPastTheCapIsRefusedBeforeTheyAreRead(t *testing.T) {
	data := workbook(t, func(file *excelize.File, sheet string) {
		for i, letter := range "abcdefgh" {
			set(t, file, sheet, "A"+strconv.Itoa(i+1), strings.Repeat(string(letter), 32_000))
		}
	})
	if len(data) >= 64<<10 {
		t.Fatalf("the workbook packs %d bytes", len(data))
	}
	_, err := readWorkbook(data, uncapped, 128<<10)
	if got := refusalOf(t, err); got.Reason != "too_large_unpacked" {
		t.Errorf("the workbook is refused as %s", got.Reason)
	}
	rows, err := readWorkbook(data, uncapped, math.MaxInt64)
	if err != nil || len(rows) != 8 {
		t.Errorf("the workbook reads %d rows, %v", len(rows), err)
	}
}

func TestAWorkbookIsReadPastItsHeaderOffsetWithinTheImportsBytes(t *testing.T) {
	data := workbook(t, func(file *excelize.File, sheet string) {
		set(t, file, sheet, "A1", "Meetup sign-ups")
		set(t, file, sheet, "A2", "Email")
		set(t, file, sheet, "A3", "mai@example.com")
	})
	got, err := read(data, 1, uncapped, MaxBytes)
	if want := [][]string{{"Email"}, {"mai@example.com"}}; err != nil || !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, %v, want %q", got, err, want)
	}
	_, err = read(data, 0, uncapped, int64(len(data)-1))
	if got := refusalOf(t, err); got.Reason != "too_large" {
		t.Errorf("a workbook past the import's bytes is refused as %s", got.Reason)
	}
}
