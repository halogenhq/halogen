// Package xlsx reads the first sheet of an Excel workbook with excelize, for
// the imports of a panel that takes its reader:
//
//	halogen.NewPanel("admin", policies.ViewPanel).WorkbookImports(xlsx.Reader{})
//
// An application that imports no workbook leaves the package out, and
// excelize with it. A workbook gives each cell's cached value, a formula's
// result included, with a date in ISO 8601 and a number as plain digits.
package xlsx

import (
	"archive/zip"
	"bytes"
	"errors"
	"math"
	"strconv"
	"strings"
	"time"

	"github.com/xuri/excelize/v2"
	"github.com/xuri/nfp"

	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
)

// Reader reads a workbook's first sheet for the panel's imports.
type Reader struct{}

type sheetRow struct {
	number  int
	cells   []string
	formats []cellFormat
}

// ReadWorkbook reads the first sheet of data into its rows of text, without
// its blank rows, or refuses it at the first of limits that it breaks.
func (Reader) ReadWorkbook(data []byte, limits imports.Limits) (rows [][]string, err error) {
	// excelize reads the shared strings whole, so a workbook that unpacks to too much is refused before it opens it.
	archive, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	if err := checkUnpacked(archive, limits.Unpacked); err != nil {
		return nil, err
	}
	file, err := excelize.OpenReader(bytes.NewReader(data), excelize.Options{RawCellValue: true, UnzipSizeLimit: limits.Unpacked})
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	defer func() { err = errors.Join(err, file.Close()) }()
	sheets := file.GetSheetList()
	if len(sheets) == 0 {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	read, err := readSheet(file, sheets[0], limits)
	if err != nil {
		return nil, err
	}
	if err := readFormats(archive, file, read); err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	cells := workbookCells{file: file, dates: map[int]bool{}}
	if props, err := file.GetWorkbookProps(); err == nil && props.Date1904 != nil {
		cells.date1904 = *props.Date1904
	}
	for i, row := range read {
		for column, raw := range row.cells {
			if raw == "" {
				continue
			}
			text, err := cells.text(row.formats[column], raw)
			if err != nil {
				return nil, err
			}
			if len(text) > limits.CellBytes {
				return nil, &bind.ImportRefusal{Reason: "cell_too_long", Row: i + 1}
			}
			row.cells[column] = text
		}
		for len(row.cells) > 0 && strings.TrimSpace(row.cells[len(row.cells)-1]) == "" {
			row.cells = row.cells[:len(row.cells)-1]
		}
		if len(row.cells) > 0 {
			rows = append(rows, row.cells)
		}
	}

	return rows, nil
}

func readSheet(file *excelize.File, sheet string, limits imports.Limits) (read []sheetRow, err error) {
	rows, err := file.Rows(sheet)
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	defer func() { err = errors.Join(err, rows.Close()) }()
	for number := 1; rows.Next(); number++ {
		cells, err := rows.Columns()
		if err != nil {
			return nil, &bind.ImportRefusal{Reason: "unreadable"}
		}
		var kept []string
		for column, text := range cells {
			if strings.TrimSpace(text) == "" {
				continue
			}
			if column+1 > limits.Columns {
				return nil, &bind.ImportRefusal{Reason: "too_many_columns"}
			}
			if kept == nil && len(read) >= limits.Rows {
				return nil, &bind.ImportRefusal{Reason: "too_many_rows"}
			}
			if len(text) > limits.CellBytes {
				return nil, &bind.ImportRefusal{Reason: "cell_too_long", Row: len(read) + 1}
			}
			for len(kept) < column {
				kept = append(kept, "")
			}
			kept = append(kept, text)
		}
		if kept != nil {
			read = append(read, sheetRow{number: number, cells: kept})
		}
	}
	if rows.Error() != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}

	return read, nil
}

// archive/zip fails a read past a file's declared size, so the declared sizes bound what excelize unpacks.
func checkUnpacked(archive *zip.Reader, limit int64) error {
	left := uint64(limit)
	for _, file := range archive.File {
		if file.UncompressedSize64 > left {
			return &bind.ImportRefusal{Reason: "too_large_unpacked"}
		}
		left -= file.UncompressedSize64
	}

	return nil
}

type workbookCells struct {
	file     *excelize.File
	date1904 bool
	dates    map[int]bool
}

func (c workbookCells) text(format cellFormat, raw string) (string, error) {
	number, err := strconv.ParseFloat(raw, 64)
	isNumber := err == nil
	if !isNumber && !strings.HasPrefix(raw, "#") {
		return raw, nil
	}
	switch format.kind {
	case "b":
		return strconv.FormatBool(raw == "1" || strings.EqualFold(raw, "true")), nil
	case "e":
		return "", nil
	case "d", "s", "str", "inlineStr":
		return raw, nil
	}
	if !isNumber {
		return raw, nil
	}
	isDate, err := c.isDate(format.style)
	if err != nil {
		return "", err
	}
	if isDate {
		if date, err := excelize.ExcelDateToTime(number, c.date1904); err == nil {
			if date.Hour() == 0 && date.Minute() == 0 && date.Second() == 0 {
				return date.Format(time.DateOnly), nil
			}
			return date.Format(time.DateTime), nil
		}
	}
	if number == math.Trunc(number) {
		return strconv.FormatFloat(number, 'f', 0, 64), nil
	}

	// A formula's 59.97 is 59.970000000000006 in the file, and a spreadsheet shows 15 digits.
	number, err = strconv.ParseFloat(strconv.FormatFloat(number, 'g', 15, 64), 64)

	return strconv.FormatFloat(number, 'f', -1, 64), err
}

func (c workbookCells) isDate(style int) (bool, error) {
	if isDate, ok := c.dates[style]; ok {
		return isDate, nil
	}
	definition, err := c.file.GetStyle(style)
	if err != nil {
		return false, err
	}
	var isDate bool
	if definition.CustomNumFmt != nil {
		parser := nfp.NumberFormatParser()
		if sections := parser.Parse(*definition.CustomNumFmt); len(sections) > 0 {
			for _, token := range sections[0].Items {
				isDate = isDate || token.TType == nfp.TokenTypeDateTimes || token.TType == nfp.TokenTypeElapsedDateTimes
			}
		}
	} else {
		id := definition.NumFmt
		isDate = id >= 14 && id <= 22 || id >= 27 && id <= 36 || id >= 45 && id <= 47 || id >= 50 && id <= 58
	}
	c.dates[style] = isDate

	return isDate, nil
}
