package imports

import (
	"bytes"
	"math"

	"golang.org/x/text/encoding"

	"halogenhq.dev/halogen/internal/bind"
)

// Limits are what a file that an import reads holds at most: its rows and a
// row's cells, and the bytes that a workbook's files unpack to, which its
// cells' text keeps to as well.
type Limits struct {
	Rows, Columns int
	Unpacked      int64
}

// WorkbookReader reads the first sheet of an Excel workbook into its rows of
// text, without its blank rows, and refuses it at the first of limits that
// it breaks. Package imports/xlsx implements it, and a panel's
// WorkbookImports takes it.
type WorkbookReader interface {
	ReadWorkbook(data []byte, limits Limits) ([][]string, error)
}

// An Excel workbook is a ZIP archive, so the file's bytes rather than its name tell it from a CSV file.
var workbookSignature = []byte("PK\x03\x04")

func read(data []byte, legacy encoding.Encoding, headerOffset int, limits bind.ImportLimits, maxBytes int64, workbooks bind.WorkbookReader) ([][]string, error) {
	if int64(len(data)) > maxBytes {
		return nil, &bind.ImportRefusal{Reason: "too_large"}
	}
	var rows [][]string
	var err error
	switch {
	case !bytes.HasPrefix(data, workbookSignature):
		rows, err = readCSV(data, legacy, headerOffset, limits)
	case workbooks == nil:
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	default:
		rows, err = workbooks.ReadWorkbook(data, limits)
	}
	if err != nil {
		return nil, err
	}
	if headerOffset >= len(rows) {
		return nil, &bind.ImportRefusal{Reason: "empty"}
	}
	rows = rows[headerOffset:]
	if len(rows) < 2 {
		return nil, &bind.ImportRefusal{Reason: "empty"}
	}

	return rows, nil
}

func unpackedLimit(maxBytes int64) int64 {
	if maxBytes > math.MaxInt64/maxUnpackedRatio {
		return math.MaxInt64
	}

	return maxBytes * maxUnpackedRatio
}
