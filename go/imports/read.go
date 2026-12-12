package imports

import (
	"bytes"
	"math"

	"halogenhq.dev/halogen/internal/bind"
)

// caps are the most rows, the most cells in a row and the most bytes in a
// cell that a file may hold.
type caps struct {
	rows, columns, cellBytes int
}

// workbookSignature starts a ZIP archive, which an Excel workbook is and
// which no CSV file starts with, so the file's bytes rather than its name
// tell the two apart.
var workbookSignature = []byte("PK\x03\x04")

// read returns the rows of a file past headerOffset rows, without blank
// rows, the header's first, refused at the first of limits that it reaches:
// the first sheet of an Excel workbook, whose files unpack to at most
// MaxUnpackedRatio times maxBytes, or else a CSV file.
func read(data []byte, headerOffset int, limits caps, maxBytes int64) ([][]string, error) {
	if int64(len(data)) > maxBytes {
		return nil, &bind.ImportRefusal{Reason: "too_large"}
	}
	var rows [][]string
	var err error
	if bytes.HasPrefix(data, workbookSignature) {
		rows, err = readWorkbook(data, limits, unpackedLimit(maxBytes))
	} else {
		rows, err = readCSV(data, headerOffset, limits)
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

// unpackedLimit returns how many bytes a workbook of at most maxBytes may
// unpack to.
func unpackedLimit(maxBytes int64) int64 {
	if maxBytes > math.MaxInt64/MaxUnpackedRatio {
		return math.MaxInt64
	}

	return maxBytes * MaxUnpackedRatio
}
