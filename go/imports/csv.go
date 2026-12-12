package imports

import (
	"bytes"
	"strings"
	"unicode"
	"unicode/utf8"

	"golang.org/x/text/encoding"
	"golang.org/x/text/encoding/charmap"
	utf16 "golang.org/x/text/encoding/unicode"

	"halogenhq.dev/halogen/internal/bind"
)

// separators are the separators that a file's cells may have, in the order
// that breaks a tie.
var separators = []rune{',', ';', '\t', '|'}

// caps are the most rows, the most cells in a row and the most bytes in a
// cell that a file may hold.
type caps struct {
	rows, columns, cellBytes int
}

// read returns the rows of a CSV file, past headerOffset rows and without
// blank rows, the header's first: in UTF-8, or UTF-16 after its byte order
// mark, or Windows-1252 when it isn't UTF-8; its cells separated by the
// separator that its header holds the most of; a quoted cell holding
// separators, line breaks and its quotes doubled.
func read(data []byte, headerOffset int, limits caps, maxBytes int64) ([][]string, error) {
	if int64(len(data)) > maxBytes {
		return nil, &bind.ImportRefusal{Reason: "too_large"}
	}
	text, err := decode(data)
	if err != nil {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	separator := separatorOf(text, headerOffset)
	var rows [][]string
	var row []string
	var cell strings.Builder
	quoted := false
	end := func() error {
		row = append(row, cell.String())
		cell.Reset()
		if strings.TrimSpace(strings.Join(row, "")) != "" {
			if len(rows) >= limits.rows {
				return &bind.ImportRefusal{Reason: "too_many_rows"}
			}
			rows = append(rows, row)
		}
		row = nil

		return nil
	}
	add := func(char rune) error {
		cell.WriteRune(char)
		if cell.Len() > limits.cellBytes {
			return &bind.ImportRefusal{Reason: "cell_too_long", Row: len(rows) + 1}
		}

		return nil
	}
	chars := []rune(text)
	for i := 0; i < len(chars); i++ {
		char := chars[i]
		next := rune(0)
		if i+1 < len(chars) {
			next = chars[i+1]
		}
		var err error
		switch {
		case char == '"' && quoted && next == '"':
			err = add('"')
			i++
		case char == '"' && quoted:
			quoted = false
		case char == '"' && cell.Len() == 0:
			quoted = true
		case char == separator && !quoted:
			row = append(row, cell.String())
			cell.Reset()
			if len(row)+1 > limits.columns {
				err = &bind.ImportRefusal{Reason: "too_many_columns"}
			}
		case char == '\r' && !quoted && next == '\n':
		case char == '\n' && !quoted:
			err = end()
		default:
			err = add(char)
		}
		if err != nil {
			return nil, err
		}
	}
	if quoted {
		return nil, &bind.ImportRefusal{Reason: "unreadable"}
	}
	if cell.Len() > 0 || len(row) > 0 {
		if err := end(); err != nil {
			return nil, err
		}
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

// decode returns data as text: after a byte order mark in its encoding, as
// UTF-8 when it is, and else as Windows-1252.
func decode(data []byte) (string, error) {
	var decoder *encoding.Decoder
	switch {
	case bytes.HasPrefix(data, []byte{0xEF, 0xBB, 0xBF}):
		return string(data[3:]), nil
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

// separatorOf returns the separator that the header, the line past
// headerOffset lines that aren't blank, holds the most of outside quotes,
// or a comma when it holds none.
func separatorOf(text string, headerOffset int) rune {
	counts := make([]int, len(separators))
	line, blank, quoted := 0, true, false
scan:
	for _, char := range text {
		switch {
		case char == '"':
			quoted, blank = !quoted, false
		case (char == '\n' || char == '\r') && !quoted:
			if !blank {
				if line == headerOffset {
					break scan
				}
				line++
			}
			blank = true
		case !quoted:
			blank = blank && unicode.IsSpace(char)
			if line == headerOffset {
				for i, separator := range separators {
					if separator == char {
						counts[i]++
					}
				}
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
