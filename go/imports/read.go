package imports

import (
	"bytes"
	"math"

	"halogenhq.dev/halogen/internal/bind"
)

type caps struct {
	rows, columns, cellBytes int
}

// An Excel workbook is a ZIP archive, so the file's bytes rather than its name tell it from a CSV file.
var workbookSignature = []byte("PK\x03\x04")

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

func unpackedLimit(maxBytes int64) int64 {
	if maxBytes > math.MaxInt64/MaxUnpackedRatio {
		return math.MaxInt64
	}

	return maxBytes * MaxUnpackedRatio
}
