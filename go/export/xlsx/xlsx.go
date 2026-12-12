// Package xlsx is the export's Excel workbook, written with excelize, which
// an export offers beside its CSV file:
//
//	export.New().Formats(xlsx.Workbook{}, export.CSV{})
//
// A workbook can't be sent as it is written, so its export always runs over
// a queue batch.
package xlsx

import (
	"fmt"
	"io"
	"iter"
	"strconv"

	"github.com/xuri/excelize/v2"

	"halogenhq.dev/halogen/internal/bind"
)

// maxExactInteger is the largest integer that a cell's number holds exactly.
const maxExactInteger = 1 << 53

// Workbook is an Excel workbook of one sheet, whose first row holds the
// columns' labels in bold, frozen above the rest. A number stays a number
// where Excel holds it exactly, and a sheet that fills up continues on the
// next one, under the same header.
type Workbook struct{}

// ID returns xlsx, which the export's dialog names the format by.
func (Workbook) ID() string { return "xlsx" }

// Label returns "", so that the renderer names the format.
func (Workbook) Label() string { return "" }

// Extension returns xlsx.
func (Workbook) Extension() string { return "xlsx" }

// ContentType returns the workbook's media type.
func (Workbook) ContentType() string {
	return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
}

// IsStreamed reports false: a workbook is written whole before it is sent.
func (Workbook) IsStreamed() bool { return false }

// Write writes the workbook of headers and rows to w. A workbook's cells
// hold text, never formulas, so protected goes unused.
func (Workbook) Write(w io.Writer, headers []string, _ []bool, rows iter.Seq2[[]bind.ExportCell, error]) error {
	return write(w, headers, rows, excelize.TotalRows-1)
}

func write(w io.Writer, headers []string, rows iter.Seq2[[]bind.ExportCell, error], perSheet int) (err error) {
	file := excelize.NewFile()
	defer func() {
		if closed := file.Close(); err == nil {
			err = closed
		}
	}()
	bold, err := file.NewStyle(&excelize.Style{Font: &excelize.Font{Bold: true}})
	if err != nil {
		return err
	}
	sheets := 0
	var sheet *excelize.StreamWriter
	addSheet := func() error {
		if sheet != nil {
			if err := sheet.Flush(); err != nil {
				return err
			}
		}
		sheets++
		name := "Sheet" + strconv.Itoa(sheets)
		if sheets > 1 {
			if _, err := file.NewSheet(name); err != nil {
				return err
			}
		}
		if sheet, err = file.NewStreamWriter(name); err != nil {
			return err
		}
		if err := sheet.SetPanes(&excelize.Panes{Freeze: true, YSplit: 1, TopLeftCell: "A2", ActivePane: "bottomLeft"}); err != nil {
			return err
		}
		header := make([]any, len(headers))
		for i, label := range headers {
			header[i] = excelize.Cell{StyleID: bold, Value: cut(label)}
		}
		return sheet.SetRow("A1", header)
	}
	if err := addSheet(); err != nil {
		return err
	}
	row := 1
	for cells, err := range rows {
		if err != nil {
			return err
		}
		if row > perSheet {
			if err := addSheet(); err != nil {
				return err
			}
			row = 1
		}
		row++
		values := make([]any, len(cells))
		for i, cell := range cells {
			values[i] = value(cell)
		}
		if err := sheet.SetRow("A"+strconv.Itoa(row), values); err != nil {
			return fmt.Errorf("the export's workbook can't be written: %w", err)
		}
	}
	if err := sheet.Flush(); err != nil {
		return err
	}
	_, err = file.WriteTo(w)

	return err
}

// value returns what a cell of the workbook holds of cell: its number when
// Excel holds it exactly, and else its text, cut to what a cell holds.
func value(cell bind.ExportCell) any {
	if cell.Text == "" {
		return nil
	}
	if cell.IsNumber {
		if integer, err := strconv.ParseInt(cell.Text, 10, 64); err == nil {
			if integer <= maxExactInteger && integer >= -maxExactInteger {
				return integer
			}
			return cell.Text
		}
		if number, err := strconv.ParseFloat(cell.Text, 64); err == nil {
			return number
		}
	}

	return cut(cell.Text)
}

func cut(text string) string {
	count := 0
	for at := range text {
		if count == excelize.TotalCellChars {
			return text[:at]
		}
		count++
	}

	return text
}
