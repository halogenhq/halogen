package imports

import (
	"bytes"
	"encoding/csv"
	"errors"
	"io"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/encoding"
	"golang.org/x/text/encoding/charmap"
	utf16 "golang.org/x/text/encoding/unicode"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/csvfile"
)

// The order breaks a tie.
var separators = []rune{',', ';', '\t', '|'}

// A file is UTF-8, UTF-16 after its byte order mark, or else Windows-1252.
func readCSV(data []byte, headerOffset int, limits bind.ImportLimits) ([][]string, error) {
	text, err := decode(data)
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	separator := separatorOf(text, headerOffset)
	if err := check(text, separator, limits.Columns); err != nil {
		return nil, err
	}
	reader := csv.NewReader(strings.NewReader(text))
	reader.Comma, reader.LazyQuotes = separator, true
	reader.FieldsPerRecord = -1
	var rows [][]string
	for {
		row, err := reader.Read()
		if errors.Is(err, io.EOF) {
			return rows, nil
		}
		if err != nil {
			return nil, err
		}
		switch {
		case slices.ContainsFunc(row, func(cell string) bool { return len(cell) > limits.CellBytes }):
			return nil, &bind.ImportRefusal{Reason: "cell_too_long", Row: len(rows) + 1}
		case strings.TrimSpace(strings.Join(row, "")) == "":
			continue
		case len(rows) >= limits.Rows:
			return nil, &bind.ImportRefusal{Reason: "too_many_rows"}
		}
		for i, cell := range row {
			row[i] = csvfile.Unprotect(cell)
		}
		rows = append(rows, row)
	}
}

// conformance/vectors/csv-files.json has the files that this refuses.
// csv.Reader needs lazy quotes for a quote within a cell, as in 5" pipe, with
// which it also takes a quoted cell that text follows or that nothing closes.
// And it builds every cell of a row before a cap can refuse the row.
func check(text string, separator rune, columns int) error {
	cells, starts, quoted := 1, true, false
	for i := 0; i < len(text); i++ {
		char := text[i]
		switch {
		case quoted && char == '"' && strings.HasPrefix(text[i+1:], `"`):
			i++
		case quoted && char == '"':
			quoted = false
			if !endsCell(text[i+1:], separator) {
				return &bind.ImportRefusal{Reason: "unreadable"}
			}
		case quoted:
		case char == '"' && starts:
			quoted, starts = true, false
		case rune(char) == separator:
			if cells++; cells > columns {
				return &bind.ImportRefusal{Reason: "too_many_columns"}
			}
			starts = true
		case char == '\n':
			cells, starts = 1, true
		default:
			starts = false
		}
	}
	if quoted {
		return &bind.ImportRefusal{Reason: "unreadable"}
	}

	return nil
}

func endsCell(rest string, separator rune) bool {
	return rest == "" || rest == "\r" || rest[0] == '\n' || rune(rest[0]) == separator || strings.HasPrefix(rest, "\r\n")
}

func decode(data []byte) (string, error) {
	var decoder *encoding.Decoder
	switch {
	case bytes.HasPrefix(data, []byte{0xEF, 0xBB, 0xBF}):
		return strings.ToValidUTF8(string(data[3:]), string(utf8.RuneError)), nil
	case bytes.HasPrefix(data, []byte{0xFF, 0xFE}):
		decoder = utf16.UTF16(utf16.LittleEndian, utf16.ExpectBOM).NewDecoder()
	case bytes.HasPrefix(data, []byte{0xFE, 0xFF}):
		decoder = utf16.UTF16(utf16.BigEndian, utf16.ExpectBOM).NewDecoder()
	case utf8.Valid(data):
		return string(data), nil
	default:
		decoder = charmap.Windows1252.NewDecoder()
	}
	decoded, err := decoder.Bytes(data)

	return string(decoded), err
}

func separatorOf(text string, headerOffset int) rune {
	counts := make([]int, len(separators))
	line, blank, starts, quoted := 0, true, true, false
scan:
	for _, char := range text {
		switch {
		case char == '"' && (quoted || starts):
			// The second of two quotes opens the cell again.
			quoted, starts, blank = !quoted, quoted, false
		case (char == '\n' || char == '\r') && !quoted:
			if !blank {
				if line == headerOffset {
					break scan
				}
				line++
			}
			blank, starts = true, true
		case !quoted:
			blank = blank && unicode.IsSpace(char)
			i := slices.Index(separators, char)
			starts = i >= 0
			if starts && line == headerOffset {
				counts[i]++
			}
		}
	}
	best := 0
	for i, count := range counts {
		if count > counts[best] {
			best = i
		}
	}
	if counts[best] == 0 {
		return ','
	}

	return separators[best]
}
