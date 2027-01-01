package xlsx

import (
	"archive/zip"
	"bytes"
	"errors"
	"math"
	"runtime"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/xuri/excelize/v2"

	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
)

func uncapped(unpacked int64) imports.Limits {
	return imports.Limits{Rows: math.MaxInt, Columns: math.MaxInt, Unpacked: unpacked}
}

// write fills the first of two sheets.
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
		style, err := file.NewStyle(&excelize.Style{CustomNumFmt: new("dd/mm/yyyy")})
		if err != nil {
			t.Fatal(err)
		}
		if err := file.SetCellStyle(sheet, "C3", "C3", style); err != nil {
			t.Fatal(err)
		}
		set(t, file, sheet, "B4", 2.5)
		set(t, file, sheet, "D4", true)
		set(t, file, sheet, "E4", 59.970000000000006)
	})
	got, err := Reader{}.ReadWorkbook(data, uncapped(math.MaxInt64))
	if err != nil {
		t.Fatal(err)
	}
	want := [][]string{{"Email", "", "Signed up"}, {"ann@example.com", "42", "2026-12-07"}, {"", "2.5", "", "true", "59.97"}}
	if !slices.EqualFunc(got, want, slices.Equal) {
		t.Errorf("rows = %q, want %q", got, want)
	}
}

func TestASheetIsRefusedAtTheFirstCapThatItReaches(t *testing.T) {
	limits := imports.Limits{Rows: 1, Columns: 2, Unpacked: math.MaxInt64}
	wide := workbook(t, func(file *excelize.File, sheet string) { set(t, file, sheet, "C1", "C") })
	_, err := Reader{}.ReadWorkbook(wide, limits)
	if got := refusalOf(t, err); got.Reason != "too_many_columns" {
		t.Errorf("a wide sheet is refused as %s", got.Reason)
	}
	tall := workbook(t, func(file *excelize.File, sheet string) {
		set(t, file, sheet, "A1", "A")
		set(t, file, sheet, "A2", "B")
	})
	_, err = Reader{}.ReadWorkbook(tall, limits)
	if got := refusalOf(t, err); got.Reason != "too_many_rows" {
		t.Errorf("a tall sheet is refused as %s", got.Reason)
	}
	_, err = Reader{}.ReadWorkbook([]byte("not a workbook"), limits)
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
	_, err := Reader{}.ReadWorkbook(data, uncapped(128<<10))
	if got := refusalOf(t, err); got.Reason != "too_large_unpacked" {
		t.Errorf("the workbook is refused as %s", got.Reason)
	}
	rows, err := Reader{}.ReadWorkbook(data, uncapped(math.MaxInt64))
	if err != nil || len(rows) != 8 {
		t.Errorf("the workbook reads %d rows, %v", len(rows), err)
	}
}

func TestTheTextOfEveryCellCountsAsUnpacked(t *testing.T) {
	text := strings.Repeat("a", 32_000)
	data := workbook(t, func(file *excelize.File, sheet string) {
		for row := range 8 {
			set(t, file, sheet, "A"+strconv.Itoa(row+1), text)
		}
	})
	_, err := Reader{}.ReadWorkbook(data, uncapped(128<<10))
	if got := refusalOf(t, err); got.Reason != "too_large_unpacked" {
		t.Errorf("the workbook is refused as %s", got.Reason)
	}
	rows, err := Reader{}.ReadWorkbook(data, uncapped(512<<10))
	if err != nil || len(rows) != 8 {
		t.Errorf("the workbook reads %d rows, %v", len(rows), err)
	}
}

// Excel writes such cells for a border or a fill that runs across a sheet.
func TestBlankCellsInAFarColumnTakeNoMemory(t *testing.T) {
	sheet := strings.Builder{}
	sheet.WriteString(`<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>`)
	sheet.WriteString(`<row r="1"><c r="A1" t="inlineStr"><is><t>Seats</t></is></c></row><row r="2"><c r="A2"><v>12</v></c></row>`)
	for row := 3; row < 10_000; row++ {
		at := strconv.Itoa(row)
		sheet.WriteString(`<row r="` + at + `"><c r="XFD` + at + `"/></row>`)
	}
	sheet.WriteString(`</sheetData></worksheet>`)
	data := replacing(t, workbook(t, func(*excelize.File, string) {}), "xl/worksheets/sheet1.xml", sheet.String())

	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	rows, err := Reader{}.ReadWorkbook(data, imports.Limits{Rows: 10_000, Columns: 200, Unpacked: math.MaxInt64})
	runtime.ReadMemStats(&after)
	if err != nil || !slices.EqualFunc(rows, [][]string{{"Seats"}, {"12"}}, slices.Equal) {
		t.Errorf("the workbook reads %v, %v", rows, err)
	}
	if took := after.TotalAlloc - before.TotalAlloc; took > 1<<30 {
		t.Errorf("reading the workbook took %d MiB", took>>20)
	}
}

func TestANumberTakesTheDateStyleOfItsRowOrItsColumn(t *testing.T) {
	data := workbook(t, func(file *excelize.File, sheet string) {
		date, err := file.NewStyle(&excelize.Style{NumFmt: 14})
		if err != nil {
			t.Fatal(err)
		}
		if err := errors.Join(file.SetColStyle(sheet, "B", date), file.SetRowStyle(sheet, 2, 2, date)); err != nil {
			t.Fatal(err)
		}
	})
	data = replacing(t, data, "xl/worksheets/sheet1.xml", `<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
		<cols><col min="2" max="2" width="9" style="1"/></cols>
		<sheetData><row r="1"><c><v>45000</v></c><c><v>45000</v></c></row><row r="2" s="1" customFormat="1"><c r="A2"><v>45000</v></c></row></sheetData></worksheet>`)
	rows, err := Reader{}.ReadWorkbook(data, uncapped(math.MaxInt64))
	if err != nil || !slices.EqualFunc(rows, [][]string{{"45000", "2023-03-15"}, {"2023-03-15"}}, slices.Equal) {
		t.Errorf("the workbook reads %v, %v", rows, err)
	}
}

// replacing is the workbook with another text in its part of name.
func replacing(t *testing.T, data []byte, name, text string) []byte {
	t.Helper()
	archive, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		t.Fatal(err)
	}
	var written bytes.Buffer
	copied := zip.NewWriter(&written)
	for _, part := range archive.File {
		if part.Name != name {
			if err := copied.Copy(part); err != nil {
				t.Fatal(err)
			}
			continue
		}
		into, err := copied.Create(name)
		if err != nil {
			t.Fatal(err)
		}
		if _, err := into.Write([]byte(text)); err != nil {
			t.Fatal(err)
		}
	}
	if err := copied.Close(); err != nil {
		t.Fatal(err)
	}

	return written.Bytes()
}
