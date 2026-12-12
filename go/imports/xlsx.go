package imports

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

	"halogenhq.dev/halogen/internal/bind"
)

// sheetRow is a row of a sheet that holds a cell, with its number on the
// sheet.
type sheetRow struct {
	number int
	cells  []string
}

// readWorkbook returns the rows of the first sheet of the Excel workbook
// data, each its cells as text, without blank rows, within limits: a number
// as a spreadsheet shows it, without a trailing .0, a date as 2026-12-07, a
// date and time as 2026-12-07 09:30:00, a boolean as true or false, an
// error as nothing and a formula as its last result. A workbook whose files
// unpack to more than unpacked bytes is refused before excelize opens it,
// as excelize reads the shared strings whole.
func readWorkbook(data []byte, limits caps, unpacked int64) (rows [][]string, err error) {
	if err := checkUnpacked(data, unpacked); err != nil {
		return nil, err
	}
	file, err := excelize.OpenReader(bytes.NewReader(data), excelize.Options{RawCellValue: true, UnzipSizeLimit: unpacked})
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
	// The caps hold the sheet to a bounded size before its cells' types and
	// styles load it whole.
	cells := workbookCells{file: file, sheet: sheets[0], dates: map[int]bool{}}
	if props, err := file.GetWorkbookProps(); err == nil && props.Date1904 != nil {
		cells.date1904 = *props.Date1904
	}
	for i, row := range read {
		for column, raw := range row.cells {
			if raw == "" {
				continue
			}
			text, err := cells.text(column+1, row.number, raw)
			if err != nil {
				return nil, err
			}
			if len(text) > limits.cellBytes {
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

// readSheet returns the rows of sheet that hold a cell, each with its cells
// as excelize reads them, a blank cell before another as "", refused at the
// first of limits that a cell reaches.
func readSheet(file *excelize.File, sheet string, limits caps) (read []sheetRow, err error) {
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
			if column+1 > limits.columns {
				return nil, &bind.ImportRefusal{Reason: "too_many_columns"}
			}
			if kept == nil && len(read) >= limits.rows {
				return nil, &bind.ImportRefusal{Reason: "too_many_rows"}
			}
			if len(text) > limits.cellBytes {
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

// checkUnpacked refuses the archive data when its files declare more than
// limit bytes unpacked in all. archive/zip fails a read past a file's
// declared size, so those sizes bound what excelize unpacks.
func checkUnpacked(data []byte, limit int64) error {
	archive, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		return &bind.ImportRefusal{Reason: "unreadable"}
	}
	left := uint64(limit)
	for _, file := range archive.File {
		if file.UncompressedSize64 > left {
			return &bind.ImportRefusal{Reason: "too_large_unpacked"}
		}
		left -= file.UncompressedSize64
	}

	return nil
}

// workbookCells reads the type and the number format of a sheet's cells,
// with whether each style that the sheet uses formats a date.
type workbookCells struct {
	file     *excelize.File
	sheet    string
	date1904 bool
	dates    map[int]bool
}

// text returns the text of the cell at column and row, whose raw value is
// raw, as a CSV file of the sheet would hold it.
func (c workbookCells) text(column, row int, raw string) (string, error) {
	number, err := strconv.ParseFloat(raw, 64)
	isNumber := err == nil
	if !isNumber && !strings.HasPrefix(raw, "#") {
		return raw, nil
	}
	name, err := excelize.CoordinatesToCellName(column, row)
	if err != nil {
		return "", err
	}
	kind, err := c.file.GetCellType(c.sheet, name)
	if err != nil {
		return "", err
	}
	switch kind {
	case excelize.CellTypeBool:
		return strconv.FormatBool(raw == "1" || strings.EqualFold(raw, "true")), nil
	case excelize.CellTypeError:
		return "", nil
	case excelize.CellTypeUnset, excelize.CellTypeNumber:
		if !isNumber {
			return raw, nil
		}
	default:
		return raw, nil
	}
	style, err := c.file.GetCellStyle(c.sheet, name)
	if err != nil {
		return "", err
	}
	isDate, err := c.isDate(style)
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
	if number == math.Trunc(number) && math.Abs(number) < 1e15 {
		return strconv.FormatFloat(number, 'f', 0, 64), nil
	}

	return strconv.FormatFloat(number, 'f', -1, 64), nil
}

// isDate reports whether the style whose index is style formats a number as
// a date, a time or a duration: one of the built-in formats that are, or a
// format of the workbook's own whose first section has a date or time code.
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
